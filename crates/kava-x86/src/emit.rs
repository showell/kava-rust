use std::collections::BTreeMap;

use kava_lower::{SlotGlobalId, ValueFmt};
use kava_vocab::{Id, IntegerType, PrimaryMap, ScalarType, FAILURE_STATUS};

use crate::arith::{emit_branch_if_false, emit_load_rax, emit_load_rcx, CmpSpec};
use crate::arrays;
use crate::elf::SLOT_SP_VADDR;
use crate::emit_instr::emit_instrs;
use crate::emit_slots::SlotFuncMeta;
use crate::encode::{Cc, CodeBuf};
use crate::ir::{Block, BlockId, Rhs, Term};
use crate::regs::{FrameLayout, FrameSlot, Gpr, RegAlloc};

/// Block-local register & EFLAGS cache maintained while emitting a basic block.
/// Centralizing updates prevents missed invalidations across instruction arms.
#[derive(Default)]
pub(crate) struct BlockState {
    rax_holds: Vec<FrameSlot>,
    flags_cmp: Option<(IntegerType, FrameSlot, Rhs)>,
}

impl BlockState {
    pub(crate) fn rax_if_holds(&self, slot: FrameSlot) -> Option<FrameSlot> {
        self.rax_holds.contains(&slot).then_some(slot)
    }

    pub(crate) fn set_rax(&mut self, slot: FrameSlot) {
        self.rax_holds.clear();
        self.rax_holds.push(slot);
    }

    pub(crate) fn also_holds_rax(&mut self, slot: FrameSlot) {
        if !self.rax_holds.contains(&slot) {
            self.rax_holds.push(slot);
        }
    }

    pub(crate) fn clear_rax(&mut self) {
        self.rax_holds.clear();
    }

    pub(crate) fn kill_slot(&mut self, written: FrameSlot) {
        self.rax_holds.retain(|s| *s != written);
        if let Some((_, l, r)) = self.flags_cmp {
            if l == written || r == Rhs::Slot(written) {
                self.flags_cmp = None;
            }
        }
    }

    pub(crate) fn clobber_flags(&mut self) {
        self.flags_cmp = None;
    }

    pub(crate) fn clobber_all(&mut self) {
        self.rax_holds.clear();
        self.flags_cmp = None;
    }

    pub(crate) fn matches_flags(&self, ty: IntegerType, lhs: FrameSlot, rhs: Rhs) -> bool {
        self.flags_cmp == Some((ty, lhs, rhs))
    }

    pub(crate) fn set_flags(&mut self, ty: IntegerType, lhs: FrameSlot, rhs: Rhs) {
        self.flags_cmp = Some((ty, lhs, rhs));
    }

