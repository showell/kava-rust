use std::collections::BTreeMap;

use kava_lower::{
    visit_stmts, ArrayGlobalId, ArrayRef, BoundsCheck, Cond, LoopGuard, LowerArg, Op,
    OverflowCheck, Stmt, ToStringFmt, ValueId, Var,
};
use kava_vocab::{
    BinOp, F64Op, Id, Rounding, ScalarType, Trap, HEAP_BUDGET, I64_MIN_F64, I64_UPPER_F64,
};

use crate::arith::{compare_opcode, emit_binary, BinaryOp};
use crate::io::{
    emit_draw_background, emit_draw_circle, emit_draw_fill, emit_draw_frame, emit_draw_line,
    emit_draw_polygon, emit_draw_stroke, emit_expect, emit_fail, emit_print_value, emit_write_bin,
    emit_write_flush, ExpectArgs,
};
use crate::leb::{
    call, f64_const, global_get, global_set, i32_const, i32_store, i64_const, leb_u32, local_get,
    local_set, VOID,
};
use crate::routines::{
    emit_elem_load, emit_elem_store, emit_trap_call, i32_load, ARRAY_HEADERS_BASE,
    ARRAY_HEADER_BYTES, FN_ALLOC_BYTES, FN_ARRAY_CLEAR, FN_ARRAY_POP, FN_ARRAY_PUSH, FN_F64_TO_STR,
    FN_FLUSH_STDOUT, FN_INT_TO_STR, FN_STR_CONCAT, FN_STR_EQ, FN_USER_BASE, GLOBAL_DEPTH,
    GLOBAL_HEAP_USED, GLOBAL_USER_BASE,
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

    pub(crate) fn push(&mut self, data: &[u8]) -> (u32, u32) {
        if let Some(&existing) = self.intern.get(data) {
            return existing;
        }
        let offset = u32::try_from(self.bytes.len()).expect("data fits u32");
        let addr = self.base_addr.checked_add(offset).expect("data fits u32");
        let len = u32::try_from(data.len()).expect("data fits u32");
        self.bytes.extend_from_slice(data);
        self.intern.insert(data.to_vec(), (addr, len));
        (addr, len)
    }

    pub(crate) fn push_aligned_8(&mut self, data: &[u8]) -> u32 {
        if let Some(&existing) = self.intern_aligned_8.get(data) {
            return existing;
        }
        let cur = self
            .base_addr
            .checked_add(u32::try_from(self.bytes.len()).expect("data fits u32"))
            .expect("data fits u32");
        let pad = (8 - (cur % 8)) % 8;
        self.bytes.resize(self.bytes.len() + pad as usize, 0);
        let addr = self
            .base_addr
            .checked_add(u32::try_from(self.bytes.len()).expect("data fits u32"))
            .expect("data fits u32");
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
        let len = u32::try_from(self.bytes.len()).expect("data fits u32");
        self.base_addr.checked_add(len).expect("data fits u32")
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
    pub(crate) hoist_slots: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    pub(crate) active_hoists: BTreeMap<ArrayRef, (u32, Option<u32>)>,
    pub(crate) index_vars: BTreeMap<ValueId, Var>,
    pub(crate) data: &'a mut DataPool,
    pub(crate) enum_tables: &'a [Vec<String>],
    pub(crate) string_addrs: &'a [u32],
    pub(crate) expect_mids: [(u32, u32); 6],
    pub(crate) newline: (u32, u32),
    pub(crate) line_prefix: (u32, u32),
    pub(crate) background_prefix: (u32, u32),
    pub(crate) stroke_prefix: (u32, u32),
    pub(crate) fill_prefix: (u32, u32),
    pub(crate) circle_prefix: (u32, u32),
    pub(crate) frame_prefix: (u32, u32),
    pub(crate) space: (u32, u32),
    pub(crate) flush_on_return: bool,
}

impl EmitCtx<'_> {
    pub(crate) fn val_loc(&self, v: ValueId) -> u32 {
        self.val_locals[v.index()]
    }

    fn val_is_f64(&self, v: ValueId) -> bool {
        self.val_types[v.index()].is_f64()
    }
}

