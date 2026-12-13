use crate::extractor::handlers::OpSpec;
use crate::extractor::string_pool::StringPool;
use crate::ir::Instruction;
use base64::{Engine, engine::general_purpose::STANDARD_NO_PAD};
use std::collections::BTreeMap;

pub struct Decoder {
    sites: BTreeMap<usize, Vec<(usize, usize)>>,
}

impl Decoder {
    pub fn new(specs: &[OpSpec], readers: &[&str]) -> Self {
        let mut sites = BTreeMap::new();
        for s in specs {
            let pairs = decode_sites(&s.source, readers);
            if !pairs.is_empty() {
                sites.insert(s.opcode, pairs);
            }
        }
        Self { sites }
    }

    pub fn ops(&self) -> usize {
        self.sites.len()
    }

    pub fn keys_used(&self, instrs: &[Instruction], pool: &StringPool) -> Vec<String> {
        let raw: Vec<&str> = pool.entries.iter().map(|e| e.as_deref().unwrap_or("")).collect();
        let mut v: Vec<String> = Vec::new();
        for ins in instrs {
            let Some(pairs) = self.sites.get(&(ins.opcode as usize)) else { continue };
            for (_, ki) in pairs {
                if let Some(k) = ins.operands.get(*ki) {
                    let k = k.value as usize;
                    if k < raw.len() && !raw[k].is_empty() && !v.iter().any(|x| x == raw[k]) {
                        v.push(raw[k].to_string());
                    }
                }
            }
        }
        v
    }

    pub fn infer(&self, pool: &StringPool, known: &BTreeMap<usize, String>, keys: &[String]) -> BTreeMap<usize, String> {
        let raw: Vec<&str> = pool.entries.iter().map(|e| e.as_deref().unwrap_or("")).collect();
        let mut out = BTreeMap::new();
        for (i, enc) in raw.iter().enumerate() {
            if known.contains_key(&i) || enc.is_empty() {
                continue;
            }
            for k in keys {
                let Some(v) = xor_b64(enc, k) else { continue };
                if v.len() >= 2 && v.chars().all(|c| c.is_ascii_graphic() || c == ' ') && v.chars().filter(|c| c.is_ascii_alphanumeric()).count() * 2 >= v.len() {
                    out.insert(i, v);
                    break;
                }
            }
        }
        out
    }

