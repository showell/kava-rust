use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use kava_lex::Position;
use kava_vocab::Id;

use crate::env::{ArrayInfo, Mutability, VarInfo};
use crate::generics::{GenericFuncId, GenericRecordId};
use crate::ir::{EnumId, FuncId, MatchBindId, RecordId, SpaceId, ValueType};
use crate::refusal::Refusal;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub(crate) struct ModuleId(u32);

impl Id for ModuleId {
    fn from_index(index: usize) -> Self {
        Self(u32::try_from(index).expect("module id fits in u32"))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

/// Every top-level / module-exported entity in Kava shares a single lexical
/// namespace per unit. Keeping `Symbol` `Copy` (by storing `FuncId` and
/// `ModuleId` into `SharedTables`) eliminates all nested `BTreeMap` cloning.
#[derive(Copy, Clone)]
pub(crate) enum Symbol {
    Func(FuncId),
    GenericFunc(GenericFuncId),
    Enum(EnumId),
    Record(RecordId),
    GenericRecord(GenericRecordId),
    Space(SpaceId),
    Var(VarInfo),
    Array(ArrayInfo),
    Module(ModuleId),
}

#[derive(Clone, Default)]
pub(crate) struct ModuleExports {
    pub(crate) module_name: String,
    pub(crate) symbols: BTreeMap<String, Symbol>,
    pub(crate) private_names: BTreeSet<String>,
}

impl ModuleExports {
    pub(crate) fn check_access(&self, member: &str, at: Position) -> Result<(), Refusal> {
        if self.private_names.contains(member) {
            Err(Refusal::PrivateSymbol {
                module: self.module_name.clone(),
                member: member.to_owned(),
                at,
            })
        } else {
            Ok(())
        }
    }

    pub(crate) fn unknown_member(&self, member: &str, at: Position) -> Refusal {
        Refusal::UnknownModuleMember {
            module: self.module_name.clone(),
            member: member.to_owned(),
            at,
        }
    }
}

/// Point-in-file top-level symbol table for a unit (main program, imported
/// module, or built-in library). Held behind `Rc<UnitScope>` so generic
/// definitions snapshot lexical scope in O(1) via `Rc::clone` and only copy on
/// write when later items advance the scope.
#[derive(Clone)]
pub(crate) struct UnitScope {
    pub(crate) symbols: BTreeMap<String, Symbol>,
    pub(crate) current_module: Option<String>,
    pub(crate) allow_lib_public: bool,
}

impl UnitScope {
    pub(crate) fn new(current_module: Option<String>, allow_lib_public: bool) -> Self {
        Self {
            symbols: BTreeMap::new(),
            current_module,
            allow_lib_public,
        }
    }

    pub(crate) fn get(&self, name: &str, allow_global_let: bool) -> Option<Symbol> {
        match self.symbols.get(name).copied()? {
            Symbol::Var(info) if !allow_global_let && info.mutability == Mutability::Let => None,
            sym => Some(sym),
        }
    }

    pub(crate) fn insert(&mut self, name: String, sym: Symbol) {
        self.symbols.insert(name, sym);
    }

    pub(crate) fn current_module(&self) -> Option<&str> {
        self.current_module.as_deref()
    }
}

/// Small per-function / per-block / per-expression overlay over a `UnitScope`.
/// Never duplicates unit-level globals, functions, types, or module tables.
#[derive(Clone, Default)]
pub(crate) struct LocalScope {
    pub(crate) vars: BTreeMap<String, VarInfo>,
    pub(crate) arrays: BTreeMap<String, ArrayInfo>,
    pub(crate) match_binds: BTreeMap<String, (MatchBindId, ValueType)>,
    pub(crate) space_params: BTreeMap<String, SpaceId>,
}

impl LocalScope {
    pub(crate) fn get(&self, name: &str) -> Option<ResolvedBinding> {
        if let Some(&info) = self.vars.get(name) {
            return Some(ResolvedBinding::Var(info));
        }
        if let Some(&info) = self.arrays.get(name) {
            return Some(ResolvedBinding::Array(info));
        }
        if let Some(&(id, ty)) = self.match_binds.get(name) {
            return Some(ResolvedBinding::MatchBind { id, ty });
        }
        if let Some(&sid) = self.space_params.get(name) {
            return Some(ResolvedBinding::Space(sid));
        }
        None
    }
}

/// Result of resolving an unqualified name across `LocalScope` + `UnitScope`.
#[derive(Copy, Clone)]
pub(crate) enum ResolvedBinding {
    Func(FuncId),
    GenericFunc(GenericFuncId),
    Enum(EnumId),
    Record(RecordId),
    GenericRecord(GenericRecordId),
    Space(SpaceId),
    Var(VarInfo),
    MatchBind { id: MatchBindId, ty: ValueType },
    Array(ArrayInfo),
    Module(ModuleId),
}

impl From<Symbol> for ResolvedBinding {
    fn from(sym: Symbol) -> Self {
        match sym {
            Symbol::Func(id) => ResolvedBinding::Func(id),
            Symbol::GenericFunc(id) => ResolvedBinding::GenericFunc(id),
            Symbol::Enum(id) => ResolvedBinding::Enum(id),
            Symbol::Record(id) => ResolvedBinding::Record(id),
            Symbol::GenericRecord(id) => ResolvedBinding::GenericRecord(id),
            Symbol::Space(id) => ResolvedBinding::Space(id),
            Symbol::Var(info) => ResolvedBinding::Var(info),
            Symbol::Array(info) => ResolvedBinding::Array(info),
            Symbol::Module(id) => ResolvedBinding::Module(id),
        }
    }
}

pub(crate) fn resolve_binding(
    unit: &UnitScope,
    locals: &LocalScope,
    allow_global_let: bool,
    name: &str,
) -> Option<ResolvedBinding> {
    locals
        .get(name)
        .or_else(|| unit.get(name, allow_global_let).map(ResolvedBinding::from))
}

/// Distinguishes top-level statements (which mutate the unit's `Rc<UnitScope>`)
/// from function bodies and child blocks (which only read `UnitScope` and
/// write into their own `LocalScope`).
pub(crate) enum UnitScopeAccess<'a> {
    TopLevel(&'a mut Rc<UnitScope>),
    ReadOnly(&'a UnitScope),
}

impl UnitScopeAccess<'_> {
    pub(crate) fn as_ref(&self) -> &UnitScope {
        match self {
            UnitScopeAccess::TopLevel(rc) => rc.as_ref(),
            UnitScopeAccess::ReadOnly(u) => u,
        }
    }

    pub(crate) fn is_top_level(&self) -> bool {
        matches!(self, UnitScopeAccess::TopLevel(_))
    }

    pub(crate) fn insert_if_top_level(&mut self, name: String, sym: Symbol) -> bool {
        match self {
            UnitScopeAccess::TopLevel(rc) => {
                Rc::make_mut(rc).insert(name, sym);
                true
            }
            UnitScopeAccess::ReadOnly(_) => false,
        }
    }
}
