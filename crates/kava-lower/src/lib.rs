#![deny(dead_code, unused, unreachable_patterns)]

mod array_analysis;
mod arrays;
mod cond;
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
mod layout;
mod lower_expr;
mod lower_stmt;
mod prune;
mod range;
mod verify;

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
pub use verify::verify;
pub use kava_check::{
    ArrayGlobalId, ArrayParamId, ArrayRef, FuncId, GlobalId, LocalId, ParamSlot, Var,
};

use std::collections::BTreeMap;

use kava_check::{
    CheckedProgram, EnumDef, EnumId, MatchBindId, RecordDef, Stmt as CheckedStmt,
};
use kava_vocab::{Id, PrimaryMap, ScalarType};

use crate::layout::{build_layouts, leaf_scalar_types, EnumLayout, RecordLayout};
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

pub(crate) struct LowerTables<'a> {
    pub(crate) records: &'a [RecordDef],
    pub(crate) enums: &'a [EnumDef],
    pub(crate) layouts: &'a [RecordLayout],
    pub(crate) enum_layouts: &'a [EnumLayout],
    global_slots: &'a [Vec<GlobalId>],
    local_slots: &'a [Vec<LocalId>],
    array_global_slots: &'a [Vec<ArrayGlobalId>],
    array_param_slots: &'a [Vec<ArrayParamId>],
}

impl LowerTables<'_> {
    pub(crate) fn var_slots(&self, var: Var) -> Vec<Var> {
        match var {
            Var::Global(g) => self.global_slots[g.index()]
                .iter()
                .map(|&id| Var::Global(id))
                .collect(),
            Var::Local(l) => self.local_slots[l.index()]
                .iter()
                .map(|&id| Var::Local(id))
                .collect(),
        }
    }

    pub(crate) fn array_slots(&self, array: ArrayRef) -> Vec<ArrayRef> {
        match array {
            ArrayRef::Global(g) => self.array_global_slots[g.index()]
                .iter()
                .map(|&id| ArrayRef::Global(id))
                .collect(),
            ArrayRef::Param(p) => self.array_param_slots[p.index()]
                .iter()
                .map(|&id| ArrayRef::Param(id))
                .collect(),
        }
    }
}

