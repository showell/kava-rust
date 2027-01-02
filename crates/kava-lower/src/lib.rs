#![deny(dead_code, unused, unreachable_patterns)]

mod array_analysis;
mod arrays;
mod cond;
mod cond_eq;
mod const_eval;
mod const_eval_exec;
mod const_eval_ops;
mod facts;
mod facts_bounds;
mod fold;
mod fold_select;
mod inline;
mod inline_main;
mod inline_remap;
mod ir;
mod ir_slots;
mod layout;
mod lower_expr;
mod lower_match;
mod lower_slot;
mod lower_stmt;
mod prune;
mod prune_globals;
mod range;
mod verify;
mod verify_soa;

#[cfg(test)]
mod arrays_tests;
#[cfg(test)]
mod const_eval_tests;
#[cfg(test)]
mod facts_tests;
#[cfg(test)]
mod fold_tests;
#[cfg(test)]
mod inline_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod verify_tests;

pub use const_eval_ops::Refusal;
pub use facts::{LoopArrayUse, LoopBoundGuard, LoopConstGuard, LoopFacts, LoopGuard};
pub use ir::{
    visit_stmts, BoundsCheck, Cond, LowerArg, LowerFunc, LowerProgram, Op, OverflowCheck, Stmt,
    ToStringFmt, ValueFmt, ValueId,
};
pub use ir_slots::{
    LowerParam, SlotArrayGlobalId, SlotArrayLayout, SlotArrayParamId, SlotArrayRef, SlotGlobalId,
    SlotLocalId, SlotParamId, SlotRef,
};
pub use layout::SLOT_LEAF_THRESHOLD;
pub use verify::verify;
pub use kava_check::{
    ArrayGlobalId, ArrayParamId, ArrayRef, FuncId, GlobalId, LocalId, ParamSlot, Var,
};

use std::collections::{BTreeMap, BTreeSet};

use kava_check::{CheckedProgram, EnumDef, MatchBindId, RecordDef, Stmt as CheckedStmt};
use kava_vocab::{Id, PrimaryMap, ScalarType};

use crate::cond_eq::EqHelpers;
use crate::layout::{
    build_layouts, is_slot_type, leaf_scalar_types, slot_array_layout, type_word_count, EnumLayout,
    RecordLayout,
};
pub(crate) use crate::lower_expr::{lower_expr, lower_val};
pub(crate) use crate::lower_stmt::{emit_match_dispatch, lower_stmts};

#[derive(Default)]
pub(crate) struct StringPool {
    strings: Vec<String>,
    intern: BTreeMap<String, u32>,
}

impl StringPool {
    pub(crate) fn intern(&mut self, s: &str) -> u32 {
        if let Some(&id) = self.intern.get(s) {
            return id;
        }
        let id = u32::try_from(self.strings.len()).expect("string count fits u32");
        self.strings.push(s.to_owned());
        self.intern.insert(s.to_owned(), id);
        id
    }
}

pub(crate) enum LoweredGlobal {
    Flat(Vec<GlobalId>),
    Slot(SlotGlobalId),
}

pub(crate) enum LoweredLocal {
    Flat(Vec<LocalId>),
    Slot(SlotRef),
}

pub(crate) enum LoweredSlotVar {
    Flat,
    Slot(SlotRef),
}

pub(crate) enum LoweredArrayGlobal {
    Flat(Vec<ArrayGlobalId>),
    Slot(SlotArrayGlobalId, SlotArrayLayout),
}

pub(crate) enum LoweredArrayParam {
    Flat(Vec<ArrayParamId>),
    Slot(SlotArrayParamId, SlotArrayLayout),
}

pub(crate) enum LoweredArray {
    Flat(Vec<ArrayRef>),
    Slot(SlotArrayRef, SlotArrayLayout),
}

pub(crate) struct LowerTables<'a> {
    pub(crate) records: &'a [RecordDef],
    pub(crate) enums: &'a [EnumDef],
    pub(crate) layouts: &'a [RecordLayout],
    pub(crate) enum_layouts: &'a [EnumLayout],
    globals: &'a [LoweredGlobal],
    locals: &'a [LoweredLocal],
    array_globals: &'a [LoweredArrayGlobal],
    array_params: &'a [LoweredArrayParam],
}

