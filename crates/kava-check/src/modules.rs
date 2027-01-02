use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use kava_lex::Position;
use kava_parse as parse;

use crate::check::{check_unit, SharedTables};
use crate::env::is_reserved_name;
use crate::ir::CheckedProgram;
use crate::refusal::Refusal;
use crate::scope::{ModuleExports, ModuleId, Symbol, UnitScope};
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

fn build_exports(
    module_name: &str,
    unit: UnitScope,
    math_symbols: &BTreeMap<String, Symbol>,
    imported_symbols: &BTreeSet<String>,
) -> ModuleExports {
    let mut exports = ModuleExports {
        module_name: module_name.to_owned(),
        ..ModuleExports::default()
    };
    for (name, sym) in unit.symbols {
        if matches!(sym, Symbol::Module(_))
            || math_symbols.contains_key(&name)
            || imported_symbols.contains(&name)
        {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.symbols.insert(name, sym);
        }
    }
    exports
}

fn direct_imports(
    decls: &[parse::ImportDecl],
    current_module: Option<&str>,
    checked_modules: &BTreeMap<String, ModuleId>,
    math_symbols: &BTreeMap<String, Symbol>,
    tables: &SharedTables,
) -> Result<(UnitScope, BTreeSet<String>), Refusal> {
    let mut scope = UnitScope {
        symbols: math_symbols.clone(),
        current_module: current_module.map(str::to_owned),
        allow_lib_public: false,
    };
    let mut imported_symbols = BTreeSet::new();
    for decl in decls {
        let Some(&mod_id) = checked_modules.get(&decl.module) else {
            continue;
        };
        let exports = tables.modules.get(mod_id);
        match &decl.kind {
            parse::ImportKind::Module { alias } => {
                let local_ns = alias
                    .as_ref()
                    .map_or_else(|| decl.module.clone(), |(a, _)| a.clone());
                scope.insert(local_ns, Symbol::Module(mod_id));
            }
            parse::ImportKind::Items(items) => {
                for item in items {
                    exports.check_access(&item.name, item.name_at)?;
                    let local_name = item
                        .alias
                        .as_ref()
                        .map_or_else(|| item.name.clone(), |(a, _)| a.clone());
                    let Some(&sym) = exports.symbols.get(&item.name) else {
                        return Err(exports.unknown_member(&item.name, item.name_at));
                    };
                    scope.insert(local_name.clone(), sym);
                    imported_symbols.insert(local_name);
                }
            }
        }
    }
    Ok((scope, imported_symbols))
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

    let math_symbols: BTreeMap<String, Symbol> =
        match crate::library::collect_used_math(&all_programs) {
            Some(math_prog) => {
                let unit = check_unit(&math_prog.items, &mut tables, UnitScope::new(None, true))?;
                unit.symbols
                    .into_iter()
                    .filter(|(name, sym)| {
                        matches!(sym, Symbol::Func(_) | Symbol::Var(_))
                            && !crate::library::is_private_mangled(name)
                    })
                    .collect()
            }
            None => BTreeMap::new(),
        };

    let mut checked_modules: BTreeMap<String, ModuleId> = BTreeMap::new();
    for (mod_name, mod_prog) in &loader.topo {
        validate_pure_module(mod_name, mod_prog)?;
        let (base_scope, imported_symbols) = direct_imports(
            &mod_prog.imports,
            Some(mod_name),
            &checked_modules,
            &math_symbols,
            &tables,
        )
        .map_err(|r| Refusal::in_module(mod_name, r.text()))?;
        let unit = check_unit(&mod_prog.items, &mut tables, base_scope)
            .map_err(|r| Refusal::in_module(mod_name, r.text()))?;
        let exports = build_exports(mod_name, unit, &math_symbols, &imported_symbols);
        let mod_id = tables.modules.push(Rc::new(exports));
        checked_modules.insert(mod_name.clone(), mod_id);
    }

    let (main_scope, _) = direct_imports(
        &program.imports,
        None,
        &checked_modules,
        &math_symbols,
        &tables,
    )?;
    let _ = check_unit(&program.items, &mut tables, main_scope)?;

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
