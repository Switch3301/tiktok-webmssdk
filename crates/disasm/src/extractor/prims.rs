use anyhow::{Result, bail};
use oxc_ast::ast::*;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_function;
use serde::Serialize;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, Hash)]
pub enum Prim {
    ReadU8,
    ReadU16,
    ReadU24,
    SlotGet,
    SlotSet,
    SlotGetRaw,
    SlotSetRaw,
    SlotInc,
    BoxHeap,
    Unwind,
    Runner,
    BytecodeArr,
    HeapBoundaryField,
    ReturnSlot,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PrimMap {
    pub by_name: HashMap<String, Prim>,
    pub by_prim: HashMap<String, String>,
    pub bytecode_var: Option<String>,
    pub heap_boundary_field: String,
    pub pc_field: String,
    pub slot_array_field: String,
    pub call_stack_field: String,
    pub exc_stack_field: String,
    pub parent_field: String,
    pub return_slot: u32,
    pub this_slot: u32,
    pub args_slot: u32,
    pub endian: Endian,
}

impl PrimMap {
    pub fn name_of(&self, p: Prim) -> Option<&str> {
        match p {
            Prim::ReadU8 => self.by_prim.get("ReadU8").map(|s| s.as_str()),
            Prim::ReadU16 => self.by_prim.get("ReadU16").map(|s| s.as_str()),
            Prim::ReadU24 => self.by_prim.get("ReadU24").map(|s| s.as_str()),
            Prim::SlotGet => self.by_prim.get("SlotGet").map(|s| s.as_str()),
            Prim::SlotSet => self.by_prim.get("SlotSet").map(|s| s.as_str()),
            Prim::SlotGetRaw => self.by_prim.get("SlotGetRaw").map(|s| s.as_str()),
            Prim::SlotSetRaw => self.by_prim.get("SlotSetRaw").map(|s| s.as_str()),
            Prim::SlotInc => self.by_prim.get("SlotInc").map(|s| s.as_str()),
            Prim::BoxHeap => self.by_prim.get("BoxHeap").map(|s| s.as_str()),
            Prim::Unwind => self.by_prim.get("Unwind").map(|s| s.as_str()),
            Prim::Runner => self.by_prim.get("Runner").map(|s| s.as_str()),
            _ => None,
        }
    }

    fn record(&mut self, p: Prim, name: &str) {
        self.by_name.insert(name.to_string(), p);
        self.by_prim.insert(prim_key(p).to_string(), name.to_string());
    }
}

fn prim_key(p: Prim) -> &'static str {
    match p {
        Prim::ReadU8 => "ReadU8",
        Prim::ReadU16 => "ReadU16",
        Prim::ReadU24 => "ReadU24",
        Prim::SlotGet => "SlotGet",
        Prim::SlotSet => "SlotSet",
        Prim::SlotGetRaw => "SlotGetRaw",
        Prim::SlotSetRaw => "SlotSetRaw",
        Prim::SlotInc => "SlotInc",
        Prim::BoxHeap => "BoxHeap",
        Prim::Unwind => "Unwind",
        Prim::Runner => "Runner",
        Prim::BytecodeArr => "BytecodeArr",
        Prim::HeapBoundaryField => "HeapBoundaryField",
        Prim::ReturnSlot => "ReturnSlot",
    }
}

struct Finder<'a> {
    map: RefCell<PrimMap>,
    _p: std::marker::PhantomData<&'a ()>,
}

impl<'a> Visit<'a> for Finder<'a> {
    fn visit_function(&mut self, f: &Function<'a>, flags: oxc_syntax::scope::ScopeFlags) {
        if let Some(name) = f.id.as_ref().map(|i| i.name.to_string()) {
            if let Some(body) = &f.body {
                self.classify(&name, &f.params, body);
            }
        }
        walk_function(self, f, flags);
    }

    fn visit_variable_declarator(&mut self, d: &VariableDeclarator<'a>) {
        let Some(init) = &d.init else { return };
        let name = match &d.id.kind {
            BindingPatternKind::BindingIdentifier(id) => id.name.to_string(),
            _ => return,
        };
        if let Expression::FunctionExpression(f) = init {
            if let Some(body) = &f.body {
                self.classify(&name, &f.params, body);
            }
        }
    }
}

