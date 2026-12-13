use crate::extractor::handlers::{OpSpec, OperandKind};
use crate::extractor::prims::Endian;
use crate::ir::{Instruction, Operand};
use anyhow::{Result, bail};

fn rd(bytes: &[u8], pc: usize, n: usize, e: Endian) -> u32 {
    let mut v = 0u32;
    for i in 0..n {
        let b = bytes[pc + i] as u32;
        match e {
            Endian::Little => v |= b << (8 * i),
            Endian::Big => v = v << 8 | b,
        }
    }
    v
}

pub fn scan(bytes: &[u8], specs: &[OpSpec], entry_pc: u32, endian: Endian) -> Result<Vec<Instruction>> {
    let mut out: Vec<Instruction> = Vec::new();
    let mut pc = entry_pc as usize;
    let mut seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut worklist: Vec<usize> = vec![pc];

    while let Some(start) = worklist.pop() {
        pc = start;
        while pc < bytes.len() {
            if seen.contains(&pc) { break; }
            seen.insert(pc);
            let instr_pc = pc;
            if pc + 2 > bytes.len() { break; }
            let op = rd(bytes, pc, 2, endian);
            pc += 2;
            let Some(spec) = specs.iter().find(|s| s.opcode as u32 == op) else {
                eprintln!("last 5 before error:");
                for ins in out.iter().rev().take(5).rev() {
                    eprintln!(
                        "  {:>6x}  op{:<4}  operands={:?}",
                        ins.pc, ins.opcode, ins.operands.iter().map(|o| o.value).collect::<Vec<_>>()
                    );
                }
                bail!("no spec for opcode {} at pc={:#x}", op, instr_pc);
            };
            let mut operands: Vec<Operand> = Vec::with_capacity(spec.operands.len());
            for k in &spec.operands {
                let (val, sz) = read_operand(bytes, pc, *k, endian)?;
                operands.push(Operand { kind: *k, value: val });
                pc += sz;
            }
            let size = (pc - instr_pc) as u32;
            out.push(Instruction {
                pc: instr_pc as u32,
                opcode: op,
                operands,
                size,
            });
        }
    }
    out.sort_by_key(|i| i.pc);
    Ok(out)
}

fn read_operand(bytes: &[u8], pc: usize, kind: OperandKind, e: Endian) -> Result<(u32, usize)> {
    let n = match kind {
        OperandKind::U8 => 1,
        OperandKind::U16 => 2,
        OperandKind::U24 => 3,
    };
    if pc + n > bytes.len() { bail!("operand read past end at {:#x}", pc); }
    Ok((rd(bytes, pc, n, e), n))
}
