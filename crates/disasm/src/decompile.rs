use crate::extractor::handlers::OpSpec;
use crate::extractor::string_pool::StringPool;
use crate::ir::Instruction;
use crate::ir::op::{BinOp, OpKind, SlotRef, UnaryOp, Value};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;

#[derive(Debug, Clone)]
enum Expr {
    Reg(u32),
    Str(String),
    Num(f64),
    Bool(bool),
    Null,
    Undef,
    EmptyObj,
    EmptyArr,
    This,
    Args,
    Ret,
    Parent(u8),
    Global(String),
    Closure { entry: u32, heap: u32 },
    Member { obj: Box<Expr>, prop: String, computed: bool },
    Index { obj: Box<Expr>, idx: Box<Expr> },
    Call { func: Box<Expr>, this: Option<Box<Expr>>, args: Vec<Expr> },
    MethodCall { obj: Box<Expr>, method: String, args: Vec<Expr> },
    Apply { func: Box<Expr>, this: Option<Box<Expr>>, arr: Box<Expr> },
    New { ctor: Box<Expr>, args: Vec<Expr> },
    Bin { op: BinOp, lhs: Box<Expr>, rhs: Box<Expr> },
    Un { op: UnaryOp, arg: Box<Expr> },
    Array(Vec<Expr>),
    Object(Vec<(String, Expr)>),
    Raw(String),
}

#[derive(Debug, Clone)]
enum Stmt {
    Label(u32),
    Assign { reg: u32, expr: Expr, pc: u32 },
    Effect { expr: Expr, pc: u32 },
    PropSet { obj: Expr, key: Expr, val: Expr, pc: u32 },
    ArrayPush { arr: Expr, val: Expr, pc: u32 },
    SetRet { expr: Expr, pc: u32 },
    Jump { target: u32, pc: u32 },
    CondJump { cond: Expr, target: u32, invert: bool, pc: u32 },
    CatchPush { target: u32, pc: u32 },
    CatchPop { pc: u32 },
    Return { pc: u32 },
    Throw { val: Expr, pc: u32 },
    Raw { text: String, pc: u32 },
    Try { body: Vec<Stmt>, handler_target: u32 },
}

impl Stmt {
    fn pc(&self) -> u32 {
        match self {
            Stmt::Label(pc) => *pc,
            Stmt::Assign { pc, .. }
            | Stmt::Effect { pc, .. }
            | Stmt::PropSet { pc, .. }
            | Stmt::ArrayPush { pc, .. }
            | Stmt::SetRet { pc, .. }
            | Stmt::Jump { pc, .. }
            | Stmt::CondJump { pc, .. }
            | Stmt::CatchPush { pc, .. }
            | Stmt::CatchPop { pc, .. }
            | Stmt::Return { pc, .. }
            | Stmt::Throw { pc, .. }
            | Stmt::Raw { pc, .. } => *pc,
            Stmt::Try { body, .. } => body.first().map(|s| s.pc()).unwrap_or(0),
        }
    }
}

pub struct Decompiler<'a> {
    max_pc: usize,
    specs: HashMap<u32, &'a OpSpec>,
    entry_pcs: HashSet<u32>,
    pool: Option<RefCell<StringPool>>,
}

impl<'a> Decompiler<'a> {
    pub fn with_entries(
        instrs: &'a [Instruction],
        specs: &'a [OpSpec],
        pool: Option<StringPool>,
        extra: HashSet<u32>,
    ) -> Self {
        let mut d = Self::new(instrs, specs, pool);
        let max_pc = instrs.last().map(|i| i.pc + i.size).unwrap_or(0);
        for e in extra {
            if e < max_pc {
                d.entry_pcs.insert(e);
            }
        }
        d
    }

    pub fn new(instrs: &'a [Instruction], specs: &'a [OpSpec], pool: Option<StringPool>) -> Self {
        let spec_by_op: HashMap<u32, &OpSpec> =
            specs.iter().map(|s| (s.opcode as u32, s)).collect();

        let mut entry_pcs: HashSet<u32> = HashSet::new();
        entry_pcs.insert(0);
        for ins in instrs {
            let Some(spec) = spec_by_op.get(&ins.opcode) else { continue };
            for op in &spec.ops {
                if let OpKind::CreateClosure { entry_operand, .. } = op {
                    if let Some(v) = ins.operands.get(*entry_operand as usize) {
                        entry_pcs.insert(v.value);
                    }
                }
            }
        }
        let max_pc = instrs.last().map(|i| i.pc + i.size).unwrap_or(0);
        for spec in specs {
            for cap in scan_x_calls(&spec.source) {
                if cap < max_pc {
                    entry_pcs.insert(cap);
                }
            }
        }

        Self {
            max_pc: max_pc as usize,
            specs: spec_by_op,
            entry_pcs,
            pool: pool.map(RefCell::new),
        }
    }

    pub fn emit_per_function(&self, instrs: &[Instruction]) -> Vec<(u32, String)> {
        let mut entries: Vec<u32> = self.entry_pcs.iter().copied().collect();
        entries.sort();
        let last_end = instrs.last().map(|i| i.pc + i.size).unwrap_or(0);

        let mut out = Vec::new();
        for (i, entry) in entries.iter().enumerate() {
            let end = entries.get(i + 1).copied().unwrap_or(last_end);
            let body = self.decompile_fn(*entry, end, instrs);
            out.push((*entry, body));
        }
        out
    }

    fn decompile_fn(&self, entry: u32, end: u32, instrs: &[Instruction]) -> String {
        let fn_instrs: Vec<&Instruction> =
            instrs.iter().filter(|i| i.pc >= entry && i.pc < end).collect();
        let jump_targets = collect_jump_targets(&fn_instrs, &self.specs);

        let mut stmts = Vec::<Stmt>::new();
        for ins in &fn_instrs {
            self.lower_instruction(ins, &mut stmts, &jump_targets);
        }

        let stmts = wrap_try_catch(stmts);
        let stmts = simplify(stmts);
        emit_function(entry, &stmts, self.max_pc)
    }

    fn lower_instruction(
        &self,
        ins: &Instruction,
        out: &mut Vec<Stmt>,
        jump_targets: &HashSet<u32>,
    ) {
        if jump_targets.contains(&ins.pc) {
            out.push(Stmt::Label(ins.pc));
        }
        let Some(spec) = self.specs.get(&ins.opcode) else {
            out.push(Stmt::Raw {
                text: format!("<unknown op{}>", ins.opcode),
                pc: ins.pc,
            });
            return;
        };
        if spec.ops.is_empty() || spec.ops.iter().all(|o| matches!(o, OpKind::Unknown)) {
            let ops: Vec<String> = ins.operands.iter().map(|o| format!("{}", o.value)).collect();
            out.push(Stmt::Raw {
                text: format!("vm_op{}({})", ins.opcode, ops.join(", ")),
                pc: ins.pc,
            });
            return;
        }

        for op in &spec.ops {
            if matches!(op, OpKind::Unknown) {
                continue;
            }
            self.lower_op(op, ins, spec, out);
        }
    }

