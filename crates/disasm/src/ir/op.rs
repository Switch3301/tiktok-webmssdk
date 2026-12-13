use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub enum Value {
    Undef,
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Slot(SlotRef),
    OperandIdx(u8),
    EmptyObj,
    EmptyArr,
    Global(String),
}

#[derive(Debug, Clone, Copy, Serialize)]
pub enum SlotRef {
    Operand(u8),
    Fixed(u16),
    Return,
    This,
    Args,
    Null,
    Undef,
    True,
    False,
    Parent(u8),
}

#[derive(Debug, Clone, Copy, Serialize)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod, Pow,
    BitAnd, BitOr, BitXor, Shl, Shr, Ushr,
    Eq, StrictEq, Neq, StrictNeq,
    Lt, Lte, Gt, Gte,
    LAnd, LOr, Coalesce,
    In, InstanceOf,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub enum UnaryOp {
    Neg, Pos, Not, BitNot, Typeof, Void, Delete,
}

#[derive(Debug, Clone, Serialize)]
pub enum OpKind {
    Unknown,
    Noop,

    DeclBox { dests: Vec<SlotRef> },
    Move { dest: SlotRef, src: SlotRef },
    LoadConst { dest: SlotRef, val: Value },
    CopyReturn { dest: SlotRef },
    SetReturn { src: SlotRef },
    ClearReturn,

    BinOp { dest: SlotRef, op: BinOp, lhs: SlotRef, rhs: SlotRef },
    UnaryOp { dest: SlotRef, op: UnaryOp, arg: SlotRef },

    PropGet { dest: SlotRef, obj: SlotRef, key: SlotRef },
    PropGetStr { dest: SlotRef, obj: SlotRef, key: String },
    PropSet { obj: SlotRef, key: SlotRef, val: SlotRef },
    PropSetStr { obj: SlotRef, key: String, val: SlotRef },
    Delete { dest: SlotRef, obj: SlotRef, key: SlotRef },

    Call { dest: SlotRef, func: SlotRef, this: SlotRef, args: Vec<SlotRef> },
    CallMethod { dest: SlotRef, obj: SlotRef, method: String, args: Vec<SlotRef> },
    New { dest: SlotRef, ctor: SlotRef, args: Vec<SlotRef> },

    NewArray { dest: SlotRef, elements: Vec<SlotRef> },
    NewObject { dest: SlotRef },
    ArrayPush { arr: SlotRef, val: SlotRef },

    Typeof { dest: SlotRef, arg: SlotRef },
    InstanceOf { dest: SlotRef, left: SlotRef, right: SlotRef },

    CreateClosure { dest: SlotRef, entry_operand: u8, heap_boundary_operand: u8 },

    Jump { target_operand: u8 },
    CondJump { cond: SlotRef, target_operand: u8, invert: bool },
    SetCatch { target_operand: u8 },
    ClearCatch,

    PushFrame,
    PopFrame,
    Return,
    Throw { val: SlotRef },

    GlobalGet { dest: SlotRef, name: String },

    LoadDecodedKey { dest: SlotRef, decode_idx: u8 },
    LoadConstB { dest: SlotRef, idx: SlotRef },
    LoadOperand { dest: SlotRef, operand_idx: u8 },
    PostInc { dest: SlotRef, src: SlotRef },
    DeleteProp { dest: SlotRef, obj: SlotRef, key: SlotRef },

    Custom { tag: String },
}
