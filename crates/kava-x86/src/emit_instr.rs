use kava_lower::{FuncId, ToStringFmt, ValueFmt};
use kava_vocab::{
    expect_prefix, BinOp, Id, IntegerType, Relation, ScalarType, Trap, FAILURE_STATUS, LINE_PREFIX,
};

use crate::arith::{
    emit_binary, emit_branch_if_false, emit_load_rax, emit_load_rcx, emit_select, emit_store_rax,
    try_emit_direct_add_sub, try_emit_direct_select, BinarySpec, CmpSpec, SelectSpec,
};
use crate::arrays::{self, ArrFrame, ElemAddr};
use crate::elf::global_vaddr;
use crate::emit::{emit_print_rax, emit_write_literal, BlockState, EmitCtx};
use crate::emit_slots::{SlotArrayGetArgs, SlotFuncMeta};
use crate::encode::{Cc, CodeBuf};
use crate::f64;
use crate::ir::{CallArg, Instr, Rhs};
use crate::regs::{FrameLayout, FrameSlot, Gpr, RegAlloc};

pub(crate) struct BlockEmitter<'a, 'b> {
    pub(crate) buf: &'a mut CodeBuf,
    pub(crate) layout: FrameLayout,
    pub(crate) slot_meta: SlotFuncMeta<'a>,
    pub(crate) alloc: &'a RegAlloc,
    pub(crate) ctx: &'a mut EmitCtx<'b>,
    pub(crate) arr_frame: ArrFrame,
    pub(crate) st: BlockState,
}

impl BlockEmitter<'_, '_> {
    fn emit_to_string(&mut self, dst: FrameSlot, fmt: ToStringFmt, src: FrameSlot) {
        if self.st.rax_if_holds(src).is_none() {
            emit_load_rax(self.buf, src, self.alloc);
        }
        match fmt {
            ToStringFmt::Scalar(ScalarType::F64) => {
                self.buf.call(self.ctx.f64_to_str);
            }
            ToStringFmt::Scalar(ScalarType::Int(it)) => {
                self.buf.emit_bytes(&[0x41, 0xb9]); // mov r9d, signed
                self.buf.emit_u32(u32::from(it.is_signed()));
                self.buf.call(self.ctx.int_to_str);
            }
            ToStringFmt::Enum(idx) => {
                let done = self.buf.new_label();
                for (tag, name) in self.ctx.enum_tables[idx as usize].iter().enumerate() {
                    let next = self.buf.new_label();
                    self.buf.emit_bytes(&[0x48, 0x3d]); // cmp rax, imm32
                    self.buf.emit_u32(u32::try_from(tag).expect("tag fits u32"));
                    self.buf.jcc(Cc::Ne, next);
                    let label = self.ctx.data_blobs.intern_string(self.buf, name);
                    self.buf.emit_rel32(&[0x48, 0x8d, 0x05], label); // lea rax, [rip + label]
                    self.buf.jmp(done);
                    self.buf.bind_label(next);
                }
                self.buf.bind_label(done);
            }
        }
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.set_rax(dst);
        self.st.clobber_flags();
    }

    fn emit_copy(&mut self, dst: FrameSlot, src: FrameSlot) {
        if src == dst {
            return;
        }
        if self.alloc.xmm_of(src).is_some() || self.alloc.xmm_of(dst).is_some() {
            if let Some(d) = self.alloc.xmm_of(dst) {
                f64::emit_load_xmm(self.buf, d, src, self.alloc);
            } else if let Some(s) = self.alloc.xmm_of(src) {
                f64::emit_store_xmm(self.buf, s, dst, self.alloc);
            }
            self.st.kill_slot(dst);
            return;
        }
        if let (Some(d), Some(s)) = (self.alloc.home_of(dst), self.alloc.home_of(src)) {
            self.buf.mov_rr(d.gpr(), s.gpr());
            self.st.kill_slot(dst);
            return;
        }
        if self.st.rax_if_holds(src).is_none() {
            emit_load_rax(self.buf, src, self.alloc);
            self.st.set_rax(src);
        }
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.also_holds_rax(dst);
        self.st.kill_flags_for(dst);
    }

