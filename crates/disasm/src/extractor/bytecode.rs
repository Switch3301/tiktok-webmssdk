use anyhow::{Context, Result, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use flate2::read::DeflateDecoder;
use oxc_ast::ast::*;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk::walk_string_literal;
use oxc_span::Span;
use std::cell::RefCell;
use std::io::Read;

struct Finder<'a> {
    candidates: RefCell<Vec<(String, Span)>>,
    _phantom: std::marker::PhantomData<&'a ()>,
}

impl<'a> Visit<'a> for Finder<'a> {
    fn visit_string_literal(&mut self, s: &StringLiteral<'a>) {
        if s.value.len() >= 4096 && looks_like_b64(s.value.as_str()) {
            self.candidates.borrow_mut().push((s.value.to_string(), s.span));
        }
        walk_string_literal(self, s);
    }
}

fn looks_like_b64(s: &str) -> bool {
    let mut n_alphanum = 0usize;
    let mut n_other = 0usize;
    for c in s.chars() {
        match c {
            'A'..='Z' | 'a'..='z' | '0'..='9' | '+' | '/' | '=' => n_alphanum += 1,
            _ => n_other += 1,
        }
    }
    n_other == 0 && n_alphanum > 0
}

pub fn find_bytecode_b64(prog: &Program) -> Result<(String, Span)> {
    let mut f = Finder {
        candidates: RefCell::new(Vec::new()),
        _phantom: std::marker::PhantomData,
    };
    f.visit_program(prog);
    let mut hits = f.candidates.into_inner();
    if hits.is_empty() {
        bail!("no large base64 string literal found (looked for len>=4096 with b64 charset)");
    }
    hits.sort_by_key(|(s, _)| std::cmp::Reverse(s.len()));
    let (pick, span) = hits.into_iter().next().unwrap();
    Ok((pick, span))
}

pub fn decode_inflate(b64: &str) -> Result<Vec<u8>> {
    let cleaned: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
    let padded = pad_b64(&cleaned);
    let raw = STANDARD.decode(padded.as_bytes()).context("b64 decode")?;
    let mut dec = DeflateDecoder::new(&raw[..]);
    let mut out = Vec::with_capacity(raw.len() * 4);
    dec.read_to_end(&mut out).context("inflate")?;
    Ok(out)
}

fn pad_b64(s: &str) -> String {
    let mut out = s.to_string();
    while out.len() % 4 != 0 { out.push('='); }
    out
}