fn is_pure_select_arm(stmts: &[Stmt]) -> bool {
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

fn collect_hoist_needs(stmts: &[Stmt], out: &mut BTreeMap<ArrayRef, bool>) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::While { facts, .. } = stmt {
            for u in &facts.stable_arrays {
                let entry = out.entry(u.array).or_insert(false);
                *entry = *entry || u.needs_len;
            }
        }
    });
}

pub(crate) fn alloc_hoist_slots(
    stmts: &[Stmt],
    first_i32_local: u32,
) -> (BTreeMap<ArrayRef, (u32, Option<u32>)>, u32) {
    let mut needs = BTreeMap::new();
    collect_hoist_needs(stmts, &mut needs);
    let mut next = first_i32_local;
    let mut slots = BTreeMap::new();
    for (arr, needs_len) in needs {
        let ptr_loc = next;
        next += 1;
        let len_loc = if needs_len {
            let l = next;
            next += 1;
            Some(l)
        } else {
            None
        };
        slots.insert(arr, (ptr_loc, len_loc));
    }
    (slots, next - first_i32_local)
}

pub(crate) fn push_header_addr(code: &mut Vec<u8>, array: ArrayRef, ctx: &EmitCtx<'_>) {
    match array {
        ArrayRef::Global(id) => {
            i32_const(
                code,
                ARRAY_HEADERS_BASE
                    + u32::try_from(id.index()).expect("id fits u32") * ARRAY_HEADER_BYTES,
            );
        }
        ArrayRef::Param(id) => {
            local_get(code, ctx.array_param_locals[id.index()]);
            code.push(0xa7); // i32.wrap_i64
        }
    }
}

fn emit_array_len_i32(code: &mut Vec<u8>, array: ArrayRef, ctx: &EmitCtx<'_>) {
    if let Some((_, Some(len_loc))) = ctx.active_hoists.get(&array).copied() {
        local_get(code, len_loc);
    } else {
        push_header_addr(code, array, ctx);
        i32_load(code, 4);
    }
}

fn emit_array_addr(
    code: &mut Vec<u8>,
    array: ArrayRef,
    elem_ty: ScalarType,
    idx_local: u32,
    bounds: BoundsCheck,
    ctx: &EmitCtx<'_>,
) {
    let hoisted = ctx.active_hoists.get(&array).copied();
    if bounds == BoundsCheck::Checked {
        local_get(code, idx_local);
        emit_array_len_i32(code, array, ctx);
        code.push(0xad); // i64.extend_i32_u
        code.push(0x5a); // i64.ge_u
        code.push(0x04);
        code.push(VOID);
        emit_trap_call(code, Trap::IndexOutOfBounds);
        code.push(0x0b);
    }

    if let Some((ptr_loc, _)) = hoisted {
        local_get(code, ptr_loc);
    } else {
        push_header_addr(code, array, ctx);
        i32_load(code, 0); // ptr
    }
    local_get(code, idx_local);
    code.push(0xa7); // i32.wrap_i64
    let shift = elem_ty.byte_shift();
    if shift > 0 {
        i32_const(code, shift);
        code.push(0x74); // i32.shl
    }
    code.push(0x6a); // i32.add
}

fn emit_args(code: &mut Vec<u8>, args: &[LowerArg], ctx: &EmitCtx<'_>) {
    for arg in args {
        match arg {
            LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) => {
                local_get(code, ctx.val_loc(*v));
            }
        }
    }
}