    fn emit_binary_instr(&mut self, dst: Option<FrameSlot>, spec: BinarySpec) {
        if let Some(d) = dst {
            if try_emit_direct_add_sub(self.buf, spec, d, self.alloc, self.ctx.trap_labels) {
                self.st.kill_slot(d);
                // `sub dst, imm` sets EFLAGS identically to `cmp lhs, imm`
                // when `lhs != dst` and `rhs` is a non-negative Imm32 or live slot.
                if spec.op == BinOp::Sub
                    && spec.ty == IntegerType::U32
                    && spec.lhs != d
                    && spec.rhs != Rhs::Slot(d)
                    && !matches!(spec.rhs, Rhs::Imm32(v) if v < 0)
                {
                    self.st.set_flags(spec.ty, spec.lhs, spec.rhs);
                } else {
                    self.st.clobber_flags();
                }
                return;
            }
        }
        emit_binary(
            self.buf,
            spec,
            self.alloc,
            self.st.rax_if_holds(spec.lhs),
            self.ctx.trap_labels,
        );
        self.st.clobber_all();
        if let Some(d) = dst {
            emit_store_rax(self.buf, d, self.alloc);
            self.st.set_rax(d);
        }
    }

    fn emit_select_instr(&mut self, dst: FrameSlot, sel: SelectSpec) {
        let skip_cmp = self.st.matches_flags(sel.ty, sel.lhs, sel.rhs);
        if try_emit_direct_select(self.buf, sel, dst, self.alloc, skip_cmp) {
            self.st.kill_slot(dst);
            self.st.set_flags(sel.ty, sel.lhs, sel.rhs);
            self.st.kill_flags_for(dst);
            return;
        }
        emit_select(
            self.buf,
            sel,
            self.alloc,
            self.st.rax_if_holds(sel.lhs),
            skip_cmp,
        );
        emit_store_rax(self.buf, dst, self.alloc);
        self.st.set_rax(dst);
        self.st.set_flags(sel.ty, sel.lhs, sel.rhs);
        self.st.kill_flags_for(dst);
    }

    fn emit_expect(
        &mut self,
        rel: Relation,
        fmt: ValueFmt,
        lhs: FrameSlot,
        rhs: FrameSlot,
        loc: (usize, usize),
    ) {
        let fail_label = self.buf.new_label();
        let ok_label = self.buf.new_label();
        match fmt {
            ValueFmt::String => {
                if self.st.rax_if_holds(lhs).is_none() {
                    emit_load_rax(self.buf, lhs, self.alloc);
                }
                emit_load_rcx(self.buf, rhs, self.alloc);
                self.buf.call(self.ctx.str_eq);
                self.buf.emit_bytes(&[0x84, 0xc0]); // test al, al
                let fail_cc = if rel == Relation::Equal { Cc::E } else { Cc::Ne };
                self.buf.jcc(fail_cc, fail_label);
            }
            ValueFmt::Scalar(_) | ValueFmt::Enum(_) => {
                emit_branch_if_false(
                    self.buf,
                    CmpSpec {
                        rel,
                        ty: fmt.scalar_type(),
                        lhs,
                        rhs: Rhs::Slot(rhs),
                    },
                    self.alloc,
                    self.st.rax_if_holds(lhs),
                    fail_label,
                );
            }
        }
        self.buf.jmp(ok_label);
        self.buf.bind_label(fail_label);

        // Save `lhs` and `rhs` on the stack before `emit_write_literal` /
        // `print` clobber caller-saved home registers (`r8`, `rsi`).
        emit_load_rax(self.buf, rhs, self.alloc);
        self.buf.push_r(Gpr::Rax);
        emit_load_rax(self.buf, lhs, self.alloc);
        self.buf.push_r(Gpr::Rax);
        let prefix = expect_prefix(loc.0, loc.1);
        emit_write_literal(
            self.buf,
            2,
            prefix.as_bytes(),
            self.ctx.write_bytes,
            &mut self.ctx.data_blobs,
        );
        self.buf.pop_r(Gpr::Rax);
        emit_print_rax(self.buf, fmt, 2, false, self.ctx);
        emit_write_literal(
            self.buf,
            2,
            rel.expect_middle().as_bytes(),
            self.ctx.write_bytes,
            &mut self.ctx.data_blobs,
        );
        self.buf.pop_r(Gpr::Rax);
        emit_print_rax(self.buf, fmt, 2, false, self.ctx);
        emit_write_literal(
            self.buf,
            2,
            b"\n",
            self.ctx.write_bytes,
            &mut self.ctx.data_blobs,
        );
        self.buf.emit_bytes(&[0xb8]);
        self.buf.emit_u32(60);
        self.buf.emit_bytes(&[0xbf]);
        self.buf
            .emit_u32(u32::try_from(FAILURE_STATUS).expect("status fits u32"));
        self.buf.emit_bytes(&[0x0f, 0x05]);

        self.buf.bind_label(ok_label);
        self.st.clobber_all();
    }

