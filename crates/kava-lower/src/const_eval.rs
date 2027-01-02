use std::collections::BTreeMap;

use kava_check::ModuleConstOrigin;
use kava_vocab::{Id, IntegerType, ScalarType, Trap, HEAP_BUDGET, STRING_HEADER_BYTES};

use crate::const_eval_exec::Flow;
use crate::const_eval_ops::{
    check_output_foldable, EvalAbort, EvalVal, Refusal, CONST_EVAL_STEP_BUDGET,
};
use crate::{
    ArrayGlobalId, ArrayRef, GlobalId, LowerFunc, LowerProgram, Op, Stmt, ValueId, Var,
};

pub(crate) enum TopStmtKind {
    Bind(Vec<GlobalId>),
    InitArray(Vec<(ArrayGlobalId, ScalarType)>),
    Other,
}

pub(crate) struct TopStmtSpan {
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) kind: TopStmtKind,
    pub(crate) temp_globals: Vec<GlobalId>,
    pub(crate) module_idx: Option<usize>,
}

pub(crate) struct EvalArray {
    pub(crate) elem_ty: ScalarType,
    pub(crate) elems: Vec<EvalVal>,
    pub(crate) initialized: bool,
}

pub(crate) struct Frame {
    pub(crate) values: Vec<Option<EvalVal>>,
    pub(crate) locals: Vec<Option<EvalVal>>,
    pub(crate) array_params: Vec<Option<ArrayGlobalId>>,
}

pub(crate) struct EvalState<'a> {
    pub(crate) funcs: &'a [LowerFunc],
    pub(crate) enum_tables: &'a [Vec<String>],
    pub(crate) global_types: &'a [ScalarType],
    pub(crate) is_func_local_array: &'a [bool],
    pub(crate) strings: Vec<String>,
    pub(crate) str_map: BTreeMap<String, u32>,
    pub(crate) globals: Vec<Option<EvalVal>>,
    pub(crate) arrays: Vec<EvalArray>,
    pub(crate) heap_bytes: u64,
    pub(crate) steps: u64,
    pub(crate) depth: u32,
}

impl<'a> EvalState<'a> {
    fn new(program: &'a LowerProgram, is_func_local_array: &'a [bool]) -> Self {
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
        Self {
            funcs: &program.funcs,
            enum_tables: &program.enum_tables,
            global_types: &program.global_types,
            is_func_local_array,
            strings: program.strings.clone(),
            str_map,
            globals: vec![None; program.global_types.len()],
            arrays,
            heap_bytes: 0,
            steps: 0,
            depth: 0,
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
            EvalVal::Str(_) | EvalVal::Array(_) => {
                Err(EvalAbort::Impure("non-scalar value in scalar op"))
            }
        }
    }

    pub(crate) fn read_str(&self, frame: &Frame, v: ValueId) -> Result<u32, EvalAbort> {
        match self.read_val(frame, v)? {
            EvalVal::Str(idx) => Ok(idx),
            EvalVal::Bits(_) | EvalVal::Array(_) => {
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

    fn clear_scratch_arrays(&mut self) {
        for (i, &is_local) in self.is_func_local_array.iter().enumerate() {
            if is_local {
                let arr = &mut self.arrays[i];
                let freed = (arr.elems.len() as u64) * u64::from(arr.elem_ty.byte_size());
                arr.elems.clear();
                self.heap_bytes = self.heap_bytes.saturating_sub(freed);
            }
        }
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
        EvalVal::Array(_) => return Err(EvalAbort::Impure("array handle as scalar constant")),
    };
    let vid = ValueId::from_index(main_value_types.len());
    main_value_types.push(ty);
    out.push(Stmt::Def(vid, op));
    Ok(vid)
}

pub(crate) fn eval_const_prefix(
    program: &mut LowerProgram,
    prefix_inits_end: usize,
    spans: &[TopStmtSpan],
    module_consts: &[ModuleConstOrigin],
    is_func_local_array: &[bool],
) -> Result<(), Refusal> {
    if spans.is_empty() {
        return Ok(());
    }
    let old_stmts = std::mem::take(&mut program.stmts);
    let mut new_stmts: Vec<Stmt> = Vec::with_capacity(old_stmts.len());
    new_stmts.extend_from_slice(&old_stmts[..prefix_inits_end]);

    let mut state = EvalState::new(program, is_func_local_array);
    let mut main_frame = Frame {
        values: vec![None; program.main_value_types.len()],
        locals: Vec::new(),
        array_params: Vec::new(),
    };
    let mut new_value_types = program.main_value_types.clone();

    let mut stopped_at: Option<usize> = None;
    for span in spans {
        let span_slice = &old_stmts[span.start..span.end];
        let is_module_span = span.module_idx.is_some();
        let origin = span.module_idx.and_then(|i| module_consts.get(i));

        let saved_str_len = state.strings.len();
        let saved_heap = state.heap_bytes;

        let eval_res: Result<(), EvalAbort> = match &span.kind {
            TopStmtKind::Bind(globals) => {
                match state.eval_stmts(span_slice, &mut main_frame, globals, &span.temp_globals) {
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
            TopStmtKind::InitArray(cols) => {
                match state.eval_stmts(span_slice, &mut main_frame, &[], &span.temp_globals) {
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
            TopStmtKind::Other => {
                stopped_at = Some(span.start);
                break;
            }
        };

        match eval_res {
            Ok(()) => {
                let mut staged_stmts = Vec::new();
                let mut staged_types = new_value_types.clone();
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
                    TopStmtKind::InitArray(cols) => {
                        // Emit all column element defs first, then all `InitArray`s
                        // immediately adjacent in original column order so
                        // `verify_soa_lockstep` stays satisfied.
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
                    TopStmtKind::Other => Ok(()),
                };
                match emit_ok {
                    Ok(()) => {
                        new_value_types = staged_types;
                        new_stmts.extend(staged_stmts);
                    }
                    Err(abort) => {
                        state.clear_scratch_arrays();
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
                // Leave NaN-producing consts (such as `math.kava`'s `0.0 / 0.0`)
                // and oversized dynamic strings (>256 B) unfolded for runtime
                // while retaining the evaluated value in `state.globals` for
                // downstream compile-time reads.
                state.clear_scratch_arrays();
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
                state.clear_scratch_arrays();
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
                    // Built-in `math.kava` fallback: keep original span untouched.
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
    program.strings = state.strings;
    program.main_value_types = new_value_types;
    program.stmts = new_stmts;
    Ok(())
}