pub(crate) enum VarFrame<'a> {
    Global(&'a mut Vec<ScalarType>),
    Local(&'a mut Vec<ScalarType>),
}

pub(crate) struct EqHelpers {
    pub(crate) base_func_id: usize,
    pub(crate) map: BTreeMap<EnumId, FuncId>,
    pub(crate) funcs: Vec<LowerFunc>,
}

impl VarFrame<'_> {
    pub(crate) fn global_count(&self) -> usize {
        match self {
            VarFrame::Global(v) => v.len(),
            VarFrame::Local(_) => 0,
        }
    }

    pub(crate) fn mint(&mut self, ty: ScalarType) -> Var {
        match self {
            VarFrame::Global(v) => {
                let id = GlobalId::from_index(v.len());
                v.push(ty);
                Var::Global(id)
            }
            VarFrame::Local(v) => {
                let id = LocalId::from_index(v.len());
                v.push(ty);
                Var::Local(id)
            }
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
    pub(crate) match_binds: BTreeMap<MatchBindId, Vec<ValueId>>,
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
    let mut global_slots: Vec<Vec<GlobalId>> = Vec::with_capacity(program.global_types.len());
    for &ty in &program.global_types {
        let leaf_tys = leaf_scalar_types(ty, &layouts, &enum_layouts);
        let mut slots = Vec::with_capacity(leaf_tys.len());
        for sty in leaf_tys {
            let id = GlobalId::from_index(global_types.len());
            global_types.push(sty);
            slots.push(id);
        }
        global_slots.push(slots);
    }

    let mut array_count: usize = 0;
    let mut array_global_slots: Vec<Vec<ArrayGlobalId>> =
        Vec::with_capacity(program.array_elem_types.len());
    for &ty in &program.array_elem_types {
        let leaf_count = leaf_scalar_types(ty, &layouts, &enum_layouts).len();
        let mut slots = Vec::with_capacity(leaf_count);
        for _ in 0..leaf_count {
            slots.push(ArrayGlobalId::from_index(array_count));
            array_count += 1;
        }
        array_global_slots.push(slots);
    }

    let mut strings = StringPool::default();
    let mut eq_helpers = EqHelpers {
        base_func_id: program.funcs.len(),
        map: BTreeMap::new(),
        funcs: Vec::new(),
    };
    let mut funcs = Vec::with_capacity(program.funcs.len());
    let mut func_array_param_slots: Vec<Vec<Vec<ArrayParamId>>> =
        Vec::with_capacity(program.funcs.len());
    let mut all_func_local_inits: Vec<(ArrayGlobalId, ScalarType)> = Vec::new();
    for func in &program.funcs {
        let mut local_types: Vec<ScalarType> = Vec::new();
        let mut local_slots: Vec<Vec<LocalId>> = Vec::with_capacity(func.local_types.len());
        for &ty in &func.local_types {
            let leaf_tys = leaf_scalar_types(ty, &layouts, &enum_layouts);
            let mut slots = Vec::with_capacity(leaf_tys.len());
            for sty in leaf_tys {
                let id = LocalId::from_index(local_types.len());
                local_types.push(sty);
                slots.push(id);
            }
            local_slots.push(slots);
        }
        let mut array_param_count: usize = 0;
        let mut array_param_slots: Vec<Vec<ArrayParamId>> =
            Vec::with_capacity(func.array_param_types.len());
        for &ty in &func.array_param_types {
            let leaf_count = leaf_scalar_types(ty, &layouts, &enum_layouts).len();
            let mut slots = Vec::with_capacity(leaf_count);
            for _ in 0..leaf_count {
                slots.push(ArrayParamId::from_index(array_param_count));
                array_param_count += 1;
            }
            array_param_slots.push(slots);
        }
        let mut params = Vec::new();
        for &p in &func.params {
            match p {
                ParamSlot::Scalar(lid) => {
                    for &slot in &local_slots[lid.index()] {
                        params.push(ParamSlot::Scalar(slot));
                    }
                }
                ParamSlot::Array(aid) => {
                    for &slot in &array_param_slots[aid.index()] {
                        params.push(ParamSlot::Array(slot));
                    }
                }
            }
        }
        let ret_tys = match func.ret_ty {
            Some(ty) => leaf_scalar_types(ty, &layouts, &enum_layouts),
            None => Vec::new(),
        };
        let tables = LowerTables {
            records: &program.records,
            enums: &program.enums,
            layouts: &layouts,
            enum_layouts: &enum_layouts,
            global_slots: &global_slots,
            local_slots: &local_slots,
            array_global_slots: &array_global_slots,
            array_param_slots: &array_param_slots,
        };
        let mut func_local_clears: Vec<(ArrayGlobalId, ScalarType)> = Vec::new();
        for &(aid, elem_ty) in &func.local_arrays {
            let slots = &array_global_slots[aid.index()];
            let leaf_tys = leaf_scalar_types(elem_ty, &layouts, &enum_layouts);
            assert_eq!(slots.len(), leaf_tys.len());
            for (&gid, sty) in slots.iter().zip(leaf_tys) {
                func_local_clears.push((gid, sty));
            }
        }
        all_func_local_inits.extend_from_slice(&func_local_clears);
        let mut values: PrimaryMap<ValueId, ScalarType> = PrimaryMap::new();
        let mut body = Vec::new();
        {
            let mut ctx = LowerCtx {
                tables: &tables,
                strings: &mut strings,
                enum_tables: &mut enum_tables,
                bool_fmt_idx: &mut bool_fmt_idx,
                eq_helpers: &mut eq_helpers,
                frame: VarFrame::Local(&mut local_types),
                values: &mut values,
                for_step: None,
                local_array_clears: &func_local_clears,
                match_binds: BTreeMap::new(),
            };
            lower_stmts(&func.body, &mut ctx, &mut body);
        }
        if func.ret_ty.is_none()
            && !func_local_clears.is_empty()
            && !matches!(body.last(), Some(Stmt::Return(_) | Stmt::Fail { .. }))
        {
            for &(gid, sty) in &func_local_clears {
                body.push(Stmt::ArrayClear {
                    array: ArrayRef::Global(gid),
                    elem_ty: sty,
                });
            }
        }
        funcs.push(LowerFunc {
            params,
            local_types,
            array_param_count,
            ret_tys,
            value_types: values.iter().map(|(_, &ty)| ty).collect(),
            body,
        });
        func_array_param_slots.push(array_param_slots);
    }

    let main_tables = LowerTables {
        records: &program.records,
        enums: &program.enums,
        layouts: &layouts,
        enum_layouts: &enum_layouts,
        global_slots: &global_slots,
        local_slots: &[],
        array_global_slots: &array_global_slots,
        array_param_slots: &[],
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
    let prefix_inits_end = stmts.len();
    let mut top_spans: Vec<const_eval::TopStmtSpan> = Vec::with_capacity(program.stmts.len());
    {
        let mut ctx = LowerCtx {
            tables: &main_tables,
            strings: &mut strings,
            enum_tables: &mut enum_tables,
            bool_fmt_idx: &mut bool_fmt_idx,
            eq_helpers: &mut eq_helpers,
            frame: VarFrame::Global(&mut global_types),
            values: &mut main_values,
            for_step: None,
            local_array_clears: &[],
            match_binds: BTreeMap::new(),
        };
        for (idx, stmt) in program.stmts.iter().enumerate() {
            let start = stmts.len();
            let temp_start = ctx.frame.global_count();
            let kind = match stmt {
                CheckedStmt::Bind(Var::Global(g), _) => {
                    const_eval::TopStmtKind::Bind(global_slots[g.index()].clone())
                }
                CheckedStmt::InitArray { id, elem_ty, .. } => {
                    let slots = &array_global_slots[id.index()];
                    let leaf_tys = leaf_scalar_types(*elem_ty, &layouts, &enum_layouts);
                    let cols = slots.iter().copied().zip(leaf_tys).collect();
                    const_eval::TopStmtKind::InitArray(cols)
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
            let temp_globals = (temp_start..temp_end).map(GlobalId::from_index).collect();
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
    let eq_count = eq_helpers.funcs.len();
    let mut eq_names = vec![String::new(); eq_count];
    for (&eid, &fid) in &eq_helpers.map {
        let rel = fid.index() - eq_helpers.base_func_id;
        eq_names[rel] = format!("__eq_enum_{}", program.enums[eid.index()].name);
    }
    func_names.extend(eq_names);
    funcs.extend(eq_helpers.funcs);
    func_array_param_slots.resize_with(funcs.len(), Vec::new);

    let mut lowered = LowerProgram {
        enum_tables,
        strings: strings.strings,
        global_types,
        array_count,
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
    verify::verify_soa_lockstep(&lowered, &array_global_slots, &func_array_param_slots)
        .unwrap_or_else(|e| panic!("kava-lower SoA lockstep verification failed: {e}"));
    Ok((lowered, func_names))
}
