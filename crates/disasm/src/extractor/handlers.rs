use super::classify::Classifier;
use super::prims::{Prim, PrimMap};
use crate::ir::op::{OpKind, SlotRef};
use anyhow::{Result, bail};
use oxc_ast::ast::*;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_array_expression;
use serde::Serialize;
use std::cell::RefCell;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum OperandKind {
    U8,
    U16,
    U24,
}

#[derive(Debug, Clone, Serialize)]
pub struct OpSpec {
    pub norm: String,
    pub opcode: usize,
    pub operands: Vec<OperandKind>,
    pub source: String,
    pub summary: String,
    pub ops: Vec<OpKind>,
    pub key_decodes: Vec<KeyDecode>,
}

#[derive(Debug, Clone, Serialize)]
pub struct KeyDecode {
    pub b64_op: u8,
    pub key_op: u8,
}

struct HandlerArrayFinder<'b, 'a: 'b> {
    best: RefCell<Option<(&'b oxc_allocator::Vec<'a, ArrayExpressionElement<'a>>, usize)>>,
}

impl<'b, 'a: 'b> Visit<'a> for HandlerArrayFinder<'b, 'a> {
    fn visit_array_expression(&mut self, a: &ArrayExpression<'a>) {
        let all_fns = a.elements.iter().all(|el| {
            matches!(el, ArrayExpressionElement::FunctionExpression(f) if f.params.items.len() == 1)
        });
        if all_fns && a.elements.len() >= 50 {
            let cur = self.best.borrow().as_ref().map(|(_, n)| *n).unwrap_or(0);
            if a.elements.len() > cur {
                let ptr: *const oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> = &a.elements;
                unsafe {
                    *self.best.borrow_mut() = Some((&*ptr, a.elements.len()));
                }
            }
        }
        walk_array_expression(self, a);
    }
}

pub fn extract_with_prims<'a>(prog: &'a Program<'a>, prims: &PrimMap) -> Result<Vec<OpSpec>> {
    let mut finder: HandlerArrayFinder<'a, 'a> = HandlerArrayFinder {
        best: RefCell::new(None),
    };
    finder.visit_program(prog);
    let Some((elements, _)) = finder.best.into_inner() else {
        bail!("no handler array found");
    };

    let read_u8 = prims.name_of(Prim::ReadU8).map(|s| s.to_string());
    let read_u16 = prims.name_of(Prim::ReadU16).map(|s| s.to_string());
    let read_u24 = prims.name_of(Prim::ReadU24).map(|s| s.to_string());

    let src = prog.source_text;
    let raw_sources: Vec<String> = elements
        .iter()
        .filter_map(|el| match el {
            ArrayExpressionElement::FunctionExpression(f) => Some(render_source(f, src)),
            _ => None,
        })
        .collect();
    let pools = super::normalize::find_pools(&raw_sources);
    let canon = super::normalize::Canon::new(prims, &pools);
    let cls = Classifier::new(prims);
    let mut specs = Vec::with_capacity(elements.len());
    for (i, el) in elements.iter().enumerate() {
        let ArrayExpressionElement::FunctionExpression(f) = el else { continue };
        let operands = derive_operands(f, read_u8.as_deref(), read_u16.as_deref(), read_u24.as_deref());
        let summary = summarize_body(f);
        let source = render_source(f, src);
        let mut ops = cls.classify(f);
        if ops.iter().all(|o| matches!(o, OpKind::Unknown)) {
            let norm = canon.apply(&source, prims);
            if let Some(name) = super::recipes::name_from_source(&norm)
                .or_else(|| super::recipes::name_from_source(&source))
            {
                ops = if name == "load_const_b_dual" && operands.len() >= 4 {
                    vec![
                        OpKind::LoadConstB { dest: SlotRef::Operand(0), idx: SlotRef::Operand(1) },
                        OpKind::LoadConstB { dest: SlotRef::Operand(2), idx: SlotRef::Operand(3) },
                    ]
                } else {
                    vec![recipe_to_kind(name, &operands)]
                };
            }
        }
        let norm_cf = canon.apply(&source, prims);
        append_post_inc(&norm_cf, &mut ops);
        append_control_flow(&norm_cf, &operands, &mut ops);
        let rd = [
            prims.name_of(Prim::ReadU8).unwrap_or(""),
            prims.name_of(Prim::ReadU16).unwrap_or(""),
            prims.name_of(Prim::ReadU24).unwrap_or(""),
        ];
        let sites = crate::strings::decode_sites_full(&source, &rd);
        let key_decodes: Vec<KeyDecode> = sites
            .iter()
            .map(|(b, k, _)| KeyDecode { b64_op: *b as u8, key_op: *k as u8 })
            .collect();
        {
            let mut loads = Vec::new();
            for (idx, (_, _, dest)) in sites.iter().enumerate() {
                if let Some(d) = dest {
                    loads.push(OpKind::LoadDecodedKey {
                        dest: SlotRef::Operand(*d as u8),
                        decode_idx: idx as u8,
                    });
                }
            }
            if !loads.is_empty() {
                ops.retain(|o| !matches!(o, OpKind::Unknown));
                loads.extend(ops.drain(..));
                ops = loads;
            }
        }
        let norm_dbg = canon.apply(&source, prims);
        specs.push(OpSpec {
            norm: norm_dbg,
            opcode: i,
            operands,
            source,
            summary,
            ops,
            key_decodes,
        });
    }
    Ok(specs)
}























