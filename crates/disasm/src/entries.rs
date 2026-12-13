use crate::extractor::handlers::OpSpec;
use crate::ir::Instruction;
use std::collections::{BTreeMap, HashSet};

pub fn module_map(specs: &[OpSpec], runner: &str) -> BTreeMap<u32, (u32, u32)> {
    let needle = format!("return {runner}(");
    let mut out = BTreeMap::new();
    for s in specs {
        if !s.source.contains(&needle) {
            continue;
        }
        let flat = crate::strings::squeeze(&s.source);
        let b = flat.as_bytes();
        let mut i = 0usize;
        while let Some(p) = flat[i..].find(".o[").map(|x| x + i) {
            i = p + 3;
            let Some(close) = flat[i..].find(']').map(|x| x + i) else { break };
            let Ok(slot) = flat[i..close].trim().parse::<u32>() else { continue };
            let tail = &flat[close + 1..];
            let Some(rt) = tail.find(&needle) else { continue };
            if rt > 80 {
                continue;
            }
            let args = &tail[rt + needle.len()..];
            let Some(ce) = args.find(')') else { continue };
            let parts: Vec<&str> = args[..ce].split(',').map(str::trim).collect();
            if parts.len() < 6 {
                continue;
            }
            let (Ok(pc), Ok(heap)) = (parts[0].parse::<u32>(), parts[5].parse::<u32>()) else { continue };
            out.insert(slot, (pc, heap));
            let _ = b;
        }
    }
    out
}

pub fn closure_operand_positions(spec: &OpSpec, runner: &str) -> Vec<usize> {
    let needle = format!("return {runner}(");
    let flat = crate::strings::squeeze(&spec.source);
    let mut order: BTreeMap<String, usize> = BTreeMap::new();
    let mut n = 0usize;
    let b = flat.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        let c = b[i];
        if (c == b'U' || c == b'R' || c == b'S' || c == b'N' || c == b'I' || c == b'D')
            && flat[i..].starts_with(&format!("{}(n)", c as char))
        {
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
                    order.entry(name).or_insert(n);
                }
            }
            n += 1;
            i += 4;
            continue;
        }
        i += 1;
    }
    let mut out = Vec::new();
    let mut j = 0usize;
    while let Some(p) = flat[j..].find(&needle).map(|x| x + j) {
        j = p + needle.len();
        let args = &flat[j..];
        let Some(ce) = args.find(')') else { break };
        let first = args[..ce].split(',').next().unwrap_or("").trim();
        if let Some(pos) = order.get(first) {
            if !out.contains(pos) {
                out.push(*pos);
            }
        }
    }
    out
}

pub fn discover(instrs: &[Instruction], specs: &[OpSpec], runner: &str) -> HashSet<u32> {
    let mut out = HashSet::new();
    out.insert(0);
    for (_, (pc, _)) in module_map(specs, runner) {
        out.insert(pc);
    }
    let by_op: BTreeMap<u32, &OpSpec> = specs.iter().map(|s| (s.opcode as u32, s)).collect();
    let mut pos_cache: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for ins in instrs {
        let Some(spec) = by_op.get(&ins.opcode) else { continue };
        let positions = pos_cache
            .entry(ins.opcode)
            .or_insert_with(|| closure_operand_positions(spec, runner));
        for p in positions.iter() {
            if let Some(v) = ins.operands.get(*p) {
                out.insert(v.value);
            }
        }
    }
    out
}