impl<'a> Finder<'a> {
    fn classify(&self, name: &str, params: &FormalParameters<'a>, body: &FunctionBody<'a>) {
        let n_params = params.items.len();

        if n_params == 1 {
            if let Some((shape, endian)) = analyze_read(body) {
                let mut m = self.map.borrow_mut();
                match shape {
                    ReadShape::U8 => m.record(Prim::ReadU8, name),
                    ReadShape::U16 => { m.record(Prim::ReadU16, name); m.endian = endian; }
                    ReadShape::U24 => { m.record(Prim::ReadU24, name); m.endian = endian; }
                }
                return;
            }
        }

        if n_params == 2 {
            if let Some(is_raw) = analyze_slot_get(body) {
                let p = if is_raw { Prim::SlotGetRaw } else { Prim::SlotGet };
                self.map.borrow_mut().record(p, name);
                return;
            }
            if let Some(is_raw) = analyze_slot_inc(body) {
                if !is_raw { self.map.borrow_mut().record(Prim::SlotInc, name); return; }
            }
        }

        if n_params == 3 {
            if let Some(is_raw) = analyze_slot_set(body) {
                let p = if is_raw { Prim::SlotSetRaw } else { Prim::SlotSet };
                self.map.borrow_mut().record(p, name);
                return;
            }
        }

        if n_params == 1 && looks_like_box(body) {
            self.map.borrow_mut().record(Prim::BoxHeap, name);
            return;
        }

        if n_params == 1 && looks_like_unwind(body) {
            self.map.borrow_mut().record(Prim::Unwind, name);
            return;
        }

        if n_params == 6 && looks_like_runner(body) {
            self.map.borrow_mut().record(Prim::Runner, name);
            if let Some(info) = extract_runner_fields(params, body) {
                let mut m = self.map.borrow_mut();
                m.pc_field = info.pc_field;
                m.slot_array_field = info.slot_array_field;
                m.call_stack_field = info.call_stack_field;
                m.exc_stack_field = info.exc_stack_field;
                m.parent_field = info.parent_field;
                m.heap_boundary_field = info.heap_boundary_field;
                m.return_slot = info.return_slot;
                m.this_slot = info.this_slot;
                m.args_slot = info.args_slot;
                m.bytecode_var = info.bytecode_var;
            }
        }
    }
}

#[derive(Debug)]
enum ReadShape { U8, U16, U24 }

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq, Default)]
pub enum Endian {
    #[default]
    Little,
    Big,
}

fn analyze_read(body: &FunctionBody) -> Option<(ReadShape, Endian)> {
    if body.statements.len() != 1 { return None; }
    let Statement::ReturnStatement(r) = &body.statements[0] else { return None; };
    let expr = r.argument.as_ref()?;
    let mut reads: Vec<u32> = Vec::new();
    count_byte_reads(expr, 0, &mut reads);
    let shape = match reads.len() {
        1 => ReadShape::U8,
        2 => ReadShape::U16,
        3 => ReadShape::U24,
        _ => return None,
    };
    let endian = if reads.len() < 2 || reads[0] < reads[reads.len() - 1] {
        Endian::Little
    } else {
        Endian::Big
    };
    Some((shape, endian))
}

fn count_byte_reads(e: &Expression, shift: u32, acc: &mut Vec<u32>) {
    match e {
        Expression::ComputedMemberExpression(m) => {
            if let Expression::Identifier(_) = &m.object {
                if let Expression::UpdateExpression(_) = &m.expression {
                    acc.push(shift);
                }
            }
        }
        Expression::BinaryExpression(b) => {
            if b.operator == oxc_syntax::operator::BinaryOperator::ShiftLeft {
                let n = match strip_paren(&b.right) {
                    Expression::NumericLiteral(v) => v.value as u32,
                    _ => shift,
                };
                count_byte_reads(&b.left, n, acc);
                return;
            }
            count_byte_reads(&b.left, shift, acc);
            count_byte_reads(&b.right, shift, acc);
        }
        Expression::ParenthesizedExpression(p) => count_byte_reads(&p.expression, shift, acc),
        _ => {}
    }
}

fn analyze_slot_get(body: &FunctionBody) -> Option<bool> {
    if body.statements.len() != 1 { return None; }
    let Statement::ReturnStatement(r) = &body.statements[0] else { return None; };
    let expr = r.argument.as_ref()?;
    let inner = strip_paren(expr);
    match inner {
        Expression::ConditionalExpression(c) => {
            let is_boxed = is_static_member_v(&c.consequent);
            let is_raw = is_static_member_v(&c.alternate);
            if is_boxed && !is_raw { Some(false) } else { None }
        }
        Expression::ComputedMemberExpression(_) => Some(true),
        _ => None,
    }
}

