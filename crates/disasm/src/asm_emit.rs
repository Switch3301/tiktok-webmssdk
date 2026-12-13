use crate::extractor::handlers::{OpSpec, OperandKind};
use crate::ir::Instruction;
use std::fmt::Write;

pub fn emit(instrs: &[Instruction], specs: &[OpSpec]) -> String {
    let mut out = String::new();
    let spec_by_op: std::collections::HashMap<u32, &OpSpec> =
        specs.iter().map(|s| (s.opcode as u32, s)).collect();

    for ins in instrs {
        let spec = spec_by_op.get(&ins.opcode);
        let ops: Vec<String> = ins
            .operands
            .iter()
            .map(|o| match o.kind {
                OperandKind::U8 => format!("{}u8", o.value),
                OperandKind::U16 => format!("{}", o.value),
                OperandKind::U24 => format!("{:#x}u24", o.value),
            })
            .collect();
        let _ = writeln!(
            out,
            "{:>6x}  op{:<4} [{}]",
            ins.pc,
            ins.opcode,
            ops.join(", ")
        );
        if let Some(s) = spec {
            let body_oneline = compress(&s.source);
            let _ = writeln!(out, "        ; {}", body_oneline);
        }
    }
    out
}

fn compress(src: &str) -> String {
    let s: String = src.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.len() > 200 {
        format!("{}...", &s[..200])
    } else {
        s
    }
}