    fn index_expr(&self, obj: &SlotRef, key: &SlotRef, ins: &Instruction) -> Expr {
        let obj_is_args = matches!(obj, SlotRef::Args) || matches!(obj, SlotRef::Fixed(6));
        if obj_is_args {
            if let SlotRef::Operand(i) = key {
                if let Some(o) = ins.operands.get(*i as usize) {
                    return Expr::Num(o.value as f64);
                }
            }
            if let SlotRef::Fixed(n) = key {
                return Expr::Num(*n as f64);
            }
        }
        self.slot_expr(key, ins)
    }

    fn lower_op(&self, op: &OpKind, ins: &Instruction, spec: &OpSpec, out: &mut Vec<Stmt>) {
        let pc = ins.pc;
        match op {
            OpKind::Noop => {}
            OpKind::Move { dest, src } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: self.slot_expr(src, ins),
                    pc,
                });
            }
            OpKind::LoadConst { dest, val } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: self.value_expr(val, ins),
                    pc,
                });
            }
            OpKind::BinOp { dest, op, lhs, rhs } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Bin {
                        op: *op,
                        lhs: Box::new(self.slot_expr(lhs, ins)),
                        rhs: Box::new(self.slot_expr(rhs, ins)),
                    },
                    pc,
                });
            }
            OpKind::UnaryOp { dest, op, arg } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Un {
                        op: *op,
                        arg: Box::new(self.slot_expr(arg, ins)),
                    },
                    pc,
                });
            }
            OpKind::PropGet { dest, obj, key } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Index {
                        obj: Box::new(self.slot_expr(obj, ins)),
                        idx: Box::new(self.index_expr(obj, key, ins)),
                    },
                    pc,
                });
            }
            OpKind::PropSet { obj, key, val } => {
                out.push(Stmt::PropSet {
                    obj: self.slot_expr(obj, ins),
                    key: self.slot_expr(key, ins),
                    val: self.slot_expr(val, ins),
                    pc,
                });
            }
            OpKind::Call { dest, func, this, args } => {
                let this_expr = self.slot_expr(this, ins);
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Call {
                        func: Box::new(self.slot_expr(func, ins)),
                        this: Some(Box::new(this_expr)),
                        args: args.iter().map(|a| self.slot_expr(a, ins)).collect(),
                    },
                    pc,
                });
            }
            OpKind::CallMethod { dest, obj, method, args } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::MethodCall {
                        obj: Box::new(self.slot_expr(obj, ins)),
                        method: method.clone(),
                        args: args.iter().map(|a| self.slot_expr(a, ins)).collect(),
                    },
                    pc,
                });
            }
            OpKind::New { dest, ctor, args } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::New {
                        ctor: Box::new(self.slot_expr(ctor, ins)),
                        args: args.iter().map(|a| self.slot_expr(a, ins)).collect(),
                    },
                    pc,
                });
            }
            OpKind::NewArray { dest, elements } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Array(elements.iter().map(|e| self.slot_expr(e, ins)).collect()),
                    pc,
                });
            }
            OpKind::NewObject { dest } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::EmptyObj,
                    pc,
                });
            }
            OpKind::ArrayPush { arr, val } => {
                out.push(Stmt::ArrayPush {
                    arr: self.slot_expr(arr, ins),
                    val: self.slot_expr(val, ins),
                    pc,
                });
            }
            OpKind::Typeof { dest, arg } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Un {
                        op: UnaryOp::Typeof,
                        arg: Box::new(self.slot_expr(arg, ins)),
                    },
                    pc,
                });
            }
            OpKind::CreateClosure { dest, entry_operand, heap_boundary_operand } => {
                let entry = ins.operands.get(*entry_operand as usize).map(|o| o.value).unwrap_or(0);
                let heap = ins.operands.get(*heap_boundary_operand as usize).map(|o| o.value).unwrap_or(0);
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Closure { entry, heap },
                    pc,
                });
            }
            OpKind::Jump { target_operand } => {
                let t = ins.operands.get(*target_operand as usize).map(|o| o.value).unwrap_or(0);
                out.push(Stmt::Jump { target: t, pc });
            }
            OpKind::CondJump { cond, target_operand, invert } => {
                let t = ins.operands.get(*target_operand as usize).map(|o| o.value).unwrap_or(0);
                out.push(Stmt::CondJump {
                    cond: self.slot_expr(cond, ins),
                    target: t,
                    invert: *invert,
                    pc,
                });
            }
            OpKind::SetCatch { target_operand } => {
                let t = ins.operands.get(*target_operand as usize).map(|o| o.value).unwrap_or(0);
                out.push(Stmt::CatchPush { target: t, pc });
            }
            OpKind::ClearCatch => {
                out.push(Stmt::CatchPop { pc });
            }
            OpKind::Return => {
                out.push(Stmt::Return { pc });
            }
            OpKind::Throw { val } => {
                out.push(Stmt::Throw {
                    val: self.slot_expr(val, ins),
                    pc,
                });
            }
            OpKind::GlobalGet { dest, name } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Global(name.clone()),
                    pc,
                });
            }
            OpKind::LoadDecodedKey { dest, decode_idx } => {
                let key = spec.key_decodes.get(*decode_idx as usize).and_then(|kd| {
                    let b64 = ins.operands.get(kd.b64_op as usize)?.value;
                    let k = ins.operands.get(kd.key_op as usize)?.value;
                    self.pool.as_ref()?.borrow_mut().decode_with_key(b64, k)
                });
                let expr = match key {
                    Some(k) => Expr::Str(k),
                    None => {
                        let pair = spec.key_decodes.get(*decode_idx as usize).map(|kd| {
                            let b = ins.operands.get(kd.b64_op as usize).map(|o| o.value).unwrap_or(0);
                            let k = ins.operands.get(kd.key_op as usize).map(|o| o.value).unwrap_or(0);
                            (b, k)
                        });
                        match pair {
                            Some((b, k)) => Expr::Raw(format!("pool_decode({b}, {k})")),
                            None => Expr::Raw(format!("pool_decode({decode_idx})")),
                        }
                    }
                };
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr,
                    pc,
                });
            }
            OpKind::PostInc { dest, src } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Raw(format!("{}++", reg_name(reg_of(src, ins)))),
                    pc,
                });
            }
            OpKind::LoadConstB { dest, idx } => {
                let expr = match idx {
                    SlotRef::Operand(i) => {
                        let v = ins.operands.get(*i as usize).map(|o| o.value).unwrap_or(0);
                        if let Some(pool_cell) = &self.pool {
                            if let Some(n) = pool_cell.borrow().numeric_pool.get(v as usize).copied() {
                                Expr::Num(n)
                            } else {
                                Expr::Raw(format!("b[{}]", v))
                            }
                        } else {
                            Expr::Raw(format!("b[{}]", v))
                        }
                    }
                    _ => Expr::Raw(format!("b[{}]", fmt_slot_raw(idx, ins))),
                };
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr,
                    pc,
                });
            }
            OpKind::LoadOperand { dest, operand_idx } => {
                let val = ins.operands.get(*operand_idx as usize).map(|o| o.value).unwrap_or(0);
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Num(val as f64),
                    pc,
                });
            }
            OpKind::DeleteProp { dest, obj, key } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Un {
                        op: UnaryOp::Delete,
                        arg: Box::new(Expr::Index {
                            obj: Box::new(self.slot_expr(obj, ins)),
                            idx: Box::new(self.slot_expr(key, ins)),
                        }),
                    },
                    pc,
                });
            }
            OpKind::SetReturn { src } => {
                out.push(Stmt::SetRet {
                    expr: self.slot_expr(src, ins),
                    pc,
                });
            }
            OpKind::CopyReturn { dest } => {
                out.push(Stmt::Assign {
                    reg: reg_of(dest, ins),
                    expr: Expr::Ret,
                    pc,
                });
            }
            OpKind::ClearReturn => {
                out.push(Stmt::SetRet { expr: Expr::Undef, pc });
            }
            OpKind::Custom { tag } => {
                let args: Vec<String> = ins.operands.iter().map(|o| format!("{}", o.value)).collect();
                out.push(Stmt::Raw {
                    text: format!("vm_{}({})", tag, args.join(", ")),
                    pc,
                });
            }
            OpKind::DeclBox { .. }
            | OpKind::PushFrame
            | OpKind::PopFrame
            | OpKind::PropGetStr { .. }
            | OpKind::PropSetStr { .. }
            | OpKind::InstanceOf { .. }
            | OpKind::Delete { .. }
            | OpKind::Unknown => {
                out.push(Stmt::Raw {
                    text: format!("{:?}", op),
                    pc,
                });
            }
        }
    }

    fn slot_expr(&self, s: &SlotRef, ins: &Instruction) -> Expr {
        match s {
            SlotRef::Operand(i) => {
                let Some(v) = ins.operands.get(*i as usize) else {
                    return Expr::Raw(format!("op{}", i));
                };
                self.slot_id_to_expr(v.value)
            }
            SlotRef::Fixed(n) => self.slot_id_to_expr(*n as u32),
            SlotRef::Return => Expr::Ret,
            SlotRef::This => Expr::This,
            SlotRef::Args => Expr::Args,
            SlotRef::Null => Expr::Null,
            SlotRef::Undef => Expr::Undef,
            SlotRef::True => Expr::Bool(true),
            SlotRef::False => Expr::Bool(false),
            SlotRef::Parent(i) => Expr::Parent(*i),
        }
    }

    fn slot_id_to_expr(&self, n: u32) -> Expr {
        match n {
            0 => Expr::Null,
            1 => Expr::Undef,
            2 => Expr::Bool(true),
            3 => Expr::Bool(false),
            4 => Expr::Ret,
            5 => Expr::This,
            6 => Expr::Args,
            n => Expr::Reg(n),
        }
    }

    fn value_expr(&self, v: &Value, ins: &Instruction) -> Expr {
        match v {
            Value::Undef => Expr::Undef,
            Value::Null => Expr::Null,
            Value::Bool(b) => Expr::Bool(*b),
            Value::Num(n) => Expr::Num(*n),
            Value::Str(s) => Expr::Str(s.clone()),
            Value::Slot(s) => self.slot_expr(s, ins),
            Value::OperandIdx(i) => {
                let val = ins.operands.get(*i as usize).map(|o| o.value).unwrap_or(0);
                Expr::Num(val as f64)
            }
            Value::EmptyObj => Expr::EmptyObj,
            Value::EmptyArr => Expr::EmptyArr,
            Value::Global(name) => Expr::Global(name.clone()),
        }
    }
}

