use super::prims::{Prim, PrimMap};
use crate::ir::op::{BinOp, OpKind, SlotRef, UnaryOp, Value};
use oxc_ast::ast::*;
use std::collections::HashMap;

pub struct Classifier<'a> {
    prims: &'a PrimMap,
    u8: Option<&'a str>,
    u16: Option<&'a str>,
    u24: Option<&'a str>,
    slot_get: Option<&'a str>,
    slot_set: Option<&'a str>,
    slot_get_raw: Option<&'a str>,
    slot_set_raw: Option<&'a str>,
    slot_inc: Option<&'a str>,
    box_heap: Option<&'a str>,
    unwind: Option<&'a str>,
    runner: Option<&'a str>,
}

impl<'a> Classifier<'a> {
    pub fn new(prims: &'a PrimMap) -> Self {
        Self {
            prims,
            u8: prims.name_of(Prim::ReadU8),
            u16: prims.name_of(Prim::ReadU16),
            u24: prims.name_of(Prim::ReadU24),
            slot_get: prims.name_of(Prim::SlotGet),
            slot_set: prims.name_of(Prim::SlotSet),
            slot_get_raw: prims.name_of(Prim::SlotGetRaw),
            slot_set_raw: prims.name_of(Prim::SlotSetRaw),
            slot_inc: prims.name_of(Prim::SlotInc),
            box_heap: prims.name_of(Prim::BoxHeap),
            unwind: prims.name_of(Prim::Unwind),
            runner: prims.name_of(Prim::Runner),
        }
    }

    pub fn classify(&self, f: &Function<'a>) -> Vec<OpKind> {
        let Some(body) = &f.body else { return vec![OpKind::Unknown] };
        let mut ctx = Ctx::default();
        self.bind_operand_reads(&mut ctx, body);
        let mut ops: Vec<OpKind> = Vec::new();
        let mut decode_cursor: u8 = 0;
        for stmt in &body.statements {
            let mut found: Vec<OpKind> = Vec::new();
            if let Statement::ExpressionStatement(es) = stmt {
                if let Expression::SequenceExpression(seq) = strip(&es.expression) {
                    for e in &seq.expressions {
                        if let Some(op) = self.analyze_expr(&ctx, e) {
                            found.push(op);
                        }
                    }
                }
            }
            if found.is_empty() {
                if let Some(op) = self.analyze_stmt(&ctx, stmt) {
                    found.push(op);
                }
            }
            for mut op in found {
                if let OpKind::LoadDecodedKey { decode_idx, .. } = &mut op {
                    *decode_idx = decode_cursor;
                    decode_cursor += 1;
                }
                ops.push(op);
            }
        }
        if ops.is_empty() { ops.push(OpKind::Noop); }
        ops
    }

    pub fn collect_operand_spans(&self, f: &Function<'a>) -> HashMap<u32, u8> {
        let Some(body) = &f.body else { return HashMap::new() };
        let mut ctx = Ctx::default();
        self.bind_operand_reads(&mut ctx, body);
        ctx.operand_spans
    }

    fn bind_operand_reads(&self, ctx: &mut Ctx, body: &FunctionBody<'a>) {
        self.walk_for_operand_binds(&body.statements, ctx);
    }

