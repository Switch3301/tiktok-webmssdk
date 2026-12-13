use crate::extractor::handlers::OpSpec;
use crate::extractor::prims::PrimMap;
use crate::extractor::string_pool::StringPool;
use crate::ir::Instruction;
use crate::ir::op::{BinOp, OpKind, SlotRef, UnaryOp, Value};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

pub struct Emitter<'a> {
    specs: HashMap<u32, &'a OpSpec>,
    instrs_by_pc: HashMap<u32, &'a Instruction>,
    entry_pcs: HashSet<u32>,
    jump_targets: HashSet<u32>,
    #[allow(dead_code)]
    prims: &'a PrimMap,
    pool: Option<RefCell<StringPool>>,
}

impl<'a> Emitter<'a> {
    pub fn with_entries(
        instrs: &'a [Instruction],
        specs: &'a [OpSpec],
        prims: &'a PrimMap,
        pool: Option<StringPool>,
        extra: std::collections::HashSet<u32>,
    ) -> Self {
        let mut e = Self::new(instrs, specs, prims, pool);
        let max_pc = instrs.last().map(|i| i.pc + i.size).unwrap_or(0);
        for x in extra {
            if x < max_pc {
                e.entry_pcs.insert(x);
            }
        }
        e
    }

    pub fn new(
        instrs: &'a [Instruction],
        specs: &'a [OpSpec],
        prims: &'a PrimMap,
        pool: Option<StringPool>,
    ) -> Self {
        let spec_by_op: HashMap<u32, &OpSpec> =
            specs.iter().map(|s| (s.opcode as u32, s)).collect();
        let instrs_by_pc: HashMap<u32, &Instruction> =
            instrs.iter().map(|i| (i.pc, i)).collect();

        let mut entry_pcs: HashSet<u32> = HashSet::new();
        entry_pcs.insert(0);
        let mut jump_targets: HashSet<u32> = HashSet::new();

        for ins in instrs {
            let Some(spec) = spec_by_op.get(&ins.opcode) else { continue };
            for op in &spec.ops {
                match op {
                    OpKind::CreateClosure { entry_operand, .. } => {
                        if let Some(v) = ins.operands.get(*entry_operand as usize) {
                            entry_pcs.insert(v.value);
                        }
                    }
                    OpKind::Jump { target_operand } | OpKind::CondJump { target_operand, .. } | OpKind::SetCatch { target_operand } => {
                        if let Some(v) = ins.operands.get(*target_operand as usize) {
                            jump_targets.insert(v.value);
                        }
                    }
                    _ => {}
                }
            }
        }

        let max_pc = instrs.last().map(|i| i.pc + i.size).unwrap_or(0);
        for spec in specs {
            for cap in extract_x_call_pcs(&spec.source) {
                if cap < max_pc {
                    entry_pcs.insert(cap);
                }
            }
        }

        Self {
            specs: spec_by_op,
            instrs_by_pc,
            entry_pcs,
            jump_targets,
            prims,
            pool: pool.map(RefCell::new),
        }
    }

    fn decode_keys_for(&self, ins: &Instruction, spec: &OpSpec) -> Vec<String> {
        let mut out = Vec::new();
        let Some(pool_cell) = &self.pool else { return out };
        for kd in &spec.key_decodes {
            let Some(b64_op) = ins.operands.get(kd.b64_op as usize) else { continue };
            let Some(key_op) = ins.operands.get(kd.key_op as usize) else { continue };
            let decoded = pool_cell
                .borrow_mut()
                .decode_with_key(b64_op.value, key_op.value);
            if let Some(s) = decoded {
                out.push(s);
            }
        }
        out
    }