fn reg_of(s: &SlotRef, ins: &Instruction) -> u32 {
    match s {
        SlotRef::Operand(i) => ins.operands.get(*i as usize).map(|o| o.value).unwrap_or(0),
        SlotRef::Fixed(n) => *n as u32,
        SlotRef::Return => 4,
        SlotRef::This => 5,
        SlotRef::Args => 6,
        _ => 0,
    }
}

fn fmt_slot_raw(s: &SlotRef, ins: &Instruction) -> String {
    match s {
        SlotRef::Operand(i) => ins.operands.get(*i as usize).map(|o| format!("{}", o.value)).unwrap_or_else(|| format!("op{i}")),
        SlotRef::Fixed(n) => format!("{}", n),
        _ => format!("{:?}", s),
    }
}

fn collect_jump_targets(
    fn_instrs: &[&Instruction],
    specs: &HashMap<u32, &OpSpec>,
) -> HashSet<u32> {
    let mut t = HashSet::new();
    for ins in fn_instrs {
        let Some(spec) = specs.get(&ins.opcode) else { continue };
        for op in &spec.ops {
            match op {
                OpKind::Jump { target_operand }
                | OpKind::CondJump { target_operand, .. }
                | OpKind::SetCatch { target_operand } => {
                    if let Some(v) = ins.operands.get(*target_operand as usize) {
                        t.insert(v.value);
                    }
                }
                _ => {}
            }
        }
    }
    t
}

fn wrap_try_catch(stmts: Vec<Stmt>) -> Vec<Stmt> {
    let mut out: Vec<Stmt> = Vec::new();
    let mut stack: Vec<(u32, Vec<Stmt>)> = Vec::new();

    for s in stmts {
        match s {
            Stmt::CatchPush { target, .. } => {
                stack.push((target, Vec::new()));
            }
            Stmt::CatchPop { .. } => {
                if let Some((target, body)) = stack.pop() {
                    let wrapped = Stmt::Try { body, handler_target: target };
                    if let Some(top) = stack.last_mut() {
                        top.1.push(wrapped);
                    } else {
                        out.push(wrapped);
                    }
                }
            }
            other => {
                if let Some(top) = stack.last_mut() {
                    top.1.push(other);
                } else {
                    out.push(other);
                }
            }
        }
    }
    while let Some((target, body)) = stack.pop() {
        let w = Stmt::Try { body, handler_target: target };
        if let Some(top) = stack.last_mut() {
            top.1.push(w);
        } else {
            out.push(w);
        }
    }
    out
}