    pub(crate) fn kill_flags_for(&mut self, written: FrameSlot) {
        if let Some((_, l, r)) = self.flags_cmp {
            if l == written || r == Rhs::Slot(written) {
                self.flags_cmp = None;
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct DataBlobs {
    entries: Vec<(usize, Vec<u8>)>,
    intern: BTreeMap<Vec<u8>, usize>,
}

impl DataBlobs {
    pub(crate) fn intern(&mut self, buf: &mut CodeBuf, text: &[u8]) -> usize {
        if let Some(&label) = self.intern.get(text) {
            return label;
        }
        let label = buf.new_label();
        self.entries.push((label, text.to_vec()));
        self.intern.insert(text.to_vec(), label);
        label
    }

    pub(crate) fn intern_string(&mut self, buf: &mut CodeBuf, text: &str) -> usize {
        let mut blob = Vec::with_capacity(8 + text.len());
        blob.extend_from_slice(&(text.len() as u64).to_le_bytes());
        blob.extend_from_slice(text.as_bytes());
        self.intern(buf, &blob)
    }

    pub(crate) fn into_entries(self) -> Vec<(usize, Vec<u8>)> {
        self.entries
    }
}

pub(crate) struct EmitCtx<'a> {
    pub(crate) enum_tables: &'a [Vec<String>],
    pub(crate) string_labels: &'a [usize],
    pub(crate) global_count: usize,
    pub(crate) array_count: usize,
    pub(crate) slot_global_vaddrs: &'a PrimaryMap<SlotGlobalId, u64>,
    pub(crate) func_labels: &'a [usize],
    pub(crate) flush_stdout: usize,
    pub(crate) write_bytes: usize,
    pub(crate) print_signed: usize,
    pub(crate) print_unsigned: usize,
    pub(crate) print_f64: usize,
    pub(crate) print_str: usize,
    pub(crate) str_eq: usize,
    pub(crate) str_concat: usize,
    pub(crate) int_to_str: usize,
    pub(crate) f64_to_str: usize,
    pub(crate) alloc_label: usize,
    pub(crate) push_label: usize,
    pub(crate) slot_copy_label: usize,
    pub(crate) slot_array_push_label: usize,
    pub(crate) trap_labels: &'a [usize],
    pub(crate) data_blobs: DataBlobs,
}

pub(crate) fn emit_print_rax(
    buf: &mut CodeBuf,
    fmt: ValueFmt,
    fd: u32,
    newline: bool,
    ctx: &mut EmitCtx<'_>,
) {
    match fmt {
        ValueFmt::Scalar(ty) => {
            let print_fn = print_label_for(ty, ctx);
            buf.emit_bytes(&[0xbf]);
            buf.emit_u32(fd);
            buf.emit_bytes(&[0x41, 0xb9]);
            buf.emit_u32(u32::from(newline));
            buf.call(print_fn);
        }
        ValueFmt::Enum(idx) => {
            let done = buf.new_label();
            for (tag, name) in ctx.enum_tables[idx as usize].iter().enumerate() {
                let next = buf.new_label();
                buf.emit_bytes(&[0x48, 0x3d]); // cmp rax, imm32
                buf.emit_u32(u32::try_from(tag).expect("tag fits u32"));
                buf.jcc(Cc::Ne, next);
                let mut bytes = name.as_bytes().to_vec();
                if newline {
                    bytes.push(b'\n');
                }
                emit_write_literal(buf, fd, &bytes, ctx.write_bytes, &mut ctx.data_blobs);
                buf.jmp(done);
                buf.bind_label(next);
            }
            buf.bind_label(done);
        }
        ValueFmt::String => {
            buf.emit_bytes(&[0xbf]);
            buf.emit_u32(fd);
            buf.emit_bytes(&[0x41, 0xb9]);
            buf.emit_u32(u32::from(newline));
            buf.call(ctx.print_str);
        }
    }
}

fn print_label_for(ty: ScalarType, ctx: &EmitCtx<'_>) -> usize {
    match ty {
        ScalarType::F64 => ctx.print_f64,
        ScalarType::Int(it) if it.is_signed() => ctx.print_signed,
        ScalarType::Int(_) => ctx.print_unsigned,
    }
}

pub(crate) fn emit_write_literal(
    buf: &mut CodeBuf,
    fd: u32,
    text: &[u8],
    write_bytes: usize,
    data_blobs: &mut DataBlobs,
) {
    let label = data_blobs.intern(buf, text);
    let len = u32::try_from(text.len()).expect("literal fits u32");
    buf.emit_bytes(&[0xbf]);
    buf.emit_u32(fd);
    buf.emit_rel32(&[0x48, 0x8d, 0x35], label);
    buf.emit_bytes(&[0xba]);
    buf.emit_u32(len);
    buf.call(write_bytes);
}

pub(crate) struct EmitBlocksSpec<'a> {
    pub(crate) blocks: &'a PrimaryMap<BlockId, Block>,
    pub(crate) layout: FrameLayout,
    pub(crate) n_params: usize,
    pub(crate) slot_meta: SlotFuncMeta<'a>,
    pub(crate) alloc: &'a RegAlloc,
}

pub(crate) fn emit_blocks(
    buf: &mut CodeBuf,
    spec: EmitBlocksSpec<'_>,
    ctx: &mut EmitCtx<'_>,
) {
    let blocks = spec.blocks;
    let layout = spec.layout;
    let n_params = spec.n_params;
    let slot_meta = spec.slot_meta;
    let alloc = spec.alloc;
    let arr_base_slot = layout.arr_base_slot();
    let labels: Vec<usize> = (0..blocks.len()).map(|_| buf.new_label()).collect();
    let count = blocks.len();
    let mut loop_end: Vec<Option<BlockId>> = vec![None; count];
    for (id, block) in blocks.iter() {
        for succ in crate::facts::successors(&block.term) {
            if succ <= id {
                let entry = &mut loop_end[succ.index()];
                *entry = Some(entry.unwrap_or(id).max(id));
            }
        }
    }
    let mut active_region: Option<(usize, BlockId)> = None;
    for (id, block) in blocks.iter() {
        let next = (id.index() + 1 < count).then_some(BlockId::from_index(id.index() + 1));
        if active_region.is_none() {
            if let Some(end_id) = loop_end[id.index()] {
                active_region = Some((buf.pos(), end_id));
                buf.begin_jcc_region();
            }
        }
        buf.bind_label(labels[id.index()]);
        let st = emit_instrs(buf, &block.instrs, layout, slot_meta, alloc, ctx);
        match &block.term {
            Term::Jump(target) => {
                if next != Some(*target) {
                    buf.emit_jcc_within_32b(buf.pos(), &[0xe9], labels[target.index()]);
                }
            }
            Term::Branch {
                rel,
                ty,
                lhs,
                rhs,
                then_block,
                else_block,
            } => {
                emit_branch_if_false(
                    buf,
                    CmpSpec {
                        rel: *rel,
                        ty: *ty,
                        lhs: *lhs,
                        rhs: *rhs,
                    },
                    alloc,
                    st.rax_if_holds(*lhs),
                    labels[else_block.index()],
                );
                if next != Some(*then_block) {
                    buf.jmp(labels[then_block.index()]);
                }
            }
            Term::BranchStringEq {
                equal,
                lhs,
                rhs,
                then_block,
                else_block,
            } => {
                if st.rax_if_holds(*lhs).is_none() {
                    emit_load_rax(buf, *lhs, alloc);
                }
                emit_load_rcx(buf, *rhs, alloc);
                buf.call(ctx.str_eq);
                buf.emit_bytes(&[0x84, 0xc0]); // test al, al
                let false_cc = if *equal { Cc::E } else { Cc::Ne };
                buf.jcc(false_cc, labels[else_block.index()]);
                if next != Some(*then_block) {
                    buf.jmp(labels[then_block.index()]);
                }
            }
            Term::BranchArrayLenGe {
                other,
                limit,
                then_block,
                else_block,
            } => {
                let arr_base = arr_base_slot.offset_bytes();
                arrays::emit_load_header_rbx(buf, *other, ctx.global_count, arr_base);
                buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8); // other.len
                arrays::emit_load_header_rbx(buf, *limit, ctx.global_count, arr_base);
                buf.emit_bytes(&[0x48, 0x3b, 0x43, 0x08]); // cmp rax, [rbx + 8] (limit.len)
                buf.jcc(Cc::B, labels[else_block.index()]);
                if next != Some(*then_block) {
                    buf.jmp(labels[then_block.index()]);
                }
            }
            Term::BranchArrayLenGeImm {
                array,
                min_len,
                then_block,
                else_block,
            } => {
                let arr_base = arr_base_slot.offset_bytes();
                arrays::emit_load_header_rbx(buf, *array, ctx.global_count, arr_base);
                buf.mov_r_mbase(Gpr::Rax, Gpr::Rbx, 8); // array.len
                buf.mov_ri64(Gpr::Rcx, *min_len);
                buf.cmp_rr(Gpr::Rax, Gpr::Rcx);
                buf.jcc(Cc::B, labels[else_block.index()]);
                if next != Some(*then_block) {
                    buf.jmp(labels[then_block.index()]);
                }
            }
            Term::Return(slot) => {
                if slot_meta.slot_frame_bytes > 0 {
                    buf.mov_ri64(Gpr::Rcx, SLOT_SP_VADDR);
                    buf.mov_ri64(Gpr::Rdx, slot_meta.slot_frame_bytes);
                    buf.emit_bytes(&[0x48, 0x01, 0x11]); // add qword [rcx], rdx
                }
                if let Some(s) = slot {
                    if st.rax_if_holds(*s).is_none() {
                        emit_load_rax(buf, *s, alloc);
                    }
                }
                for &reg in alloc.used_regs().iter().rev() {
                    buf.pop_r(reg.gpr());
                }
                buf.mov_rr(Gpr::Rsp, Gpr::Rbp);
                buf.pop_r(Gpr::Rbp);
                buf.emit_bytes(&[0x49, 0xff, 0xcf]); // dec r15
                buf.emit_bytes(&[0xc3]); // ret
            }
            Term::ReturnMulti(slots) => {
                if slot_meta.slot_frame_bytes > 0 {
                    buf.mov_ri64(Gpr::Rcx, SLOT_SP_VADDR);
                    buf.mov_ri64(Gpr::Rdx, slot_meta.slot_frame_bytes);
                    buf.emit_bytes(&[0x48, 0x01, 0x11]); // add qword [rcx], rdx
                }
                let ret_ptr_off =
                    i32::try_from(16 + n_params * 8).expect("ret_ptr offset fits i32");
                buf.mov_r_mbase(Gpr::Rbx, Gpr::Rbp, ret_ptr_off);
                for (i, &s) in slots.iter().enumerate() {
                    emit_load_rax(buf, s, alloc);
                    let disp = i32::try_from(i * 8).expect("ret elem disp fits i32");
                    buf.mov_mbase_r(Gpr::Rbx, disp, Gpr::Rax);
                }
                for &reg in alloc.used_regs().iter().rev() {
                    buf.pop_r(reg.gpr());
                }
                buf.mov_rr(Gpr::Rsp, Gpr::Rbp);
                buf.pop_r(Gpr::Rbp);
                buf.emit_bytes(&[0x49, 0xff, 0xcf]); // dec r15
                buf.emit_bytes(&[0xc3]); // ret
            }
            Term::Fail {
                kind,
                msg,
                line,
                column,
            } => {
                if st.rax_if_holds(*msg).is_none() {
                    emit_load_rax(buf, *msg, alloc);
                }
                buf.push_r(Gpr::Rax);
                let prefix = kind.prefix(*line, *column);
                emit_write_literal(
                    buf,
                    2,
                    prefix.as_bytes(),
                    ctx.write_bytes,
                    &mut ctx.data_blobs,
                );
                buf.pop_r(Gpr::Rax);
                emit_print_rax(buf, ValueFmt::String, 2, true, ctx);
                buf.emit_bytes(&[0xb8]);
                buf.emit_u32(60);
                buf.emit_bytes(&[0xbf]);
                buf.emit_u32(u32::try_from(FAILURE_STATUS).expect("status fits u32"));
                buf.emit_bytes(&[0x0f, 0x05]);
            }
            Term::Exit => {
                buf.call(ctx.flush_stdout);
                buf.emit_bytes(&[0xb8]);
                buf.emit_u32(60);
                buf.emit_bytes(&[0x31, 0xff]);
                buf.emit_bytes(&[0x0f, 0x05]);
            }
        }
        if let Some((start_pos, end_id)) = active_region {
            if id == end_id {
                buf.end_jcc_region(start_pos);
                active_region = None;
            }
        }
    }
}
