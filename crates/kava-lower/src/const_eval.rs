use std::collections::BTreeMap;

use kava_check::ModuleConstOrigin;
use kava_vocab::{Id, IntegerType, PrimaryMap, ScalarType, Trap, HEAP_BUDGET, STRING_HEADER_BYTES};

use crate::const_eval_exec::Flow;
use crate::const_eval_ops::{
    check_output_foldable, check_slot_word_foldable, EvalAbort, EvalVal, Refusal, SlotWord,
    CONST_EVAL_STEP_BUDGET,
};
use crate::{
    ArrayGlobalId, ArrayRef, GlobalId, LowerFunc, LowerProgram, Op, SlotArrayGlobalId,
    SlotArrayLayout, SlotArrayRef, SlotGlobalId, SlotRef, Stmt, ValueId, Var,
};

pub(crate) enum TopStmtKind {
    Bind(Vec<GlobalId>),
    BindSlot(SlotGlobalId),
    InitArray(Vec<(ArrayGlobalId, ScalarType)>),
    InitSlotArray(SlotArrayGlobalId, SlotArrayLayout),
    Other,
}

pub(crate) struct TopStmtSpan {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) kind: TopStmtKind,
    pub(crate) temp_globals: Vec<GlobalId>,
    pub(crate) temp_slot_globals: Vec<SlotGlobalId>,
    pub(crate) module_idx: Option<usize>,
}

#[derive(Copy, Clone)]
pub(crate) struct AllowedTargets<'a> {
    pub(crate) globals: &'a [GlobalId],
    pub(crate) temp_globals: &'a [GlobalId],
    pub(crate) slot_globals: &'a [SlotGlobalId],
    pub(crate) temp_slot_globals: &'a [SlotGlobalId],
    pub(crate) init_slot_array: Option<SlotArrayGlobalId>,
}

impl AllowedTargets<'_> {
    pub(crate) const EMPTY: Self = Self {
        globals: &[],
        temp_globals: &[],
        slot_globals: &[],
        temp_slot_globals: &[],
        init_slot_array: None,
    };
}

pub(crate) struct EvalArray {
    pub(crate) elem_ty: ScalarType,
    pub(crate) elems: Vec<EvalVal>,
    pub(crate) initialized: bool,
}

pub(crate) struct EvalSlotArray {
    pub(crate) layout: SlotArrayLayout,
    pub(crate) elems: Vec<Vec<SlotWord>>,
    pub(crate) initialized: bool,
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) enum SlotLoc {
    Global(SlotGlobalId, u32),
    Stack(usize, u32),
}

pub(crate) struct Frame {
    pub(crate) values: Vec<Option<EvalVal>>,
    pub(crate) value_is_f64: Vec<bool>,
    pub(crate) locals: Vec<Option<EvalVal>>,
    pub(crate) array_params: Vec<Option<ArrayGlobalId>>,
    pub(crate) slot_local_base: usize,
    pub(crate) slot_params: Vec<Option<SlotLoc>>,
    pub(crate) slot_array_params: Vec<Option<SlotArrayGlobalId>>,
    pub(crate) ret_slot: Option<SlotLoc>,
}

pub(crate) struct EvalState<'a> {
    pub(crate) funcs: &'a [LowerFunc],
    pub(crate) enum_tables: &'a [Vec<String>],
    pub(crate) global_types: &'a [ScalarType],
    pub(crate) is_func_local_array: &'a [bool],
    pub(crate) is_func_local_slot_array: &'a [bool],
    pub(crate) strings: Vec<String>,
    pub(crate) str_map: BTreeMap<String, u32>,
    pub(crate) globals: Vec<Option<EvalVal>>,
    pub(crate) arrays: Vec<EvalArray>,
    pub(crate) slot_globals: PrimaryMap<SlotGlobalId, Vec<SlotWord>>,
    pub(crate) slot_global_init: PrimaryMap<SlotGlobalId, bool>,
    pub(crate) slot_stack: Vec<Vec<SlotWord>>,
    pub(crate) slot_stack_words: usize,
    pub(crate) slot_arrays: PrimaryMap<SlotArrayGlobalId, EvalSlotArray>,
    pub(crate) heap_bytes: u64,
    pub(crate) steps: u64,
    pub(crate) depth: u32,
}