fn analyze_slot_inc(body: &FunctionBody) -> Option<bool> {
    if body.statements.len() != 1 { return None; }
    let Statement::ReturnStatement(r) = &body.statements[0] else { return None; };
    let expr = r.argument.as_ref()?;
    let inner = strip_paren(expr);
    if let Expression::ConditionalExpression(c) = inner {
        let c_has_inc = contains_update(&c.consequent);
        let a_has_inc = contains_update(&c.alternate);
        if c_has_inc && a_has_inc { return Some(false); }
    }
    None
}

fn contains_update(e: &Expression) -> bool {
    match e {
        Expression::UpdateExpression(_) => true,
        Expression::ParenthesizedExpression(p) => contains_update(&p.expression),
        _ => false,
    }
}

fn analyze_slot_set(body: &FunctionBody) -> Option<bool> {
    if body.statements.len() != 1 { return None; }
    let stmt = &body.statements[0];
    let Statement::ExpressionStatement(es) = stmt else { return None; };
    let inner = strip_paren(&es.expression);
    match inner {
        Expression::ConditionalExpression(c) => {
            let c_is_boxed = is_assign_to_v(&c.consequent);
            let a_is_raw = is_assign_to_computed(&c.alternate);
            if c_is_boxed && a_is_raw { Some(false) } else { None }
        }
        Expression::AssignmentExpression(_) => Some(true),
        _ => None,
    }
}

fn is_static_member_v(e: &Expression) -> bool {
    let e = strip_paren(e);
    if let Expression::StaticMemberExpression(m) = e {
        return m.property.name.as_str() == "v";
    }
    false
}

fn is_assign_to_v(e: &Expression) -> bool {
    let e = strip_paren(e);
    if let Expression::AssignmentExpression(a) = e {
        if let AssignmentTarget::StaticMemberExpression(m) = &a.left {
            return m.property.name.as_str() == "v";
        }
    }
    false
}

fn is_assign_to_computed(e: &Expression) -> bool {
    let e = strip_paren(e);
    if let Expression::AssignmentExpression(a) = e {
        return matches!(a.left, AssignmentTarget::ComputedMemberExpression(_));
    }
    false
}

fn looks_like_box(body: &FunctionBody) -> bool {
    if body.statements.len() != 1 { return false; }
    let Statement::ReturnStatement(r) = &body.statements[0] else { return false; };
    let Some(expr) = r.argument.as_ref() else { return false; };
    let inner = strip_paren(expr);
    if let Expression::ObjectExpression(o) = inner {
        if o.properties.len() == 1 {
            if let ObjectPropertyKind::ObjectProperty(p) = &o.properties[0] {
                if let PropertyKey::StaticIdentifier(id) = &p.key {
                    return id.name.as_str() == "v";
                }
            }
        }
    }
    false
}

fn looks_like_unwind(body: &FunctionBody) -> bool {
    let mut has_for = 0;
    let mut has_pop = false;
    let mut has_pc_assign = false;
    for s in &body.statements {
        if matches!(s, Statement::ForStatement(_)) { has_for += 1; }
        if let Statement::ForStatement(f) = s {
            let body = &f.body;
            if let Statement::ExpressionStatement(es) = body {
                if let Expression::CallExpression(c) = &es.expression {
                    if let Expression::StaticMemberExpression(m) = &c.callee {
                        if m.property.name.as_str() == "pop" { has_pop = true; }
                    }
                }
            }
        }
        if let Statement::ExpressionStatement(es) = s {
            if let Expression::AssignmentExpression(a) = &es.expression {
                if let AssignmentTarget::StaticMemberExpression(_) = &a.left {
                    has_pc_assign = true;
                }
            }
        }
    }
    has_for >= 2 && has_pop && has_pc_assign
}

fn looks_like_runner(body: &FunctionBody) -> bool {
    let mut has_init_obj = false;
    let mut has_for = false;
    let mut has_try = false;
    for s in &body.statements {
        if let Statement::VariableDeclaration(vd) = s {
            for d in &vd.declarations {
                if let Some(Expression::ObjectExpression(o)) = &d.init {
                    if o.properties.len() >= 5 { has_init_obj = true; }
                }
            }
        }
        if let Statement::ForStatement(fs) = s {
            has_for = true;
            if let Statement::BlockStatement(b) = &fs.body {
                for bs in &b.body {
                    if matches!(bs, Statement::TryStatement(_)) { has_try = true; }
                }
            }
        }
    }
    has_init_obj && has_for && has_try
}

struct RunnerFields {
    pc_field: String,
    slot_array_field: String,
    call_stack_field: String,
    exc_stack_field: String,
    parent_field: String,
    heap_boundary_field: String,
    return_slot: u32,
    this_slot: u32,
    args_slot: u32,
    bytecode_var: Option<String>,
}

