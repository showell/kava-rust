use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap};

use kava_lower::{Cond, LowerArg, Op, Stmt, ValueId};
use kava_vocab::{PrimaryMap, ScalarType};

use crate::stmt::is_pure_select_arm;

const UNDEF: u32 = u32::MAX;

struct LoopFrame {
    start: u32,
    outer_uses: BTreeSet<ValueId>,
}

struct LivenessWalk {
    next_pos: u32,
    def_pos: PrimaryMap<ValueId, u32>,
    last_use: PrimaryMap<ValueId, u32>,
    defs_in_order: Vec<ValueId>,
    loop_stack: Vec<LoopFrame>,
}

impl LivenessWalk {
    fn new(value_count: usize) -> Self {
        let mut def_pos = PrimaryMap::new();
        let mut last_use = PrimaryMap::new();
        for _ in 0..value_count {
            def_pos.push(UNDEF);
            last_use.push(0);
        }
        Self {
            next_pos: 0,
            def_pos,
            last_use,
            defs_in_order: Vec::with_capacity(value_count),
            loop_stack: Vec::new(),
        }
    }

    fn bump(&mut self) -> u32 {
        let p = self.next_pos;
        self.next_pos += 1;
        p
    }

    fn record_def(&mut self, v: ValueId, pos: u32) {
        debug_assert_eq!(*self.def_pos.get(v), UNDEF);
        *self.def_pos.get_mut(v) = pos;
        *self.last_use.get_mut(v) = pos;
        self.defs_in_order.push(v);
    }

    fn record_use(&mut self, v: ValueId, pos: u32) {
        let def_p = *self.def_pos.get(v);
        debug_assert_ne!(def_p, UNDEF);
        let last = self.last_use.get_mut(v);
        if let Some(top) = self.loop_stack.last_mut() {
            if def_p < top.start && *last < top.start {
                top.outer_uses.insert(v);
            }
        }
        if pos > *last {
            *last = pos;
        }
    }

    fn record_cond(&mut self, cond: &Cond, pos: u32) {
        let (l, r) = cond.operands();
        self.record_use(l, pos);
        self.record_use(r, pos);
    }

    fn record_args(&mut self, args: &[LowerArg], pos: u32) {
        for a in args {
            match *a {
                LowerArg::Scalar(v)
                | LowerArg::ArrayHandle(v)
                | LowerArg::SlotArrayHandle(v) => self.record_use(v, pos),
                LowerArg::Slot { .. } => {}
            }
        }
    }

    fn record_op_uses(&mut self, op: &Op, pos: u32) {
        match op {
            Op::ConstBits(_)
            | Op::ConstString(_)
            | Op::LoadVar(_)
            | Op::ArrayLen(_)
            | Op::ArrayHandle(_)
            | Op::SlotGetWord { .. }
            | Op::SlotArrayLen(_)
            | Op::SlotArrayHandle(_) => {}
            Op::StringLen(v)
            | Op::ToString { value: v, .. }
            | Op::F64Negate(v)
            | Op::Sqrt(v)
            | Op::ToF64 { value: v, .. }
            | Op::RoundToI64 { value: v, .. }
            | Op::RoundToU8 { value: v }
            | Op::ArrayGet { index: v, .. }
            | Op::SlotArrayGetWord { index: v, .. } => self.record_use(*v, pos),
            Op::StringConcat { left, right }
            | Op::Binary { left, right, .. }
            | Op::F64Binary { left, right, .. } => {
                self.record_use(*left, pos);
                self.record_use(*right, pos);
            }
            Op::Call { args, .. } => self.record_args(args, pos),
        }
    }