impl<'a> EvalState<'a> {
    fn new(
        program: &'a LowerProgram,
        is_func_local_array: &'a [bool],
        is_func_local_slot_array: &'a [bool],
    ) -> Self {
        let mut str_map = BTreeMap::new();
        for (i, s) in program.strings.iter().enumerate() {
            if let Ok(idx) = u32::try_from(i) {
                str_map.entry(s.clone()).or_insert(idx);
            }
        }
        let mut arrays = Vec::with_capacity(program.array_count);
        for &is_local in is_func_local_array {
            arrays.push(EvalArray {
                elem_ty: ScalarType::Int(IntegerType::U8),
                elems: Vec::new(),
                initialized: is_local,
            });
        }
        let mut slot_globals = PrimaryMap::new();
        let mut slot_global_init = PrimaryMap::new();
        for (_, &words) in program.slot_global_words.iter() {
            slot_globals.push(vec![SlotWord::ZERO; words as usize]);
            slot_global_init.push(false);
        }
        let mut slot_arrays = PrimaryMap::new();
        for ((_, &layout), &is_local) in program
            .slot_array_layouts
            .iter()
            .zip(is_func_local_slot_array)
        {
            slot_arrays.push(EvalSlotArray {
                layout,
                elems: Vec::new(),
                initialized: is_local,
            });
        }
        Self {
            funcs: &program.funcs,
            enum_tables: &program.enum_tables,
            global_types: &program.global_types,
            is_func_local_array,
            is_func_local_slot_array,
            strings: program.strings.clone(),
            str_map,
            globals: vec![None; program.global_types.len()],
            arrays,
            slot_globals,
            slot_global_init,
            slot_stack: Vec::new(),
            slot_stack_words: 0,
            slot_arrays,
            heap_bytes: 0,
            steps: 0,
            depth: 0,
        }
    }

    fn rollback_span(&mut self, kind: &TopStmtKind, temp_slots: &[SlotGlobalId]) {
        self.clear_scratch_arrays();
        self.slot_stack.clear();
        self.slot_stack_words = 0;
        for &sg in temp_slots {
            self.slot_globals.get_mut(sg).fill(SlotWord::ZERO);
            *self.slot_global_init.get_mut(sg) = false;
        }
        match kind {
            TopStmtKind::BindSlot(sg) => {
                self.slot_globals.get_mut(*sg).fill(SlotWord::ZERO);
                *self.slot_global_init.get_mut(*sg) = false;
            }
            TopStmtKind::InitSlotArray(sid, _) => {
                let arr = self.slot_arrays.get_mut(*sid);
                arr.elems.clear();
                arr.initialized = false;
            }
            TopStmtKind::Bind(_) | TopStmtKind::InitArray(_) | TopStmtKind::Other => {}
        }
    }

    pub(crate) fn tick(&mut self) -> Result<(), EvalAbort> {
        self.steps += 1;
        if self.steps > CONST_EVAL_STEP_BUDGET {
            Err(EvalAbort::StepBudget)
        } else {
            Ok(())
        }
    }

    pub(crate) fn charge_heap(&mut self, bytes: u64) -> Result<(), EvalAbort> {
        let next = self.heap_bytes.saturating_add(bytes);
        if next > HEAP_BUDGET {
            Err(EvalAbort::Trapped(Trap::OutOfMemory))
        } else {
            self.heap_bytes = next;
            Ok(())
        }
    }

    pub(crate) fn intern_string(
        &mut self,
        s: String,
        charge_runtime_heap: bool,
    ) -> Result<u32, EvalAbort> {
        if charge_runtime_heap && !s.is_empty() {
            let cost = STRING_HEADER_BYTES.saturating_add(s.len() as u64);
            self.charge_heap(cost)?;
        }
        if let Some(&idx) = self.str_map.get(&s) {
            return Ok(idx);
        }
        let idx = u32::try_from(self.strings.len()).map_err(|_| EvalAbort::StringTooLarge)?;
        self.strings.push(s.clone());
        self.str_map.insert(s, idx);
        Ok(idx)
    }