fn derive_operands(f: &Function, u8_name: Option<&str>, u16_name: Option<&str>, u24_name: Option<&str>) -> Vec<OperandKind> {
    let Some(body) = &f.body else { return Vec::new() };
    let mut shadow = std::collections::HashSet::new();
    for s in &body.statements {
        collect_decls(s, &mut shadow);
    }
    fn keep<'s>(n: Option<&'s str>, shadow: &std::collections::HashSet<String>) -> Option<&'s str> {
        match n {
            Some(x) if shadow.contains(x) => None,
            other => other,
        }
    }
    let mut out = Vec::new();
    collect_prim_calls(
        body,
        keep(u8_name, &shadow),
        keep(u16_name, &shadow),
        keep(u24_name, &shadow),
        &mut out,
    );
    out
}



fn append_post_inc(norm: &str, ops: &mut Vec<OpKind>) {
    let flat = crate::strings::squeeze(norm);
    let Some(p) = flat.find("C(n,") else { return };
    let head = &flat[..p];
    let Some(q) = head.rfind("Q(n,") else { return };
    let dest_s = head[q + 4..].split(',').next().unwrap_or("").trim().to_string();
    let src_s = flat[p + 4..].split(')').next().unwrap_or("").trim().to_string();
    let pos = reader_positions(&flat);
    if let (Some(d), Some(sv)) = (pos.get(dest_s.as_str()), pos.get(src_s.as_str())) {
        ops.retain(|o| !matches!(o, OpKind::UnaryOp { .. } | OpKind::Unknown));
        ops.insert(0, OpKind::PostInc {
            dest: SlotRef::Operand(*d as u8),
            src: SlotRef::Operand(*sv as u8),
        });
    }
}

fn reader_positions(src: &str) -> std::collections::BTreeMap<String, usize> {
    let flat = &crate::strings::squeeze(src);
    let mut map = std::collections::BTreeMap::new();
    let mut n = 0usize;
    let b = flat.as_bytes();
    let mut i = 0usize;
    while i + 4 <= b.len() {
        let c = b[i] as char;
        if matches!(c, 'I' | 'N' | 'D') && &flat[i..i + 4] == format!("{c}(n)") {
            let before = flat[..i].trim_end();
            if let Some(eq) = before.strip_suffix('=') {
                let name: String = eq
                    .trim_end()
                    .chars()
                    .rev()
                    .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                if !name.is_empty() {
                    map.entry(name).or_insert(n);
                }
            }
            n += 1;
            i += 4;
            continue;
        }
        i += 1;
    }
    map
}