#[derive(Debug, Clone)]
struct RegState {
    known: HashMap<u32, Expr>,
    uses: HashMap<u32, usize>,
}

fn compute_use_counts(stmts: &[Stmt]) -> Vec<HashMap<u32, usize>> {
    let n = stmts.len();
    let mut counts = vec![HashMap::<u32, usize>::new(); n];

    for (i, s) in stmts.iter().enumerate() {
        if let Stmt::Assign { reg, .. } = s {
            let mut c = 0;
            for j in (i + 1)..n {
                if matches!(stmts[j], Stmt::Raw { .. }) {
                    c += 1;
                    continue;
                }
                let (reads, defines) = stmt_uses_and_defs(&stmts[j]);
                c += reads.iter().filter(|r| *r == reg).count();
                if defines.contains(reg) {
                    break;
                }
            }
            counts[i].insert(*reg, c);
        }
    }
    counts
}

fn stmt_uses_and_defs(s: &Stmt) -> (Vec<u32>, Vec<u32>) {
    let mut uses = Vec::new();
    let mut defs = Vec::new();
    match s {
        Stmt::Assign { reg, expr, .. } => {
            defs.push(*reg);
            expr_uses(expr, &mut uses);
        }
        Stmt::Effect { expr, .. } => expr_uses(expr, &mut uses),
        Stmt::PropSet { obj, key, val, .. } => {
            expr_uses(obj, &mut uses);
            expr_uses(key, &mut uses);
            expr_uses(val, &mut uses);
        }
        Stmt::ArrayPush { arr, val, .. } => {
            expr_uses(arr, &mut uses);
            expr_uses(val, &mut uses);
        }
        Stmt::SetRet { expr, .. } => expr_uses(expr, &mut uses),
        Stmt::CondJump { cond, .. } => expr_uses(cond, &mut uses),
        Stmt::Throw { val, .. } => expr_uses(val, &mut uses),
        Stmt::Try { body, .. } => {
            for s in body {
                let (u, d) = stmt_uses_and_defs(s);
                uses.extend(u);
                defs.extend(d);
            }
        }
        _ => {}
    }
    (uses, defs)
}

fn expr_uses(e: &Expr, out: &mut Vec<u32>) {
    match e {
        Expr::Reg(r) => out.push(*r),
        Expr::Member { obj, .. } => expr_uses(obj, out),
        Expr::Index { obj, idx } => {
            expr_uses(obj, out);
            expr_uses(idx, out);
        }
        Expr::Call { func, this, args } => {
            expr_uses(func, out);
            if let Some(t) = this {
                expr_uses(t, out);
            }
            for a in args {
                expr_uses(a, out);
            }
        }
        Expr::MethodCall { obj, args, .. } => {
            expr_uses(obj, out);
            for a in args {
                expr_uses(a, out);
            }
        }
        Expr::Apply { func, this, arr } => {
            expr_uses(func, out);
            if let Some(t) = this {
                expr_uses(t, out);
            }
            expr_uses(arr, out);
        }
        Expr::New { ctor, args } => {
            expr_uses(ctor, out);
            for a in args {
                expr_uses(a, out);
            }
        }
        Expr::Bin { lhs, rhs, .. } => {
            expr_uses(lhs, out);
            expr_uses(rhs, out);
        }
        Expr::Un { arg, .. } => expr_uses(arg, out),
        Expr::Array(xs) => {
            for x in xs {
                expr_uses(x, out);
            }
        }
        Expr::Object(pairs) => {
            for (_, v) in pairs {
                expr_uses(v, out);
            }
        }
        _ => {}
    }
}

fn simplify(stmts: Vec<Stmt>) -> Vec<Stmt> {
    let mut stmts = simplify_pass(stmts);
    for _ in 0..10 {
        let next = simplify_pass(stmts.clone());
        if stmt_list_eq(&next, &stmts) {
            return next;
        }
        stmts = next;
    }
    stmts
}

fn stmt_list_eq(a: &[Stmt], b: &[Stmt]) -> bool {
    format!("{:?}", a) == format!("{:?}", b)
}

fn simplify_pass(stmts: Vec<Stmt>) -> Vec<Stmt> {
    let stmts: Vec<Stmt> = stmts
        .into_iter()
        .map(|s| match s {
            Stmt::Try { body, handler_target } => Stmt::Try {
                body: simplify(body),
                handler_target,
            },
            other => other,
        })
        .collect();

    let use_counts = compute_use_counts(&stmts);

    let mut state: HashMap<u32, (Expr, usize, usize)> = HashMap::new();
    let mut inlined: HashSet<usize> = HashSet::new();
    let mut new_stmts: Vec<Option<Stmt>> = stmts.iter().cloned().map(Some).collect();

    for i in 0..stmts.len() {
        if let Some(mut s) = new_stmts[i].clone() {
            substitute_stmt(&mut s, &mut state, &mut inlined);

            let (_, defs) = stmt_uses_and_defs(&s);
            for d in &defs {
                state.remove(d);
                let dependents: Vec<u32> = state
                    .iter()
                    .filter(|(_, (e, _, _))| expr_mentions_reg(e, *d))
                    .map(|(k, _)| *k)
                    .collect();
                for k in dependents {
                    state.remove(&k);
                }
            }

            if let Stmt::Assign { reg, expr, .. } = &s {
                let c = use_counts[i].get(reg).copied().unwrap_or(0);
                if c == 1 && is_inlineable(expr) {
                    state.insert(*reg, (expr.clone(), i, 1));
                }
            }

            new_stmts[i] = Some(s);
        }
    }

    let mut stmts2: Vec<Stmt> = new_stmts
        .into_iter()
        .enumerate()
        .filter_map(|(i, s)| if inlined.contains(&i) { None } else { s })
        .collect();
    stmts2 = coalesce_method_calls(stmts2);
    stmts2 = coalesce_apply(stmts2);
    stmts2 = coalesce_array_literals(stmts2);
    stmts2 = coalesce_object_literals(stmts2);
    stmts2 = drop_dead_assigns(stmts2);

    stmts2
}

fn coalesce_array_literals(stmts: Vec<Stmt>) -> Vec<Stmt> {
    let mut out: Vec<Stmt> = Vec::new();
    let mut i = 0;
    while i < stmts.len() {
        let initial_arr: Option<(u32, u32, Vec<Expr>)> = match &stmts[i] {
            Stmt::Assign { reg, expr: Expr::EmptyArr, pc } => Some((*reg, *pc, Vec::new())),
            Stmt::Assign { reg, expr: Expr::Array(xs), pc } => Some((*reg, *pc, xs.clone())),
            _ => None,
        };
        if let Some((target, pc, mut vals)) = initial_arr {
            let mut j = i + 1;
            while j < stmts.len() {
                match &stmts[j] {
                    Stmt::ArrayPush { arr: Expr::Reg(r), val, .. } if *r == target => {
                        vals.push(val.clone());
                        j += 1;
                    }
                    _ => break,
                }
            }
            if j > i + 1 {
                out.push(Stmt::Assign {
                    reg: target,
                    expr: Expr::Array(vals),
                    pc,
                });
                i = j;
                continue;
            }
        }
        out.push(stmts[i].clone());
        i += 1;
    }
    out.into_iter()
        .map(|s| match s {
            Stmt::Try { body, handler_target } => Stmt::Try {
                body: coalesce_array_literals(body),
                handler_target,
            },
            other => other,
        })
        .collect()
}

