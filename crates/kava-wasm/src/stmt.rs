use std::collections::BTreeMap;

use kava_lower::{
    ArrayRef, BoundsCheck, LoopGuard, Op, OverflowCheck, SlotArrayParamId, SlotArrayRef,
    SlotGlobalId, SlotLocalId, SlotParamId, Stmt, ValueId, Var,
};
use kava_vocab::{BinOp, Id, PrimaryMap, ScalarType};

use crate::io::{
    emit_draw_line, emit_expect, emit_fail, emit_print_value, emit_write_bin, emit_write_flush,
    ExpectArgs,
};
use crate::leb::{
    call, global_get, global_set, i32_const, i32_store, leb_u32, local_get, local_set, VOID,
};
use crate::loops::{emit_while_stmt, LoopScope, WhileParts};
use crate::op::{
    emit_args, emit_array_addr, emit_cond, emit_def, emit_init_array, emit_slot_word_store,
    push_header_addr, push_slot_addr, push_slot_array_header_addr,
};
use crate::routines::{
    emit_elem_store, FN_ARRAY_CLEAR, FN_ARRAY_POP, FN_ARRAY_PUSH, FN_FLUSH_STDOUT,
    FN_SLOT_ARRAY_ADDR, FN_SLOT_ARRAY_PUSH, FN_USER_BASE, GLOBAL_DEPTH, GLOBAL_SP,
    GLOBAL_USER_BASE,
};

pub(crate) struct DataPool {
    base_addr: u32,
    bytes: Vec<u8>,
    intern: BTreeMap<Vec<u8>, (u32, u32)>,
    intern_aligned_8: BTreeMap<Vec<u8>, u32>,
}

impl DataPool {
    pub(crate) fn new(start: u32) -> Self {
        Self {
            base_addr: start,
            bytes: Vec::new(),
            intern: BTreeMap::new(),
            intern_aligned_8: BTreeMap::new(),
        }
    }

    fn cur_addr(&self) -> u32 {
        u32::try_from(u64::from(self.base_addr) + (self.bytes.len() as u64))
            .expect("data fits u32")
    }

    pub(crate) fn push(&mut self, data: &[u8]) -> (u32, u32) {
        if let Some(&existing) = self.intern.get(data) {
            return existing;
        }
        let addr = self.cur_addr();
        let len = u32::try_from(data.len()).expect("data fits u32");
        self.bytes.extend_from_slice(data);
        self.intern.insert(data.to_vec(), (addr, len));
        (addr, len)
    }

    pub(crate) fn push_aligned_8(&mut self, data: &[u8]) -> u32 {
        if let Some(&existing) = self.intern_aligned_8.get(data) {
            return existing;
        }
        let cur = self.cur_addr();
        let pad = (8 - (cur % 8)) % 8;
        self.bytes.resize(self.bytes.len() + pad as usize, 0);
        let addr = self.cur_addr();
        self.bytes.extend_from_slice(data);
        self.intern_aligned_8.insert(data.to_vec(), addr);
        addr
    }

    pub(crate) fn push_length_prefixed(&mut self, text: &str) -> u32 {
        let mut buf = Vec::with_capacity(8 + text.len());
        buf.extend_from_slice(&(text.len() as u64).to_le_bytes());
        buf.extend_from_slice(text.as_bytes());
        self.push_aligned_8(&buf)
    }

    pub(crate) fn end_addr(&self) -> u32 {
        self.cur_addr()
    }

    pub(crate) fn base_addr(&self) -> u32 {
        self.base_addr
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

pub(crate) struct EmitCtx<'a> {
    pub(crate) val_locals: Vec<u32>,
    pub(crate) val_types: &'a [ScalarType],
    pub(crate) init_ptr_tmp: u32,
    pub(crate) array_param_locals: Vec<u32>,
    pub(crate) local_var_locals: Vec<u32>,
    pub(crate) slot_global_addrs: &'a PrimaryMap<SlotGlobalId, u32>,
    pub(crate) slot_array_headers_base: u32,
    pub(crate) slot_local_offsets: PrimaryMap<SlotLocalId, u32>,
    pub(crate) slot_param_locals: PrimaryMap<SlotParamId, u32>,
    pub(crate) slot_array_param_locals: PrimaryMap<SlotArrayParamId, u32>,
    pub(crate) slot_fp_local: u32,
    pub(crate) sret_local: u32,
    pub(crate) slot_frame_bytes: u32,
    pub(crate) hoist_slots: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    pub(crate) active_hoists: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    pub(crate) index_vars: BTreeMap<ValueId, Var>,
    pub(crate) data: &'a mut DataPool,
    pub(crate) enum_tables: &'a [Vec<String>],
    pub(crate) string_addrs: &'a [u32],
    pub(crate) expect_mids: [(u32, u32); 6],
    pub(crate) newline: (u32, u32),
    pub(crate) line_prefix: (u32, u32),
    pub(crate) space: (u32, u32),
    pub(crate) flush_on_return: bool,
}

impl EmitCtx<'_> {
    pub(crate) fn val_loc(&self, v: ValueId) -> u32 {
        let loc = self.val_locals[v.index()];
        debug_assert_ne!(loc, u32::MAX, "unallocated ValueId {}", v.index());
        loc
    }