    pub(crate) fn emit_push_args(&mut self, arg_slots: &[CallArg]) {
        for arg in arg_slots {
            match *arg {
                CallArg::Value(slot) => {
                    if let Some(reg) = self.alloc.home_of(slot) {
                        self.buf.push_r(reg.gpr());
                    } else if let Some(xr) = self.alloc.xmm_of(slot) {
                        self.buf.movq_r_xmm(Gpr::Rax, xr);
                        self.buf.push_r(Gpr::Rax);
                    } else {
                        let disp = -i32::try_from(slot.offset_bytes()).expect("slot fits i32");
                        self.buf.emit_bytes(&[0xff, 0xb5]); // push qword [rbp - slot]
                        self.buf.emit_bytes(&disp.to_le_bytes());
                    }
                }
                CallArg::SlotPtr { slot, offset } => {
                    self.emit_slot_addr(Gpr::Rax, slot, offset);
                    self.buf.push_r(Gpr::Rax);
                }
            }
        }
    }

    fn emit_call(&mut self, dst: Option<FrameSlot>, func: FuncId, arg_slots: &[CallArg]) {
        self.emit_push_args(arg_slots);
        self.buf.call(self.ctx.func_labels[func.index()]);
        if !arg_slots.is_empty() {
            let bytes = u32::try_from(arg_slots.len() * 8).expect("arg bytes fit u32");
            self.buf.emit_bytes(&[0x48, 0x81, 0xc4]); // add rsp, bytes
            self.buf.emit_u32(bytes);
        }
        self.st.clobber_all();
        if let Some(d) = dst {
            emit_store_rax(self.buf, d, self.alloc);
            self.st.set_rax(d);
        }
    }