fn emit_cond(code: &mut Vec<u8>, cond: &Cond, ctx: &EmitCtx<'_>) {
    match cond {
        Cond::Compare {
            rel,
            ty,
            left,
            right,
        } => {
            local_get(code, ctx.val_loc(*left));
            local_get(code, ctx.val_loc(*right));
            code.push(compare_opcode(*rel, *ty));
        }
        Cond::StringEq { equal, left, right } => {
            local_get(code, ctx.val_loc(*left));
            local_get(code, ctx.val_loc(*right));
            call(code, FN_STR_EQ);
            if !*equal {
                code.push(0x45); // i32.eqz
            }
        }
    }
}

#[derive(Copy, Clone)]
struct LoopScope<'a> {
    guard: Option<&'a LoopGuard>,
    allow_versioning: bool,
    /// `(break_depth, continue_depth)` relative to the current Wasm structured
    /// control-flow nesting inside the innermost `Stmt::While` body.
    loop_depth: Option<(u32, u32)>,
}

impl LoopScope<'_> {
    fn enter_block(self) -> Self {
        Self {
            loop_depth: self.loop_depth.map(|(b, c)| (b + 1, c + 1)),
            ..self
        }
    }
}

struct WhileParts<'a> {
    cond_stmts: &'a [Stmt],
    cond: &'a Cond,
    body: &'a [Stmt],
    facts: &'a kava_lower::LoopFacts,
}

