use anyhow::{Result, bail};
use oxc_ast::ast::*;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_function;
use serde::Serialize;
use std::cell::RefCell;

#[derive(Debug, Serialize, Clone)]
pub struct VmInfo {
    pub entry_pc: u32,
    pub heap_boundary: u32,
    pub initial_this: String,
    pub prim_names: PrimNames,
}

#[derive(Debug, Serialize, Clone, Default)]
pub struct PrimNames {
    pub read_u8: String,
    pub read_u16: String,
    pub read_u24: String,
    pub slot_get: String,
    pub slot_set: String,
    pub slot_get_raw: String,
    pub slot_set_raw: String,
    pub slot_inc: String,
    pub box_heap: String,
    pub unwind: String,
    pub runner: String,
}

struct RunnerFinder<'a> {
    runner_param_e: RefCell<Option<String>>,
    entry_call: RefCell<Option<EntryCall>>,
    _phantom: std::marker::PhantomData<&'a ()>,
}

#[derive(Debug, Clone)]
struct EntryCall {
    pc: u32,
    heap_boundary: u32,
    this_name: Option<String>,
}

impl<'a> Visit<'a> for RunnerFinder<'a> {
    fn visit_function(&mut self, f: &Function<'a>, _flags: oxc_syntax::scope::ScopeFlags) {
        if let Some(body) = &f.body {
            if looks_like_runner(body) && f.params.items.len() == 6 {
                if let BindingPatternKind::BindingIdentifier(id) = &f.params.items[5].pattern.kind {
                    *self.runner_param_e.borrow_mut() = Some(id.name.to_string());
                }
            }
        }
        walk_function(self, f, _flags);
    }

    fn visit_call_expression(&mut self, c: &CallExpression<'a>) {
        if let Expression::Identifier(_id) = &c.callee {
            if c.arguments.len() == 6 {
                let pc = num_arg(&c.arguments, 0);
                let heap = num_arg(&c.arguments, 5);
                if let (Some(pc), Some(heap)) = (pc, heap) {
                    if pc == 0.0 && heap >= 10.0 && heap <= 100.0 {
                        let this_name = match c.arguments.get(2).and_then(|a| a.as_expression()) {
                            Some(Expression::Identifier(i)) => Some(i.name.to_string()),
                            _ => None,
                        };
                        *self.entry_call.borrow_mut() = Some(EntryCall {
                            pc: pc as u32,
                            heap_boundary: heap as u32,
                            this_name,
                        });
                    }
                }
            }
        }
        oxc_ast_visit::walk::walk_call_expression(self, c);
    }
}

fn num_arg(args: &oxc_allocator::Vec<Argument>, i: usize) -> Option<f64> {
    match args.get(i).and_then(|a| a.as_expression()) {
        Some(Expression::NumericLiteral(n)) => Some(n.value),
        _ => None,
    }
}

fn looks_like_runner(body: &FunctionBody) -> bool {
    let mut has_for = false;
    let mut has_try = false;
    let mut has_slot_init = false;
    for s in &body.statements {
        if let Statement::VariableDeclaration(vd) = s {
            for d in &vd.declarations {
                if let Some(Expression::ObjectExpression(o)) = &d.init {
                    if o.properties.len() >= 5 {
                        has_slot_init = true;
                    }
                }
            }
        }
        if matches!(s, Statement::ForStatement(_)) {
            has_for = true;
            if let Statement::ForStatement(fs) = s {
                if let Statement::BlockStatement(b) = &fs.body {
                    for bs in &b.body {
                        if matches!(bs, Statement::TryStatement(_)) {
                            has_try = true;
                        }
                    }
                }
            }
        }
    }
    has_for && has_try && has_slot_init
}

pub fn extract(prog: &Program) -> Result<VmInfo> {
    let mut finder = RunnerFinder {
        runner_param_e: RefCell::new(None),
        entry_call: RefCell::new(None),
        _phantom: std::marker::PhantomData,
    };
    finder.visit_program(prog);
    let entry = finder.entry_call.into_inner();
    let Some(entry) = entry else { bail!("entry x(0,...,heap) call not found"); };

    Ok(VmInfo {
        entry_pc: entry.pc,
        heap_boundary: entry.heap_boundary,
        initial_this: entry.this_name.unwrap_or_default(),
        prim_names: PrimNames::default(),
    })
}