impl LowerTables<'_> {
    pub(crate) fn var_slots(&self, var: Var) -> Vec<Var> {
        match var {
            Var::Global(g) => {
                let LoweredGlobal::Flat(ids) = &self.globals[g.index()] else {
                    unreachable!("var_slots called on slot global");
                };
                ids.iter().map(|&id| Var::Global(id)).collect()
            }
            Var::Local(l) => {
                let LoweredLocal::Flat(ids) = &self.locals[l.index()] else {
                    unreachable!("var_slots called on slot local");
                };
                ids.iter().map(|&id| Var::Local(id)).collect()
            }
        }
    }

    pub(crate) fn slot_var(&self, var: Var) -> LoweredSlotVar {
        match var {
            Var::Global(g) => match &self.globals[g.index()] {
                LoweredGlobal::Flat(_) => LoweredSlotVar::Flat,
                LoweredGlobal::Slot(sg) => LoweredSlotVar::Slot(SlotRef::Global(*sg)),
            },
            Var::Local(l) => match &self.locals[l.index()] {
                LoweredLocal::Flat(_) => LoweredSlotVar::Flat,
                LoweredLocal::Slot(s) => LoweredSlotVar::Slot(*s),
            },
        }
    }

    pub(crate) fn lowered_array(&self, array: ArrayRef) -> LoweredArray {
        match array {
            ArrayRef::Global(g) => match &self.array_globals[g.index()] {
                LoweredArrayGlobal::Flat(ids) => {
                    LoweredArray::Flat(ids.iter().map(|&id| ArrayRef::Global(id)).collect())
                }
                LoweredArrayGlobal::Slot(id, layout) => {
                    LoweredArray::Slot(SlotArrayRef::Global(*id), *layout)
                }
            },
            ArrayRef::Param(p) => match &self.array_params[p.index()] {
                LoweredArrayParam::Flat(ids) => {
                    LoweredArray::Flat(ids.iter().map(|&id| ArrayRef::Param(id)).collect())
                }
                LoweredArrayParam::Slot(id, layout) => {
                    LoweredArray::Slot(SlotArrayRef::Param(*id), *layout)
                }
            },
        }
    }

    pub(crate) fn array_slots(&self, array: ArrayRef) -> Vec<ArrayRef> {
        let LoweredArray::Flat(v) = self.lowered_array(array) else {
            unreachable!("array_slots called on slot array");
        };
        v
    }
}

pub(crate) enum VarFrame<'a> {
    Global(&'a mut Vec<ScalarType>, &'a mut PrimaryMap<SlotGlobalId, u32>),
    Local(&'a mut Vec<ScalarType>, &'a mut PrimaryMap<SlotLocalId, u32>),
}

impl VarFrame<'_> {
    pub(crate) fn global_count(&self) -> usize {
        match self {
            VarFrame::Global(v, _) => v.len(),
            VarFrame::Local(_, _) => 0,
        }
    }

    pub(crate) fn slot_global_count(&self) -> usize {
        match self {
            VarFrame::Global(_, s) => s.len(),
            VarFrame::Local(_, _) => 0,
        }
    }

    pub(crate) fn mint(&mut self, ty: ScalarType) -> Var {
        match self {
            VarFrame::Global(v, _) => {
                let id = GlobalId::from_index(v.len());
                v.push(ty);
                Var::Global(id)
            }
            VarFrame::Local(v, _) => {
                let id = LocalId::from_index(v.len());
                v.push(ty);
                Var::Local(id)
            }
        }
    }

    pub(crate) fn mint_slot(&mut self, words: u32) -> SlotRef {
        match self {
            VarFrame::Global(_, slots) => SlotRef::Global(slots.push(words)),
            VarFrame::Local(_, slots) => SlotRef::Local(slots.push(words)),
        }
    }
}

pub(crate) struct LowerCtx<'a, 'b> {
    pub(crate) tables: &'a LowerTables<'a>,
    pub(crate) strings: &'b mut StringPool,
    pub(crate) enum_tables: &'b mut Vec<Vec<String>>,
    pub(crate) bool_fmt_idx: &'b mut Option<u32>,
    pub(crate) eq_helpers: &'b mut EqHelpers,
    pub(crate) frame: VarFrame<'b>,
    pub(crate) values: &'b mut PrimaryMap<ValueId, ScalarType>,
    pub(crate) for_step: Option<(Var, kava_vocab::IntegerType)>,
    pub(crate) local_array_clears: &'a [(ArrayGlobalId, ScalarType)],
    pub(crate) local_slot_array_clears: &'a [(SlotArrayGlobalId, SlotArrayLayout)],
    pub(crate) match_binds: BTreeMap<MatchBindId, Vec<ValueId>>,
    pub(crate) match_slot_binds: BTreeMap<MatchBindId, (SlotRef, u32)>,
}

