use anyhow::{Result, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use oxc_ast::ast::*;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_variable_declarator;
use serde::Serialize;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct StringPool {
    pub entries: Vec<Option<String>>,
    pub decoded: HashMap<(u32, u32), String>,
    pub numeric_pool: Vec<f64>,
}

impl StringPool {
    pub fn get_raw(&self, idx: u32) -> Option<&str> {
        match self.entries.get(idx as usize) {
            Some(Some(v)) => Some(v.as_str()),
            Some(None) => Some(""),
            None => None,
        }
    }

    pub fn decode_with_key(&mut self, idx: u32, key_idx: u32) -> Option<String> {
        let k = (idx, key_idx);
        if let Some(v) = self.decoded.get(&k) {
            return Some(v.clone());
        }
        let enc = self.get_raw(idx)?.to_string();
        let key = self.get_raw(key_idx)?.to_string();
        let out = xor_decode(&enc, &key)?;
        self.decoded.insert(k, out.clone());
        Some(out)
    }
}

fn plausible(s: &str) -> bool {
    if s.is_empty() {
        return true;
    }
    if s.contains('\u{fffd}') {
        return false;
    }
    let mut ok = 0usize;
    for c in s.chars() {
        let printable = c.is_ascii_graphic() || c == ' ';
        let formatting = matches!(c, '\n' | '\r' | '\t' | '\u{8}' | '\u{b}' | '\u{c}');
        let script = !c.is_ascii() && !c.is_control();
        if printable || formatting || script {
            ok += 1;
        }
    }
    ok * 10 >= s.chars().count() * 9
}

fn xor_decode(b64: &str, key: &str) -> Option<String> {
    if key.is_empty() {
        return None;
    }
    if b64.is_empty() {
        return Some(String::new());
    }
    if b64 == key {
        return None;
    }
    let raw = STANDARD.decode(pad_b64(b64).as_bytes()).ok()?;
    let text = String::from_utf8(raw).ok()?;
    let k: Vec<char> = key.chars().collect();
    let out: String = text
        .chars()
        .enumerate()
        .filter_map(|(i, c)| char::from_u32(c as u32 ^ k[i % k.len()] as u32))
        .collect();
    if plausible(&out) { Some(out) } else { None }
}

fn pad_b64(s: &str) -> String {
    let mut s = s.to_string();
    while s.len() % 4 != 0 { s.push('='); }
    s
}

struct Finder<'a> {
    best: RefCell<Option<(usize, Vec<Option<String>>)>>,
    _p: std::marker::PhantomData<&'a ()>,
}

impl<'a> Visit<'a> for Finder<'a> {
    fn visit_variable_declarator(&mut self, d: &VariableDeclarator<'a>) {
        if let Some(Expression::ArrayExpression(arr)) = &d.init {
            let mut entries: Vec<Option<String>> = Vec::with_capacity(arr.elements.len());
            let mut b64_count = 0usize;
            for el in &arr.elements {
                match el {
                    ArrayExpressionElement::StringLiteral(s) => {
                        let v = s.value.to_string();
                        if looks_like_b64(&v) { b64_count += 1; }
                        entries.push(Some(v));
                    }
                    ArrayExpressionElement::Identifier(_) => {
                        entries.push(None);
                    }
                    _ => {
                        entries.clear();
                        walk_variable_declarator(self, d);
                        return;
                    }
                }
            }
            if entries.len() >= 200 && b64_count >= entries.len() / 2 {
                let cur = self.best.borrow().as_ref().map(|(n, _)| *n).unwrap_or(0);
                if entries.len() > cur {
                    *self.best.borrow_mut() = Some((entries.len(), entries));
                }
            }
        }
        walk_variable_declarator(self, d);
    }
}

fn looks_like_b64(s: &str) -> bool {
    if s.is_empty() { return true; }
    s.chars().all(|c| matches!(c, 'A'..='Z' | 'a'..='z' | '0'..='9' | '+' | '/' | '='))
}

pub fn resolve_top_strings(prog: &Program) -> HashMap<String, String> {
    let mut out = HashMap::new();
    collect_assigns_in_stmts(&prog.body, &mut out);
    out
}

fn collect_assigns_in_stmts(stmts: &oxc_allocator::Vec<Statement>, out: &mut HashMap<String, String>) {
    for s in stmts {
        collect_assigns_in_stmt(s, out);
    }
}

fn collect_assigns_in_stmt(s: &Statement, out: &mut HashMap<String, String>) {
    match s {
        Statement::ExpressionStatement(es) => collect_assigns_in_expr(&es.expression, out),
        Statement::VariableDeclaration(vd) => {
            for d in &vd.declarations {
                if let (BindingPatternKind::BindingIdentifier(id), Some(Expression::StringLiteral(s))) =
                    (&d.id.kind, &d.init)
                {
                    out.insert(id.name.to_string(), s.value.to_string());
                }
            }
        }
        _ => {}
    }
    if let Statement::ExpressionStatement(es) = s {
        if let Expression::CallExpression(c) = &es.expression {
            if let Expression::FunctionExpression(f) = &c.callee {
                if let Some(body) = &f.body {
                    collect_assigns_in_stmts(&body.statements, out);
                }
            }
            if let Expression::ParenthesizedExpression(p) = &c.callee {
                if let Expression::FunctionExpression(f) = &p.expression {
                    if let Some(body) = &f.body {
                        collect_assigns_in_stmts(&body.statements, out);
                    }
                }
            }
        }
    }
}