fn is_inlineable(e: &Expr) -> bool {
    match e {
        Expr::Str(_)
        | Expr::Num(_)
        | Expr::Bool(_)
        | Expr::Null
        | Expr::Undef
        | Expr::Closure { .. }
        | Expr::EmptyObj
        | Expr::EmptyArr
        | Expr::Global(_)
        | Expr::Parent(_)
        | Expr::This
        | Expr::Args
        | Expr::Ret
        | Expr::Reg(_) => true,
        Expr::Member { obj, .. } => is_inlineable(obj),
        Expr::Index { obj, idx } => is_inlineable(obj) && is_inlineable(idx),
        Expr::Un { arg, .. } => is_inlineable(arg),
        Expr::Bin { lhs, rhs, .. } => is_inlineable(lhs) && is_inlineable(rhs),
        Expr::Array(xs) => xs.iter().all(is_inlineable),
        Expr::Object(ps) => ps.iter().all(|(_, v)| is_inlineable(v)),
        _ => false,
    }
}

fn expr_mentions_reg(e: &Expr, reg: u32) -> bool {
    let mut uses = Vec::new();
    expr_uses(e, &mut uses);
    uses.contains(&reg)
}

fn substitute_stmt(
    s: &mut Stmt,
    state: &mut HashMap<u32, (Expr, usize, usize)>,
    inlined: &mut HashSet<usize>,
) {
    match s {
        Stmt::Assign { expr, .. } => substitute_expr(expr, state, inlined),
        Stmt::Effect { expr, .. } => substitute_expr(expr, state, inlined),
        Stmt::PropSet { obj, key, val, .. } => {
            substitute_expr(obj, state, inlined);
            substitute_expr(key, state, inlined);
            substitute_expr(val, state, inlined);
        }
        Stmt::ArrayPush { arr, val, .. } => {
            substitute_expr(arr, state, inlined);
            substitute_expr(val, state, inlined);
        }
        Stmt::SetRet { expr, .. } => substitute_expr(expr, state, inlined),
        Stmt::CondJump { cond, .. } => substitute_expr(cond, state, inlined),
        Stmt::Throw { val, .. } => substitute_expr(val, state, inlined),
        _ => {}
    }
}

fn substitute_expr(
    e: &mut Expr,
    state: &mut HashMap<u32, (Expr, usize, usize)>,
    inlined: &mut HashSet<usize>,
) {
    match e {
        Expr::Member { obj, .. } => substitute_expr(obj, state, inlined),
        Expr::Index { obj, idx } => {
            substitute_expr(obj, state, inlined);
            substitute_expr(idx, state, inlined);
        }
        Expr::Call { func, this, args } => {
            substitute_expr(func, state, inlined);
            if let Some(t) = this.as_deref_mut() {
                substitute_expr(t, state, inlined);
            }
            for a in args.iter_mut() {
                substitute_expr(a, state, inlined);
            }
        }
        Expr::MethodCall { obj, args, .. } => {
            substitute_expr(obj, state, inlined);
            for a in args.iter_mut() {
                substitute_expr(a, state, inlined);
            }
        }
        Expr::Apply { func, this, arr } => {
            substitute_expr(func, state, inlined);
            if let Some(t) = this.as_deref_mut() {
                substitute_expr(t, state, inlined);
            }
            substitute_expr(arr, state, inlined);
        }
        Expr::New { ctor, args } => {
            substitute_expr(ctor, state, inlined);
            for a in args.iter_mut() {
                substitute_expr(a, state, inlined);
            }
        }
        Expr::Bin { lhs, rhs, .. } => {
            substitute_expr(lhs, state, inlined);
            substitute_expr(rhs, state, inlined);
        }
        Expr::Un { arg, .. } => substitute_expr(arg, state, inlined),
        Expr::Array(xs) => {
            for x in xs.iter_mut() {
                substitute_expr(x, state, inlined);
            }
        }
        Expr::Object(pairs) => {
            for (_, v) in pairs.iter_mut() {
                substitute_expr(v, state, inlined);
            }
        }
        _ => {}
    }

    if let Expr::Reg(r) = e {
        let r = *r;
        if let Some((expr, def_idx, _)) = state.get(&r).cloned() {
            *e = expr;
            inlined.insert(def_idx);
            state.remove(&r);
        }
    }

    if let Expr::Index { obj, idx } = e {
        if let Expr::Str(k) = idx.as_ref() {
            let k = k.clone();
            let obj = obj.clone();
            *e = Expr::Member {
                obj,
                prop: k,
                computed: false,
            };
        }
    }
}

fn coalesce_method_calls(stmts: Vec<Stmt>) -> Vec<Stmt> {
    stmts
        .into_iter()
        .map(|s| match s {
            Stmt::Try { body, handler_target } => Stmt::Try {
                body: coalesce_method_calls(body),
                handler_target,
            },
            Stmt::Assign { reg, expr, pc } => {
                let expr = rewrite_call_to_method(expr);
                Stmt::Assign { reg, expr, pc }
            }
            Stmt::Effect { expr, pc } => Stmt::Effect {
                expr: rewrite_call_to_method(expr),
                pc,
            },
            other => other,
        })
        .collect()
}