    fn emit_call_multi(
        &mut self,
        dsts: &[Option<FrameSlot>],
        func: FuncId,
        arg_slots: &[CallArg],
    ) {
        let ret_disp = self.layout.ret_buf_disp();
        // Push hidden return-buffer pointer FIRST so existing params stay at
        // `[rbp + 16 + (n_params - 1 - p) * 8]` and ret_ptr sits at
        // `[rbp + 16 + n_params * 8]`.
        self.buf.lea_r_rbp(Gpr::Rax, ret_disp);
        self.buf.push_r(Gpr::Rax);
        self.emit_push_args(arg_slots);
        self.buf.call(self.ctx.func_labels[func.index()]);
        let bytes = u32::try_from((arg_slots.len() + 1) * 8).expect("arg bytes fit u32");
        self.buf.emit_bytes(&[0x48, 0x81, 0xc4]); // add rsp, bytes
        self.buf.emit_u32(bytes);
        self.st.clobber_all();
        for (i, dst_opt) in dsts.iter().enumerate() {
            if let Some(d) = *dst_opt {
                let elem_disp = ret_disp + i32::try_from(i * 8).expect("ret disp fits i32");
                self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbp, elem_disp);
                emit_store_rax(self.buf, d, self.alloc);
            }
        }
    }

    fn emit_draw_line(&mut self, coords: [FrameSlot; 4]) {
        emit_write_literal(
            self.buf,
            1,
            LINE_PREFIX.as_bytes(),
            self.ctx.write_bytes,
            &mut self.ctx.data_blobs,
        );
        for (k, slot) in coords.iter().enumerate() {
            emit_load_rax(self.buf, *slot, self.alloc);
            self.buf.emit_bytes(&[0xbf]);
            self.buf.emit_u32(1);
            self.buf.emit_bytes(&[0x41, 0xb9]);
            self.buf.emit_u32(u32::from(k == 3));
            self.buf.call(self.ctx.print_f64);
            if k < 3 {
                emit_write_literal(
                    self.buf,
                    1,
                    b" ",
                    self.ctx.write_bytes,
                    &mut self.ctx.data_blobs,
                );
            }
        }
        self.st.clobber_all();
    }

    fn emit_write_bin(&mut self, kind: kava_vocab::BinWriteKind, val: FrameSlot) {
        match kind {
            kava_vocab::BinWriteKind::U8 | kava_vocab::BinWriteKind::U32 => {
                if self.st.rax_if_holds(val).is_none() {
                    emit_load_rax(self.buf, val, self.alloc);
                }
            }
            kava_vocab::BinWriteKind::F32 => {
                f64::emit_f64_to_f32_bits(self.buf, val, self.alloc);
            }
        }
        self.buf.emit_bytes(&[0x48, 0x83, 0xec, 0x10]); // sub rsp, 16
        self.buf.emit_bytes(&[0x48, 0x89, 0x04, 0x24]); // mov [rsp], rax
        self.buf.emit_bytes(&[0xbf]); // mov edi, 1
        self.buf.emit_u32(1);
        self.buf.emit_bytes(&[0x48, 0x89, 0xe6]); // mov rsi, rsp
        self.buf.emit_bytes(&[0xba]); // mov edx, byte_len
        self.buf.emit_u32(kind.byte_len());
        self.buf.call(self.ctx.write_bytes);
        self.buf.emit_bytes(&[0x48, 0x83, 0xc4, 0x10]); // add rsp, 16
        self.st.clobber_all();
    }

    fn emit_write_flush(&mut self) {
        self.buf.call(self.ctx.flush_stdout);
        self.st.clobber_all();
    }

    fn emit_one(&mut self, instr: &Instr) {
        let arr_base = self.arr_frame.arr_base_slot;
        match instr {
            Instr::MovImm64 { dst, bits } => {
                if *bits == 0 {
                    if let Some(d) = self.alloc.xmm_of(*dst) {
                        f64::emit_xorpd_zero(self.buf, d);
                        self.st.kill_slot(*dst);
                        return;
                    }
                }
                self.buf.mov_ri64(Gpr::Rax, *bits);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::ConstString { dst, idx } => {
                let label = self.ctx.string_labels[*idx as usize];
                self.buf.emit_rel32(&[0x48, 0x8d, 0x05], label); // lea rax, [rip + label]
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::StringConcat { dst, lhs, rhs } => {
                if self.st.rax_if_holds(*lhs).is_none() {
                    emit_load_rax(self.buf, *lhs, self.alloc);
                }
                emit_load_rcx(self.buf, *rhs, self.alloc);
                self.buf.call(self.ctx.str_concat);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.clobber_flags();
            }
            Instr::StringLen { dst, src } => {
                if self.st.rax_if_holds(*src).is_none() {
                    emit_load_rax(self.buf, *src, self.alloc);
                }
                self.buf.emit_bytes(&[0x48, 0x8b, 0x00]); // mov rax, [rax]
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::ToString { dst, fmt, src } => self.emit_to_string(*dst, *fmt, *src),
            Instr::Copy { dst, src } => self.emit_copy(*dst, *src),
            Instr::LoadGlobal { dst, id } => {
                self.buf.mov_ri64(Gpr::Rbx, global_vaddr(*id));
                self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 0);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::StoreGlobal { id, src } => {
                if self.st.rax_if_holds(*src).is_none() {
                    emit_load_rax(self.buf, *src, self.alloc);
                    self.st.set_rax(*src);
                }
                self.buf.mov_ri64(Gpr::Rbx, global_vaddr(*id));
                self.buf.mov_mbase_r(Gpr::Rbx, 0, Gpr::Rax);
            }
            Instr::Binary {
                dst,
                op,
                ty,
                lhs,
                rhs,
                overflow,
            } => self.emit_binary_instr(
                *dst,
                BinarySpec {
                    op: *op,
                    ty: *ty,
                    lhs: *lhs,
                    rhs: *rhs,
                    overflow: *overflow,
                },
            ),
            Instr::Select {
                dst,
                rel,
                ty,
                lhs,
                rhs,
                then_val,
                else_val,
            } => self.emit_select_instr(
                *dst,
                SelectSpec {
                    rel: *rel,
                    ty: *ty,
                    lhs: *lhs,
                    rhs: *rhs,
                    then_val: *then_val,
                    else_val: *else_val,
                },
            ),
            Instr::F64Binary { dst, op, lhs, rhs } => {
                f64::emit_f64_binary_direct(self.buf, *op, *lhs, *rhs, *dst, self.alloc);
                self.st.kill_slot(*dst);
            }
            Instr::F64Negate { dst, val } => {
                f64::emit_f64_negate(self.buf, *val, self.alloc);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.clobber_flags();
            }
            Instr::Sqrt { dst, val } => {
                f64::emit_f64_sqrt_direct(self.buf, *val, *dst, self.alloc);
                self.st.kill_slot(*dst);
            }
            Instr::ToF64 { dst, from, val } => {
                f64::emit_to_f64(self.buf, *from, *val, self.alloc);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.clobber_flags();
            }
            Instr::RoundToI64 { dst, rounding, val } => {
                f64::emit_round_to_i64(
                    self.buf,
                    *rounding,
                    *val,
                    self.alloc,
                    self.ctx.trap_labels[Trap::NoI64.index()],
                );
                self.st.clobber_all();
                if let Some(d) = *dst {
                    emit_store_rax(self.buf, d, self.alloc);
                    self.st.set_rax(d);
                }
            }
            Instr::RoundToU8 { dst, val } => {
                f64::emit_round_to_u8(
                    self.buf,
                    *val,
                    self.alloc,
                    self.ctx.trap_labels[Trap::NoU8.index()],
                );
                self.st.clobber_all();
                if let Some(d) = *dst {
                    emit_store_rax(self.buf, d, self.alloc);
                    self.st.set_rax(d);
                }
            }
            Instr::InitArray {
                id,
                elem_ty,
                elem_slots,
            } => self.emit_init_array(*id, *elem_ty, elem_slots),
            Instr::HoistArray {
                array,
                ptr_reg,
                len_reg,
            } => {
                arrays::emit_hoist_array(
                    self.buf,
                    *array,
                    *ptr_reg,
                    *len_reg,
                    self.ctx.global_count,
                    arr_base,
                );
                // HoistArray only touches rbx/r9/r10/r11/rsi, never rax or flags.
            }
            Instr::ArrayGet {
                dst,
                array,
                elem_ty,
                idx,
                bounds,
                hoisted_ptr,
                hoisted_len,
            } => self.emit_array_get(
                *dst,
                ElemAddr {
                    array: *array,
                    elem_ty: *elem_ty,
                    idx: *idx,
                    bounds: *bounds,
                    hoisted_ptr: *hoisted_ptr,
                    hoisted_len: *hoisted_len,
                },
            ),
            Instr::ArrayLen {
                dst,
                array,
                hoisted_len,
            } => {
                if let Some(lr) = *hoisted_len {
                    arrays::emit_load_hoisted_len_rax(self.buf, lr);
                } else {
                    arrays::emit_load_header_rbx(self.buf, *array, self.ctx.global_count, arr_base);
                    self.buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8);
                }
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::ArrayHandle { dst, array } => {
                arrays::emit_load_header_rbx(self.buf, *array, self.ctx.global_count, arr_base);
                self.buf.mov_rr(Gpr::Rax, Gpr::Rbx);
                emit_store_rax(self.buf, *dst, self.alloc);
                self.st.set_rax(*dst);
                self.st.kill_flags_for(*dst);
            }
            Instr::ArraySet {
                array,
                elem_ty,
                idx,
                val,
                bounds,
                hoisted_ptr,
                hoisted_len,
            } => self.emit_array_set(
                ElemAddr {
                    array: *array,
                    elem_ty: *elem_ty,
                    idx: *idx,
                    bounds: *bounds,
                    hoisted_ptr: *hoisted_ptr,
                    hoisted_len: *hoisted_len,
                },
                *val,
            ),
            Instr::ArrayPush {
                array,
                elem_ty,
                val,
            } => self.emit_array_push(*array, *elem_ty, *val),
            Instr::ArrayPop {
                array,
                elem_ty,
                bounds,
            } => self.emit_array_pop(*array, *elem_ty, *bounds),
            Instr::ArrayClear { array, elem_ty } => self.emit_array_clear(*array, *elem_ty),
            Instr::Expect {
                rel,
                fmt,
                lhs,
                rhs,
                line,
                column,
            } => self.emit_expect(*rel, *fmt, *lhs, *rhs, (*line, *column)),
            Instr::Call {
                dst,
                func,
                arg_slots,
            } => self.emit_call(*dst, *func, arg_slots),
            Instr::CallMulti {
                dsts,
                func,
                arg_slots,
            } => self.emit_call_multi(dsts, *func, arg_slots),
            Instr::CallPrint { fmt, slot, newline } => {
                if self.st.rax_if_holds(*slot).is_none() {
                    emit_load_rax(self.buf, *slot, self.alloc);
                }
                emit_print_rax(self.buf, *fmt, 1, *newline, self.ctx);
                self.st.clobber_all();
            }
            Instr::Line { x1, y1, x2, y2 } => self.emit_draw_line([*x1, *y1, *x2, *y2]),
            Instr::WriteBin { kind, val } => self.emit_write_bin(*kind, *val),
            Instr::WriteFlush => self.emit_write_flush(),
            Instr::SlotGetWord { dst, src, offset } => {
                self.emit_slot_get_word(*dst, *src, *offset);
            }
            Instr::SlotArrayGetWord {
                dst,
                array,
                layout,
                idx,
                word_offset,
                bounds,
            } => {
                self.emit_slot_array_get_word(*dst, *array, *layout, *idx, *word_offset, *bounds);
            }
            Instr::SlotArrayLen { dst, array } => self.emit_slot_array_len(*dst, *array),
            Instr::SlotArrayHandle { dst, array } => self.emit_slot_array_handle(*dst, *array),
            Instr::SlotCopy {
                dst,
                dst_off,
                src,
                src_off,
                len,
            } => self.emit_slot_copy(*dst, *dst_off, *src, *src_off, *len),
            Instr::SlotSetWord { dst, offset, val } => {
                self.emit_slot_set_word(*dst, *offset, *val);
            }
            Instr::SlotZero { dst, offset, len } => self.emit_slot_zero(*dst, *offset, *len),
            Instr::InitSlotArray { id, layout } => self.emit_init_slot_array(*id, *layout),
            Instr::SlotArrayGet {
                array,
                layout,
                idx,
                src_off,
                dst,
                dst_off,
                len,
                bounds,
            } => {
                self.emit_slot_array_get(SlotArrayGetArgs {
                    array: *array,
                    sa_layout: *layout,
                    idx: *idx,
                    src_off: *src_off,
                    dst: *dst,
                    dst_off: *dst_off,
                    len: *len,
                    bounds: *bounds,
                });
            }
            Instr::SlotArraySet {
                array,
                layout,
                idx,
                src,
                src_off,
                bounds,
            } => {
                self.emit_slot_array_set(*array, *layout, *idx, *src, *src_off, *bounds);
            }
            Instr::SlotArrayPush {
                array,
                layout,
                src,
                src_off,
            } => self.emit_slot_array_push(*array, *layout, *src, *src_off),
            Instr::SlotArrayPop {
                array,
                layout,
                bounds,
            } => self.emit_slot_array_pop(*array, *layout, *bounds),
            Instr::SlotArrayClear { array, layout } => self.emit_slot_array_clear(*array, *layout),
            Instr::CallSlot {
                func,
                args,
                ret_dst,
                ret_dst_off,
            } => self.emit_call_slot(*func, args, *ret_dst, *ret_dst_off),
        }
    }
}

pub(crate) fn emit_instrs(
    buf: &mut CodeBuf,
    instrs: &[Instr],
    layout: FrameLayout,
    slot_meta: SlotFuncMeta<'_>,
    alloc: &RegAlloc,
    ctx: &mut EmitCtx<'_>,
) -> BlockState {
    let arr_frame = ArrFrame {
        global_count: ctx.global_count,
        arr_base_slot: layout.arr_base_slot().offset_bytes(),
        oob_label: ctx.trap_labels[Trap::IndexOutOfBounds.index()],
    };
    let mut emitter = BlockEmitter {
        buf,
        layout,
        slot_meta,
        alloc,
        ctx,
        arr_frame,
        st: BlockState::default(),
    };
    for instr in instrs {
        emitter.emit_one(instr);
    }
    emitter.st
}