    pub(crate) fn val_is_f64(&self, v: ValueId) -> bool {
        self.val_types[v.index()].is_f64()
    }
}

pub(crate) fn is_pure_select_arm(stmts: &[Stmt]) -> bool {
    stmts.iter().all(|s| {
        matches!(
            s,
            Stmt::Def(
                _,
                Op::ConstBits(_)
                    | Op::ConstString(_)
                    | Op::StringLen(_)
                    | Op::LoadVar(_)
                    | Op::ArrayHandle(_)
                    | Op::F64Binary { .. }
                    | Op::F64Negate(_)
                    | Op::Binary {
                        op: BinOp::Add | BinOp::Sub | BinOp::Mul,
                        overflow: OverflowCheck::Proven,
                        ..
                    }
            )
        )
    })
}

pub(crate) fn emit_stmts(code: &mut Vec<u8>, stmts: &[Stmt], ctx: &mut EmitCtx<'_>) {
    emit_stmts_with(
        code,
        stmts,
        LoopScope {
            guard: None,
            allow_versioning: true,
            loop_depth: None,
        },
        ctx,
    );
}

pub(crate) fn emit_stmts_with(
    code: &mut Vec<u8>,
    stmts: &[Stmt],
    scope: LoopScope<'_>,
    ctx: &mut EmitCtx<'_>,
) {
    let guard = scope.guard;
    for stmt in stmts {
        match stmt {
            Stmt::Def(id, op) => emit_def(code, *id, op, guard, ctx),
            Stmt::InitArray {
                id,
                elem_ty,
                elements,
            } => emit_init_array(code, *id, *elem_ty, elements, ctx),
            Stmt::ArraySet {
                array,
                elem_ty,
                index,
                value,
                bounds,
            } => {
                let idx_local = ctx.val_loc(*index);
                let eff =
                    LoopGuard::resolve_bounds(guard, *array, *index, *bounds, &ctx.index_vars);
                emit_array_addr(code, *array, *elem_ty, idx_local, eff, ctx);
                local_get(code, ctx.val_loc(*value));
                emit_elem_store(code, *elem_ty);
            }
            Stmt::ArrayPush {
                array,
                elem_ty,
                value,
            } => {
                push_header_addr(code, *array, ctx);
                i32_const(code, elem_ty.byte_size());
                local_get(code, ctx.val_loc(*value));
                if *elem_ty == ScalarType::F64 {
                    code.push(0xbd); // i64.reinterpret_f64
                }
                call(code, FN_ARRAY_PUSH);
            }
            Stmt::ArrayPop {
                array,
                elem_ty,
                bounds,
            } => {
                push_header_addr(code, *array, ctx);
                i32_const(code, elem_ty.byte_size());
                i32_const(code, u32::from(*bounds == BoundsCheck::Checked));
                call(code, FN_ARRAY_POP);
            }
            Stmt::ArrayClear { array, elem_ty } => {
                push_header_addr(code, *array, ctx);
                i32_const(code, elem_ty.byte_size());
                call(code, FN_ARRAY_CLEAR);
            }
            Stmt::IfElse {
                cond,
                then_stmts,
                then_result,
                else_stmts,
                else_result,
                dst,
            } => {
                let dst_local = ctx.val_loc(*dst);
                if is_pure_select_arm(then_stmts) && is_pure_select_arm(else_stmts) {
                    emit_stmts_with(code, then_stmts, scope, ctx);
                    emit_stmts_with(code, else_stmts, scope, ctx);
                    local_get(code, ctx.val_loc(*then_result));
                    local_get(code, ctx.val_loc(*else_result));
                    emit_cond(code, cond, ctx);
                    code.push(0x1b); // select
                    local_set(code, dst_local);
                } else {
                    let inner = scope.enter_block();
                    emit_cond(code, cond, ctx);
                    code.push(0x04);
                    code.push(VOID);
                    emit_stmts_with(code, then_stmts, inner, ctx);
                    local_get(code, ctx.val_loc(*then_result));
                    local_set(code, dst_local);
                    code.push(0x05);
                    emit_stmts_with(code, else_stmts, inner, ctx);
                    local_get(code, ctx.val_loc(*else_result));
                    local_set(code, dst_local);
                    code.push(0x0b);
                }
            }
            Stmt::IfStmt {
                cond,
                then_stmts,
                else_stmts,
            } => {
                let inner = scope.enter_block();
                emit_cond(code, cond, ctx);
                code.push(0x04);
                code.push(VOID);
                emit_stmts_with(code, then_stmts, inner, ctx);
                code.push(0x05);
                emit_stmts_with(code, else_stmts, inner, ctx);
                code.push(0x0b);
            }
            Stmt::While {
                cond_stmts,
                cond,
                body,
                facts,
            } => emit_while_stmt(
                code,
                WhileParts {
                    cond_stmts,
                    cond,
                    body,
                    facts,
                },
                scope,
                ctx,
            ),
            Stmt::Expect {
                rel,
                fmt,
                left,
                right,
                line,
                column,
            } => emit_expect(
                code,
                ExpectArgs {
                    rel: *rel,
                    fmt: *fmt,
                    left: *left,
                    right: *right,
                    line: *line,
                    column: *column,
                },
                ctx,
            ),
            Stmt::Fail {
                kind,
                msg,
                line,
                column,
            } => emit_fail(code, *kind, *msg, *line, *column, ctx),
            Stmt::StoreVar(Var::Global(g), v) => {
                ctx.index_vars.retain(|_, var| *var != Var::Global(*g));
                local_get(code, ctx.val_loc(*v));
                global_set(
                    code,
                    GLOBAL_USER_BASE + u32::try_from(g.index()).expect("global id fits u32"),
                );
            }
            Stmt::StoreVar(Var::Local(l), v) => {
                ctx.index_vars.retain(|_, var| *var != Var::Local(*l));
                local_get(code, ctx.val_loc(*v));
                local_set(code, ctx.local_var_locals[l.index()]);
            }
            Stmt::Return(vals) => {
                global_get(code, GLOBAL_DEPTH);
                i32_const(code, 1);
                code.push(0x6b);
                global_set(code, GLOBAL_DEPTH);
                if ctx.slot_frame_bytes > 0 {
                    global_get(code, GLOBAL_SP);
                    i32_const(code, ctx.slot_frame_bytes);
                    code.push(0x6a); // i32.add
                    global_set(code, GLOBAL_SP);
                }
                if ctx.flush_on_return {
                    call(code, FN_FLUSH_STDOUT);
                }
                for v in vals {
                    local_get(code, ctx.val_loc(*v));
                }
                code.push(0x0f);
            }
            Stmt::Break => {
                let (br_depth, _) = scope.loop_depth.expect("Break verified inside loop");
                code.push(0x0c); // br
                leb_u32(code, br_depth);
            }
            Stmt::Continue => {
                let (_, cont_depth) = scope.loop_depth.expect("Continue verified inside loop");
                code.push(0x0c); // br
                leb_u32(code, cont_depth);
            }
            Stmt::CallVoid { func, args } => {
                emit_args(code, args, ctx);
                call(
                    code,
                    FN_USER_BASE + u32::try_from(func.index()).expect("func id fits u32"),
                );
            }
            Stmt::CallMulti { dsts, func, args } => {
                emit_args(code, args, ctx);
                call(
                    code,
                    FN_USER_BASE + u32::try_from(func.index()).expect("func id fits u32"),
                );
                for dst in dsts.iter().rev() {
                    local_set(code, ctx.val_loc(*dst));
                }
            }
            Stmt::Print {
                fmt,
                value,
                newline,
            } => {
                emit_print_value(code, *fmt, ctx.val_loc(*value), 1, *newline, ctx);
            }
            Stmt::Line { x1, y1, x2, y2 } => emit_draw_line(code, [*x1, *y1, *x2, *y2], ctx),
            Stmt::WriteBin { kind, value } => emit_write_bin(code, *kind, *value, ctx),
            Stmt::WriteFlush => emit_write_flush(code),
            Stmt::SlotCopy {
                dst,
                dst_off,
                src,
                src_off,
                len,
            } => {
                push_slot_addr(code, *dst, *dst_off, ctx);
                push_slot_addr(code, *src, *src_off, ctx);
                i32_const(code, len * 8);
                code.extend_from_slice(&[0xfc, 0x0a, 0x00, 0x00]); // memory.copy
            }
            Stmt::SlotSetWord { dst, offset, value } => {
                push_slot_addr(code, *dst, *offset, ctx);
                local_get(code, ctx.val_loc(*value));
                emit_slot_word_store(code, ctx.val_is_f64(*value));
            }
            Stmt::SlotZero { dst, offset, len } => {
                push_slot_addr(code, *dst, *offset, ctx);
                i32_const(code, 0);
                i32_const(code, len * 8);
                code.extend_from_slice(&[0xfc, 0x0b, 0x00]); // memory.fill
            }
            Stmt::InitSlotArray { id, layout } => {
                let hdr = SlotArrayRef::Global(*id);
                push_slot_array_header_addr(code, hdr, ctx);
                i32_const(code, layout.elem_byte_size);
                call(code, FN_ARRAY_CLEAR);
                push_slot_array_header_addr(code, hdr, ctx);
                i32_const(code, 0);
                i32_store(code, 0);
                push_slot_array_header_addr(code, hdr, ctx);
                i32_const(code, 0);
                i32_store(code, 8);
            }
            Stmt::SlotArrayGet {
                array,
                layout,
                index,
                src_off,
                dst,
                dst_off,
                len,
                bounds,
            } => {
                push_slot_addr(code, *dst, *dst_off, ctx);
                push_slot_array_header_addr(code, *array, ctx);
                i32_const(code, layout.elem_words);
                local_get(code, ctx.val_loc(*index));
                i32_const(code, u32::from(*bounds == BoundsCheck::Checked));
                call(code, FN_SLOT_ARRAY_ADDR);
                if *src_off > 0 {
                    i32_const(code, src_off * 8);
                    code.push(0x6a); // i32.add
                }
                i32_const(code, len * 8);
                code.extend_from_slice(&[0xfc, 0x0a, 0x00, 0x00]); // memory.copy
            }
            Stmt::SlotArraySet {
                array,
                layout,
                index,
                src,
                src_off,
                bounds,
            } => {
                push_slot_array_header_addr(code, *array, ctx);
                i32_const(code, layout.elem_words);
                local_get(code, ctx.val_loc(*index));
                i32_const(code, u32::from(*bounds == BoundsCheck::Checked));
                call(code, FN_SLOT_ARRAY_ADDR);
                push_slot_addr(code, *src, *src_off, ctx);
                i32_const(code, layout.elem_words * 8);
                code.extend_from_slice(&[0xfc, 0x0a, 0x00, 0x00]); // memory.copy
            }
            Stmt::SlotArrayPush {
                array,
                layout,
                src,
                src_off,
            } => {
                push_slot_array_header_addr(code, *array, ctx);
                i32_const(code, layout.elem_words);
                i32_const(code, layout.elem_byte_size);
                push_slot_addr(code, *src, *src_off, ctx);
                call(code, FN_SLOT_ARRAY_PUSH);
            }
            Stmt::SlotArrayPop {
                array,
                layout,
                bounds,
            } => {
                push_slot_array_header_addr(code, *array, ctx);
                i32_const(code, layout.elem_byte_size);
                i32_const(code, u32::from(*bounds == BoundsCheck::Checked));
                call(code, FN_ARRAY_POP);
            }
            Stmt::SlotArrayClear { array, layout } => {
                push_slot_array_header_addr(code, *array, ctx);
                i32_const(code, layout.elem_byte_size);
                call(code, FN_ARRAY_CLEAR);
            }
            Stmt::CallSlot {
                func,
                args,
                ret_dst,
                ret_dst_off,
            } => {
                emit_args(code, args, ctx);
                push_slot_addr(code, *ret_dst, *ret_dst_off, ctx);
                call(
                    code,
                    FN_USER_BASE + u32::try_from(func.index()).expect("func id fits u32"),
                );
            }
        }
    }
}
