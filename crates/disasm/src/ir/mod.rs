pub mod op;

use crate::extractor::handlers::OperandKind;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Instruction {
    pub pc: u32,
    pub opcode: u32,
    pub operands: Vec<Operand>,
    pub size: u32,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Operand {
    pub kind: OperandKind,
    pub value: u32,
}