fn rewrite_call_to_method(e: Expr) -> Expr {
    match e {
        Expr::Call { func, this, args } => {
            if let Expr::Member { obj, prop, computed: false } = *func.clone() {
                if let Some(this_expr) = &this {
                    if exprs_equivalent(obj.as_ref(), this_expr.as_ref()) {
                        return Expr::MethodCall {
                            obj,
                            method: prop,
                            args: args.into_iter().map(rewrite_call_to_method).collect(),
                        };
                    }
                }
            }
            Expr::Call {
                func: Box::new(rewrite_call_to_method(*func)),
                this,
                args: args.into_iter().map(rewrite_call_to_method).collect(),
            }
        }
        Expr::MethodCall { obj, method, args } => Expr::MethodCall {
            obj: Box::new(rewrite_call_to_method(*obj)),
            method,
            args: args.into_iter().map(rewrite_call_to_method).collect(),
        },
        Expr::Member { obj, prop, computed } => Expr::Member {
            obj: Box::new(rewrite_call_to_method(*obj)),
            prop,
            computed,
        },
        Expr::Index { obj, idx } => Expr::Index {
            obj: Box::new(rewrite_call_to_method(*obj)),
            idx: Box::new(rewrite_call_to_method(*idx)),
        },
        Expr::New { ctor, args } => Expr::New {
            ctor: Box::new(rewrite_call_to_method(*ctor)),
            args: args.into_iter().map(rewrite_call_to_method).collect(),
        },
        Expr::Bin { op, lhs, rhs } => Expr::Bin {
            op,
            lhs: Box::new(rewrite_call_to_method(*lhs)),
            rhs: Box::new(rewrite_call_to_method(*rhs)),
        },
        Expr::Un { op, arg } => Expr::Un {
            op,
            arg: Box::new(rewrite_call_to_method(*arg)),
        },
        Expr::Array(xs) => Expr::Array(xs.into_iter().map(rewrite_call_to_method).collect()),
        Expr::Object(pairs) => Expr::Object(
            pairs
                .into_iter()
                .map(|(k, v)| (k, rewrite_call_to_method(v)))
                .collect(),
        ),
        other => other,
    }
}

fn coalesce_apply(stmts: Vec<Stmt>) -> Vec<Stmt> {
    stmts
}

fn coalesce_object_literals(stmts: Vec<Stmt>) -> Vec<Stmt> {
    let mut out: Vec<Stmt> = Vec::new();
    let mut i = 0;
    while i < stmts.len() {
        if let Stmt::Assign { reg, expr: Expr::EmptyObj, pc } = &stmts[i] {
            let target = *reg;
            let pc = *pc;
            let mut pairs: Vec<(String, Expr)> = Vec::new();
            let mut j = i + 1;
            let mut used_elsewhere = false;
            while j < stmts.len() {
                match &stmts[j] {
                    Stmt::PropSet { obj: Expr::Reg(r), key: Expr::Str(k), val, .. }
                        if *r == target =>
                    {
                        pairs.push((k.clone(), val.clone()));
                        j += 1;
                    }
                    Stmt::Label(_) => break,
                    other => {
                        let (uses, _defs) = stmt_uses_and_defs(other);
                        if uses.contains(&target) {
                            used_elsewhere = true;
                        }
                        break;
                    }
                }
            }
            if !pairs.is_empty() && !used_elsewhere {
                out.push(Stmt::Assign {
                    reg: target,
                    expr: Expr::Object(pairs),
                    pc,
                });
                i = j;
                continue;
            }
        }
        out.push(stmts[i].clone());
        i += 1;
    }
    out.into_iter()
        .map(|s| match s {
            Stmt::Try { body, handler_target } => Stmt::Try {
                body: coalesce_object_literals(body),
                handler_target,
            },
            other => other,
        })
        .collect()
}

fn drop_dead_assigns(stmts: Vec<Stmt>) -> Vec<Stmt> {
    let use_counts = compute_use_counts(&stmts);
    stmts
        .into_iter()
        .enumerate()
        .filter_map(|(i, s)| {
            if let Stmt::Assign { reg, expr, .. } = &s {
                if *reg <= 6 {
                    return Some(s);
                }
                let c = use_counts[i].get(reg).copied().unwrap_or(0);
                if c == 0 && !expr_has_side_effect(expr) {
                    return None;
                }
            }
            Some(s)
        })
        .map(|s| match s {
            Stmt::Try { body, handler_target } => Stmt::Try {
                body: drop_dead_assigns(body),
                handler_target,
            },
            other => other,
        })
        .collect()
}

fn expr_has_side_effect(e: &Expr) -> bool {
    match e {
        Expr::Call { .. }
        | Expr::MethodCall { .. }
        | Expr::Apply { .. }
        | Expr::New { .. }
        | Expr::Global(_) => true,
        Expr::Bin { lhs, rhs, .. } => expr_has_side_effect(lhs) || expr_has_side_effect(rhs),
        Expr::Un { arg, .. } => expr_has_side_effect(arg),
        Expr::Member { obj, .. } => expr_has_side_effect(obj),
        Expr::Index { obj, idx } => expr_has_side_effect(obj) || expr_has_side_effect(idx),
        Expr::Array(xs) => xs.iter().any(expr_has_side_effect),
        Expr::Object(pairs) => pairs.iter().any(|(_, v)| expr_has_side_effect(v)),
        _ => false,
    }
}

fn exprs_equivalent(a: &Expr, b: &Expr) -> bool {
    match (a, b) {
        (Expr::Reg(x), Expr::Reg(y)) => x == y,
        (Expr::Null, Expr::Null)
        | (Expr::Undef, Expr::Undef)
        | (Expr::This, Expr::This)
        | (Expr::Args, Expr::Args) => true,
        (Expr::Bool(x), Expr::Bool(y)) => x == y,
        (Expr::Str(x), Expr::Str(y)) => x == y,
        (Expr::Num(x), Expr::Num(y)) => x == y,
        (Expr::Parent(x), Expr::Parent(y)) => x == y,
        (Expr::Global(x), Expr::Global(y)) => x == y,
        (Expr::Member { obj: a, prop: ap, .. }, Expr::Member { obj: b, prop: bp, .. }) => {
            ap == bp && exprs_equivalent(a, b)
        }
        _ => false,
    }
}

fn emit_function(entry: u32, stmts: &[Stmt], max_pc: usize) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "function fn_{:x}() {{", entry);
    let mut used_labels = HashSet::<u32>::new();
    collect_referenced_labels(stmts, &mut used_labels);

    let mut ctx = EmitCtx {
        out: &mut out,
        indent: 1,
        used_labels: &used_labels,
        max_pc,
    };
    ctx.emit_block(stmts);
    let _ = writeln!(out, "}}");
    let _ = writeln!(out);
    out
}

fn collect_referenced_labels(stmts: &[Stmt], out: &mut HashSet<u32>) {
    for s in stmts {
        match s {
            Stmt::Jump { target, .. } | Stmt::CondJump { target, .. } => {
                out.insert(*target);
            }
            Stmt::Try { body, handler_target } => {
                out.insert(*handler_target);
                collect_referenced_labels(body, out);
            }
            _ => {}
        }
    }
}

struct EmitCtx<'a> {
    out: &'a mut String,
    indent: usize,
    used_labels: &'a HashSet<u32>,
    max_pc: usize,
}

impl<'a> EmitCtx<'a> {
    fn ind(&self) -> String {
        "    ".repeat(self.indent)
    }

    fn emit_block(&mut self, stmts: &[Stmt]) {
        for s in stmts {
            self.emit_stmt(s);
        }
    }