    pub fn emit(&self, instrs: &[Instruction]) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "// function entries: {}", self.entry_pcs.len());
        let _ = writeln!(out, "// jump targets: {}", self.jump_targets.len());
        let _ = writeln!(out);

        self.write_legend(&mut out, instrs);

        let (sorted_entries, fn_end) = self.function_layout(instrs);

        for entry in &sorted_entries {
            let end = fn_end.get(entry).copied().unwrap_or(u32::MAX);
            self.write_function(&mut out, *entry, end, instrs);
        }
        out
    }

    pub fn emit_per_function(&self, instrs: &[Instruction]) -> Vec<(u32, String)> {
        let (sorted_entries, fn_end) = self.function_layout(instrs);
        let mut out = Vec::new();
        for entry in &sorted_entries {
            let end = fn_end.get(entry).copied().unwrap_or(u32::MAX);
            let mut s = String::new();
            self.write_function(&mut s, *entry, end, instrs);
            out.push((*entry, s));
        }
        out
    }

    pub fn emit_legend(&self, instrs: &[Instruction]) -> String {
        let mut s = String::new();
        self.write_legend(&mut s, instrs);
        s
    }

    pub fn emit_strings(&self) -> String {
        let mut out = String::new();
        let Some(pool_cell) = &self.pool else { return out; };
        let pool = pool_cell.borrow();
        let _ = writeln!(out, "// === numeric constant pool b ===");
        let _ = writeln!(out, "// total entries: {}", pool.numeric_pool.len());
        for (i, n) in pool.numeric_pool.iter().enumerate() {
            let as_hex = if n.fract() == 0.0 && *n >= 0.0 && *n < (u32::MAX as f64) {
                format!(" (0x{:08X})", *n as u32)
            } else {
                String::new()
            };
            let _ = writeln!(out, "b[{}] = {}{}", i, format_num(*n), as_hex);
        }
        let _ = writeln!(out);
        let _ = writeln!(out, "// === string pool m (raw) ===");
        let _ = writeln!(out, "// total entries: {}", pool.entries.len());
        let _ = writeln!(out);
        for (i, e) in pool.entries.iter().enumerate() {
            match e {
                Some(s) => {
                    let _ = writeln!(out, "m[{}] = {:?}", i, s);
                }
                None => {
                    let _ = writeln!(out, "m[{}] = <unresolved>", i);
                }
            }
        }
        let _ = writeln!(out);
        let _ = writeln!(out, "// === decoded pairs (enc_idx, key_idx) => decoded ===");
        let mut keys: Vec<(u32, u32)> = pool.decoded.keys().copied().collect();
        keys.sort();
        for (enc, key) in keys {
            if let Some(v) = pool.decoded.get(&(enc, key)) {
                let _ = writeln!(out, "decode(m[{}], m[{}]) = {:?}", enc, key, v);
            }
        }
        out
    }

    pub fn precompute_all_decodes(&self, instrs: &[Instruction]) {
        let Some(pool_cell) = &self.pool else { return; };
        for ins in instrs {
            let Some(spec) = self.specs.get(&ins.opcode) else { continue };
            for kd in &spec.key_decodes {
                let Some(b64) = ins.operands.get(kd.b64_op as usize) else { continue };
                let Some(key) = ins.operands.get(kd.key_op as usize) else { continue };
                let _ = pool_cell.borrow_mut().decode_with_key(b64.value, key.value);
            }
        }
    }

    fn function_layout(&self, instrs: &[Instruction]) -> (Vec<u32>, HashMap<u32, u32>) {
        let mut sorted: Vec<u32> = self.entry_pcs.iter().copied().collect();
        sorted.sort();
        let end_map = self.function_end_map(instrs, &sorted);
        (sorted, end_map)
    }

    fn write_function(&self, out: &mut String, entry: u32, end: u32, instrs: &[Instruction]) {
        let _ = writeln!(out, "function fn_{:x}() {{", entry);
        for ins in instrs.iter().filter(|i| i.pc >= entry && i.pc < end) {
            self.emit_instr(out, ins);
        }
        let _ = writeln!(out, "}}");
        let _ = writeln!(out);
    }

    fn write_legend(&self, out: &mut String, instrs: &[Instruction]) {
        let mut used_ops: HashSet<u32> = HashSet::new();
        for ins in instrs { used_ops.insert(ins.opcode); }

        let mut unknown_ops: Vec<u32> = self
            .specs
            .iter()
            .filter(|(op, s)| used_ops.contains(op) && s.ops.iter().all(|o| matches!(o, OpKind::Unknown)))
            .map(|(op, _)| *op)
            .collect();
        unknown_ops.sort();

        if !unknown_ops.is_empty() {
            let _ = writeln!(out, "// ===== opcode legend (unclassified handlers) =====");
            for op in &unknown_ops {
                if let Some(spec) = self.specs.get(op) {
                    let ops_sig: Vec<&'static str> = spec
                        .operands
                        .iter()
                        .map(|o| match o {
                            crate::extractor::handlers::OperandKind::U8 => "u8",
                            crate::extractor::handlers::OperandKind::U16 => "u16",
                            crate::extractor::handlers::OperandKind::U24 => "u24",
                        })
                        .collect();
                    let flat: String = spec.source.split_whitespace().collect::<Vec<_>>().join(" ");
                    let _ = writeln!(
                        out,
                        "// op{} [{}]\n//   {}\n",
                        op,
                        ops_sig.join(","),
                        flat
                    );
                }
            }
            let _ = writeln!(out);
        }
    }

    fn function_end_map(&self, instrs: &[Instruction], entries: &[u32]) -> HashMap<u32, u32> {
        let mut m: HashMap<u32, u32> = HashMap::new();
        let last_end = instrs.last().map(|i| i.pc + i.size).unwrap_or(0);
        for (i, e) in entries.iter().enumerate() {
            let nxt = entries.get(i + 1).copied().unwrap_or(last_end);
            m.insert(*e, nxt);
        }
        m
    }

    fn emit_instr(&self, out: &mut String, ins: &Instruction) {
        if self.jump_targets.contains(&ins.pc) {
            let _ = writeln!(out);
            let _ = writeln!(out, "  L_{:x}:", ins.pc);
        }
        let Some(spec) = self.specs.get(&ins.opcode) else {
            let _ = writeln!(out, "    {:04x}    <unknown op{}>", ins.pc, ins.opcode);
            return;
        };
        if spec.ops.is_empty() {
            let _ = writeln!(out, "    {:04x}    <no ops>", ins.pc);
            return;
        }

        let all_unknown = spec.ops.iter().all(|o| matches!(o, OpKind::Unknown));
        if all_unknown {
            let ops: Vec<String> = ins.operands.iter().map(|o| format!("{}", o.value)).collect();
            let _ = writeln!(out, "    {:04x}    op{} [{}]", ins.pc, ins.opcode, ops.join(", "));
            return;
        }

        let mut first = true;
        for op in &spec.ops {
            if matches!(op, OpKind::Unknown) { continue; }
            let pc_label = if first {
                first = false;
                format!("{:04x}", ins.pc)
            } else {
                "    ".to_string()
            };
            let line = self.render_op(op, ins);
            let _ = writeln!(out, "    {}    {}", pc_label, line);
        }
    }

    fn render_op(&self, op: &OpKind, ins: &Instruction) -> String {
        match op {
            OpKind::Noop => "nop".into(),
            OpKind::Unknown => {
                let ops: Vec<String> = ins.operands.iter().map(|o| format!("{}", o.value)).collect();
                format!("unknown op{} [{}]", ins.opcode, ops.join(", "))
            }
            OpKind::Move { dest, src } => {
                format!("{} = {}", self.fmt_slot(dest, ins), self.fmt_slot(src, ins))
            }
            OpKind::LoadConst { dest, val } => {
                format!("{} = {}", self.fmt_slot(dest, ins), self.fmt_value(val, ins))
            }
            OpKind::BinOp { dest, op, lhs, rhs } => {
                format!(
                    "{} = {} {} {}",
                    self.fmt_slot(dest, ins),
                    self.fmt_slot(lhs, ins),
                    binop_str(*op),
                    self.fmt_slot(rhs, ins),
                )
            }
            OpKind::UnaryOp { dest, op, arg } => {
                format!("{} = {}{}", self.fmt_slot(dest, ins), unaryop_str(*op), self.fmt_slot(arg, ins))
            }
            OpKind::PropGet { dest, obj, key } => {
                format!(
                    "{} = {}[{}]",
                    self.fmt_slot(dest, ins),
                    self.fmt_slot(obj, ins),
                    self.fmt_slot(key, ins)
                )
            }
            OpKind::PropSet { obj, key, val } => {
                format!(
                    "{}[{}] = {}",
                    self.fmt_slot(obj, ins),
                    self.fmt_slot(key, ins),
                    self.fmt_slot(val, ins)
                )
            }
            OpKind::Call { dest, func, this, args } => {
                let args_s: Vec<String> = args.iter().map(|s| self.fmt_slot(s, ins)).collect();
                format!(
                    "{} = {}.call({}, {})",
                    self.fmt_slot(dest, ins),
                    self.fmt_slot(func, ins),
                    self.fmt_slot(this, ins),
                    args_s.join(", ")
                )
            }
            OpKind::New { dest, ctor, args } => {
                let args_s: Vec<String> = args.iter().map(|s| self.fmt_slot(s, ins)).collect();
                format!(
                    "{} = new {}({})",
                    self.fmt_slot(dest, ins),
                    self.fmt_slot(ctor, ins),
                    args_s.join(", ")
                )
            }
            OpKind::NewObject { dest } => format!("{} = {{}}", self.fmt_slot(dest, ins)),
            OpKind::NewArray { dest, elements } => {
                let es: Vec<String> = elements.iter().map(|s| self.fmt_slot(s, ins)).collect();
                format!("{} = [{}]", self.fmt_slot(dest, ins), es.join(", "))
            }
            OpKind::ArrayPush { arr, val } => {
                format!("{}.push({})", self.fmt_slot(arr, ins), self.fmt_slot(val, ins))
            }
            OpKind::CreateClosure { dest, entry_operand, heap_boundary_operand } => {
                let entry = ins.operands.get(*entry_operand as usize).map(|o| o.value).unwrap_or(0);
                let heap = ins.operands.get(*heap_boundary_operand as usize).map(|o| o.value).unwrap_or(0);
                format!(
                    "{} = closure(fn_{:x}, heap={})",
                    self.fmt_slot(dest, ins),
                    entry,
                    heap
                )
            }
            OpKind::Jump { target_operand } => {
                let t = ins.operands.get(*target_operand as usize).map(|o| o.value).unwrap_or(0);
                format!("goto_L_{:x}()", t)
            }
            OpKind::CondJump { cond, target_operand, invert } => {
                let t = ins.operands.get(*target_operand as usize).map(|o| o.value).unwrap_or(0);
                let s = self.fmt_slot(cond, ins);
                if *invert {
                    format!("if (!{}) goto_L_{:x}()", s, t)
                } else {
                    format!("if ({}) goto_L_{:x}()", s, t)
                }
            }
            OpKind::SetCatch { target_operand } => {
                let t = ins.operands.get(*target_operand as usize).map(|o| o.value).unwrap_or(0);
                format!("catch_L_{:x}()", t)
            }
            OpKind::ClearCatch => "clear_catch".into(),
            OpKind::Return => "return".into(),
            OpKind::Throw { val } => format!("throw {}", self.fmt_slot(val, ins)),
            OpKind::Typeof { dest, arg } => {
                format!("{} = typeof {}", self.fmt_slot(dest, ins), self.fmt_slot(arg, ins))
            }
            OpKind::Custom { tag } => {
                let ops_s: Vec<String> = ins.operands.iter().map(|o| format!("{}", o.value)).collect();
                format!("vm_{}({})", tag, ops_s.join(", "))
            }
            OpKind::CallMethod { dest, obj, method, args } => {
                let args_s: Vec<String> = args.iter().map(|s| self.fmt_slot(s, ins)).collect();
                format!(
                    "{} = {}.{}({})",
                    self.fmt_slot(dest, ins),
                    self.fmt_slot(obj, ins),
                    method,
                    args_s.join(", ")
                )
            }
            OpKind::LoadDecodedKey { dest, decode_idx } => {
                let spec = self.specs.get(&ins.opcode);
                let key = spec.and_then(|s| {
                    let kd = s.key_decodes.get(*decode_idx as usize)?;
                    let b64 = ins.operands.get(kd.b64_op as usize)?.value;
                    let k = ins.operands.get(kd.key_op as usize)?.value;
                    self.pool.as_ref()?.borrow_mut().decode_with_key(b64, k)
                });
                match key {
                    Some(k) => format!("{} = \"{}\"", self.fmt_slot(dest, ins), k.escape_default()),
                    None => format!("{} = pool_decode({})", self.fmt_slot(dest, ins), decode_idx),
                }
            }
            OpKind::LoadConstB { dest, idx } => {
                let val_str = match idx {
                    SlotRef::Operand(i) => {
                        let v = ins.operands.get(*i as usize).map(|o| o.value).unwrap_or(0);
                        if let Some(pool_cell) = &self.pool {
                            let pool = pool_cell.borrow();
                            if let Some(n) = pool.numeric_pool.get(v as usize) {
                                if n.fract() == 0.0 && n.abs() < 1e16 {
                                    format!("{}", *n as i64)
                                } else {
                                    format!("{}", n)
                                }
                            } else {
                                format!("b[{}]", v)
                            }
                        } else {
                            format!("b[{}]", v)
                        }
                    }
                    _ => format!("b[{}]", self.fmt_slot(idx, ins)),
                };
                format!("{} = {}", self.fmt_slot(dest, ins), val_str)
            }
            OpKind::LoadOperand { dest, operand_idx } => {
                let val = ins.operands.get(*operand_idx as usize).map(|o| o.value).unwrap_or(0);
                format!("{} = {}", self.fmt_slot(dest, ins), val)
            }
            OpKind::DeleteProp { dest, obj, key } => {
                format!(
                    "{} = delete {}[{}]",
                    self.fmt_slot(dest, ins),
                    self.fmt_slot(obj, ins),
                    self.fmt_slot(key, ins)
                )
            }
            _ => format!("<{:?}>", op),
        }
    }

    fn fmt_slot(&self, s: &SlotRef, ins: &Instruction) -> String {
        match s {
            SlotRef::Operand(i) => {
                let Some(v) = ins.operands.get(*i as usize) else { return format!("op{i}") };
                self.slot_name(v.value)
            }
            SlotRef::Fixed(n) => self.slot_name(*n as u32),
            SlotRef::Return => "RET".into(),
            SlotRef::This => "THIS".into(),
            SlotRef::Args => "ARGS".into(),
            SlotRef::Null => "null".into(),
            SlotRef::Undef => "undefined".into(),
            SlotRef::True => "true".into(),
            SlotRef::False => "false".into(),
            SlotRef::Parent(i) => format!("parent_op{i}"),
        }
    }

    fn slot_name(&self, n: u32) -> String {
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

    fn fmt_value(&self, v: &Value, ins: &Instruction) -> String {
        match v {
            Value::Undef => "undefined".into(),
            Value::Null => "null".into(),
            Value::Bool(b) => b.to_string(),
            Value::Num(n) => fmt_num(*n),
            Value::Str(s) => format!("\"{}\"", s.escape_default()),
            Value::Slot(s) => self.fmt_slot(s, ins),
            Value::OperandIdx(i) => {
                let Some(o) = ins.operands.get(*i as usize) else { return format!("op{i}") };
                fmt_num(o.value as f64)
            }
            Value::EmptyObj => "{}".into(),
            Value::EmptyArr => "[]".into(),
            Value::Global(n) => n.clone(),
        }
    }
}

