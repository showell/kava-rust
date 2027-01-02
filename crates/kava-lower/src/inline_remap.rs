use kava_vocab::Id;

use crate::ir::visit_stmts;
use crate::{ArrayRef, Cond, LoopFacts, LowerArg, Op, Stmt, ValueId, Var};

pub(crate) fn contains_return(stmts: &[Stmt]) -> bool {
    let mut found = false;
    visit_stmts(stmts, &mut |s| {
        if matches!(s, Stmt::Return(_)) {
            found = true;
        }
    });
    found
}

pub(crate) struct Remap<'a> {
    pub(crate) val_map: &'a [ValueId],
    pub(crate) local_map: &'a [Var],
    pub(crate) arr_map: &'a [ArrayRef],
}

impl Remap<'_> {
    pub(crate) fn val(&self, v: ValueId) -> ValueId {
        self.val_map[v.index()]
    }

    fn var(&self, var: Var) -> Var {
        match var {
            Var::Global(g) => Var::Global(g),
            Var::Local(l) => self.local_map[l.index()],
        }
    }

    fn arr(&self, a: ArrayRef) -> ArrayRef {
        match a {
            ArrayRef::Global(g) => ArrayRef::Global(g),
            ArrayRef::Param(p) => self.arr_map[p.index()],
        }
    }

    fn arg(&self, a: &LowerArg) -> LowerArg {
        match *a {
            LowerArg::Scalar(v) => LowerArg::Scalar(self.val(v)),
            LowerArg::ArrayHandle(v) => LowerArg::ArrayHandle(self.val(v)),
            LowerArg::Slot { slot, offset } => LowerArg::Slot { slot, offset },
            LowerArg::SlotArrayHandle(v) => LowerArg::SlotArrayHandle(self.val(v)),
        }
    }

    fn cond(&self, c: &Cond) -> Cond {
        match *c {
            Cond::Compare {
                rel,
                ty,
                left,
                right,
            } => Cond::Compare {
                rel,
                ty,
                left: self.val(left),
                right: self.val(right),
            },
            Cond::StringEq { equal, left, right } => Cond::StringEq {
                equal,
                left: self.val(left),
                right: self.val(right),
            },
        }
    }

    fn op(&self, op: &Op) -> Op {
        match op {
            Op::ConstBits(b) => Op::ConstBits(*b),
            Op::ConstString(idx) => Op::ConstString(*idx),
            Op::StringConcat { left, right } => Op::StringConcat {
                left: self.val(*left),
                right: self.val(*right),
            },
            Op::StringLen(s) => Op::StringLen(self.val(*s)),
            Op::ToString { fmt, value } => Op::ToString {
                fmt: *fmt,
                value: self.val(*value),
            },
            Op::LoadVar(v) => Op::LoadVar(self.var(*v)),
            Op::Binary {
                op,
                ty,
                left,
                right,
                overflow,
            } => Op::Binary {
                op: *op,
                ty: *ty,
                left: self.val(*left),
                right: self.val(*right),
                overflow: *overflow,
            },
            Op::F64Binary { op, left, right } => Op::F64Binary {
                op: *op,
                left: self.val(*left),
                right: self.val(*right),
            },
            Op::F64Negate(v) => Op::F64Negate(self.val(*v)),
            Op::Sqrt(v) => Op::Sqrt(self.val(*v)),
            Op::ToF64 { from, value } => Op::ToF64 {
                from: *from,
                value: self.val(*value),
            },
            Op::RoundToI64 { rounding, value } => Op::RoundToI64 {
                rounding: *rounding,
                value: self.val(*value),
            },
            Op::RoundToU8 { value } => Op::RoundToU8 {
                value: self.val(*value),
            },
            Op::ArrayGet {
                array,
                elem_ty,
                index,
                bounds,
            } => Op::ArrayGet {
                array: self.arr(*array),
                elem_ty: *elem_ty,
                index: self.val(*index),
                bounds: *bounds,
            },
            Op::ArrayLen(a) => Op::ArrayLen(self.arr(*a)),
            Op::ArrayHandle(a) => Op::ArrayHandle(self.arr(*a)),
            Op::SlotGetWord { src, offset, ty } => Op::SlotGetWord {
                src: *src,
                offset: *offset,
                ty: *ty,
            },
            Op::SlotArrayGetWord {
                array,
                layout,
                index,
                word_offset,
                ty,
                bounds,
            } => Op::SlotArrayGetWord {
                array: *array,
                layout: *layout,
                index: self.val(*index),
                word_offset: *word_offset,
                ty: *ty,
                bounds: *bounds,
            },
            Op::SlotArrayLen(a) => Op::SlotArrayLen(*a),
            Op::SlotArrayHandle(a) => Op::SlotArrayHandle(*a),
            Op::Call { func, args } => Op::Call {
                func: *func,
                args: args.iter().map(|a| self.arg(a)).collect(),
            },
        }
    }

    pub(crate) fn stmts(&self, stmts: &[Stmt], out: &mut Vec<Stmt>) {
        for s in stmts {
            match s {
                Stmt::Def(v, op) => out.push(Stmt::Def(self.val(*v), self.op(op))),
                Stmt::InitArray {
                    id,
                    elem_ty,
                    elements,
                } => out.push(Stmt::InitArray {
                    id: *id,
                    elem_ty: *elem_ty,
                    elements: elements.iter().map(|&v| self.val(v)).collect(),
                }),
                Stmt::ArraySet {
                    array,
                    elem_ty,
                    index,
                    value,
                    bounds,
                } => out.push(Stmt::ArraySet {
                    array: self.arr(*array),
                    elem_ty: *elem_ty,
                    index: self.val(*index),
                    value: self.val(*value),
                    bounds: *bounds,
                }),
                Stmt::ArrayPush {
                    array,
                    elem_ty,
                    value,
                } => out.push(Stmt::ArrayPush {
                    array: self.arr(*array),
                    elem_ty: *elem_ty,
                    value: self.val(*value),
                }),
                Stmt::ArrayPop {
                    array,
                    elem_ty,
                    bounds,
                } => out.push(Stmt::ArrayPop {
                    array: self.arr(*array),
                    elem_ty: *elem_ty,
                    bounds: *bounds,
                }),
                Stmt::ArrayClear { array, elem_ty } => out.push(Stmt::ArrayClear {
                    array: self.arr(*array),
                    elem_ty: *elem_ty,
                }),
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    let mut ts = Vec::with_capacity(then_stmts.len());
                    self.stmts(then_stmts, &mut ts);
                    let mut es = Vec::with_capacity(else_stmts.len());
                    self.stmts(else_stmts, &mut es);
                    out.push(Stmt::IfElse {
                        cond: self.cond(cond),
                        then_stmts: ts,
                        then_result: self.val(*then_result),
                        else_stmts: es,
                        else_result: self.val(*else_result),
                        dst: self.val(*dst),
                    });
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    let mut ts = Vec::with_capacity(then_stmts.len());
                    self.stmts(then_stmts, &mut ts);
                    let mut es = Vec::with_capacity(else_stmts.len());
                    self.stmts(else_stmts, &mut es);
                    out.push(Stmt::IfStmt {
                        cond: self.cond(cond),
                        then_stmts: ts,
                        else_stmts: es,
                    });
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    facts: _,
                } => {
                    let mut cs = Vec::with_capacity(cond_stmts.len());
                    self.stmts(cond_stmts, &mut cs);
                    let mut bs = Vec::with_capacity(body.len());
                    self.stmts(body, &mut bs);
                    out.push(Stmt::While {
                        cond_stmts: cs,
                        cond: self.cond(cond),
                        body: bs,
                        facts: LoopFacts::empty(),
                    });
                }
                Stmt::Expect {
                    rel,
                    fmt,
                    left,
                    right,
                    line,
                    column,
                } => out.push(Stmt::Expect {
                    rel: *rel,
                    fmt: *fmt,
                    left: self.val(*left),
                    right: self.val(*right),
                    line: *line,
                    column: *column,
                }),
                Stmt::Fail {
                    kind,
                    msg,
                    line,
                    column,
                } => out.push(Stmt::Fail {
                    kind: *kind,
                    msg: self.val(*msg),
                    line: *line,
                    column: *column,
                }),
                Stmt::StoreVar(var, v) => out.push(Stmt::StoreVar(self.var(*var), self.val(*v))),
                Stmt::Return(_) => {}
                Stmt::Break => out.push(Stmt::Break),
                Stmt::Continue => out.push(Stmt::Continue),
                Stmt::CallVoid { func, args } => out.push(Stmt::CallVoid {
                    func: *func,
                    args: args.iter().map(|a| self.arg(a)).collect(),
                }),
                Stmt::CallMulti { dsts, func, args } => out.push(Stmt::CallMulti {
                    dsts: dsts.iter().map(|&v| self.val(v)).collect(),
                    func: *func,
                    args: args.iter().map(|a| self.arg(a)).collect(),
                }),
                Stmt::Print {
                    fmt,
                    value,
                    newline,
                } => out.push(Stmt::Print {
                    fmt: *fmt,
                    value: self.val(*value),
                    newline: *newline,
                }),
                Stmt::Line { x1, y1, x2, y2 } => out.push(Stmt::Line {
                    x1: self.val(*x1),
                    y1: self.val(*y1),
                    x2: self.val(*x2),
                    y2: self.val(*y2),
                }),
                Stmt::WriteBin { kind, value } => out.push(Stmt::WriteBin {
                    kind: *kind,
                    value: self.val(*value),
                }),
                Stmt::WriteFlush => out.push(Stmt::WriteFlush),
                Stmt::SlotCopy {
                    dst,
                    dst_off,
                    src,
                    src_off,
                    len,
                } => out.push(Stmt::SlotCopy {
                    dst: *dst,
                    dst_off: *dst_off,
                    src: *src,
                    src_off: *src_off,
                    len: *len,
                }),
                Stmt::SlotSetWord { dst, offset, value } => out.push(Stmt::SlotSetWord {
                    dst: *dst,
                    offset: *offset,
                    value: self.val(*value),
                }),
                Stmt::SlotZero { dst, offset, len } => out.push(Stmt::SlotZero {
                    dst: *dst,
                    offset: *offset,
                    len: *len,
                }),
                Stmt::InitSlotArray { id, layout } => out.push(Stmt::InitSlotArray {
                    id: *id,
                    layout: *layout,
                }),
                Stmt::SlotArrayGet {
                    array,
                    layout,
                    index,
                    src_off,
                    dst,
                    dst_off,
                    len,
                    bounds,
                } => out.push(Stmt::SlotArrayGet {
                    array: *array,
                    layout: *layout,
                    index: self.val(*index),
                    src_off: *src_off,
                    dst: *dst,
                    dst_off: *dst_off,
                    len: *len,
                    bounds: *bounds,
                }),
                Stmt::SlotArraySet {
                    array,
                    layout,
                    index,
                    src,
                    src_off,
                    bounds,
                } => out.push(Stmt::SlotArraySet {
                    array: *array,
                    layout: *layout,
                    index: self.val(*index),
                    src: *src,
                    src_off: *src_off,
                    bounds: *bounds,
                }),
                Stmt::SlotArrayPush {
                    array,
                    layout,
                    src,
                    src_off,
                } => out.push(Stmt::SlotArrayPush {
                    array: *array,
                    layout: *layout,
                    src: *src,
                    src_off: *src_off,
                }),
                Stmt::SlotArrayPop {
                    array,
                    layout,
                    bounds,
                } => out.push(Stmt::SlotArrayPop {
                    array: *array,
                    layout: *layout,
                    bounds: *bounds,
                }),
                Stmt::SlotArrayClear { array, layout } => out.push(Stmt::SlotArrayClear {
                    array: *array,
                    layout: *layout,
                }),
                Stmt::CallSlot {
                    func,
                    args,
                    ret_dst,
                    ret_dst_off,
                } => out.push(Stmt::CallSlot {
                    func: *func,
                    args: args.iter().map(|a| self.arg(a)).collect(),
                    ret_dst: *ret_dst,
                    ret_dst_off: *ret_dst_off,
                }),
            }
        }
    }

    pub(crate) fn stmts_with_ret(&self, stmts: &[Stmt], ret_vars: &[Var], out: &mut Vec<Stmt>) {
        for (i, s) in stmts.iter().enumerate() {
            match s {
                Stmt::Return(vals) => {
                    for (&rv, &v) in ret_vars.iter().zip(vals.iter()) {
                        out.push(Stmt::StoreVar(rv, self.val(v)));
                    }
                    return;
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    let then_has = contains_return(then_stmts);
                    let else_has = contains_return(else_stmts);
                    match (then_has, else_has) {
                        (false, false) => {
                            self.stmts(std::slice::from_ref(s), out);
                        }
                        (true, true) => {
                            let mut ts = Vec::with_capacity(then_stmts.len());
                            self.stmts_with_ret(then_stmts, ret_vars, &mut ts);
                            let mut es = Vec::with_capacity(else_stmts.len());
                            self.stmts_with_ret(else_stmts, ret_vars, &mut es);
                            out.push(Stmt::IfStmt {
                                cond: self.cond(cond),
                                then_stmts: ts,
                                else_stmts: es,
                            });
                            return;
                        }
                        (true, false) => {
                            let mut ts = Vec::with_capacity(then_stmts.len());
                            self.stmts_with_ret(then_stmts, ret_vars, &mut ts);
                            let mut es = Vec::with_capacity(else_stmts.len() + stmts.len() - i - 1);
                            self.stmts(else_stmts, &mut es);
                            self.stmts_with_ret(&stmts[i + 1..], ret_vars, &mut es);
                            out.push(Stmt::IfStmt {
                                cond: self.cond(cond),
                                then_stmts: ts,
                                else_stmts: es,
                            });
                            return;
                        }
                        (false, true) => {
                            let mut ts = Vec::with_capacity(then_stmts.len() + stmts.len() - i - 1);
                            self.stmts(then_stmts, &mut ts);
                            self.stmts_with_ret(&stmts[i + 1..], ret_vars, &mut ts);
                            let mut es = Vec::with_capacity(else_stmts.len());
                            self.stmts_with_ret(else_stmts, ret_vars, &mut es);
                            out.push(Stmt::IfStmt {
                                cond: self.cond(cond),
                                then_stmts: ts,
                                else_stmts: es,
                            });
                            return;
                        }
                    }
                }
                Stmt::Def(_, _)
                | Stmt::InitArray { .. }
                | Stmt::ArraySet { .. }
                | Stmt::ArrayPush { .. }
                | Stmt::ArrayPop { .. }
                | Stmt::ArrayClear { .. }
                | Stmt::IfElse { .. }
                | Stmt::While { .. }
                | Stmt::Expect { .. }
                | Stmt::Fail { .. }
                | Stmt::StoreVar(_, _)
                | Stmt::Break
                | Stmt::Continue
                | Stmt::CallVoid { .. }
                | Stmt::CallMulti { .. }
                | Stmt::Print { .. }
                | Stmt::Line { .. }
                | Stmt::WriteBin { .. }
                | Stmt::WriteFlush
                | Stmt::SlotCopy { .. }
                | Stmt::SlotSetWord { .. }
                | Stmt::SlotZero { .. }
                | Stmt::InitSlotArray { .. }
                | Stmt::SlotArrayGet { .. }
                | Stmt::SlotArraySet { .. }
                | Stmt::SlotArrayPush { .. }
                | Stmt::SlotArrayPop { .. }
                | Stmt::SlotArrayClear { .. }
                | Stmt::CallSlot { .. } => self.stmts(std::slice::from_ref(s), out),
            }
        }
    }
}