    fn emit_stmt(&mut self, s: &Stmt) {
        match s {
            Stmt::Label(pc) => {
                if self.used_labels.contains(pc) {
                    let _ = writeln!(self.out);
                    let _ = writeln!(self.out, "{}L_{:x}: ;", "  ".repeat(self.indent.saturating_sub(1)), pc);
                }
            }
            Stmt::Assign { reg, expr, pc } => {
                if *reg == 4 {
                    let _ = writeln!(
                        self.out,
                        "{}{}return {};",
                        self.ind(),
                        pc_comment(*pc),
                        render_expr(expr, 0)
                    );
                } else {
                    let _ = writeln!(
                        self.out,
                        "{}{}{} = {};",
                        self.ind(),
                        pc_comment(*pc),
                        reg_name_lhs(*reg),
                        render_expr(expr, 0)
                    );
                }
            }
            Stmt::Effect { expr, pc } => {
                let _ = writeln!(
                    self.out,
                    "{}{}{};",
                    self.ind(),
                    pc_comment(*pc),
                    render_expr(expr, 0)
                );
            }
            Stmt::PropSet { obj, key, val, pc } => {
                let lhs = match key {
                    Expr::Str(s) if is_ident(s) => {
                        format!("{}.{}", render_expr(obj, 1), s)
                    }
                    _ => format!("{}[{}]", render_expr(obj, 1), render_expr(key, 0)),
                };
                let _ = writeln!(
                    self.out,
                    "{}{}{} = {};",
                    self.ind(),
                    pc_comment(*pc),
                    lhs,
                    render_expr(val, 0)
                );
            }
            Stmt::ArrayPush { arr, val, pc } => {
                let _ = writeln!(
                    self.out,
                    "{}{}{}.push({});",
                    self.ind(),
                    pc_comment(*pc),
                    render_expr(arr, 1),
                    render_expr(val, 0)
                );
            }
            Stmt::SetRet { expr, pc } => {
                let _ = writeln!(
                    self.out,
                    "{}{}return {};",
                    self.ind(),
                    pc_comment(*pc),
                    render_expr(expr, 0)
                );
            }
            Stmt::Jump { target, pc } => {
                if *target as usize > self.max_pc {
                    let _ = writeln!(
                        self.out,
                        "{}{}/* jump target {:#x} is outside the bytecode - this region is data, not code */",
                        self.ind(), pc_comment(*pc), target
                    );
                } else {
                    let _ = writeln!(self.out, "{}{}goto_L_{:x}();", self.ind(), pc_comment(*pc), target);
                }
            }
            Stmt::CondJump { cond, target, invert, pc } => {
                let c = render_expr(cond, 0);
                let head = if *invert { format!("!{}", wrap_unary_operand(cond, &c)) } else { c };
                let _ = writeln!(
                    self.out,
                    "{}{}if ({}) goto_L_{:x}();",
                    self.ind(),
                    pc_comment(*pc),
                    head,
                    target
                );
            }
            Stmt::CatchPush { target, pc } => {
                let _ = writeln!(
                    self.out,
                    "{}{}try_push(L_{:x});",
                    self.ind(),
                    pc_comment(*pc),
                    target
                );
            }
            Stmt::CatchPop { pc } => {
                let _ = writeln!(self.out, "{}{}try_pop();", self.ind(), pc_comment(*pc));
            }
            Stmt::Return { pc } => {
                let _ = writeln!(self.out, "{}{}return RET;", self.ind(), pc_comment(*pc));
            }
            Stmt::Throw { val, pc } => {
                let _ = writeln!(
                    self.out,
                    "{}{}throw {};",
                    self.ind(),
                    pc_comment(*pc),
                    render_expr(val, 0)
                );
            }
            Stmt::Raw { text, pc } => {
                let _ = writeln!(self.out, "{}{}{};", self.ind(), pc_comment(*pc), text);
            }
            Stmt::Try { body, handler_target } => {
                let _ = writeln!(self.out, "{}try {{", self.ind());
                self.indent += 1;
                self.emit_block(body);
                self.indent -= 1;
                let _ = writeln!(
                    self.out,
                    "{}}} catch (e) {{ goto_L_{:x}(); }}",
                    self.ind(),
                    handler_target
                );
            }
        }
    }
}

fn pc_comment(pc: u32) -> String {
    format!("/*{:04x}*/ ", pc)
}

fn reg_name_lhs(n: u32) -> String {
    match n {
        0..=3 => format!("r{n}"),
        other => reg_name(other),
    }
}

fn reg_name(n: u32) -> String {
    match n {
        0 => "null".into(),
        1 => "undefined".into(),
        2 => "true".into(),
        3 => "false".into(),
        4 => "RET".into(),
        5 => "THIS".into(),
        6 => "ARGS".into(),
        n => format!("r{n}"),
    }
}

fn render_expr(e: &Expr, ctx_prec: u8) -> String {
    let (prec, s) = render_expr_prec(e);
    if prec < ctx_prec {
        format!("({})", s)
    } else {
        s
    }
}

fn wrap_unary_operand(e: &Expr, rendered: &str) -> String {
    match e {
        Expr::Reg(_)
        | Expr::Str(_)
        | Expr::Num(_)
        | Expr::Bool(_)
        | Expr::Null
        | Expr::Undef
        | Expr::Global(_)
        | Expr::Parent(_)
        | Expr::Member { .. }
        | Expr::Index { .. }
        | Expr::Call { .. }
        | Expr::MethodCall { .. }
        | Expr::New { .. } => rendered.to_string(),
        _ => format!("({})", rendered),
    }
}