    pub(crate) fn read_val(&self, frame: &Frame, v: ValueId) -> Result<EvalVal, EvalAbort> {
        frame.values[v.index()].ok_or(EvalAbort::Impure("uninitialized value in const eval"))
    }

    pub(crate) fn read_bits(&self, frame: &Frame, v: ValueId) -> Result<u64, EvalAbort> {
        match self.read_val(frame, v)? {
            EvalVal::Bits(b) => Ok(b),
            EvalVal::Str(_) | EvalVal::Array(_) | EvalVal::SlotArray(_) => {
                Err(EvalAbort::Impure("non-scalar value in scalar op"))
            }
        }
    }

    pub(crate) fn read_str(&self, frame: &Frame, v: ValueId) -> Result<u32, EvalAbort> {
        match self.read_val(frame, v)? {
            EvalVal::Str(idx) => Ok(idx),
            EvalVal::Bits(_) | EvalVal::Array(_) | EvalVal::SlotArray(_) => {
                Err(EvalAbort::Impure("non-string value in string op"))
            }
        }
    }

    pub(crate) fn resolve_array(
        &self,
        frame: &Frame,
        aref: ArrayRef,
    ) -> Result<ArrayGlobalId, EvalAbort> {
        match aref {
            ArrayRef::Global(g) => Ok(g),
            ArrayRef::Param(p) => frame.array_params[p.index()]
                .ok_or(EvalAbort::Impure("missing array parameter in const eval")),
        }
    }

    pub(crate) fn resolve_slot_array(
        &self,
        frame: &Frame,
        sref: SlotArrayRef,
    ) -> Result<SlotArrayGlobalId, EvalAbort> {
        match sref {
            SlotArrayRef::Global(g) => Ok(g),
            SlotArrayRef::Param(p) => frame.slot_array_params[p.index()]
                .ok_or(EvalAbort::Impure("missing slot array parameter in const eval")),
        }
    }

    pub(crate) fn resolve_slot(
        &self,
        frame: &Frame,
        sref: SlotRef,
        extra_off: u32,
    ) -> Result<SlotLoc, EvalAbort> {
        match sref {
            SlotRef::Global(g) => Ok(SlotLoc::Global(g, extra_off)),
            SlotRef::Local(l) => Ok(SlotLoc::Stack(frame.slot_local_base + l.index(), extra_off)),
            SlotRef::Param(p) => match frame.slot_params[p.index()] {
                Some(SlotLoc::Global(g, off)) => Ok(SlotLoc::Global(g, off + extra_off)),
                Some(SlotLoc::Stack(idx, off)) => Ok(SlotLoc::Stack(idx, off + extra_off)),
                None => Err(EvalAbort::Impure("missing slot parameter in const eval")),
            },
            SlotRef::Ret => match frame.ret_slot {
                Some(SlotLoc::Global(g, off)) => Ok(SlotLoc::Global(g, off + extra_off)),
                Some(SlotLoc::Stack(idx, off)) => Ok(SlotLoc::Stack(idx, off + extra_off)),
                None => Err(EvalAbort::Impure("missing ret slot in const eval")),
            },
        }
    }

    pub(crate) fn read_slot_slice(&self, loc: SlotLoc, len: usize) -> Result<Vec<SlotWord>, EvalAbort> {
        match loc {
            SlotLoc::Global(g, off) => {
                if !*self.slot_global_init.get(g) {
                    return Err(EvalAbort::Impure(
                        "reads non-constant slot global in const initializer",
                    ));
                }
                let start = off as usize;
                let buf = self.slot_globals.get(g);
                buf.get(start..start + len)
                    .map(|s| s.to_vec())
                    .ok_or(EvalAbort::Impure("slot global slice out of bounds"))
            }
            SlotLoc::Stack(idx, off) => {
                let start = off as usize;
                let buf = self
                    .slot_stack
                    .get(idx)
                    .ok_or(EvalAbort::Impure("slot stack index out of bounds"))?;
                buf.get(start..start + len)
                    .map(|s| s.to_vec())
                    .ok_or(EvalAbort::Impure("slot stack slice out of bounds"))
            }
        }
    }