fn append_control_flow(norm: &str, _operands: &[OperandKind], ops: &mut Vec<OpKind>) {
    let flat = crate::strings::squeeze(norm);
    if !flat.contains("n.M=") {
        return;
    }
    if ops.iter().any(|o| matches!(o, OpKind::Jump { .. } | OpKind::CondJump { .. })) {
        return;
    }
    let pos = reader_positions(&flat);

    if let Some(q) = flat.find("?n.M=") {
        let head = &flat[..q];
        let cond = head
            .rfind("J(n,")
            .map(|p| head[p + 4..].split(')').next().unwrap_or("").trim().to_string());
        let tail = &flat[q + 5..];
        let t_true = tail.split(':').next().unwrap_or("").trim().trim_end_matches(';').to_string();
        let t_false = tail
            .split(':')
            .nth(1)
            .map(|x| x.trim().trim_end_matches(';').trim_end_matches('}').trim().to_string())
            .unwrap_or_default();
        if let (Some(c), Some(a), Some(b2)) = (
            cond.as_deref().and_then(|c| pos.get(c)),
            pos.get(t_true.as_str()),
            pos.get(t_false.as_str()),
        ) {
            ops.retain(|o| !matches!(o, OpKind::Noop | OpKind::Unknown));
            ops.push(OpKind::CondJump { cond: SlotRef::Operand(*c as u8), target_operand: *a as u8, invert: false });
            ops.push(OpKind::Jump { target_operand: *b2 as u8 });
        }
        return;
    }

    let p = flat.rfind("n.M=").unwrap();
    let var = flat[p + 4..].split(|c| c == ';' || c == '}' || c == ',').next().unwrap_or("").trim();
    if let Some(t) = pos.get(var) {
        ops.retain(|o| !matches!(o, OpKind::Unknown));
        ops.push(OpKind::Jump { target_operand: *t as u8 });
    }
}

fn recipe_to_kind(name: &str, operands: &[OperandKind]) -> OpKind {
    let first_u24 = operands.iter().position(|o| matches!(o, OperandKind::U24));
    match name {
        "load_const_b" => {
            if operands.len() >= 2 {
                return OpKind::LoadConstB { dest: SlotRef::Operand(0), idx: SlotRef::Operand(1) };
            }
            OpKind::Custom { tag: name.to_string() }
        }
        "jump_abs" | "frame_pop_jump" | "frame_push_jump" | "member_assign_jump" => {
            match first_u24 {
                Some(i) => OpKind::Jump { target_operand: i as u8 },
                None => OpKind::Custom { tag: name.to_string() },
            }
        }
        _ => OpKind::Custom { tag: name.to_string() },
    }
}

fn collect_decls(s: &Statement, acc: &mut std::collections::HashSet<String>) {
    match s {
        Statement::FunctionDeclaration(f) => {
            if let Some(id) = &f.id {
                acc.insert(id.name.to_string());
            }
        }
        Statement::VariableDeclaration(vd) => {
            for d in &vd.declarations {
                if let BindingPatternKind::BindingIdentifier(id) = &d.id.kind {
                    acc.insert(id.name.to_string());
                }
            }
        }
        Statement::BlockStatement(b) => {
            for s in &b.body {
                collect_decls(s, acc);
            }
        }
        Statement::IfStatement(i) => {
            collect_decls(&i.consequent, acc);
            if let Some(a) = &i.alternate {
                collect_decls(a, acc);
            }
        }
        Statement::TryStatement(t) => {
            for s in &t.block.body {
                collect_decls(s, acc);
            }
            if let Some(h) = &t.handler {
                for s in &h.body.body {
                    collect_decls(s, acc);
                }
            }
        }
        Statement::ForStatement(f) => {
            if let Some(ForStatementInit::VariableDeclaration(vd)) = &f.init {
                for d in &vd.declarations {
                    if let BindingPatternKind::BindingIdentifier(id) = &d.id.kind {
                        acc.insert(id.name.to_string());
                    }
                }
            }
            collect_decls(&f.body, acc);
        }
        _ => {}
    }
}

fn collect_prim_calls(body: &FunctionBody, u8n: Option<&str>, u16n: Option<&str>, u24n: Option<&str>, out: &mut Vec<OperandKind>) {
    for s in &body.statements {
        visit_stmt_for_calls(s, u8n, u16n, u24n, out);
    }
}