fn render_expr_prec(e: &Expr) -> (u8, String) {
    match e {
        Expr::Reg(r) => (17, reg_name(*r)),
        Expr::Str(s) => (17, format!("\"{}\"", s.escape_default())),
        Expr::Num(n) => (17, fmt_num(*n)),
        Expr::Bool(b) => (17, b.to_string()),
        Expr::Null => (17, "null".into()),
        Expr::Undef => (17, "undefined".into()),
        Expr::EmptyObj => (17, "{}".into()),
        Expr::EmptyArr => (17, "[]".into()),
        Expr::This => (17, "THIS".into()),
        Expr::Args => (17, "ARGS".into()),
        Expr::Ret => (17, "RET".into()),
        Expr::Parent(i) => (17, format!("parent[{}]", i)),
        Expr::Global(s) => (17, format!("${}", s)),
        Expr::Closure { entry, heap } => (17, format!("fn_{:x}/*heap={}*/", entry, heap)),
        Expr::Member { obj, prop, computed } => {
            let o = render_expr(obj, 16);
            let s = if *computed || !is_ident(prop) {
                format!("{}[\"{}\"]", o, prop.escape_default())
            } else {
                format!("{}.{}", o, prop)
            };
            (16, s)
        }
        Expr::Index { obj, idx } => {
            let o = render_expr(obj, 16);
            let i = render_expr(idx, 0);
            (16, format!("{}[{}]", o, i))
        }
        Expr::Call { func, this, args } => {
            let f = render_expr(func, 16);
            let ar: Vec<String> = args.iter().map(|a| render_expr(a, 2)).collect();
            let s = match (this, func.as_ref()) {
                (Some(this_expr), Expr::Closure { entry, .. }) if is_trivial_this(this_expr) => {
                    format!("fn_{:x}({})", entry, ar.join(", "))
                }
                (Some(_), _) if matches!(func.as_ref(), Expr::Reg(_)) && this_is_trivial(this.as_deref().unwrap()) => {
                    format!("{}({})", f, ar.join(", "))
                }
                (Some(t), _) => {
                    let ts = render_expr(t, 2);
                    format!("{}.call({}, {})", f, ts, ar.join(", "))
                }
                (None, _) => format!("{}({})", f, ar.join(", ")),
            };
            (16, s)
        }
        Expr::MethodCall { obj, method, args } => {
            let o = render_expr(obj, 16);
            let ar: Vec<String> = args.iter().map(|a| render_expr(a, 2)).collect();
            let s = if is_ident(method) {
                format!("{}.{}({})", o, method, ar.join(", "))
            } else {
                format!("{}[\"{}\"]({})", o, method.escape_default(), ar.join(", "))
            };
            (16, s)
        }
        Expr::Apply { func, this, arr } => {
            let f = render_expr(func, 16);
            let t = match this {
                Some(t) => render_expr(t, 2),
                None => "undefined".into(),
            };
            let a = render_expr(arr, 2);
            (16, format!("{}.apply({}, {})", f, t, a))
        }
        Expr::New { ctor, args } => {
            let c = render_expr(ctor, 16);
            let ar: Vec<String> = args.iter().map(|a| render_expr(a, 2)).collect();
            (16, format!("new {}({})", c, ar.join(", ")))
        }
        Expr::Bin { op, lhs, rhs } => {
            let (lp, rp, sp, sym) = binop_info(*op);
            let l = render_expr(lhs, lp);
            let r = render_expr(rhs, rp);
            (sp, format!("{} {} {}", l, sym, r))
        }
        Expr::Un { op, arg } => {
            let sym = unaryop_str(*op);
            let a = render_expr(arg, 15);
            let s = if sym.ends_with(' ') {
                format!("{}{}", sym, a)
            } else {
                format!("{}{}", sym, a)
            };
            (15, s)
        }
        Expr::Array(xs) => {
            let parts: Vec<String> = xs.iter().map(|x| render_expr(x, 2)).collect();
            (17, format!("[{}]", parts.join(", ")))
        }
        Expr::Object(pairs) => {
            let parts: Vec<String> = pairs
                .iter()
                .map(|(k, v)| {
                    let key = if is_ident(k) {
                        k.clone()
                    } else {
                        format!("\"{}\"", k.escape_default())
                    };
                    format!("{}: {}", key, render_expr(v, 2))
                })
                .collect();
            (17, format!("{{ {} }}", parts.join(", ")))
        }
        Expr::Raw(s) => (17, s.clone()),
    }
}

fn is_trivial_this(e: &Expr) -> bool {
    matches!(e, Expr::Null | Expr::Undef)
}

fn this_is_trivial(e: &Expr) -> bool {
    matches!(e, Expr::Null | Expr::Undef)
}

fn binop_info(op: BinOp) -> (u8, u8, u8, &'static str) {
    match op {
        BinOp::Mul => (14, 15, 14, "*"),
        BinOp::Div => (14, 15, 14, "/"),
        BinOp::Mod => (14, 15, 14, "%"),
        BinOp::Pow => (15, 14, 14, "**"),
        BinOp::Add => (13, 14, 13, "+"),
        BinOp::Sub => (13, 14, 13, "-"),
        BinOp::Shl => (12, 13, 12, "<<"),
        BinOp::Shr => (12, 13, 12, ">>"),
        BinOp::Ushr => (12, 13, 12, ">>>"),
        BinOp::Lt => (11, 12, 11, "<"),
        BinOp::Lte => (11, 12, 11, "<="),
        BinOp::Gt => (11, 12, 11, ">"),
        BinOp::Gte => (11, 12, 11, ">="),
        BinOp::In => (11, 12, 11, " in "),
        BinOp::InstanceOf => (11, 12, 11, " instanceof "),
        BinOp::Eq => (10, 11, 10, "=="),
        BinOp::Neq => (10, 11, 10, "!="),
        BinOp::StrictEq => (10, 11, 10, "==="),
        BinOp::StrictNeq => (10, 11, 10, "!=="),
        BinOp::BitAnd => (9, 10, 9, "&"),
        BinOp::BitXor => (8, 9, 8, "^"),
        BinOp::BitOr => (7, 8, 7, "|"),
        BinOp::LAnd => (6, 7, 6, "&&"),
        BinOp::LOr => (5, 6, 5, "||"),
        BinOp::Coalesce => (5, 6, 5, "??"),
    }
}

fn unaryop_str(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Neg => "-",
        UnaryOp::Pos => "+",
        UnaryOp::Not => "!",
        UnaryOp::BitNot => "~",
        UnaryOp::Typeof => "typeof ",
        UnaryOp::Void => "void ",
        UnaryOp::Delete => "delete ",
    }
}

fn is_ident(s: &str) -> bool {
    let mut it = s.chars();
    match it.next() {
        Some(c) if c.is_ascii_alphabetic() || c == '_' || c == '$' => {}
        _ => return false,
    }
    it.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn fmt_num(n: f64) -> String {
    if n.is_nan() {
        return "NaN".into();
    }
    if n.is_infinite() {
        return if n > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if n.fract() != 0.0 || n.abs() >= 1e16 {
        return format!("{}", n);
    }
    let i = n as i64;
    if i.unsigned_abs() >= 0x10000 {
        format!("{} /* {:#x} */", i, i)
    } else {
        format!("{}", i)
    }
}

fn scan_x_calls(src: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut bytes = src.as_bytes();
    while let Some(pos) = find_subseq(bytes, b"return x(") {
        bytes = &bytes[pos + 9..];
        let mut digits = Vec::new();
        for &b in bytes {
            if b.is_ascii_digit() {
                digits.push(b);
            } else {
                break;
            }
        }
        if !digits.is_empty() {
            let s: String = digits.iter().map(|b| *b as char).collect();
            if let Ok(n) = s.parse::<u32>() {
                out.push(n);
            }
        }
    }
    out
}

fn find_subseq(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

#[allow(dead_code)]
fn _touch_maps() {
    let _: BTreeMap<u32, u32> = BTreeMap::new();
}