fn emit_while_loop(
    code: &mut Vec<u8>,
    parts: WhileParts<'_>,
    scope: LoopScope<'_>,
    ctx: &mut EmitCtx<'_>,
) {
    let WhileParts {
        cond_stmts,
        cond,
        body,
        facts,
    } = parts;
    let guard = scope.guard;
    let allow_versioning = scope.allow_versioning;
    let mut saved: Vec<(ArrayRef, Option<(u32, Option<u32>)>)> = Vec::new();
    for u in &facts.stable_arrays {
        let guarded = guard.is_some_and(|g| g.elides_len_hoist(u.array));
        let needs_len = u.needs_len && !guarded;
        let prev = ctx.active_hoists.get(&u.array).copied();
        let already_ok = matches!(prev, Some((_, len)) if !needs_len || len.is_some());
        if already_ok {
            continue;
        }
        let (ptr_loc, len_loc) = ctx.hoist_slots[&u.array];
        if prev.is_none() {
            push_header_addr(code, u.array, ctx);
            i32_load(code, 0);
            local_set(code, ptr_loc);
        }
        debug_assert!(!needs_len || len_loc.is_some(), "allocated len local");
        let loaded_len = if let (true, Some(l)) = (needs_len, len_loc) {
            push_header_addr(code, u.array, ctx);
            i32_load(code, 4);
            local_set(code, l);
            Some(l)
        } else {
            prev.and_then(|(_, l)| l)
        };
        saved.push((u.array, prev));
        ctx.active_hoists.insert(u.array, (ptr_loc, loaded_len));
    }

    code.push(0x02);
    code.push(VOID);
    code.push(0x03);
    code.push(VOID);
    let cond_guard = match guard {
        Some(LoopGuard::ArrayLen(_)) => None,
        other => other,
    };
    emit_stmts_with(
        code,
        cond_stmts,
        LoopScope {
            guard: cond_guard,
            allow_versioning,
            loop_depth: None,
        },
        ctx,
    );
    emit_cond(code, cond, ctx);
    code.push(0x45);
    code.push(0x0d);
    leb_u32(code, 1);
    emit_stmts_with(
        code,
        body,
        LoopScope {
            guard,
            allow_versioning,
            loop_depth: Some((1, 0)),
        },
        ctx,
    );
    code.push(0x0c);
    leb_u32(code, 0);
    code.push(0x0b);
    code.push(0x0b);

    for (arr, prev) in saved.into_iter().rev() {
        match prev {
            Some(p) => {
                ctx.active_hoists.insert(arr, p);
            }
            None => {
                ctx.active_hoists.remove(&arr);
            }
        }
    }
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

fn emit_def(
    code: &mut Vec<u8>,
    id: ValueId,
    op: &Op,
    guard: Option<&LoopGuard>,
    ctx: &mut EmitCtx<'_>,
) {
    let dst = ctx.val_loc(id);
    let is_f64 = ctx.val_is_f64(id);
    match op {
        Op::ConstBits(bits) => {
            if is_f64 {
                f64_const(code, *bits);
            } else {
                i64_const(code, *bits as i64);
            }
            local_set(code, dst);
        }
        Op::ConstString(idx) => {
            i64_const(code, i64::from(ctx.string_addrs[*idx as usize]));
            local_set(code, dst);
        }
        Op::StringConcat { left, right } => {
            local_get(code, ctx.val_loc(*left));
            local_get(code, ctx.val_loc(*right));
            call(code, FN_STR_CONCAT);
            local_set(code, dst);
        }
        Op::StringLen(s) => {
            local_get(code, ctx.val_loc(*s));
            code.push(0xa7); // i32.wrap_i64
            code.push(0x29); // i64.load align=3 offset=0
            leb_u32(code, 3);
            leb_u32(code, 0);
            local_set(code, dst);
        }
        Op::ToString { fmt, value } => {
            let vi = ctx.val_loc(*value);
            match *fmt {
                ToStringFmt::Scalar(ScalarType::F64) => {
                    local_get(code, vi);
                    code.push(0xbd); // i64.reinterpret_f64
                    call(code, FN_F64_TO_STR);
                    local_set(code, dst);
                }
                ToStringFmt::Scalar(ScalarType::Int(it)) => {
                    local_get(code, vi);
                    i32_const(code, u32::from(it.is_signed()));
                    call(code, FN_INT_TO_STR);
                    local_set(code, dst);
                }
                ToStringFmt::Enum(idx) => {
                    for (tag, name) in ctx.enum_tables[idx as usize].iter().enumerate() {
                        let addr = ctx.data.push_length_prefixed(name);
                        local_get(code, vi);
                        i64_const(code, tag as i64);
                        code.push(0x51); // i64.eq
                        code.push(0x04);
                        code.push(VOID);
                        i64_const(code, i64::from(addr));
                        local_set(code, dst);
                        code.push(0x0b);
                    }
                }
            }
        }
        Op::LoadVar(Var::Global(g)) => {
            ctx.index_vars.insert(id, Var::Global(*g));
            global_get(
                code,
                GLOBAL_USER_BASE + u32::try_from(g.index()).expect("global id fits u32"),
            );
            local_set(code, dst);
        }
        Op::LoadVar(Var::Local(l)) => {
            ctx.index_vars.insert(id, Var::Local(*l));
            local_get(code, ctx.local_var_locals[l.index()]);
            local_set(code, dst);
        }
        Op::Binary {
            op,
            ty,
            left,
            right,
            overflow,
        } => {
            let li = ctx.val_loc(*left);
            let ri = ctx.val_loc(*right);
            emit_binary(
                code,
                BinaryOp {
                    op: *op,
                    ty: *ty,
                    overflow: *overflow,
                },
                dst,
                li,
                ri,
            );
        }
        Op::F64Binary { op, left, right } => {
            local_get(code, ctx.val_loc(*left));
            local_get(code, ctx.val_loc(*right));
            code.push(match op {
                F64Op::Add => 0xa0,
                F64Op::Sub => 0xa1,
                F64Op::Mul => 0xa2,
                F64Op::Div => 0xa3,
            });
            local_set(code, dst);
        }
        Op::F64Negate(v) => {
            local_get(code, ctx.val_loc(*v));
            code.push(0x9a); // f64.neg
            local_set(code, dst);
        }
        Op::Sqrt(v) => {
            local_get(code, ctx.val_loc(*v));
            code.push(0x9f); // f64.sqrt
            local_set(code, dst);
        }
        Op::ToF64 { from, value } => {
            local_get(code, ctx.val_loc(*value));
            code.push(if from.is_signed() { 0xb9 } else { 0xba }); // f64.convert_i64_s/u
            local_set(code, dst);
        }
        Op::RoundToI64 { rounding, value } => {
            let vi = ctx.val_loc(*value);
            local_get(code, vi);
            f64_const(code, I64_MIN_F64.to_bits());
            code.push(0x66); // f64.ge
            local_get(code, vi);
            f64_const(code, I64_UPPER_F64.to_bits());
            code.push(0x63); // f64.lt
            code.push(0x71); // i32.and
            code.push(0x45); // i32.eqz
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::NoI64);
            code.push(0x0b);
            local_get(code, vi);
            if matches!(rounding, Rounding::TiesToEven) {
                code.push(0x9e); // f64.nearest
            }
            code.push(0xb0); // i64.trunc_f64_s
            local_set(code, dst);
        }
        Op::RoundToU8 { value } => {
            let vi = ctx.val_loc(*value);
            local_get(code, vi);
            code.push(0x9e); // f64.nearest
            f64_const(code, kava_vocab::U8_MIN_F64.to_bits());
            code.push(0x66); // f64.ge
            local_get(code, vi);
            code.push(0x9e); // f64.nearest
            f64_const(code, kava_vocab::U8_MAX_F64.to_bits());
            code.push(0x65); // f64.le
            code.push(0x71); // i32.and
            code.push(0x45); // i32.eqz
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::NoU8);
            code.push(0x0b);
            local_get(code, vi);
            code.push(0x9e); // f64.nearest
            code.push(0xb0); // i64.trunc_f64_s
            local_set(code, dst);
        }
        Op::ArrayGet {
            array,
            elem_ty,
            index,
            bounds,
        } => {
            let idx_local = ctx.val_loc(*index);
            let eff = LoopGuard::resolve_bounds(guard, *array, *index, *bounds, &ctx.index_vars);
            emit_array_addr(code, *array, *elem_ty, idx_local, eff, ctx);
            emit_elem_load(code, *elem_ty);
            local_set(code, dst);
        }
        Op::ArrayLen(array) => {
            emit_array_len_i32(code, *array, ctx);
            code.push(0xad); // i64.extend_i32_u
            local_set(code, dst);
        }
        Op::ArrayHandle(array) => {
            push_header_addr(code, *array, ctx);
            code.push(0xad); // i64.extend_i32_u
            local_set(code, dst);
        }
        Op::Call { func, args } => {
            emit_args(code, args, ctx);
            call(
                code,
                FN_USER_BASE + u32::try_from(func.index()).expect("func id fits u32"),
            );
            local_set(code, dst);
        }
    }
}