    pub fn resolve(&self, instrs: &[Instruction], pool: &StringPool) -> BTreeMap<usize, String> {
        let raw: Vec<&str> = pool
            .entries
            .iter()
            .map(|e| e.as_deref().unwrap_or(""))
            .collect();
        let mut out = BTreeMap::new();
        for ins in instrs {
            let Some(pairs) = self.sites.get(&(ins.opcode as usize)) else { continue };
            for (ei, ki) in pairs {
                let (Some(e), Some(k)) = (ins.operands.get(*ei), ins.operands.get(*ki)) else { continue };
                let (e, k) = (e.value as usize, k.value as usize);
                if e >= raw.len() || k >= raw.len() {
                    continue;
                }
                if let Some(v) = xor_b64(raw[e], raw[k]) {
                    out.insert(e, v);
                }
            }
        }
        out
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

fn xor_b64(enc: &str, key: &str) -> Option<String> {
    if key.is_empty() {
        return None;
    }
    if enc.is_empty() {
        return Some(String::new());
    }
    if enc == key {
        return None;
    }
    let t: String = enc.chars().filter(|c| *c != '=').collect();
    let bytes = STANDARD_NO_PAD.decode(t.as_bytes()).ok()?;
    let s = String::from_utf8(bytes).ok()?;
    let k: Vec<char> = key.chars().collect();
    let out: String = s
        .chars()
        .enumerate()
        .map(|(i, c)| char::from_u32(c as u32 ^ k[i % k.len()] as u32).unwrap_or('\u{fffd}'))
        .collect();
    if plausible(&out) { Some(out) } else { None }
}

fn expand_idioms(s: &str) -> String {
    let mut out = s.replace("void 0", "undefined");
    out = out.replace("!0", "true");
    out = out.replace("!1", "false");
    out
}

pub fn squeeze(src: &str) -> String {
    fn word_char(c: char) -> bool {
        c.is_alphanumeric() || c == '_' || c == '$'
    }
    let mut out = String::with_capacity(src.len());
    let mut instr: Option<char> = None;
    let mut esc = false;
    let mut pending_ws = false;
    for c in src.chars() {
        if let Some(q) = instr {
            out.push(c);
            if esc { esc = false; }
            else if c == '\\' { esc = true; }
            else if c == q { instr = None; }
            continue;
        }
        if c.is_whitespace() {
            pending_ws = true;
            continue;
        }
        if pending_ws {
            pending_ws = false;
            if out.chars().last().map_or(false, word_char) && word_char(c) {
                out.push(' ');
            }
        }
        if c == '"' || c == '\'' || c == '`' { instr = Some(c); }
        out.push(c);
    }
    expand_idioms(&out)
}

pub fn decode_sites_full(src: &str, readers: &[&str]) -> Vec<(usize, usize, Option<usize>)> {
    let flat = squeeze(src);
    let order = reader_order(&flat, readers);
    let pairs = decode_sites(src, readers);
    let mut dests: Vec<usize> = Vec::new();
    let b = flat.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        let Some(p) = flat[i..].find("(n,").map(|x| x + i) else { break };
        i = p + 3;
        let rest = &flat[i..];
        let Some(comma) = rest.find(',') else { continue };
        let var = rest[..comma].trim();
        let after = rest[comma + 1..].trim_start();
        let is_cache_read = after
            .find('[')
            .map(|br| after[..br].chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$') && !after[..br].is_empty())
            .unwrap_or(false);
        if !is_cache_read {
            continue;
        }
        if let Some(pos) = order.get(var) {
            dests.push(*pos);
        }
    }
    pairs
        .into_iter()
        .enumerate()
        .map(|(n, (e, k))| (e, k, dests.get(n).copied()))
        .collect()
}

pub fn decode_sites(src: &str, readers: &[&str]) -> Vec<(usize, usize)> {
    let flat = squeeze(src);
    let dbg = std::env::var("DBG_OP").ok().map_or(false, |v| flat.contains(&v));
    if dbg { eprintln!("[dbg] flat={}", &flat[..flat.len().min(200)]); }
    let order = reader_order(&flat, readers);
    if order.is_empty() {
        return Vec::new();
    }
    let mut ev: Vec<(usize, Ev)> = Vec::new();
    collect_binds(&flat, &order, &mut ev);
    collect_calls(&flat, &mut ev);
    ev.sort_by_key(|(p, _)| *p);

    if dbg { eprintln!("[dbg] order={:?} events={}", order, ev.len()); }
    let mut live: BTreeMap<String, usize> = BTreeMap::new();
    let mut out = Vec::new();
    for (_, e) in ev {
        match e {
            Ev::Bind(name, pos) => {
                live.insert(name, pos);
            }
            Ev::Call(a, b) => {
                if let (Some(x), Some(y)) = (live.get(&a), live.get(&b)) {
                    if x != y {
                        out.push((*x, *y));
                    }
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

enum Ev {
    Bind(String, usize),
    Call(String, String),
}

fn ident_before(src: &str, end: usize) -> String {
    let b = src.as_bytes();
    let mut s = end;
    while s > 0 {
        let c = b[s - 1];
        if c.is_ascii_alphanumeric() || c == b'_' || c == b'$' {
            s -= 1;
        } else {
            break;
        }
    }
    src[s..end].to_string()
}

fn collect_binds(src: &str, order: &BTreeMap<String, usize>, out: &mut Vec<(usize, Ev)>) {
    let b = src.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        let Some(br) = find_from(src, "[", i) else { break };
        i = br + 1;
        let Some(close) = find_from(src, "]", br) else { continue };
        let idx = src[br + 1..close].trim();
        let Some(pos) = order.get(idx) else { continue };
        let arr = ident_before(src, br);
        if arr.is_empty() {
            continue;
        }
        let before = src[..br - arr.len()].trim_end();
        let Some(eq) = before.strip_suffix('=') else { continue };
        if eq.ends_with('!') || eq.ends_with('<') || eq.ends_with('>') || eq.ends_with('=') {
            continue;
        }
        let name = ident_before(eq.trim_end(), eq.trim_end().len());
        if !name.is_empty() {
            out.push((br, Ev::Bind(name, *pos)));
        }
    }
}

fn collect_calls(src: &str, out: &mut Vec<(usize, Ev)>) {
    let b = src.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        let Some(open) = find_from(src, "(", i) else { break };
        i = open + 1;
        let name = ident_before(src, open);
        if name.is_empty() {
            continue;
        }
        let ns = open - name.len();
        if ns > 0 && (b[ns - 1] == b'.' || b[ns - 1] == b']') {
            continue;
        }
        let Some(close) = find_from(src, ")", open) else { continue };
        let args = &src[open + 1..close];
        if args.contains('(') || args.contains('[') {
            continue;
        }
        let parts: Vec<&str> = args.split(',').map(str::trim).collect();
        if parts.len() != 2 {
            continue;
        }
        if parts.iter().any(|p| p.is_empty() || !p.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '$')) {
            continue;
        }
        out.push((open, Ev::Call(parts[0].to_string(), parts[1].to_string())));
    }
}

pub fn reader_order(src: &str, readers: &[&str]) -> BTreeMap<String, usize> {
    let mut hits: Vec<(usize, String)> = Vec::new();
    let b = src.as_bytes();
    for r in readers {
        if r.is_empty() {
            continue;
        }
        let pat = format!("{r}(");
        let mut i = 0usize;
        while let Some(p) = find_from(src, &pat, i) {
            i = p + pat.len();
            if p > 0 {
                let c = b[p - 1];
                if c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c == b'.' {
                    continue;
                }
            }
            let before = &src[..p];
            let name = match before.strip_suffix('=') {
                Some(eq) => eq
                    .trim_end()
                    .chars()
                    .rev()
                    .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<String>(),
                None => String::new(),
            };
            hits.push((p, name));
        }
    }
    hits.sort_unstable();
    let mut map = BTreeMap::new();
    for (n, (_, name)) in hits.into_iter().enumerate() {
        if !name.is_empty() {
            map.entry(name).or_insert(n);
        }
    }
    map
}

fn find_from(h: &str, needle: &str, from: usize) -> Option<usize> {
    h.get(from..).and_then(|s| s.find(needle)).map(|p| p + from)
}