fn visit_assign_target_for_calls(t: &AssignmentTarget, u8n: Option<&str>, u16n: Option<&str>, u24n: Option<&str>, out: &mut Vec<OperandKind>) {
    match t {
        AssignmentTarget::ComputedMemberExpression(m) => {
            visit_expr_for_calls(&m.object, u8n, u16n, u24n, out);
            visit_expr_for_calls(&m.expression, u8n, u16n, u24n, out);
        }
        AssignmentTarget::StaticMemberExpression(m) => {
            visit_expr_for_calls(&m.object, u8n, u16n, u24n, out);
        }
        _ => {}
    }
}

fn visit_stmt_for_calls(s: &Statement, u8n: Option<&str>, u16n: Option<&str>, u24n: Option<&str>, out: &mut Vec<OperandKind>) {
    match s {
        Statement::VariableDeclaration(vd) => {
            for d in &vd.declarations {
                if let Some(init) = &d.init {
                    visit_expr_for_calls(init, u8n, u16n, u24n, out);
                }
            }
        }
        Statement::ExpressionStatement(es) => visit_expr_for_calls(&es.expression, u8n, u16n, u24n, out),
        Statement::IfStatement(i) => {
            visit_expr_for_calls(&i.test, u8n, u16n, u24n, out);
            visit_stmt_for_calls(&i.consequent, u8n, u16n, u24n, out);
            if let Some(a) = &i.alternate { visit_stmt_for_calls(a, u8n, u16n, u24n, out); }
        }
        Statement::BlockStatement(b) => {
            for s in &b.body { visit_stmt_for_calls(s, u8n, u16n, u24n, out); }
        }
        Statement::ReturnStatement(r) => {
            if let Some(e) = &r.argument { visit_expr_for_calls(e, u8n, u16n, u24n, out); }
        }
        Statement::TryStatement(t) => {
            for s in &t.block.body { visit_stmt_for_calls(s, u8n, u16n, u24n, out); }
            if let Some(h) = &t.handler {
                for s in &h.body.body { visit_stmt_for_calls(s, u8n, u16n, u24n, out); }
            }
        }
        Statement::ForStatement(f) => {
            if let Some(init) = &f.init {
                match init {
                    ForStatementInit::VariableDeclaration(vd) => {
                        for d in &vd.declarations {
                            if let Some(e) = &d.init {
                                visit_expr_for_calls(e, u8n, u16n, u24n, out);
                            }
                        }
                    }
                    _ => {
                        if let Some(e) = init.as_expression() {
                            visit_expr_for_calls(e, u8n, u16n, u24n, out);
                        }
                    }
                }
            }
            if let Some(t) = &f.test { visit_expr_for_calls(t, u8n, u16n, u24n, out); }
            if let Some(u) = &f.update { visit_expr_for_calls(u, u8n, u16n, u24n, out); }
            visit_stmt_for_calls(&f.body, u8n, u16n, u24n, out);
        }
        Statement::WhileStatement(w) => {
            visit_expr_for_calls(&w.test, u8n, u16n, u24n, out);
            visit_stmt_for_calls(&w.body, u8n, u16n, u24n, out);
        }
        Statement::DoWhileStatement(w) => {
            visit_stmt_for_calls(&w.body, u8n, u16n, u24n, out);
            visit_expr_for_calls(&w.test, u8n, u16n, u24n, out);
        }
        Statement::SwitchStatement(sw) => {
            visit_expr_for_calls(&sw.discriminant, u8n, u16n, u24n, out);
            for c in &sw.cases {
                if let Some(t) = &c.test { visit_expr_for_calls(t, u8n, u16n, u24n, out); }
                for s in &c.consequent { visit_stmt_for_calls(s, u8n, u16n, u24n, out); }
            }
        }
        Statement::ThrowStatement(t) => visit_expr_for_calls(&t.argument, u8n, u16n, u24n, out),
        Statement::ForInStatement(f) => {
            visit_expr_for_calls(&f.right, u8n, u16n, u24n, out);
            visit_stmt_for_calls(&f.body, u8n, u16n, u24n, out);
        }
        Statement::ForOfStatement(f) => {
            visit_expr_for_calls(&f.right, u8n, u16n, u24n, out);
            visit_stmt_for_calls(&f.body, u8n, u16n, u24n, out);
        }
        _ => {}
    }
}