    fn walk_stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            match stmt {
                Stmt::Def(id, op) => {
                    let t = self.bump();
                    self.record_op_uses(op, t);
                    self.record_def(*id, t);
                }
                Stmt::InitArray { elements, .. } => {
                    let t = self.bump();
                    for &e in elements {
                        self.record_use(e, t);
                    }
                }
                Stmt::ArraySet { index, value, .. } => {
                    let t = self.bump();
                    self.record_use(*index, t);
                    self.record_use(*value, t);
                }
                Stmt::ArrayPush { value, .. }
                | Stmt::Fail { msg: value, .. }
                | Stmt::StoreVar(_, value)
                | Stmt::Print { value, .. }
                | Stmt::WriteBin { value, .. }
                | Stmt::SlotSetWord { value, .. } => {
                    let t = self.bump();
                    self.record_use(*value, t);
                }
                Stmt::SlotArrayGet { index, .. } | Stmt::SlotArraySet { index, .. } => {
                    let t = self.bump();
                    self.record_use(*index, t);
                }
                Stmt::ArrayPop { .. }
                | Stmt::ArrayClear { .. }
                | Stmt::Break
                | Stmt::Continue
                | Stmt::WriteFlush
                | Stmt::SlotCopy { .. }
                | Stmt::SlotZero { .. }
                | Stmt::InitSlotArray { .. }
                | Stmt::SlotArrayPush { .. }
                | Stmt::SlotArrayPop { .. }
                | Stmt::SlotArrayClear { .. } => {}
                Stmt::Expect { left, right, .. } => {
                    let t = self.bump();
                    self.record_use(*left, t);
                    self.record_use(*right, t);
                }
                Stmt::Line { x1, y1, x2, y2 } => {
                    let t = self.bump();
                    self.record_use(*x1, t);
                    self.record_use(*y1, t);
                    self.record_use(*x2, t);
                    self.record_use(*y2, t);
                }
                Stmt::Return(vals) => {
                    let t = self.bump();
                    for &v in vals {
                        self.record_use(v, t);
                    }
                }
                Stmt::CallVoid { args, .. } | Stmt::CallSlot { args, .. } => {
                    let t = self.bump();
                    self.record_args(args, t);
                }
                Stmt::CallMulti { dsts, args, .. } => {
                    let t = self.bump();
                    self.record_args(args, t);
                    for &d in dsts {
                        self.record_def(d, t);
                    }
                }
                Stmt::IfStmt {
                    cond,
                    then_stmts,
                    else_stmts,
                } => {
                    let t = self.bump();
                    self.record_cond(cond, t);
                    self.walk_stmts(then_stmts);
                    self.walk_stmts(else_stmts);
                }
                Stmt::IfElse {
                    cond,
                    then_stmts,
                    then_result,
                    else_stmts,
                    else_result,
                    dst,
                } => {
                    if is_pure_select_arm(then_stmts) && is_pure_select_arm(else_stmts) {
                        self.walk_stmts(then_stmts);
                        self.walk_stmts(else_stmts);
                        let t = self.bump();
                        self.record_use(*then_result, t);
                        self.record_use(*else_result, t);
                        self.record_cond(cond, t);
                        self.record_def(*dst, t);
                    } else {
                        let t_cond = self.bump();
                        self.record_cond(cond, t_cond);
                        self.walk_stmts(then_stmts);
                        let t_then = self.bump();
                        self.record_use(*then_result, t_then);
                        self.walk_stmts(else_stmts);
                        let t_else = self.bump();
                        self.record_use(*else_result, t_else);
                        let t_dst = self.bump();
                        self.record_def(*dst, t_dst);
                    }
                }
                Stmt::While {
                    cond_stmts,
                    cond,
                    body,
                    ..
                } => {
                    let loop_start = self.next_pos;
                    self.loop_stack.push(LoopFrame {
                        start: loop_start,
                        outer_uses: BTreeSet::new(),
                    });
                    self.walk_stmts(cond_stmts);
                    let t_cond = self.bump();
                    self.record_cond(cond, t_cond);
                    self.walk_stmts(body);
                    let loop_end = self.next_pos - 1;
                    if let Some(frame) = self.loop_stack.pop() {
                        for v in frame.outer_uses {
                            let last = self.last_use.get_mut(v);
                            if loop_end > *last {
                                *last = loop_end;
                            }
                            if let Some(parent) = self.loop_stack.last_mut() {
                                if *self.def_pos.get(v) < parent.start {
                                    parent.outer_uses.insert(v);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Default)]
struct SlotPool {
    active: BinaryHeap<Reverse<(u32, u32)>>,
    free: BinaryHeap<Reverse<u32>>,
    count: u32,
}

impl SlotPool {
    fn alloc(&mut self, start: u32, end: u32) -> u32 {
        while let Some(&Reverse((active_end, slot))) = self.active.peek() {
            if active_end < start {
                self.active.pop();
                self.free.push(Reverse(slot));
            } else {
                break;
            }
        }
        let slot = match self.free.pop() {
            Some(Reverse(s)) => s,
            None => {
                let s = self.count;
                self.count += 1;
                s
            }
        };
        self.active.push(Reverse((end, slot)));
        slot
    }
}

pub(crate) struct ValueLocalSlots {
    pub(crate) slot_of: Vec<u32>,
    pub(crate) i64_count: u32,
    pub(crate) f64_count: u32,
}

pub(crate) fn allocate_value_slots(
    value_types: &[ScalarType],
    stmts: &[Stmt],
) -> ValueLocalSlots {
    let mut walk = LivenessWalk::new(value_types.len());
    walk.walk_stmts(stmts);

    let mut ty_map: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
    let mut slot_map: PrimaryMap<ValueId, u32> = PrimaryMap::new();
    for &ty in value_types {
        ty_map.push(ty);
        slot_map.push(UNDEF);
    }

    let mut i64_pool = SlotPool::default();
    let mut f64_pool = SlotPool::default();

    for v in walk.defs_in_order {
        let start = *walk.def_pos.get(v);
        let end = *walk.last_use.get(v);
        let slot = if ty_map.get(v).is_f64() {
            f64_pool.alloc(start, end)
        } else {
            i64_pool.alloc(start, end)
        };
        *slot_map.get_mut(v) = slot;
    }

    ValueLocalSlots {
        slot_of: slot_map.into_vec(),
        i64_count: i64_pool.count,
        f64_count: f64_pool.count,
    }
}

#[cfg(test)]
mod tests {
    use super::{allocate_value_slots, UNDEF};
    use kava_lower::{
        Cond, FuncId, LoopFacts, LowerArg, Op, OverflowCheck, Stmt, ToStringFmt, ValueFmt, ValueId,
    };
    use kava_vocab::{BinOp, Id, IntegerType, Relation, ScalarType};

    fn vid(n: usize) -> ValueId {
        ValueId::from_index(n)
    }

    #[test]
    fn compresses_sequential_temps_and_isolates_f64_from_i64() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u8_ty = ScalarType::Int(IntegerType::U8);
        let f64_ty = ScalarType::F64;
        let mut types = Vec::new();
        let mut stmts = Vec::new();
        for i in 0..200 {
            let ty = if i % 3 == 0 {
                f64_ty
            } else if i % 3 == 1 {
                u8_ty
            } else {
                i64_ty
            };
            types.push(ty);
            let v = vid(i);
            stmts.push(Stmt::Def(v, Op::ConstBits(i as u64)));
            stmts.push(Stmt::Print {
                fmt: ValueFmt::Scalar(ty),
                value: v,
                newline: false,
            });
        }
        let alloc = allocate_value_slots(&types, &stmts);
        assert_eq!(alloc.i64_count, 1);
        assert_eq!(alloc.f64_count, 1);
    }

    #[test]
    fn pure_select_if_else_keeps_cond_and_then_result_live_across_else() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        // v0, v1 = cond operands; v2 = then_result; v3, v4 = else temps; v5 = else_result; v6 = dst
        let types = vec![i64_ty; 7];
        let stmts = vec![
            Stmt::Def(vid(0), Op::ConstBits(1)),
            Stmt::Def(vid(1), Op::ConstBits(2)),
            Stmt::IfElse {
                cond: Cond::Compare {
                    rel: Relation::Less,
                    ty: i64_ty,
                    left: vid(0),
                    right: vid(1),
                },
                then_stmts: vec![Stmt::Def(vid(2), Op::ConstBits(10))],
                then_result: vid(2),
                else_stmts: vec![
                    Stmt::Def(vid(3), Op::ConstBits(20)),
                    Stmt::Def(vid(4), Op::ConstBits(30)),
                    Stmt::Def(
                        vid(5),
                        Op::Binary {
                            op: BinOp::Add,
                            ty: IntegerType::I64,
                            left: vid(3),
                            right: vid(4),
                            overflow: OverflowCheck::Proven,
                        },
                    ),
                ],
                else_result: vid(5),
                dst: vid(6),
            },
            Stmt::Print {
                fmt: ValueFmt::Scalar(i64_ty),
                value: vid(6),
                newline: true,
            },
        ];
        let alloc = allocate_value_slots(&types, &stmts);
        for protected in [0, 1, 2] {
            for else_def in [3, 4, 5] {
                assert_ne!(
                    alloc.slot_of[protected], alloc.slot_of[else_def],
                    "select hazard: v{protected} aliased v{else_def}"
                );
            }
        }
    }

    #[test]
    fn nested_while_extends_outer_loop_carried_values() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        // v0 defined outside both loops, used only inside inner loop body;
        // v1 defined inside outer loop after inner loop must NOT alias v0.
        let types = vec![i64_ty; 6];
        let stmts = vec![
            Stmt::Def(vid(0), Op::ConstBits(99)),
            Stmt::While {
                cond_stmts: vec![Stmt::Def(vid(1), Op::ConstBits(1))],
                cond: Cond::Compare {
                    rel: Relation::Equal,
                    ty: i64_ty,
                    left: vid(1),
                    right: vid(1),
                },
                body: vec![
                    Stmt::While {
                        cond_stmts: vec![Stmt::Def(vid(2), Op::ConstBits(1))],
                        cond: Cond::Compare {
                            rel: Relation::Equal,
                            ty: i64_ty,
                            left: vid(2),
                            right: vid(2),
                        },
                        body: vec![Stmt::Print {
                            fmt: ValueFmt::Scalar(i64_ty),
                            value: vid(0),
                            newline: true,
                        }],
                        facts: LoopFacts::default(),
                    },
                    Stmt::Def(vid(3), Op::ConstBits(7)),
                    Stmt::Def(vid(4), Op::ConstBits(8)),
                    Stmt::Def(vid(5), Op::ConstBits(9)),
                    Stmt::Print {
                        fmt: ValueFmt::Scalar(i64_ty),
                        value: vid(3),
                        newline: true,
                    },
                    Stmt::Print {
                        fmt: ValueFmt::Scalar(i64_ty),
                        value: vid(4),
                        newline: true,
                    },
                    Stmt::Print {
                        fmt: ValueFmt::Scalar(i64_ty),
                        value: vid(5),
                        newline: true,
                    },
                ],
                facts: LoopFacts::default(),
            },
        ];
        let alloc = allocate_value_slots(&types, &stmts);
        for inner_def in [1, 2, 3, 4, 5] {
            assert_ne!(
                alloc.slot_of[0], alloc.slot_of[inner_def],
                "outer loop-carried v0 aliased v{inner_def}"
            );
        }
    }

    #[test]
    fn checked_binary_and_enum_to_string_do_not_alias_dst_with_last_use_inputs() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let u8_ty = ScalarType::Int(IntegerType::U8);
        let types = vec![i64_ty, i64_ty, i64_ty, u8_ty, i64_ty];
        let stmts = vec![
            Stmt::Def(vid(0), Op::ConstBits(10)),
            Stmt::Def(vid(1), Op::ConstBits(20)),
            Stmt::Def(
                vid(2),
                Op::Binary {
                    op: BinOp::Add,
                    ty: IntegerType::I64,
                    left: vid(0),
                    right: vid(1),
                    overflow: OverflowCheck::Checked,
                },
            ),
            Stmt::Def(vid(3), Op::ConstBits(1)),
            Stmt::Def(
                vid(4),
                Op::ToString {
                    fmt: ToStringFmt::Enum(0),
                    value: vid(3),
                },
            ),
            Stmt::Print {
                fmt: ValueFmt::Scalar(i64_ty),
                value: vid(2),
                newline: true,
            },
            Stmt::Print {
                fmt: ValueFmt::String,
                value: vid(4),
                newline: true,
            },
        ];
        let alloc = allocate_value_slots(&types, &stmts);
        assert_ne!(alloc.slot_of[2], alloc.slot_of[0]);
        assert_ne!(alloc.slot_of[2], alloc.slot_of[1]);
        assert_ne!(alloc.slot_of[4], alloc.slot_of[3]);
    }

    #[test]
    fn call_multi_unused_dsts_stay_distinct_and_immediately_reusable() {
        let i64_ty = ScalarType::Int(IntegerType::I64);
        let f64_ty = ScalarType::F64;
        // v0 = arg; v1 (unused i64), v2 (live i64), v3 (unused i64), v4 (unused f64); v5 = hole; v6 = next i64
        let types = vec![i64_ty, i64_ty, i64_ty, i64_ty, f64_ty, i64_ty, i64_ty];
        let stmts = vec![
            Stmt::Def(vid(0), Op::ConstBits(5)),
            Stmt::CallMulti {
                dsts: vec![vid(1), vid(2), vid(3), vid(4)],
                func: FuncId::from_index(0),
                args: vec![LowerArg::Scalar(vid(0))],
            },
            Stmt::Def(vid(6), Op::ConstBits(42)),
            Stmt::Print {
                fmt: ValueFmt::Scalar(i64_ty),
                value: vid(2),
                newline: true,
            },
            Stmt::Print {
                fmt: ValueFmt::Scalar(i64_ty),
                value: vid(6),
                newline: true,
            },
        ];
        let alloc = allocate_value_slots(&types, &stmts);
        // v0, v1, v2, v3 all overlap at the CallMulti statement -> 4 distinct i64 slots.
        let mut call_i64 = vec![
            alloc.slot_of[0],
            alloc.slot_of[1],
            alloc.slot_of[2],
            alloc.slot_of[3],
        ];
        call_i64.sort();
        call_i64.dedup();
        assert_eq!(call_i64.len(), 4);
        assert_eq!(alloc.slot_of[5], UNDEF);
        // v6 reuses one of the dead slots (v0, v1, or v3) without growing i64_count past 4.
        assert_eq!(alloc.i64_count, 4);
        assert_ne!(alloc.slot_of[6], alloc.slot_of[2]);
    }
}