fn extract_runner_fields(params: &FormalParameters, body: &FunctionBody) -> Option<RunnerFields> {
    let param_names: Vec<String> = params
        .items
        .iter()
        .map(|p| match &p.pattern.kind {
            BindingPatternKind::BindingIdentifier(id) => id.name.to_string(),
            _ => String::new(),
        })
        .collect();
    if param_names.len() != 6 { return None; }

    let mut pc_field = String::new();
    let mut slot_array_field = String::new();
    let mut call_stack_field = String::new();
    let mut exc_stack_field = String::new();
    let mut parent_field = String::new();
    let mut heap_boundary_field = String::new();

    for s in &body.statements {
        if let Statement::VariableDeclaration(vd) = s {
            for d in &vd.declarations {
                if let Some(Expression::ObjectExpression(o)) = &d.init {
                    for p in &o.properties {
                        let ObjectPropertyKind::ObjectProperty(op) = p else { continue };
                        let key = match &op.key {
                            PropertyKey::StaticIdentifier(id) => id.name.to_string(),
                            _ => continue,
                        };
                        match &op.value {
                            Expression::Identifier(id) => {
                                let v = id.name.as_str();
                                if v == param_names[0] { pc_field = key; }
                                else if v == param_names[1] { parent_field = key; }
                                else if v == param_names[5] { heap_boundary_field = key; }
                            }
                            Expression::ArrayExpression(a) if a.elements.is_empty() => {
                                if slot_array_field.is_empty() { slot_array_field = key; }
                                else if call_stack_field.is_empty() { call_stack_field = key; }
                                else if exc_stack_field.is_empty() { exc_stack_field = key; }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    let mut return_slot = 0;
    let mut this_slot = 0;
    let mut args_slot = 0;
    for s in &body.statements {
        if let Statement::ForStatement(fs) = s {
            if let Some(init) = &fs.init {
                let expr = match init {
                    ForStatementInit::VariableDeclaration(_) => continue,
                    _ => init.as_expression(),
                };
                let Some(e) = expr else { continue };
                if let Expression::SequenceExpression(seq) = strip_paren(e) {
                    for sub in &seq.expressions {
                        if let Expression::AssignmentExpression(a) = strip_paren(sub) {
                            let AssignmentTarget::ComputedMemberExpression(m) = &a.left else { continue };
                            let Expression::NumericLiteral(idx) = &m.expression else { continue };
                            let slot = idx.value as u32;
                            match &a.right {
                                Expression::Identifier(id) => {
                                    let v = id.name.as_str();
                                    if v == param_names[2] { this_slot = slot; }
                                    else if v == param_names[3] { args_slot = slot; }
                                    else if is_return_sentinel(v) { return_slot = slot; }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    let bytecode_var = find_bytecode_var_in_runner(body);

    Some(RunnerFields {
        pc_field,
        slot_array_field,
        call_stack_field,
        exc_stack_field,
        parent_field,
        heap_boundary_field,
        return_slot,
        this_slot,
        args_slot,
        bytecode_var,
    })
}

fn is_return_sentinel(name: &str) -> bool {
    name.chars().all(|c| c.is_ascii_alphabetic()) && name.len() <= 2
}

fn find_bytecode_var_in_runner(body: &FunctionBody) -> Option<String> {
    for s in &body.statements {
        if let Statement::ForStatement(fs) = s {
            if let Some(test) = &fs.test {
                if let Expression::LogicalExpression(l) = strip_paren(test) {
                    if let Expression::BinaryExpression(b) = strip_paren(&l.left) {
                        if let Expression::StaticMemberExpression(m) = &b.right {
                            if m.property.name.as_str() == "length" {
                                if let Expression::Identifier(id) = &m.object {
                                    return Some(id.name.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn strip_paren<'a>(e: &'a Expression<'a>) -> &'a Expression<'a> {
    match e {
        Expression::ParenthesizedExpression(p) => strip_paren(&p.expression),
        _ => e,
    }
}

pub fn extract(prog: &Program) -> Result<PrimMap> {
    let mut f = Finder { map: RefCell::new(PrimMap::default()), _p: std::marker::PhantomData };
    f.visit_program(prog);
    let m = f.map.into_inner();
    if m.by_prim.get("ReadU16").is_none() { bail!("could not find u16 reader primitive"); }
    if m.by_prim.get("SlotSet").is_none() { bail!("could not find slot_set primitive"); }
    if m.by_prim.get("SlotGet").is_none() { bail!("could not find slot_get primitive"); }
    if m.by_prim.get("Runner").is_none() { bail!("could not find runner primitive"); }
    Ok(m)
}
