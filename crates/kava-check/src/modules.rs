use std::collections::{BTreeMap, BTreeSet};

use kava_lex::Position;
use kava_parse as parse;

use crate::check::{check_unit, CheckedUnit, SharedTables, UnitBase};
use crate::env::{is_reserved_name, ArrayInfo, FuncSig, ModuleExports, VarInfo};
use crate::generics::{GenericFuncId, GenericRecordId};
use crate::ir::{CheckedProgram, EnumId, RecordId, SpaceId};
use crate::refusal::Refusal;
use crate::stmt::stmt_pos;

const MAX_IMPORT_DEPTH: usize = 128;

pub enum ModuleLoad {
    Loaded(Vec<u8>),
    NotFound,
    Ambiguous {
        direct: String,
        modules_dir: String,
    },
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum VisitState {
    Visiting,
    Done,
}

struct GraphLoader<'a> {
    load: &'a mut dyn FnMut(&str) -> ModuleLoad,
    state: BTreeMap<String, VisitState>,
    stack: Vec<String>,
    topo: Vec<(String, parse::Program)>,
}

impl GraphLoader<'_> {
    fn validate_imports(imports: &[parse::ImportDecl]) -> Result<(), Refusal> {
        let mut seen_mod_ns = BTreeSet::new();
        let mut seen_local = BTreeSet::new();
        for decl in imports {
            match &decl.kind {
                parse::ImportKind::Module { alias } => {
                    if !seen_mod_ns.insert(decl.module.as_str()) {
                        return Err(Refusal::DuplicateImport {
                            module: decl.module.clone(),
                            at: decl.module_at,
                        });
                    }
                    let (local_name, local_at) = match alias {
                        Some((a, at)) => {
                            if a == &decl.module {
                                return Err(Refusal::RedundantImportAlias {
                                    name: a.clone(),
                                    at: *at,
                                });
                            }
                            (a.as_str(), *at)
                        }
                        None => (decl.module.as_str(), decl.module_at),
                    };
                    if is_reserved_name(local_name) || !seen_local.insert(local_name) {
                        return Err(Refusal::DuplicateName {
                            name: local_name.to_owned(),
                            at: local_at,
                        });
                    }
                }
                parse::ImportKind::Items(items) => {
                    for item in items {
                        let (local_name, local_at) = match &item.alias {
                            Some((a, at)) => {
                                if a == &item.name {
                                    return Err(Refusal::RedundantImportAlias {
                                        name: a.clone(),
                                        at: *at,
                                    });
                                }
                                (a.as_str(), *at)
                            }
                            None => (item.name.as_str(), item.name_at),
                        };
                        if is_reserved_name(local_name) || !seen_local.insert(local_name) {
                            return Err(Refusal::DuplicateName {
                                name: local_name.to_owned(),
                                at: local_at,
                            });
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn wrap_if_needed(module: &str, err: Refusal) -> Refusal {
        match err {
            Refusal::InModule { .. } => err,
            other => Refusal::in_module(module, other.text()),
        }
    }

    fn visit(&mut self, module: &str, at: Position) -> Result<(), Refusal> {
        match self.state.get(module).copied() {
            Some(VisitState::Done) => return Ok(()),
            Some(VisitState::Visiting) => {
                let start = self
                    .stack
                    .iter()
                    .position(|s| s == module)
                    .unwrap_or(0);
                let mut chain = self.stack[start..].join(" -> ");
                chain.push_str(" -> ");
                chain.push_str(module);
                return Err(Refusal::ImportCycle { chain, at });
            }
            None => {}
        }
        if self.stack.len() >= MAX_IMPORT_DEPTH {
            return Err(Refusal::ImportDepthExceeded {
                module: module.to_owned(),
                limit: MAX_IMPORT_DEPTH,
                at,
            });
        }
        let bytes = match (self.load)(module) {
            ModuleLoad::Loaded(bytes) => bytes,
            ModuleLoad::NotFound => {
                return Err(Refusal::ModuleNotFound {
                    module: module.to_owned(),
                    at,
                });
            }
            ModuleLoad::Ambiguous {
                direct,
                modules_dir,
            } => {
                return Err(Refusal::AmbiguousModule {
                    module: module.to_owned(),
                    direct,
                    modules_dir,
                    at,
                });
            }
        };
        let tokens = kava_lex::run(&bytes)
            .map_err(|r| Refusal::in_module(module, r.text()))?;
        let mod_prog = parse::run(&tokens)
            .map_err(|r| Refusal::in_module(module, r.text()))?;
        Self::validate_imports(&mod_prog.imports)
            .map_err(|r| Refusal::in_module(module, r.text()))?;

        self.state.insert(module.to_owned(), VisitState::Visiting);
        self.stack.push(module.to_owned());
        for sub in &mod_prog.imports {
            if let Err(err) = self.visit(&sub.module, sub.module_at) {
                self.stack.pop();
                return Err(Self::wrap_if_needed(module, err));
            }
        }
        self.stack.pop();
        self.state.insert(module.to_owned(), VisitState::Done);
        self.topo.push((module.to_owned(), mod_prog));
        Ok(())
    }
}

fn validate_pure_module(module: &str, program: &parse::Program) -> Result<(), Refusal> {
    for item in &program.items {
        match item {
            parse::TopItem::Enum(_)
            | parse::TopItem::Record(_)
            | parse::TopItem::Methods(_)
            | parse::TopItem::Space(_)
            | parse::TopItem::Func(_) => {}
            parse::TopItem::Stmt(parse::Stmt::Const { .. } | parse::Stmt::ConstArray { .. }) => {}
            parse::TopItem::Stmt(stmt) => {
                return Err(Refusal::in_module(
                    module,
                    Refusal::DisallowedInModule { at: stmt_pos(stmt) }.text(),
                ));
            }
        }
    }
    Ok(())
}

#[derive(Default)]
struct ResolvedImports {
    modules: BTreeMap<String, ModuleExports>,
    funcs: BTreeMap<String, FuncSig>,
    generic_funcs: BTreeMap<String, GenericFuncId>,
    enums: BTreeMap<String, EnumId>,
    records: BTreeMap<String, RecordId>,
    generic_records: BTreeMap<String, GenericRecordId>,
    spaces: BTreeMap<String, SpaceId>,
    vars: BTreeMap<String, VarInfo>,
    arrays: BTreeMap<String, ArrayInfo>,
    imported_symbols: BTreeSet<String>,
}

fn build_exports(
    module_name: &str,
    unit: CheckedUnit,
    math_funcs: &BTreeMap<String, FuncSig>,
    math_vars: &BTreeMap<String, VarInfo>,
    imported_symbols: &BTreeSet<String>,
) -> ModuleExports {
    let mut exports = ModuleExports {
        module_name: module_name.to_owned(),
        ..ModuleExports::default()
    };
    for (name, sig) in unit.funcs {
        if math_funcs.contains_key(&name) || imported_symbols.contains(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.funcs.insert(name, sig);
        }
    }
    for (name, id) in unit.generic_funcs {
        if imported_symbols.contains(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.generic_funcs.insert(name, id);
        }
    }
    for (name, id) in unit.enums {
        if imported_symbols.contains(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.enums.insert(name, id);
        }
    }
    for (name, id) in unit.records {
        if imported_symbols.contains(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.records.insert(name, id);
        }
    }
    for (name, id) in unit.generic_records {
        if imported_symbols.contains(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.generic_records.insert(name, id);
        }
    }
    for (name, id) in unit.spaces {
        if imported_symbols.contains(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.spaces.insert(name, id);
        }
    }
    for (name, info) in unit.vars {
        if math_vars.contains_key(&name) || imported_symbols.contains(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.vars.insert(name, info);
        }
    }
    for (name, info) in unit.arrays {
        if imported_symbols.contains(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.arrays.insert(name, info);
        }
    }
    exports
}

fn direct_imports(
    decls: &[parse::ImportDecl],
    checked_modules: &BTreeMap<String, ModuleExports>,
    math_funcs: &BTreeMap<String, FuncSig>,
    math_vars: &BTreeMap<String, VarInfo>,
) -> Result<ResolvedImports, Refusal> {
    let mut out = ResolvedImports {
        funcs: math_funcs.clone(),
        vars: math_vars.clone(),
        ..ResolvedImports::default()
    };
    for decl in decls {
        let Some(exports) = checked_modules.get(&decl.module) else {
            continue;
        };
        match &decl.kind {
            parse::ImportKind::Module { alias } => {
                let local_ns = alias
                    .as_ref()
                    .map_or_else(|| decl.module.clone(), |(a, _)| a.clone());
                out.modules.insert(local_ns, exports.clone());
            }
            parse::ImportKind::Items(items) => {
                for item in items {
                    exports.check_access(&item.name, item.name_at)?;
                    let local_name = item
                        .alias
                        .as_ref()
                        .map_or_else(|| item.name.clone(), |(a, _)| a.clone());
                    if let Some(sig) = exports.funcs.get(&item.name) {
                        out.funcs.insert(local_name.clone(), sig.clone());
                    } else if let Some(&id) = exports.generic_funcs.get(&item.name) {
                        out.generic_funcs.insert(local_name.clone(), id);
                    } else if let Some(&id) = exports.enums.get(&item.name) {
                        out.enums.insert(local_name.clone(), id);
                    } else if let Some(&id) = exports.records.get(&item.name) {
                        out.records.insert(local_name.clone(), id);
                    } else if let Some(&id) = exports.generic_records.get(&item.name) {
                        out.generic_records.insert(local_name.clone(), id);
                    } else if let Some(&id) = exports.spaces.get(&item.name) {
                        out.spaces.insert(local_name.clone(), id);
                    } else if let Some(&info) = exports.vars.get(&item.name) {
                        out.vars.insert(local_name.clone(), info);
                    } else if let Some(&info) = exports.arrays.get(&item.name) {
                        out.arrays.insert(local_name.clone(), info);
                    } else {
                        return Err(exports.unknown_member(&item.name, item.name_at));
                    }
                    out.imported_symbols.insert(local_name);
                }
            }
        }
    }
    Ok(out)
}

pub(crate) fn run_with_loader(
    program: &parse::Program,
    load: &mut dyn FnMut(&str) -> ModuleLoad,
) -> Result<CheckedProgram, Refusal> {
    if program.imports.is_empty() && program.items.is_empty() {
        return Err(Refusal::EmptyProgram);
    }
    GraphLoader::validate_imports(&program.imports)?;
    let mut loader = GraphLoader {
        load,
        state: BTreeMap::new(),
        stack: Vec::new(),
        topo: Vec::new(),
    };
    for decl in &program.imports {
        loader.visit(&decl.module, decl.module_at)?;
    }

    let mut all_programs: Vec<&parse::Program> = Vec::with_capacity(loader.topo.len() + 1);
    all_programs.push(program);
    for (_, mod_prog) in &loader.topo {
        all_programs.push(mod_prog);
    }

    let mut tables = SharedTables::new();
    let empty_funcs: BTreeMap<String, FuncSig> = BTreeMap::new();
    let empty_generic_funcs: BTreeMap<String, GenericFuncId> = BTreeMap::new();
    let empty_enums: BTreeMap<String, EnumId> = BTreeMap::new();
    let empty_records: BTreeMap<String, RecordId> = BTreeMap::new();
    let empty_generic_records: BTreeMap<String, GenericRecordId> = BTreeMap::new();
    let empty_spaces: BTreeMap<String, SpaceId> = BTreeMap::new();
    let empty_vars: BTreeMap<String, VarInfo> = BTreeMap::new();
    let empty_arrays: BTreeMap<String, ArrayInfo> = BTreeMap::new();
    let empty_modules: BTreeMap<String, ModuleExports> = BTreeMap::new();

    let (math_funcs, math_vars) = match crate::library::collect_used_math(&all_programs) {
        Some(math_prog) => {
            let unit = check_unit(
                &math_prog.items,
                &mut tables,
                UnitBase {
                    funcs: &empty_funcs,
                    generic_funcs: &empty_generic_funcs,
                    enums: &empty_enums,
                    records: &empty_records,
                    generic_records: &empty_generic_records,
                    spaces: &empty_spaces,
                    vars: &empty_vars,
                    arrays: &empty_arrays,
                    modules: &empty_modules,
                    current_module: None,
                    allow_lib_public: true,
                },
            )?;
            let funcs = unit
                .funcs
                .into_iter()
                .filter(|(name, _)| !crate::library::is_private_mangled(name))
                .collect();
            let vars = unit
                .vars
                .into_iter()
                .filter(|(name, _)| !crate::library::is_private_mangled(name))
                .collect();
            (funcs, vars)
        }
        None => (BTreeMap::new(), BTreeMap::new()),
    };

    let mut checked_modules: BTreeMap<String, ModuleExports> = BTreeMap::new();
    for (mod_name, mod_prog) in &loader.topo {
        validate_pure_module(mod_name, mod_prog)?;
        let mod_imports = direct_imports(
            &mod_prog.imports,
            &checked_modules,
            &math_funcs,
            &math_vars,
        )
        .map_err(|r| Refusal::in_module(mod_name, r.text()))?;
        let unit = check_unit(
            &mod_prog.items,
            &mut tables,
            UnitBase {
                funcs: &mod_imports.funcs,
                generic_funcs: &mod_imports.generic_funcs,
                enums: &mod_imports.enums,
                records: &mod_imports.records,
                generic_records: &mod_imports.generic_records,
                spaces: &mod_imports.spaces,
                vars: &mod_imports.vars,
                arrays: &mod_imports.arrays,
                modules: &mod_imports.modules,
                current_module: Some(mod_name),
                allow_lib_public: false,
            },
        )
        .map_err(|r| Refusal::in_module(mod_name, r.text()))?;
        let exports = build_exports(
            mod_name,
            unit,
            &math_funcs,
            &math_vars,
            &mod_imports.imported_symbols,
        );
        checked_modules.insert(mod_name.clone(), exports);
    }

    let main_imports = direct_imports(
        &program.imports,
        &checked_modules,
        &math_funcs,
        &math_vars,
    )?;
    let _ = check_unit(
        &program.items,
        &mut tables,
        UnitBase {
            funcs: &main_imports.funcs,
            generic_funcs: &main_imports.generic_funcs,
            enums: &main_imports.enums,
            records: &main_imports.records,
            generic_records: &main_imports.generic_records,
            spaces: &main_imports.spaces,
            vars: &main_imports.vars,
            arrays: &main_imports.arrays,
            modules: &main_imports.modules,
            current_module: None,
            allow_lib_public: false,
        },
    )?;

    tables.verify_local_array_cycles()?;

    let user_has_entry = program.items.iter().any(|i| {
        matches!(
            i,
            parse::TopItem::Stmt(_)
                | parse::TopItem::Func(parse::FuncDef {
                    exported: Some(_),
                    ..
                })
        )
    });
    if !user_has_entry {
        return Err(Refusal::NothingRuns);
    }

    Ok(tables.into_program())
}
