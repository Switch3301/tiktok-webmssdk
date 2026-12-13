use super::prims::{Prim, PrimMap};
use std::collections::BTreeMap;

pub struct Canon {
    map: BTreeMap<String, &'static str>,
}

impl Canon {
    pub fn new(p: &PrimMap, pools: &Pools) -> Self {
        let mut map = BTreeMap::new();
        let mut put = |from: Option<&str>, to: &'static str| {
            if let Some(f) = from {
                if !f.is_empty() {
                    map.insert(f.to_string(), to);
                }
            }
        };
        put(p.name_of(Prim::ReadU8), "I");
        put(p.name_of(Prim::ReadU16), "N");
        put(p.name_of(Prim::ReadU24), "D");
        put(p.name_of(Prim::SlotGet), "J");
        put(p.name_of(Prim::SlotSet), "Q");
        put(p.name_of(Prim::SlotGetRaw), "j");
        put(p.name_of(Prim::SlotSetRaw), "S");
        put(p.name_of(Prim::SlotInc), "C");
        put(p.name_of(Prim::BoxHeap), "F");
        put(p.name_of(Prim::Unwind), "P");
        put(pools.string_pool.as_deref(), "m");
        put(pools.decoder.as_deref(), "p");
        put(pools.cache.as_deref(), "w");
        put(pools.numeric_pool.as_deref(), "b");
        Self { map }
    }

    pub fn fields(&self, p: &PrimMap) -> Vec<(String, &'static str)> {
        let mut v = Vec::new();
        if !p.parent_field.is_empty() {
            v.push((format!(".{}", p.parent_field), ".A"));
        }
        if !p.slot_array_field.is_empty() {
            v.push((format!(".{}", p.slot_array_field), ".u"));
        }
        if !p.pc_field.is_empty() {
            v.push((format!(".{}", p.pc_field), ".M"));
        }
        if !p.call_stack_field.is_empty() {
            v.push((format!(".{}", p.call_stack_field), ".o"));
        }
        if !p.exc_stack_field.is_empty() {
            v.push((format!(".{}", p.exc_stack_field), ".N"));
        }
        v
    }

    pub fn apply(&self, src: &str, p: &PrimMap) -> String {
        let fields: BTreeMap<String, &'static str> = self
            .fields(p)
            .into_iter()
            .map(|(k, v)| (k.trim_start_matches('.').to_string(), v.trim_start_matches('.')))
            .collect();
        let b = src.as_bytes();
        let mut out = String::with_capacity(src.len());
        let mut i = 0usize;
        while i < b.len() {
            let c = b[i];
            if c.is_ascii_alphabetic() || c == b'_' || c == b'$' {
                let s = i;
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') {
                    i += 1;
                }
                let word = &src[s..i];
                let prev_dot = s > 0 && b[s - 1] == b'.';
                if prev_dot {
                    match fields.get(word) {
                        Some(to) => out.push_str(to),
                        None => out.push_str(word),
                    }
                } else {
                    match self.map.get(word) {
                        Some(to) => out.push_str(to),
                        None => out.push_str(word),
                    }
                }
                continue;
            }
            out.push(c as char);
            i += 1;
        }
        out
    }
}

#[derive(Default, Debug, Clone)]
pub struct Pools {
    pub string_pool: Option<String>,
    pub decoder: Option<String>,
    pub cache: Option<String>,
    pub numeric_pool: Option<String>,
}

pub fn find_pools(specs_src: &[String]) -> Pools {
    use std::collections::HashMap;
    let mut out = Pools::default();
    let mut pool_votes: HashMap<String, usize> = HashMap::new();
    let mut cache_votes: HashMap<String, usize> = HashMap::new();
    let mut dec_votes: HashMap<String, usize> = HashMap::new();

    for s in specs_src {
        let flat = crate::strings::squeeze(s);
        if !flat.contains("+\":\"+") {
            continue;
        }
        let b = flat.as_bytes();
        let mut i = 0usize;
        while i < b.len() {
            let Some(br) = flat[i..].find('[').map(|p| p + i) else { break };
            i = br + 1;
            let name: String = flat[..br]
                .chars()
                .rev()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$')
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            if name.is_empty() {
                continue;
            }
            let before = flat[..br - name.len()].trim_end();
            if before.ends_with('=') {
                *pool_votes.entry(name).or_default() += 1;
            } else if flat[br..].starts_with('[') || before.ends_with(';') || before.ends_with('{') || before.ends_with(')') {
                *cache_votes.entry(name).or_default() += 1;
            }
        }
        if let Some(p) = flat.find("]=") {
            let tail = &flat[p + 2..];
            let nm: String = tail.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$').collect();
            if !nm.is_empty() && tail[nm.len()..].starts_with('(') {
                *dec_votes.entry(nm).or_default() += 1;
            }
        }
    }
    let top = |m: HashMap<String, usize>| m.into_iter().max_by_key(|(_, v)| *v).map(|(k, _)| k);
    out.string_pool = top(pool_votes);
    out.cache = top(cache_votes);
    out.decoder = top(dec_votes);
    out
}