    pub(crate) fn write_slot_slice(
        &mut self,
        loc: SlotLoc,
        words: &[SlotWord],
        allowed: AllowedTargets<'_>,
    ) -> Result<(), EvalAbort> {
        match loc {
            SlotLoc::Global(g, off) => {
                let permitted = self.depth == 0
                    && (allowed.slot_globals.contains(&g)
                        || allowed.temp_slot_globals.contains(&g));
                if !permitted {
                    return Err(EvalAbort::Impure(
                        "writes unexpected slot global in const initializer",
                    ));
                }
                let start = off as usize;
                let buf = self.slot_globals.get_mut(g);
                let dst = buf
                    .get_mut(start..start + words.len())
                    .ok_or(EvalAbort::Impure("slot global write out of bounds"))?;
                dst.copy_from_slice(words);
                *self.slot_global_init.get_mut(g) = true;
                Ok(())
            }
            SlotLoc::Stack(idx, off) => {
                let start = off as usize;
                let buf = self
                    .slot_stack
                    .get_mut(idx)
                    .ok_or(EvalAbort::Impure("slot stack index out of bounds"))?;
                let dst = buf
                    .get_mut(start..start + words.len())
                    .ok_or(EvalAbort::Impure("slot stack write out of bounds"))?;
                dst.copy_from_slice(words);
                Ok(())
            }
        }
    }

    fn clear_scratch_arrays(&mut self) {
        for (i, &is_local) in self.is_func_local_array.iter().enumerate() {
            if is_local {
                let arr = &mut self.arrays[i];
                let freed = (arr.elems.len() as u64) * u64::from(arr.elem_ty.byte_size());
                arr.elems.clear();
                self.heap_bytes = self.heap_bytes.saturating_sub(freed);
            }
        }
        for (i, &is_local) in self.is_func_local_slot_array.iter().enumerate() {
            if is_local {
                let sid = SlotArrayGlobalId::from_index(i);
                let arr = self.slot_arrays.get_mut(sid);
                let freed = (arr.elems.len() as u64) * u64::from(arr.layout.elem_byte_size);
                arr.elems.clear();
                self.heap_bytes = self.heap_bytes.saturating_sub(freed);
            }
        }
        self.slot_stack.clear();
    }

    fn rollback_strings(&mut self, saved_len: usize) {
        while self.strings.len() > saved_len {
            if let Some(s) = self.strings.pop() {
                self.str_map.remove(&s);
            }
        }
    }
}

fn emit_const_def(
    val: EvalVal,
    ty: ScalarType,
    main_value_types: &mut Vec<ScalarType>,
    out: &mut Vec<Stmt>,
) -> Result<ValueId, EvalAbort> {
    let op = match val {
        EvalVal::Bits(b) => Op::ConstBits(b),
        EvalVal::Str(idx) => Op::ConstString(idx),
        EvalVal::Array(_) | EvalVal::SlotArray(_) => {
            return Err(EvalAbort::Impure("array handle as scalar constant"))
        }
    };
    let vid = ValueId::from_index(main_value_types.len());
    main_value_types.push(ty);
    out.push(Stmt::Def(vid, op));
    Ok(vid)
}

fn emit_const_slot_writes(
    dst: SlotRef,
    words: &[SlotWord],
    main_value_types: &mut Vec<ScalarType>,
    out: &mut Vec<Stmt>,
) -> Result<(), EvalAbort> {
    let len = u32::try_from(words.len()).expect("slot words fit u32");
    out.push(Stmt::SlotZero {
        dst,
        offset: 0,
        len,
    });
    for (i, &w) in words.iter().enumerate() {
        if matches!(w.val, EvalVal::Bits(0)) {
            continue;
        }
        let ty = if w.is_f64 {
            ScalarType::F64
        } else {
            ScalarType::Int(IntegerType::U64)
        };
        let vid = emit_const_def(w.val, ty, main_value_types, out)?;
        out.push(Stmt::SlotSetWord {
            dst,
            offset: u32::try_from(i).expect("word offset fits u32"),
            value: vid,
        });
    }
    Ok(())
}