impl LowerCtx<'_, '_> {
    pub(crate) fn bool_enum_table(&mut self) -> u32 {
        if let Some(idx) = *self.bool_fmt_idx {
            return idx;
        }
        let idx = u32::try_from(self.enum_tables.len()).expect("enum table count fits u32");
        self.enum_tables
            .push(vec!["false".to_owned(), "true".to_owned()]);
        *self.bool_fmt_idx = Some(idx);
        idx
    }
}

pub fn run(program: &CheckedProgram) -> Result<LowerProgram, Refusal> {
    run_with_names(program).map(|(p, _)| p)
}

pub fn run_with_names(program: &CheckedProgram) -> Result<(LowerProgram, Vec<String>), Refusal> {
    let mut enum_tables: Vec<Vec<String>> = program
        .enums
        .iter()
        .map(|def| {
            def.variants
                .iter()
                .map(|v| format!("{}.{}", def.name, v.name))
                .collect()
        })
        .collect();
    let mut bool_fmt_idx: Option<u32> = None;
    let (layouts, enum_layouts) = build_layouts(&program.records, &program.enums);

    let mut global_types: Vec<ScalarType> = Vec::new();
    let mut slot_global_words: PrimaryMap<SlotGlobalId, u32> = PrimaryMap::new();
    let mut lowered_globals: Vec<LoweredGlobal> = Vec::with_capacity(program.global_types.len());
    for &ty in &program.global_types {
        if is_slot_type(ty, &layouts, &enum_layouts) {
            let words = type_word_count(ty, &layouts, &enum_layouts);
            lowered_globals.push(LoweredGlobal::Slot(slot_global_words.push(words)));
        } else {
            let leaf_tys = leaf_scalar_types(ty, &layouts, &enum_layouts);
            let mut slots = Vec::with_capacity(leaf_tys.len());
            for sty in leaf_tys {
                let id = GlobalId::from_index(global_types.len());
                global_types.push(sty);
                slots.push(id);
            }
            lowered_globals.push(LoweredGlobal::Flat(slots));
        }
    }

    let mut array_count: usize = 0;
    let mut slot_array_layouts: PrimaryMap<SlotArrayGlobalId, SlotArrayLayout> = PrimaryMap::new();
    let mut lowered_array_globals: Vec<LoweredArrayGlobal> =
        Vec::with_capacity(program.array_elem_types.len());
    let mut flat_array_global_slots: Vec<Vec<ArrayGlobalId>> = Vec::new();
    for &ty in &program.array_elem_types {
        if is_slot_type(ty, &layouts, &enum_layouts) {
            let layout = slot_array_layout(ty, &layouts, &enum_layouts);
            let sid = slot_array_layouts.push(layout);
            lowered_array_globals.push(LoweredArrayGlobal::Slot(sid, layout));
        } else {
            let leaf_count = leaf_scalar_types(ty, &layouts, &enum_layouts).len();
            let mut slots = Vec::with_capacity(leaf_count);
            for _ in 0..leaf_count {
                slots.push(ArrayGlobalId::from_index(array_count));
                array_count += 1;
            }
            flat_array_global_slots.push(slots.clone());
            lowered_array_globals.push(LoweredArrayGlobal::Flat(slots));
        }
    }

    let mut strings = StringPool::default();
    let mut eq_helpers = EqHelpers {
        base_func_id: program.funcs.len(),
        map: BTreeMap::new(),
        funcs: Vec::new(),
        names: Vec::new(),
    };
    let mut funcs = Vec::with_capacity(program.funcs.len());
    let mut func_array_param_slots: Vec<Vec<Vec<ArrayParamId>>> =
        Vec::with_capacity(program.funcs.len());
    let mut all_func_local_inits: Vec<(ArrayGlobalId, ScalarType)> = Vec::new();
    let mut all_func_local_slot_inits: Vec<(SlotArrayGlobalId, SlotArrayLayout)> = Vec::new();

    for func in &program.funcs {
        let scalar_param_set: BTreeSet<LocalId> = func
            .params
            .iter()
            .filter_map(|p| match *p {
                ParamSlot::Scalar(lid) => Some(lid),
                ParamSlot::Array(_) => None,
            })
            .collect();

        let mut local_types: Vec<ScalarType> = Vec::new();
        let mut slot_local_words: PrimaryMap<SlotLocalId, u32> = PrimaryMap::new();
        let mut slot_param_words: PrimaryMap<SlotParamId, u32> = PrimaryMap::new();
        let mut lowered_locals: Vec<LoweredLocal> = Vec::with_capacity(func.local_types.len());
        for (idx, &ty) in func.local_types.iter().enumerate() {
            let lid = LocalId::from_index(idx);
            if is_slot_type(ty, &layouts, &enum_layouts) {
                let words = type_word_count(ty, &layouts, &enum_layouts);
                if scalar_param_set.contains(&lid) {
                    let sp = slot_param_words.push(words);
                    lowered_locals.push(LoweredLocal::Slot(SlotRef::Param(sp)));
                } else {
                    let sl = slot_local_words.push(words);
                    lowered_locals.push(LoweredLocal::Slot(SlotRef::Local(sl)));
                }
            } else {
                let leaf_tys = leaf_scalar_types(ty, &layouts, &enum_layouts);
                let mut slots = Vec::with_capacity(leaf_tys.len());
                for sty in leaf_tys {
                    let id = LocalId::from_index(local_types.len());
                    local_types.push(sty);
                    slots.push(id);
                }
                lowered_locals.push(LoweredLocal::Flat(slots));
            }
        }

        let mut array_param_count: usize = 0;
        let mut slot_array_param_layouts: PrimaryMap<SlotArrayParamId, SlotArrayLayout> =
            PrimaryMap::new();
        let mut lowered_array_params: Vec<LoweredArrayParam> =
            Vec::with_capacity(func.array_param_types.len());
        let mut flat_array_param_slots: Vec<Vec<ArrayParamId>> = Vec::new();
        for &ty in &func.array_param_types {
            if is_slot_type(ty, &layouts, &enum_layouts) {
                let layout = slot_array_layout(ty, &layouts, &enum_layouts);
                let sp = slot_array_param_layouts.push(layout);
                lowered_array_params.push(LoweredArrayParam::Slot(sp, layout));
            } else {
                let leaf_count = leaf_scalar_types(ty, &layouts, &enum_layouts).len();
                let mut slots = Vec::with_capacity(leaf_count);
                for _ in 0..leaf_count {
                    slots.push(ArrayParamId::from_index(array_param_count));
                    array_param_count += 1;
                }
                flat_array_param_slots.push(slots.clone());
                lowered_array_params.push(LoweredArrayParam::Flat(slots));
            }
        }

        let mut params = Vec::new();
        for &p in &func.params {
            match p {
                ParamSlot::Scalar(lid) => match &lowered_locals[lid.index()] {
                    LoweredLocal::Flat(slots) => {
                        for &slot in slots {
                            params.push(LowerParam::Scalar(slot));
                        }
                    }
                    LoweredLocal::Slot(sref) => {
                        let SlotRef::Param(sp) = *sref else {
                            unreachable!("param local must map to SlotRef::Param");
                        };
                        params.push(LowerParam::Slot(sp));
                    }
                },
                ParamSlot::Array(aid) => match &lowered_array_params[aid.index()] {
                    LoweredArrayParam::Flat(slots) => {
                        for &slot in slots {
                            params.push(LowerParam::Array(slot));
                        }
                    }
                    LoweredArrayParam::Slot(sp, _) => params.push(LowerParam::SlotArray(*sp)),
                },
            }
        }

        let (ret_tys, ret_slot_words) = match func.ret_ty {
            Some(ty) => {
                if is_slot_type(ty, &layouts, &enum_layouts) {
                    (Vec::new(), Some(type_word_count(ty, &layouts, &enum_layouts)))
                } else {
                    (leaf_scalar_types(ty, &layouts, &enum_layouts), None)
                }
            }
            None => (Vec::new(), None),
        };

        let tables = LowerTables {
            records: &program.records,
            enums: &program.enums,
            layouts: &layouts,
            enum_layouts: &enum_layouts,
            globals: &lowered_globals,
            locals: &lowered_locals,
            array_globals: &lowered_array_globals,
            array_params: &lowered_array_params,
        };

        let mut func_local_clears: Vec<(ArrayGlobalId, ScalarType)> = Vec::new();
        let mut func_local_slot_clears: Vec<(SlotArrayGlobalId, SlotArrayLayout)> = Vec::new();
        for &(aid, elem_ty) in &func.local_arrays {
            match &lowered_array_globals[aid.index()] {
                LoweredArrayGlobal::Flat(slots) => {
                    let leaf_tys = leaf_scalar_types(elem_ty, &layouts, &enum_layouts);
                    assert_eq!(slots.len(), leaf_tys.len());
                    for (&gid, sty) in slots.iter().zip(leaf_tys) {
                        func_local_clears.push((gid, sty));
                    }
                }
                LoweredArrayGlobal::Slot(sid, layout) => {
                    func_local_slot_clears.push((*sid, *layout));
                }
            }
        }
        all_func_local_inits.extend_from_slice(&func_local_clears);
        all_func_local_slot_inits.extend_from_slice(&func_local_slot_clears);

        let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
        let mut body = Vec::new();
        {
            let mut ctx = LowerCtx {
                tables: &tables,
                strings: &mut strings,
                enum_tables: &mut enum_tables,
                bool_fmt_idx: &mut bool_fmt_idx,
                eq_helpers: &mut eq_helpers,
                frame: VarFrame::Local(&mut local_types, &mut slot_local_words),
                values: &mut values,
                for_step: None,
                local_array_clears: &func_local_clears,
                local_slot_array_clears: &func_local_slot_clears,
                match_binds: BTreeMap::new(),
                match_slot_binds: BTreeMap::new(),
            };
            lower_stmts(&func.body, &mut ctx, &mut body);
        }
        if func.ret_ty.is_none()
            && (!func_local_clears.is_empty() || !func_local_slot_clears.is_empty())
            && !matches!(body.last(), Some(Stmt::Return(_) | Stmt::Fail { .. }))
        {
            for &(gid, sty) in &func_local_clears {
                body.push(Stmt::ArrayClear {
                    array: ArrayRef::Global(gid),
                    elem_ty: sty,
                });
            }
            for &(sid, layout) in &func_local_slot_clears {
                body.push(Stmt::SlotArrayClear {
                    array: SlotArrayRef::Global(sid),
                    layout,
                });
            }
        }
        funcs.push(LowerFunc {
            params,
            local_types,
            array_param_count,
            ret_tys,
            value_types: values.iter().map(|(_, &ty)| ty).collect(),
            slot_local_words,
            slot_param_words,
            slot_array_param_layouts,
            ret_slot_words,
            body,
        });
        func_array_param_slots.push(flat_array_param_slots);
    }

    let main_tables = LowerTables {
        records: &program.records,
        enums: &program.enums,
        layouts: &layouts,
        enum_layouts: &enum_layouts,
        globals: &lowered_globals,
        locals: &[],
        array_globals: &lowered_array_globals,
        array_params: &[],
    };
    let mut main_values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
    let mut stmts = Vec::new();
    let mut is_func_local_array = vec![false; array_count];
    for &(gid, sty) in &all_func_local_inits {
        is_func_local_array[gid.index()] = true;
        stmts.push(Stmt::InitArray {
            id: gid,
            elem_ty: sty,
            elements: Vec::new(),
        });
    }
    let mut is_func_local_slot_array = vec![false; slot_array_layouts.len()];
    for &(sid, layout) in &all_func_local_slot_inits {
        is_func_local_slot_array[sid.index()] = true;
        stmts.push(Stmt::InitSlotArray { id: sid, layout });
    }

    let prefix_inits_end = stmts.len();
    let mut top_spans: Vec<const_eval::TopStmtSpan> = Vec::with_capacity(program.stmts.len());
    {
        let mut ctx = LowerCtx {
            tables: &main_tables,
            strings: &mut strings,
            enum_tables: &mut enum_tables,
            bool_fmt_idx: &mut bool_fmt_idx,
            eq_helpers: &mut eq_helpers,
            frame: VarFrame::Global(&mut global_types, &mut slot_global_words),
            values: &mut main_values,
            for_step: None,
            local_array_clears: &[],
            local_slot_array_clears: &[],
            match_binds: BTreeMap::new(),
            match_slot_binds: BTreeMap::new(),
        };
        for (idx, stmt) in program.stmts.iter().enumerate() {
            let start = stmts.len();
            let temp_start = ctx.frame.global_count();
            let temp_slot_start = ctx.frame.slot_global_count();
            let kind = match stmt {
                CheckedStmt::Bind(Var::Global(g), _) => match &lowered_globals[g.index()] {
                    LoweredGlobal::Flat(ids) => const_eval::TopStmtKind::Bind(ids.clone()),
                    LoweredGlobal::Slot(sg) => const_eval::TopStmtKind::BindSlot(*sg),
                },
                CheckedStmt::InitArray { id, elem_ty, .. } => {
                    match &lowered_array_globals[id.index()] {
                        LoweredArrayGlobal::Flat(slots) => {
                            let leaf_tys = leaf_scalar_types(*elem_ty, &layouts, &enum_layouts);
                            let cols = slots.iter().copied().zip(leaf_tys).collect();
                            const_eval::TopStmtKind::InitArray(cols)
                        }
                        LoweredArrayGlobal::Slot(sid, layout) => {
                            const_eval::TopStmtKind::InitSlotArray(*sid, *layout)
                        }
                    }
                }
                CheckedStmt::Bind(Var::Local(_), _)
                | CheckedStmt::Assign(_, _)
                | CheckedStmt::ArraySet { .. }
                | CheckedStmt::ArrayPush { .. }
                | CheckedStmt::ArrayPop { .. }
                | CheckedStmt::ArrayClear { .. }
                | CheckedStmt::While { .. }
                | CheckedStmt::ForRange { .. }
                | CheckedStmt::If { .. }
                | CheckedStmt::Match { .. }
                | CheckedStmt::Expect { .. }
                | CheckedStmt::Ensure { .. }
                | CheckedStmt::Fail { .. }
                | CheckedStmt::Return(_)
                | CheckedStmt::Break
                | CheckedStmt::Continue
                | CheckedStmt::CallVoid { .. }
                | CheckedStmt::Print { .. }
                | CheckedStmt::Line { .. }
                | CheckedStmt::WriteBin { .. }
                | CheckedStmt::WriteFlush => const_eval::TopStmtKind::Other,
            };
            lower_stmts(std::slice::from_ref(stmt), &mut ctx, &mut stmts);
            let end = stmts.len();
            let temp_end = ctx.frame.global_count();
            let temp_slot_end = ctx.frame.slot_global_count();
            let temp_globals = (temp_start..temp_end).map(GlobalId::from_index).collect();
            let temp_slot_globals = (temp_slot_start..temp_slot_end)
                .map(SlotGlobalId::from_index)
                .collect();
            let module_idx = if idx < program.module_consts.len() {
                Some(idx)
            } else {
                None
            };
            top_spans.push(const_eval::TopStmtSpan {
                start,
                end,
                kind,
                temp_globals,
                temp_slot_globals,
                module_idx,
            });
        }
    }

    let mut func_names: Vec<String> = (0..program.funcs.len())
        .map(|i| {
            program
                .func_names
                .get(i)
                .cloned()
                .unwrap_or_else(|| format!("func#{i}"))
        })
        .collect();
    func_names.extend(eq_helpers.names);
    funcs.extend(eq_helpers.funcs);
    func_array_param_slots.resize_with(funcs.len(), Vec::new);

    let mut lowered = LowerProgram {
        enum_tables,
        strings: strings.strings,
        global_types,
        array_count,
        slot_global_words,
        slot_array_layouts,
        funcs,
        exports: program.exports.clone(),
        main_value_types: main_values.iter().map(|(_, &ty)| ty).collect(),
        stmts,
    };
    const_eval::eval_const_prefix(
        &mut lowered,
        prefix_inits_end,
        &top_spans,
        &program.module_consts,
        &is_func_local_array,
        &is_func_local_slot_array,
    )?;
    fold::fold_const_globals(&mut lowered);
    inline::inline_small_funcs(&mut lowered);
    fold::fold_constants_fixpoint(&mut lowered);
    prune::prune_dead(&mut lowered, &mut func_array_param_slots, &mut func_names);
    arrays::optimize_fixed_arrays(&mut lowered);
    facts::analyze_program(&mut lowered);
    range::prove_ranges(&mut lowered);
    fold_select::fold_select_arith(&mut lowered);
    verify::verify(&lowered).unwrap_or_else(|e| panic!("kava-lower IR verification failed: {e}"));
    verify_soa::verify_soa_lockstep(&lowered, &flat_array_global_slots, &func_array_param_slots)
        .unwrap_or_else(|e| panic!("kava-lower SoA lockstep verification failed: {e}"));
    Ok((lowered, func_names))
}