fn emit_init_array(
    code: &mut Vec<u8>,
    id: ArrayGlobalId,
    elem_ty: ScalarType,
    elements: &[ValueId],
    ctx: &mut EmitCtx<'_>,
) {
    let hdr = ARRAY_HEADERS_BASE
        + u32::try_from(id.index()).expect("array id fits u32") * ARRAY_HEADER_BYTES;
    if elements.is_empty() {
        // Match kava-x86 / kava-vm / kava-pascal: empty array allocates 0 bytes
        // (`build_array_push` handles `cap == 0 -> new_cap = 4`).
        i32_const(code, hdr);
        i32_const(code, 0);
        i32_store(code, 0);
        i32_const(code, hdr);
        i32_const(code, 0);
        i32_store(code, 4);
        i32_const(code, hdr);
        i32_const(code, 0);
        i32_store(code, 8);
        return;
    }
    let len = u32::try_from(elements.len()).expect("len fits u32");
    let cap = if len < 4 { 4 } else { len };
    let esz = elem_ty.byte_size();
    let budget = u32::try_from(HEAP_BUDGET).expect("heap budget fits u32");
    let Some(data_bytes) = len.checked_mul(esz).filter(|&b| b <= budget) else {
        emit_trap_call(code, Trap::OutOfMemory);
        return;
    };
    global_get(code, GLOBAL_HEAP_USED);
    i32_const(code, budget - data_bytes);
    code.push(0x4b); // i32.gt_u
    code.push(0x04);
    code.push(VOID);
    emit_trap_call(code, Trap::OutOfMemory);
    code.push(0x0b);
    global_get(code, GLOBAL_HEAP_USED);
    i32_const(code, data_bytes);
    code.push(0x6a); // i32.add
    global_set(code, GLOBAL_HEAP_USED);

    i32_const(code, cap * esz);
    call(code, FN_ALLOC_BYTES);
    local_set(code, ctx.init_ptr_tmp);
    i32_const(code, hdr);
    local_get(code, ctx.init_ptr_tmp);
    i32_store(code, 0);
    i32_const(code, hdr);
    i32_const(code, len);
    i32_store(code, 4);
    i32_const(code, hdr);
    i32_const(code, cap);
    i32_store(code, 8);
    for (i, elem) in elements.iter().enumerate() {
        local_get(code, ctx.init_ptr_tmp);
        i32_const(code, u32::try_from(i).expect("idx fits u32") * esz);
        code.push(0x6a);
        local_get(code, ctx.val_loc(*elem));
        emit_elem_store(code, elem_ty);
    }
}