fn visit_expr_for_calls(e: &Expression, u8n: Option<&str>, u16n: Option<&str>, u24n: Option<&str>, out: &mut Vec<OperandKind>) {
    match e {
        Expression::CallExpression(c) => {
            if let Expression::Identifier(id) = &c.callee {
                let name = id.name.as_str();
                if Some(name) == u16n { out.push(OperandKind::U16); }
                else if Some(name) == u8n { out.push(OperandKind::U8); }
                else if Some(name) == u24n { out.push(OperandKind::U24); }
            }
            for a in &c.arguments {
                if let Some(e) = a.as_expression() {
                    visit_expr_for_calls(e, u8n, u16n, u24n, out);
                }
            }
            visit_expr_for_calls(&c.callee, u8n, u16n, u24n, out);
        }
        Expression::NewExpression(c) => {
            for a in &c.arguments {
                if let Some(e) = a.as_expression() {
                    visit_expr_for_calls(e, u8n, u16n, u24n, out);
                }
            }
            visit_expr_for_calls(&c.callee, u8n, u16n, u24n, out);
        }
        Expression::BinaryExpression(b) => {
            visit_expr_for_calls(&b.left, u8n, u16n, u24n, out);
            visit_expr_for_calls(&b.right, u8n, u16n, u24n, out);
        }
        Expression::LogicalExpression(l) => {
            visit_expr_for_calls(&l.left, u8n, u16n, u24n, out);
            visit_expr_for_calls(&l.right, u8n, u16n, u24n, out);
        }
        Expression::ConditionalExpression(c) => {
            visit_expr_for_calls(&c.test, u8n, u16n, u24n, out);
            visit_expr_for_calls(&c.consequent, u8n, u16n, u24n, out);
            visit_expr_for_calls(&c.alternate, u8n, u16n, u24n, out);
        }
        Expression::AssignmentExpression(a) => {
            visit_assign_target_for_calls(&a.left, u8n, u16n, u24n, out);
            visit_expr_for_calls(&a.right, u8n, u16n, u24n, out);
        }
        Expression::SequenceExpression(s) => {
            for e in &s.expressions { visit_expr_for_calls(e, u8n, u16n, u24n, out); }
        }
        Expression::ParenthesizedExpression(p) => visit_expr_for_calls(&p.expression, u8n, u16n, u24n, out),
        Expression::UnaryExpression(u) => visit_expr_for_calls(&u.argument, u8n, u16n, u24n, out),
        Expression::StaticMemberExpression(m) => visit_expr_for_calls(&m.object, u8n, u16n, u24n, out),
        Expression::ComputedMemberExpression(m) => {
            visit_expr_for_calls(&m.object, u8n, u16n, u24n, out);
            visit_expr_for_calls(&m.expression, u8n, u16n, u24n, out);
        }
        Expression::ArrayExpression(a) => {
            for el in &a.elements {
                if let Some(e) = el.as_expression() { visit_expr_for_calls(e, u8n, u16n, u24n, out); }
            }
        }
        Expression::ObjectExpression(o) => {
            for p in &o.properties {
                if let ObjectPropertyKind::ObjectProperty(op) = p {
                    visit_expr_for_calls(&op.value, u8n, u16n, u24n, out);
                }
            }
        }
        _ => {}
    }
}

fn summarize_body(f: &Function) -> String {
    let n = f.body.as_ref().map(|b| b.statements.len()).unwrap_or(0);
    format!("fn body: {} stmt(s)", n)
}

pub fn render_source(f: &Function, src: &str) -> String {
    let sp = &f.span;
    let start = sp.start as usize;
    let end = sp.end as usize;
    if end <= src.len() { src[start..end].to_string() } else { String::new() }
}
