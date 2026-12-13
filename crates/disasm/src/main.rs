#![allow(dead_code)]

mod asm_emit;
mod decompile;
mod entries;
mod emit;
pub mod extractor;
mod ir;
mod scan;
mod strings;

use anyhow::{Context, Result};
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let inp = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("samples/webmssdk.clean.js"));
    let out_dir = PathBuf::from(args.get(2).map(String::as_str).unwrap_or("out"));
    let src = fs::read_to_string(&inp).with_context(|| format!("read {}", inp.display()))?;

    let ex = extractor::extract(&src).context("extraction")?;
    fs::create_dir_all(&out_dir).with_context(|| format!("mkdir {}", out_dir.display()))?;

    let p = &ex.prims;
    let widths = ex.handlers.iter().map(|h| h.operands.len()).collect::<Vec<_>>();
    let no_ops = widths.iter().filter(|n| **n == 0).count();
    eprintln!("vm:");
    eprintln!("  bytecode     {} bytes", ex.bytecode.len());
    eprintln!("  endian       {:?}", p.endian);
    eprintln!("  entry pc     {:#x}", ex.vm_info.entry_pc);
    eprintln!("  heap bound   {}", ex.vm_info.heap_boundary);
    eprintln!("  pc/slots     {}.{} / {}.{}", "ctx", p.pc_field, "ctx", p.slot_array_field);
    let nm = |k| p.name_of(k).unwrap_or("?");
    eprintln!("  readers      u8={} u16={} u24={}",
        nm(extractor::prims::Prim::ReadU8),
        nm(extractor::prims::Prim::ReadU16),
        nm(extractor::prims::Prim::ReadU24));
    eprintln!("  slot get/set {} / {}",
        nm(extractor::prims::Prim::SlotGet),
        nm(extractor::prims::Prim::SlotSet));
    eprintln!("  handlers     {} ({} with no operands)", ex.handlers.len(), no_ops);

    fs::write(out_dir.join("vm.json"), serde_json::to_string_pretty(&serde_json::json!({
        "bytecode_len": ex.bytecode.len(),
        "vm": ex.vm_info,
        "prims": p,
        "handlers": ex.handlers.len(),
        "operand_widths": widths,
    }))?)?;

    let specs_dump = ex.handlers.iter().map(|h| serde_json::json!({
        "opcode": h.opcode,
        "operands": h.operands.iter().map(|o| format!("{o:?}")).collect::<Vec<_>>(),
        "ops": h.ops.iter().map(|o| format!("{o:?}")).collect::<Vec<_>>(),
        "source": h.source,
        "norm": h.norm,
    })).collect::<Vec<_>>();
    fs::write(out_dir.join("opcodes.json"), serde_json::to_string_pretty(&specs_dump)?)?;

    let instrs = match scan::scan(&ex.bytecode, &ex.handlers, ex.vm_info.entry_pc, p.endian) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("\nscan failed: {e:#}");
            eprintln!("wrote vm.json + handlers.json to {} for inspection", out_dir.display());
            return Ok(());
        }
    };

    let last_pc = instrs.last().map(|i| i.pc + i.size).unwrap_or(0);
    let cov = 100.0 * last_pc as f64 / ex.bytecode.len() as f64;
    eprintln!("  instrs       {} covering {:#x}/{:#x} ({cov:.1}%)", instrs.len(), last_pc, ex.bytecode.len());
    if let Some(pool) = &ex.string_pool {
        eprintln!("  string pool  {} slots, {} populated",
            pool.entries.len(), pool.entries.iter().filter(|e| e.is_some()).count());
    }

    fs::write(out_dir.join("disasm.asm"), asm_emit::emit(&instrs, &ex.handlers))?;

    let runner = p.name_of(extractor::prims::Prim::Runner).unwrap_or("T").to_string();
    let extra = entries::discover(&instrs, &ex.handlers, &runner);
    let emitter = emit::Emitter::with_entries(&instrs, &ex.handlers, &ex.prims, ex.string_pool.clone(), extra.clone());
    emitter.precompute_all_decodes(&instrs);
    fs::write(out_dir.join("program.js"), emitter.emit(&instrs))?;
    fs::write(out_dir.join("macro-opcodes.js"), emitter.emit_legend(&instrs))?;

    let dec_dir = out_dir.join("decompiled");
    fs::create_dir_all(&dec_dir)?;
    let mm = entries::module_map(&ex.handlers, &runner);
    let module_json = mm.iter().map(|(s, (pc, h))| (s.to_string(), serde_json::json!({"entry": pc, "heap": h})))
            .collect::<serde_json::Map<_, _>>();
    eprintln!("  module map   {} slot bindings", mm.len());
    let dec = decompile::Decompiler::with_entries(&instrs, &ex.handlers, ex.string_pool.clone(), extra);
    let per_fn = dec.emit_per_function(&instrs);
    for (entry, body) in &per_fn {
        fs::write(dec_dir.join(format!("fn_{entry:04x}.js")), body)?;
    }

    if let Some(pool) = &ex.string_pool {
        let rd = [
            p.name_of(extractor::prims::Prim::ReadU8).unwrap_or(""),
            p.name_of(extractor::prims::Prim::ReadU16).unwrap_or(""),
            p.name_of(extractor::prims::Prim::ReadU24).unwrap_or(""),
        ];
        let dec = strings::Decoder::new(&ex.handlers, &rd);
        let resolved = dec.resolve(&instrs, pool);
        let keys = dec.keys_used(&instrs, pool);
        let inferred = dec.infer(pool, &resolved, &keys);
        let mut body = String::new();
        for (k, v) in &resolved {
            body.push_str(&format!("x[{k}] = {v:?}\n"));
        }
        for (k, v) in &inferred {
            body.push_str(&format!("x[{k}] = {v:?}  // inferred\n"));
        }
        let _ = &body;
        let entries: Vec<serde_json::Value> = pool.entries.iter().enumerate().map(|(i, raw)| {
            serde_json::json!({
                "i": i,
                "raw": raw,
                "decoded": resolved.get(&i),
                "inferred": inferred.get(&i),
            })
        }).collect();
        fs::write(out_dir.join("strings.json"), serde_json::to_string_pretty(&serde_json::json!({
            "exact": resolved.len(),
            "inferred": inferred.len(),
            "total": pool.entries.len(),
            "keys": keys,
            "numeric_pool": pool.numeric_pool,
            "entries": entries,
        }))?)?;
        let mut pm: Vec<serde_json::Value> = Vec::new();
        for (slot, name) in resolved.iter() {
            if let Some(ins) = instrs.iter().find(|i| i.operands.iter().any(|o| o.value as usize == *slot)) {
                pm.push(serde_json::json!({"param": name, "slot": slot, "pc": ins.pc, "opcode": ins.opcode}));
            }
        }
        fs::write(out_dir.join("modules.json"), serde_json::to_string_pretty(&serde_json::json!({
            "module_slots": module_json,
            "parameters": pm,
        }))?)?;
        eprintln!("  decoded      {}/{} exact + {} inferred ({} keys, {} decode opcodes)",
            resolved.len(), pool.entries.len(), inferred.len(), keys.len(), dec.ops());
    }

    eprintln!("  decompiled   {} functions -> {}", per_fn.len(), dec_dir.display());
    Ok(())
}