fn collect_assigns_in_expr(e: &Expression, out: &mut HashMap<String, String>) {
    if let Expression::AssignmentExpression(a) = e {
        if let AssignmentTarget::AssignmentTargetIdentifier(id) = &a.left {
            if let Expression::StringLiteral(s) = &a.right {
                out.insert(id.name.to_string(), s.value.to_string());
            }
        }
    }
}

pub fn extract(prog: &Program, resolved_strings: &HashMap<String, String>) -> Result<StringPool> {
    let mut finder = Finder {
        best: RefCell::new(None),
        _p: std::marker::PhantomData,
    };
    finder.visit_program(prog);
    let Some((_n, entries_raw)) = finder.best.into_inner() else {
        bail!("string pool not found (no array of >=200 b64 strings)");
    };

    let var_names = resolve_var_names(prog, &entries_raw);
    let mut entries: Vec<Option<String>> = Vec::with_capacity(entries_raw.len());
    for (i, e) in entries_raw.iter().enumerate() {
        match e {
            Some(s) => entries.push(Some(s.clone())),
            None => {
                let name = var_names.get(&i).cloned().unwrap_or_default();
                if let Some(v) = resolved_strings.get(&name) {
                    entries.push(Some(v.clone()));
                } else {
                    entries.push(None);
                }
            }
        }
    }

    let numeric_pool = find_numeric_pool(prog);

    Ok(StringPool {
        entries,
        decoded: HashMap::new(),
        numeric_pool,
    })
}

fn find_numeric_pool(prog: &Program) -> Vec<f64> {
    struct NumFinder {
        best: RefCell<Vec<f64>>,
    }
    impl<'a> Visit<'a> for NumFinder {
        fn visit_variable_declarator(&mut self, d: &VariableDeclarator<'a>) {
            if let Some(Expression::ArrayExpression(arr)) = &d.init {
                let mut nums: Vec<f64> = Vec::new();
                let mut all_num = true;
                for el in &arr.elements {
                    let ex = match el.as_expression() {
                        Some(e) => e,
                        None => { all_num = false; break; }
                    };
                    if let Some(v) = extract_number(ex) {
                        nums.push(v);
                    } else {
                        all_num = false;
                        break;
                    }
                }
                let has_large = nums.iter().any(|n| n.abs() > 1e6);
                if all_num && nums.len() >= 5 && has_large {
                    if self.best.borrow().len() < nums.len() {
                        *self.best.borrow_mut() = nums;
                    }
                }
            }
            walk_variable_declarator(self, d);
        }
    }
    let mut f = NumFinder { best: RefCell::new(Vec::new()) };
    f.visit_program(prog);
    f.best.into_inner()
}

fn extract_number(e: &Expression) -> Option<f64> {
    match e {
        Expression::NumericLiteral(n) => Some(n.value),
        Expression::UnaryExpression(u) => match u.operator {
            UnaryOperator::UnaryNegation => extract_number(&u.argument).map(|v| -v),
            UnaryOperator::UnaryPlus => extract_number(&u.argument),
            _ => None,
        },
        Expression::ParenthesizedExpression(p) => extract_number(&p.expression),
        _ => None,
    }
}

fn resolve_var_names(prog: &Program, template: &[Option<String>]) -> HashMap<usize, String> {
    let mut out = HashMap::new();
    let mut finder = NameFinder { target_len: template.len(), result: RefCell::new(Vec::new()), _p: std::marker::PhantomData };
    finder.visit_program(prog);
    let names = finder.result.into_inner();
    for (i, n) in names.iter().enumerate() {
        if let Some(n) = n {
            out.insert(i, n.clone());
        }
    }
    out
}

struct NameFinder<'a> {
    target_len: usize,
    result: RefCell<Vec<Option<String>>>,
    _p: std::marker::PhantomData<&'a ()>,
}

impl<'a> Visit<'a> for NameFinder<'a> {
    fn visit_variable_declarator(&mut self, d: &VariableDeclarator<'a>) {
        if let Some(Expression::ArrayExpression(arr)) = &d.init {
            if arr.elements.len() == self.target_len {
                let mut names: Vec<Option<String>> = Vec::with_capacity(arr.elements.len());
                let mut has_ids = false;
                for el in &arr.elements {
                    match el {
                        ArrayExpressionElement::Identifier(id) => {
                            names.push(Some(id.name.to_string()));
                            has_ids = true;
                        }
                        _ => names.push(None),
                    }
                }
                if has_ids {
                    let cur_len = self.result.borrow().len();
                    if cur_len == 0 {
                        *self.result.borrow_mut() = names;
                    }
                }
            }
        }
        walk_variable_declarator(self, d);
    }
}