fn emit_while_stmt(
    code: &mut Vec<u8>,
    parts: WhileParts<'_>,
    scope: LoopScope<'_>,
    ctx: &mut EmitCtx<'_>,
) {
    if scope.allow_versioning {
        if let Some(loop_guard) = &parts.facts.guard {
            match loop_guard {
                LoopGuard::ArrayLen(bg) => {
                    for (idx, &other) in bg.guarded_arrays.iter().enumerate() {
                        emit_array_len_i32(code, other, ctx);
                        emit_array_len_i32(code, bg.limit, ctx);
                        code.push(0x4f); // i32.ge_u
                        if idx > 0 {
                            code.push(0x71); // i32.and
                        }
                    }
                }
                LoopGuard::ConstLens(cgs) => {
                    for (idx, cg) in cgs.iter().enumerate() {
                        if let Ok(min_u32) = u32::try_from(cg.min_len) {
                            emit_array_len_i32(code, cg.array, ctx);
                            i32_const(code, min_u32);
                            code.push(0x4f); // i32.ge_u
                        } else {
                            i32_const(code, 0);
                        }
                        if idx > 0 {
                            code.push(0x71); // i32.and
                        }
                    }
                }
            }
            code.push(0x04);
            code.push(VOID);
            emit_while_loop(
                code,
                WhileParts {
                    cond_stmts: parts.cond_stmts,
                    cond: parts.cond,
                    body: parts.body,
                    facts: parts.facts,
                },
                LoopScope {
                    guard: Some(loop_guard),
                    allow_versioning: false,
                    loop_depth: None,
                },
                ctx,
            );
            code.push(0x05);
            emit_while_loop(
                code,
                parts,
                LoopScope {
                    guard: scope.guard,
                    allow_versioning: false,
                    loop_depth: None,
                },
                ctx,
            );
            code.push(0x0b);
            return;
        }
    }
    emit_while_loop(code, parts, scope, ctx);
}

fn emit_stmts_with(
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
            Stmt::Background { color } => emit_draw_background(code, *color, ctx),
            Stmt::Stroke { color, width } => emit_draw_stroke(code, *color, *width, ctx),
            Stmt::Fill { color } => emit_draw_fill(code, *color, ctx),
            Stmt::Circle { cx, cy, r } => emit_draw_circle(code, [*cx, *cy, *r], ctx),
            Stmt::Polygon { xs, ys } => emit_draw_polygon(code, *xs, *ys, ctx),
            Stmt::Frame { ms } => emit_draw_frame(code, *ms, ctx),
            Stmt::WriteBin { kind, value } => emit_write_bin(code, *kind, *value, ctx),
            Stmt::WriteFlush => emit_write_flush(code),
        }
    }
}