pub(crate) fn eval_const_prefix(
    program: &mut LowerProgram,
    prefix_inits_end: usize,
    spans: &[TopStmtSpan],
    module_consts: &[ModuleConstOrigin],
    is_func_local_array: &[bool],
    is_func_local_slot_array: &[bool],
) -> Result<(), Refusal> {
    if spans.is_empty() {
        return Ok(());
    }
    let old_stmts = std::mem::take(&mut program.stmts);
    let mut new_stmts: Vec<Stmt> = Vec::with_capacity(old_stmts.len());
    new_stmts.extend_from_slice(&old_stmts[..prefix_inits_end]);

    let mut state = EvalState::new(program, is_func_local_array, is_func_local_slot_array);
    let mut main_frame = Frame {
        values: vec![None; program.main_value_types.len()],
        value_is_f64: program
            .main_value_types
            .iter()
            .map(|ty| ty.is_f64())
            .collect(),
        locals: Vec::new(),
        array_params: Vec::new(),
        slot_local_base: 0,
        slot_params: Vec::new(),
        slot_array_params: Vec::new(),
        ret_slot: None,
    };
    let mut new_value_types = program.main_value_types.clone();
    let mut extra_slot_globals: Vec<u32> = Vec::new();
    let base_slot_globals = program.slot_global_words.len();

    let mut stopped_at: Option<usize> = None;
    for span in spans {
        let span_slice = &old_stmts[span.start..span.end];
        let is_module_span = span.module_idx.is_some();
        let origin = span.module_idx.and_then(|i| module_consts.get(i));

        let saved_str_len = state.strings.len();
        let saved_heap = state.heap_bytes;

        let eval_res: Result<(), EvalAbort> = match &span.kind {
            TopStmtKind::Bind(globals) => {
                let allowed = AllowedTargets {
                    globals,
                    temp_globals: &span.temp_globals,
                    slot_globals: &[],
                    temp_slot_globals: &span.temp_slot_globals,
                    init_slot_array: None,
                };
                match state.eval_stmts(span_slice, &mut main_frame, allowed) {
                    Ok(Flow::Normal) => {
                        let mut check_ok = Ok(());
                        for &g in globals {
                            match state.globals[g.index()] {
                                Some(val) => {
                                    if let Err(e) = check_output_foldable(
                                        state.global_types[g.index()],
                                        val,
                                        &state.strings,
                                    ) {
                                        check_ok = Err(e);
                                        break;
                                    }
                                }
                                None => {
                                    check_ok = Err(EvalAbort::Impure("const binding not written"));
                                    break;
                                }
                            }
                        }
                        check_ok
                    }
                    Ok(Flow::Break | Flow::Continue | Flow::Return(_)) => {
                        Err(EvalAbort::Impure("control flow in const binding"))
                    }
                    Err(e) => Err(e),
                }
            }
            TopStmtKind::BindSlot(sg) => {
                let target = [*sg];
                let allowed = AllowedTargets {
                    globals: &[],
                    temp_globals: &span.temp_globals,
                    slot_globals: &target,
                    temp_slot_globals: &span.temp_slot_globals,
                    init_slot_array: None,
                };
                match state.eval_stmts(span_slice, &mut main_frame, allowed) {
                    Ok(Flow::Normal) => {
                        if !*state.slot_global_init.get(*sg) {
                            Err(EvalAbort::Impure("const slot binding not written"))
                        } else {
                            let mut check_ok = Ok(());
                            for &w in state.slot_globals.get(*sg) {
                                if let Err(e) = check_slot_word_foldable(w, &state.strings) {
                                    check_ok = Err(e);
                                    break;
                                }
                            }
                            check_ok
                        }
                    }
                    Ok(Flow::Break | Flow::Continue | Flow::Return(_)) => {
                        Err(EvalAbort::Impure("control flow in const slot binding"))
                    }
                    Err(e) => Err(e),
                }
            }
            TopStmtKind::InitArray(cols) => {
                let allowed = AllowedTargets {
                    globals: &[],
                    temp_globals: &span.temp_globals,
                    slot_globals: &[],
                    temp_slot_globals: &span.temp_slot_globals,
                    init_slot_array: None,
                };
                match state.eval_stmts(span_slice, &mut main_frame, allowed) {
                    Ok(Flow::Normal) => {
                        let mut check_ok = Ok(());
                        for &(aid, sty) in cols {
                            let arr = &state.arrays[aid.index()];
                            if !arr.initialized {
                                check_ok = Err(EvalAbort::Impure("const array not initialized"));
                                break;
                            }
                            for &val in &arr.elems {
                                if let Err(e) = check_output_foldable(sty, val, &state.strings) {
                                    check_ok = Err(e);
                                    break;
                                }
                            }
                            if check_ok.is_err() {
                                break;
                            }
                        }
                        check_ok
                    }
                    Ok(Flow::Break | Flow::Continue | Flow::Return(_)) => {
                        Err(EvalAbort::Impure("control flow in const array"))
                    }
                    Err(e) => Err(e),
                }
            }
            TopStmtKind::InitSlotArray(sid, _) => {
                let allowed = AllowedTargets {
                    globals: &[],
                    temp_globals: &span.temp_globals,
                    slot_globals: &[],
                    temp_slot_globals: &span.temp_slot_globals,
                    init_slot_array: Some(*sid),
                };
                match state.eval_stmts(span_slice, &mut main_frame, allowed) {
                    Ok(Flow::Normal) => {
                        let arr = state.slot_arrays.get(*sid);
                        if !arr.initialized {
                            Err(EvalAbort::Impure("const slot array not initialized"))
                        } else {
                            let mut check_ok = Ok(());
                            for elem in &arr.elems {
                                for &w in elem {
                                    if let Err(e) = check_slot_word_foldable(w, &state.strings) {
                                        check_ok = Err(e);
                                        break;
                                    }
                                }
                                if check_ok.is_err() {
                                    break;
                                }
                            }
                            check_ok
                        }
                    }
                    Ok(Flow::Break | Flow::Continue | Flow::Return(_)) => {
                        Err(EvalAbort::Impure("control flow in const slot array"))
                    }
                    Err(e) => Err(e),
                }
            }
            TopStmtKind::Other => {
                stopped_at = Some(span.start);
                break;
            }
        };

        match eval_res {
            Ok(()) => {
                let mut staged_stmts = Vec::new();
                let mut staged_types = new_value_types.clone();
                let mut staged_extra_slots = extra_slot_globals.clone();
                let emit_ok: Result<(), EvalAbort> = match &span.kind {
                    TopStmtKind::Bind(globals) => {
                        let mut res = Ok(());
                        for &g in globals {
                            match state.globals[g.index()] {
                                Some(val) => {
                                    let ty = state.global_types[g.index()];
                                    match emit_const_def(
                                        val,
                                        ty,
                                        &mut staged_types,
                                        &mut staged_stmts,
                                    ) {
                                        Ok(vid) => {
                                            staged_stmts.push(Stmt::StoreVar(Var::Global(g), vid))
                                        }
                                        Err(e) => {
                                            res = Err(e);
                                            break;
                                        }
                                    }
                                }
                                None => {
                                    res = Err(EvalAbort::Impure("const binding missing"));
                                    break;
                                }
                            }
                        }
                        res
                    }
                    TopStmtKind::BindSlot(sg) => emit_const_slot_writes(
                        SlotRef::Global(*sg),
                        state.slot_globals.get(*sg),
                        &mut staged_types,
                        &mut staged_stmts,
                    ),
                    TopStmtKind::InitArray(cols) => {
                        let mut res = Ok(());
                        let mut col_vids: Vec<(ArrayGlobalId, ScalarType, Vec<ValueId>)> =
                            Vec::with_capacity(cols.len());
                        for &(aid, sty) in cols {
                            let elems = state.arrays[aid.index()].elems.clone();
                            let mut vids = Vec::with_capacity(elems.len());
                            for val in elems {
                                match emit_const_def(
                                    val,
                                    sty,
                                    &mut staged_types,
                                    &mut staged_stmts,
                                ) {
                                    Ok(vid) => vids.push(vid),
                                    Err(e) => {
                                        res = Err(e);
                                        break;
                                    }
                                }
                            }
                            if res.is_err() {
                                break;
                            }
                            col_vids.push((aid, sty, vids));
                        }
                        if res.is_ok() {
                            for (aid, elem_ty, elements) in col_vids {
                                staged_stmts.push(Stmt::InitArray {
                                    id: aid,
                                    elem_ty,
                                    elements,
                                });
                            }
                        }
                        res
                    }
                    TopStmtKind::InitSlotArray(sid, layout) => {
                        let elems = state.slot_arrays.get(*sid).elems.clone();
                        staged_stmts.push(Stmt::InitSlotArray {
                            id: *sid,
                            layout: *layout,
                        });
                        let mut res = Ok(());
                        if !elems.is_empty() {
                            let tmp_id = SlotGlobalId::from_index(
                                base_slot_globals + staged_extra_slots.len(),
                            );
                            staged_extra_slots.push(layout.elem_words);
                            for elem in &elems {
                                if let Err(e) = emit_const_slot_writes(
                                    SlotRef::Global(tmp_id),
                                    elem,
                                    &mut staged_types,
                                    &mut staged_stmts,
                                ) {
                                    res = Err(e);
                                    break;
                                }
                                staged_stmts.push(Stmt::SlotArrayPush {
                                    array: SlotArrayRef::Global(*sid),
                                    layout: *layout,
                                    src: SlotRef::Global(tmp_id),
                                    src_off: 0,
                                });
                            }
                        }
                        res
                    }
                    TopStmtKind::Other => Ok(()),
                };
                match emit_ok {
                    Ok(()) => {
                        new_value_types = staged_types;
                        extra_slot_globals = staged_extra_slots;
                        new_stmts.extend(staged_stmts);
                    }
                    Err(abort) => {
                        state.rollback_span(&span.kind, &span.temp_slot_globals);
                        state.rollback_strings(saved_str_len);
                        state.heap_bytes = saved_heap;
                        if let Some(orig) = origin {
                            if orig.module.is_some() {
                                program.stmts = old_stmts;
                                return Err(Refusal {
                                    module: orig.module.clone(),
                                    name: orig.name.clone(),
                                    line: orig.line,
                                    column: orig.column,
                                    reason: abort.reason(),
                                });
                            }
                            new_stmts.extend_from_slice(span_slice);
                        } else {
                            stopped_at = Some(span.start);
                            break;
                        }
                    }
                }
            }
            Err(EvalAbort::NanOutput | EvalAbort::StringTooLarge) => {
                state.rollback_span(&span.kind, &span.temp_slot_globals);
                if is_module_span {
                    new_stmts.extend_from_slice(span_slice);
                } else {
                    state.rollback_strings(saved_str_len);
                    state.heap_bytes = saved_heap;
                    stopped_at = Some(span.start);
                    break;
                }
            }
            Err(abort) => {
                state.rollback_span(&span.kind, &span.temp_slot_globals);
                state.rollback_strings(saved_str_len);
                state.heap_bytes = saved_heap;
                if let Some(orig) = origin {
                    if orig.module.is_some() {
                        program.stmts = old_stmts;
                        return Err(Refusal {
                            module: orig.module.clone(),
                            name: orig.name.clone(),
                            line: orig.line,
                            column: orig.column,
                            reason: abort.reason(),
                        });
                    }
                    new_stmts.extend_from_slice(span_slice);
                } else {
                    stopped_at = Some(span.start);
                    break;
                }
            }
        }
    }

    if let Some(rest_start) = stopped_at {
        new_stmts.extend_from_slice(&old_stmts[rest_start..]);
    }
    let final_strings = state.strings;
    for words in extra_slot_globals {
        program.slot_global_words.push(words);
    }
    program.strings = final_strings;
    program.main_value_types = new_value_types;
    program.stmts = new_stmts;
    Ok(())
}