fn extract_x_call_pcs(src: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let mut bytes = src.as_bytes();
    while let Some(pos) = find_subseq(bytes, b"return x(") {
        bytes = &bytes[pos + 9..];
        let mut digits = Vec::new();
        for &b in bytes {
            if b.is_ascii_digit() { digits.push(b); }
            else { break; }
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

fn fmt_num(n: f64) -> String {
    if n.is_nan() { return "NaN".into(); }
    if n.is_infinite() { return if n > 0.0 { "Infinity".into() } else { "-Infinity".into() }; }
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

fn binop_str(op: BinOp) -> &'static str {
    match op {
        BinOp::Add => "+", BinOp::Sub => "-", BinOp::Mul => "*", BinOp::Div => "/", BinOp::Mod => "%", BinOp::Pow => "**",
        BinOp::BitAnd => "&", BinOp::BitOr => "|", BinOp::BitXor => "^",
        BinOp::Shl => "<<", BinOp::Shr => ">>", BinOp::Ushr => ">>>",
        BinOp::Eq => "==", BinOp::StrictEq => "===", BinOp::Neq => "!=", BinOp::StrictNeq => "!==",
        BinOp::Lt => "<", BinOp::Lte => "<=", BinOp::Gt => ">", BinOp::Gte => ">=",
        BinOp::LAnd => "&&", BinOp::LOr => "||", BinOp::Coalesce => "??",
        BinOp::In => " in ", BinOp::InstanceOf => " instanceof ",
    }
}

fn unaryop_str(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Neg => "-", UnaryOp::Pos => "+", UnaryOp::Not => "!", UnaryOp::BitNot => "~",
        UnaryOp::Typeof => "typeof ", UnaryOp::Void => "void ", UnaryOp::Delete => "delete ",
    }
}

fn format_num(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e16 {
        format!("{}", n as i64)
    } else {
        format!("{}", n)
    }
}