    fn walk_for_operand_binds(&self, stmts: &[Statement<'a>], ctx: &mut Ctx) {
        for stmt in stmts {
            self.walk_stmt_binds(stmt, ctx);
        }
    }

    fn walk_stmt_binds(&self, stmt: &Statement<'a>, ctx: &mut Ctx) {
        match stmt {
            Statement::VariableDeclaration(vd) => {
                for d in &vd.declarations {
                    let Some(init) = &d.init else { continue };
                    let idx_before = ctx.next_idx;
                    self.walk_expr_binds(init, ctx);
                    if self.is_operand_read(init) {
                        if let BindingPatternKind::BindingIdentifier(id) = &d.id.kind {
                            ctx.operand_bindings.insert(id.name.to_string(), idx_before);
                        }
                    }
                }
            }
            Statement::ExpressionStatement(es) => self.walk_expr_binds(&es.expression, ctx),
            Statement::ForStatement(f) => {
                if let Some(init) = &f.init {
                    if let ForStatementInit::VariableDeclaration(vd) = init {
                        for d in &vd.declarations {
                            let Some(init) = &d.init else { continue };
                            let idx_before = ctx.next_idx;
                            self.walk_expr_binds(init, ctx);
                            if self.is_operand_read(init) {
                                if let BindingPatternKind::BindingIdentifier(id) = &d.id.kind {
                                    ctx.operand_bindings.insert(id.name.to_string(), idx_before);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn walk_expr_binds(&self, e: &Expression<'a>, ctx: &mut Ctx) {
        let e = strip(e);
        if self.is_operand_read(e) {
            if let Expression::CallExpression(c) = e {
                ctx.operand_spans.insert(c.span.start, ctx.next_idx);
            }
            ctx.next_idx += 1;
            return;
        }
        let e = strip(e);
        match e {
            Expression::CallExpression(c) => {
                self.walk_expr_binds(&c.callee, ctx);
                for a in &c.arguments {
                    if let Some(e) = a.as_expression() { self.walk_expr_binds(e, ctx); }
                }
            }
            Expression::BinaryExpression(b) => {
                self.walk_expr_binds(&b.left, ctx);
                self.walk_expr_binds(&b.right, ctx);
            }
            Expression::LogicalExpression(l) => {
                self.walk_expr_binds(&l.left, ctx);
                self.walk_expr_binds(&l.right, ctx);
            }
            Expression::ConditionalExpression(c) => {
                self.walk_expr_binds(&c.test, ctx);
                self.walk_expr_binds(&c.consequent, ctx);
                self.walk_expr_binds(&c.alternate, ctx);
            }
            Expression::AssignmentExpression(a) => self.walk_expr_binds(&a.right, ctx),
            Expression::UnaryExpression(u) => self.walk_expr_binds(&u.argument, ctx),
            Expression::StaticMemberExpression(m) => self.walk_expr_binds(&m.object, ctx),
            Expression::ComputedMemberExpression(m) => {
                self.walk_expr_binds(&m.object, ctx);
                self.walk_expr_binds(&m.expression, ctx);
            }
            Expression::SequenceExpression(s) => {
                for e in &s.expressions { self.walk_expr_binds(e, ctx); }
            }
            Expression::NewExpression(c) => {
                self.walk_expr_binds(&c.callee, ctx);
                for a in &c.arguments {
                    if let Some(e) = a.as_expression() { self.walk_expr_binds(e, ctx); }
                }
            }
            _ => {}
        }
    }

    fn is_operand_read(&self, e: &Expression<'a>) -> bool {
        let e = strip(e);
        let Expression::CallExpression(c) = e else { return false };
        let Expression::Identifier(id) = &c.callee else { return false };
        let n = id.name.as_str();
        Some(n) == self.u8 || Some(n) == self.u16 || Some(n) == self.u24
    }

    fn analyze_stmt(&self, ctx: &Ctx, s: &Statement<'a>) -> Option<OpKind> {
        match s {
            Statement::VariableDeclaration(vd) => {
                for d in &vd.declarations {
                    if let Some(init) = &d.init {
                        if !self.is_operand_read(init) {
                            return self.analyze_expr(ctx, init);
                        }
                    }
                }
                None
            }
            Statement::ExpressionStatement(es) => self.analyze_expr(ctx, &es.expression),
            Statement::IfStatement(i) => {
                if let Some(op) = self.try_condjump(ctx, i) {
                    return Some(op);
                }
                Some(OpKind::Unknown)
            }
            Statement::ThrowStatement(t) => {
                if let Some(slot) = self.expr_as_slot(ctx, &t.argument) {
                    return Some(OpKind::Throw { val: slot });
                }
                Some(OpKind::Unknown)
            }
            Statement::ReturnStatement(_) => Some(OpKind::Return),
            _ => Some(OpKind::Unknown),
        }
    }

    fn try_condjump(&self, ctx: &Ctx, i: &IfStatement<'a>) -> Option<OpKind> {
        let cond = self.expr_as_slot(ctx, &i.test)?;
        let cons_tgt = self.pc_assign_target(ctx, &i.consequent)?;
        if let Some(alt) = &i.alternate {
            let _alt = self.pc_assign_target(ctx, alt)?;
        }
        Some(OpKind::CondJump { cond, target_operand: cons_tgt, invert: false })
    }

    fn pc_assign_target(&self, ctx: &Ctx, s: &Statement<'a>) -> Option<u8> {
        let stmt = match s {
            Statement::BlockStatement(b) => b.body.first()?,
            _ => s,
        };
        let Statement::ExpressionStatement(es) = stmt else { return None };
        let Expression::AssignmentExpression(a) = strip(&es.expression) else { return None };
        let AssignmentTarget::StaticMemberExpression(m) = &a.left else { return None };
        if m.property.name.as_str() != "M" { return None; }
        let e = strip(&a.right);
        if let Expression::Identifier(id) = e {
            return ctx.operand_bindings.get(id.name.as_str()).copied();
        }
        None
    }

    fn analyze_expr(&self, ctx: &Ctx, e: &Expression<'a>) -> Option<OpKind> {
        let e = strip(e);

        if let Expression::ConditionalExpression(c) = e {
            let cond = self.expr_as_slot(ctx, &c.test)?;
            let cons_tgt = self.pc_assign_expr(ctx, &c.consequent)?;
            let _alt_tgt = self.pc_assign_expr(ctx, &c.alternate)?;
            return Some(OpKind::CondJump { cond, target_operand: cons_tgt, invert: false });
        }

        if let Some(op) = self.analyze_call(ctx, e) {
            return Some(op);
        }
        if let Expression::AssignmentExpression(a) = e {
            return Some(self.analyze_assignment(ctx, a));
        }
        Some(OpKind::Unknown)
    }

    fn pc_assign_expr(&self, ctx: &Ctx, e: &Expression<'a>) -> Option<u8> {
        let e = strip(e);
        let Expression::AssignmentExpression(a) = e else { return None };
        let AssignmentTarget::StaticMemberExpression(m) = &a.left else { return None };
        if m.property.name.as_str() != "M" { return None; }
        let e = strip(&a.right);
        if let Expression::Identifier(id) = e {
            return ctx.operand_bindings.get(id.name.as_str()).copied();
        }
        None
    }

    fn analyze_call(&self, ctx: &Ctx, e: &Expression<'a>) -> Option<OpKind> {
        let Expression::CallExpression(c) = e else { return None };
        let Expression::Identifier(id) = &c.callee else {
            if let Expression::StaticMemberExpression(m) = &c.callee {
                return self.analyze_method_call(ctx, m, &c.arguments);
            }
            return None;
        };
        let name = id.name.as_str();

        if Some(name) == self.slot_set || Some(name) == self.slot_set_raw {
            if c.arguments.len() == 3 {
                let dest = self.arg_as_slot(ctx, &c.arguments[1])?;
                let val = &c.arguments[2].as_expression()?;
                return Some(self.build_store(ctx, dest, val));
            }
        }

        if Some(name) == self.slot_inc {
            if c.arguments.len() == 2 {
                let dest = self.arg_as_slot(ctx, &c.arguments[1])?;
                return Some(OpKind::UnaryOp { dest, op: UnaryOp::Pos, arg: dest });
            }
        }

        if Some(name) == self.box_heap {
            return None;
        }

        None
    }

    fn analyze_method_call(
        &self,
        ctx: &Ctx,
        m: &StaticMemberExpression<'a>,
        args: &oxc_allocator::Vec<'a, Argument<'a>>,
    ) -> Option<OpKind> {
        if m.property.name.as_str() == "push" {
            if args.len() == 1 {
                if let Expression::CallExpression(c) = &m.object {
                    if let Expression::Identifier(id) = &c.callee {
                        if Some(id.name.as_str()) == self.slot_get && c.arguments.len() == 2 {
                            let arr = self.arg_as_slot(ctx, &c.arguments[1])?;
                            let val = self.arg_as_slot(ctx, &args[0])?;
                            return Some(OpKind::ArrayPush { arr, val });
                        }
                    }
                }
            }
        }
        None
    }

    fn analyze_assignment(&self, ctx: &Ctx, a: &AssignmentExpression<'a>) -> OpKind {
        if !matches!(a.operator, AssignmentOperator::Assign) {
            return OpKind::Unknown;
        }
        if let AssignmentTarget::StaticMemberExpression(m) = &a.left {
            let name = m.property.name.as_str();
            if name == "M" {
                if let Some(src) = self.expr_as_slot(ctx, &a.right) {
                    return OpKind::Jump { target_operand: slot_to_operand(src) };
                }
            }
        }
        OpKind::Unknown
    }

    fn build_store(&self, ctx: &Ctx, dest: SlotRef, val: &Expression<'a>) -> OpKind {
        let val = strip(val);

        if self.is_operand_read(val) {
            if let Expression::CallExpression(c) = val {
                if let Some(&idx) = ctx.operand_spans.get(&c.span.start) {
                    return OpKind::LoadOperand { dest, operand_idx: idx };
                }
            }
        }

        if let Expression::UnaryExpression(u) = val {
            if matches!(u.operator, UnaryOperator::Delete) {
                if let Expression::ComputedMemberExpression(m) = &u.argument {
                    if let (Some(obj), Some(key)) = (
                        self.expr_as_slot(ctx, &m.object),
                        self.expr_as_slot(ctx, &m.expression),
                    ) {
                        return OpKind::DeleteProp { dest, obj, key };
                    }
                }
            }
        }

        if let Expression::CallExpression(c) = val {
            if let Expression::Identifier(id) = &c.callee {
                let n = id.name.as_str();
                if Some(n) == self.slot_get && c.arguments.len() == 2 {
                    if let Some(src) = self.arg_as_slot(ctx, &c.arguments[1]) {
                        return OpKind::Move { dest, src };
                    }
                }
                if Some(n) == self.box_heap && c.arguments.len() == 1 {
                    if let Some(v) = self.arg_as_value(ctx, &c.arguments[0]) {
                        return OpKind::LoadConst { dest, val: v };
                    }
                }
                if Some(n) == self.slot_inc && c.arguments.len() == 2 {
                    if let Some(src) = self.arg_as_slot(ctx, &c.arguments[1]) {
                        return OpKind::UnaryOp { dest, op: UnaryOp::Pos, arg: src };
                    }
                }
            }
        }

        if let Expression::BinaryExpression(b) = val {
            if let (Some(l), Some(r), Some(op)) = (
                self.expr_as_slot(ctx, &b.left),
                self.expr_as_slot(ctx, &b.right),
                binop_from(b.operator),
            ) {
                return OpKind::BinOp { dest, op, lhs: l, rhs: r };
            }
        }

        if let Expression::UnaryExpression(u) = val {
            if let (Some(arg), Some(op)) = (self.expr_as_slot(ctx, &u.argument), unaryop_from(u.operator)) {
                return OpKind::UnaryOp { dest, op, arg };
            }
        }

        if let Expression::LogicalExpression(l) = val {
            if let (Some(lh), Some(rh)) = (self.expr_as_slot(ctx, &l.left), self.expr_as_slot(ctx, &l.right)) {
                let op = match l.operator {
                    LogicalOperator::And => BinOp::LAnd,
                    LogicalOperator::Or => BinOp::LOr,
                    LogicalOperator::Coalesce => BinOp::Coalesce,
                };
                return OpKind::BinOp { dest, op, lhs: lh, rhs: rh };
            }
        }

        if let Expression::FunctionExpression(f) = val {
            if let Some(cc) = self.analyze_closure(ctx, f) {
                return OpKind::CreateClosure {
                    dest,
                    entry_operand: cc.0,
                    heap_boundary_operand: cc.1,
                };
            }
        }

        if let Expression::ComputedMemberExpression(m) = val {
            if let Expression::Identifier(oid) = &m.object {
                if oid.name.as_str() == "w" {
                    return OpKind::LoadDecodedKey { dest, decode_idx: 0 };
                }
                if oid.name.as_str() == "b" {
                    if let Some(key) = self.expr_as_slot(ctx, &m.expression) {
                        return OpKind::LoadConstB { dest, idx: key };
                    }
                }
            }
            if let (Some(obj), Some(key)) = (
                self.expr_as_slot(ctx, &m.object),
                self.expr_as_slot(ctx, &m.expression),
            ) {
                return OpKind::PropGet { dest, obj, key };
            }
        }

        if let Expression::ObjectExpression(o) = val {
            if o.properties.is_empty() {
                return OpKind::NewObject { dest };
            }
        }
        if let Expression::ArrayExpression(arr) = val {
            let mut els = Vec::new();
            let mut all_ok = true;
            for el in &arr.elements {
                match el.as_expression() {
                    Some(e) => {
                        if let Some(s) = self.expr_as_slot(ctx, e) {
                            els.push(s);
                        } else { all_ok = false; break; }
                    }
                    None => { all_ok = false; break; }
                }
            }
            if all_ok {
                return OpKind::NewArray { dest, elements: els };
            }
        }

        if let Some(v) = self.expr_as_value(ctx, val) {
            return OpKind::LoadConst { dest, val: v };
        }

        if let Expression::NewExpression(ne) = val {
            if let Some(ctor) = self.expr_as_slot(ctx, &ne.callee) {
                let mut args = Vec::new();
                let mut ok = true;
                for a in &ne.arguments {
                    let Some(e) = a.as_expression() else { ok = false; break };
                    let Some(s) = self.expr_as_slot(ctx, e) else { ok = false; break };
                    args.push(s);
                }
                if ok {
                    return OpKind::New { dest, ctor, args };
                }
            }
        }

        if let Expression::CallExpression(c) = val {
            if let Expression::StaticMemberExpression(m) = &c.callee {
                if m.property.name.as_str() == "call" {
                    if let Some(func) = self.expr_as_slot(ctx, &m.object) {
                        if let Some(this_arg) = c.arguments.first() {
                            if let Some(this_slot) = self.arg_as_slot(ctx, this_arg) {
                                let mut args = Vec::new();
                                let mut ok = true;
                                for a in c.arguments.iter().skip(1) {
                                    let Some(e) = a.as_expression() else { ok = false; break };
                                    let Some(s) = self.expr_as_slot(ctx, e) else { ok = false; break };
                                    args.push(s);
                                }
                                if ok {
                                    return OpKind::Call { dest, func, this: this_slot, args };
                                }
                            }
                        }
                    }
                }
                if let Some(obj) = self.expr_as_slot(ctx, &m.object) {
                    let method = m.property.name.to_string();
                    let mut args = Vec::new();
                    let mut ok = true;
                    for a in &c.arguments {
                        let Some(e) = a.as_expression() else { ok = false; break };
                        let Some(s) = self.expr_as_slot(ctx, e) else { ok = false; break };
                        args.push(s);
                    }
                    if ok {
                        return OpKind::CallMethod { dest, obj, method, args };
                    }
                }
            }
        }

        OpKind::Unknown
    }

    fn analyze_closure(&self, ctx: &Ctx, f: &Function<'a>) -> Option<(u8, u8)> {
        let body = f.body.as_ref()?;
        if body.statements.len() != 1 { return None; }
        let Statement::ReturnStatement(r) = &body.statements[0] else { return None; };
        let e = r.argument.as_ref()?;
        let Expression::CallExpression(c) = strip(e) else { return None; };
        let Expression::Identifier(id) = &c.callee else { return None; };
        if Some(id.name.as_str()) != self.runner { return None; }
        if c.arguments.len() != 6 { return None; }
        let entry = self.arg_as_operand_idx(ctx, &c.arguments[0])?;
        let heap = self.arg_as_operand_idx(ctx, &c.arguments[5])?;
        Some((entry, heap))
    }

    fn arg_as_operand_idx(&self, ctx: &Ctx, a: &Argument<'a>) -> Option<u8> {
        let e = a.as_expression()?;
        let Expression::Identifier(id) = strip(e) else { return None; };
        ctx.operand_bindings.get(id.name.as_str()).copied()
    }

    fn arg_as_slot(&self, ctx: &Ctx, a: &Argument<'a>) -> Option<SlotRef> {
        let e = a.as_expression()?;
        self.expr_as_slot(ctx, e)
    }

    fn expr_as_slot(&self, ctx: &Ctx, e: &Expression<'a>) -> Option<SlotRef> {
        let e = strip(e);
        match e {
            Expression::Identifier(id) => {
                ctx.operand_bindings.get(id.name.as_str()).copied().map(SlotRef::Operand)
            }
            Expression::CallExpression(c) => {
                let Expression::Identifier(id) = &c.callee else { return None; };
                let name = id.name.as_str();
                if Some(name) == self.u8 || Some(name) == self.u16 || Some(name) == self.u24 {
                    if let Some(&idx) = ctx.operand_spans.get(&c.span.start) {
                        return Some(SlotRef::Operand(idx));
                    }
                    return None;
                }
                if Some(name) == self.slot_get || Some(name) == self.slot_get_raw {
                    if c.arguments.len() == 2 {
                        let arg = &c.arguments[1];
                        let e = arg.as_expression()?;
                        return self.expr_as_slot(ctx, e);
                    }
                }
                None
            }
            Expression::NumericLiteral(n) => Some(SlotRef::Fixed(n.value as u16)),
            _ => None,
        }
    }

    fn arg_as_value(&self, ctx: &Ctx, a: &Argument<'a>) -> Option<Value> {
        let e = a.as_expression()?;
        self.expr_as_value(ctx, e)
    }

    fn expr_as_value(&self, ctx: &Ctx, e: &Expression<'a>) -> Option<Value> {
        let e = strip(e);
        match e {
            Expression::NumericLiteral(n) => Some(Value::Num(n.value)),
            Expression::StringLiteral(s) => Some(Value::Str(s.value.to_string())),
            Expression::BooleanLiteral(b) => Some(Value::Bool(b.value)),
            Expression::NullLiteral(_) => Some(Value::Null),
            Expression::UnaryExpression(u) => match u.operator {
                oxc_syntax::operator::UnaryOperator::Void => Some(Value::Undef),
                oxc_syntax::operator::UnaryOperator::LogicalNot => {
                    match strip(&u.argument) {
                        Expression::NumericLiteral(n) => Some(Value::Bool(n.value == 0.0)),
                        _ => None,
                    }
                }
                _ => None,
            },
            Expression::Identifier(id) => {
                let n = id.name.as_str();
                if n == "undefined" { return Some(Value::Undef); }
                if let Some(&idx) = ctx.operand_bindings.get(n) {
                    return Some(Value::OperandIdx(idx));
                }
                Some(Value::Global(n.to_string()))
            }
            _ => None,
        }
    }
}

trait CalleeName {
    fn callee_name(&self) -> Option<&str>;
}

impl<'a> CalleeName for CallExpression<'a> {
    fn callee_name(&self) -> Option<&str> {
        if let Expression::Identifier(id) = &self.callee {
            return Some(id.name.as_str());
        }
        None
    }
}

fn slot_to_operand(s: SlotRef) -> u8 {
    match s {
        SlotRef::Operand(i) => i,
        _ => 0,
    }
}

fn binop_from(op: BinaryOperator) -> Option<BinOp> {
    Some(match op {
        BinaryOperator::Addition => BinOp::Add,
        BinaryOperator::Subtraction => BinOp::Sub,
        BinaryOperator::Multiplication => BinOp::Mul,
        BinaryOperator::Division => BinOp::Div,
        BinaryOperator::Remainder => BinOp::Mod,
        BinaryOperator::Exponential => BinOp::Pow,
        BinaryOperator::BitwiseAnd => BinOp::BitAnd,
        BinaryOperator::BitwiseOR => BinOp::BitOr,
        BinaryOperator::BitwiseXOR => BinOp::BitXor,
        BinaryOperator::ShiftLeft => BinOp::Shl,
        BinaryOperator::ShiftRight => BinOp::Shr,
        BinaryOperator::ShiftRightZeroFill => BinOp::Ushr,
        BinaryOperator::Equality => BinOp::Eq,
        BinaryOperator::StrictEquality => BinOp::StrictEq,
        BinaryOperator::Inequality => BinOp::Neq,
        BinaryOperator::StrictInequality => BinOp::StrictNeq,
        BinaryOperator::LessThan => BinOp::Lt,
        BinaryOperator::LessEqualThan => BinOp::Lte,
        BinaryOperator::GreaterThan => BinOp::Gt,
        BinaryOperator::GreaterEqualThan => BinOp::Gte,
        BinaryOperator::In => BinOp::In,
        BinaryOperator::Instanceof => BinOp::InstanceOf,
        _ => return None,
    })
}

fn unaryop_from(op: UnaryOperator) -> Option<UnaryOp> {
    Some(match op {
        UnaryOperator::UnaryNegation => UnaryOp::Neg,
        UnaryOperator::UnaryPlus => UnaryOp::Pos,
        UnaryOperator::LogicalNot => UnaryOp::Not,
        UnaryOperator::BitwiseNot => UnaryOp::BitNot,
        UnaryOperator::Typeof => UnaryOp::Typeof,
        UnaryOperator::Void => UnaryOp::Void,
        UnaryOperator::Delete => UnaryOp::Delete,
    })
}

fn strip<'a, 'b>(e: &'b Expression<'a>) -> &'b Expression<'a> {
    match e {
        Expression::ParenthesizedExpression(p) => strip(&p.expression),
        _ => e,
    }
}

#[derive(Default)]
struct Ctx {
    operand_bindings: HashMap<String, u8>,
    operand_spans: HashMap<u32, u8>,
    next_idx: u8,
}
