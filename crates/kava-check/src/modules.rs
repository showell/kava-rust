use std::collections::{BTreeMap, BTreeSet};

use kava_lex::Position;
use kava_parse as parse;

use crate::check::{check_unit, CheckedUnit, SharedTables, UnitBase};
use crate::env::{is_reserved_name, FuncSig, ModuleExports, VarInfo};
use crate::ir::CheckedProgram;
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
        let mut seen = BTreeSet::new();
        for decl in imports {
            if !seen.insert(decl.module.as_str()) {
                return Err(Refusal::DuplicateImport {
                    module: decl.module.clone(),
                    at: decl.module_at,
                });
            }
            if is_reserved_name(&decl.module) {
                return Err(Refusal::DuplicateName {
                    name: decl.module.clone(),
                    at: decl.module_at,
                });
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
    unit: CheckedUnit,
    math_funcs: &BTreeMap<String, FuncSig>,
    math_vars: &BTreeMap<String, VarInfo>,
) -> ModuleExports {
    let mut exports = ModuleExports::default();
    for (name, sig) in unit.funcs {
        if math_funcs.contains_key(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.funcs.insert(name, sig);
        }
    }
    for (name, id) in unit.enums {
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.enums.insert(name, id);
        }
    }
    for (name, id) in unit.records {
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.records.insert(name, id);
        }
    }
    for (name, id) in unit.spaces {
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.spaces.insert(name, id);
        }
    }
    for (name, info) in unit.vars {
        if math_vars.contains_key(&name) {
            continue;
        }
        if name.starts_with('_') {
            exports.private_names.insert(name);
        } else {
            exports.vars.insert(name, info);
        }
    }
    for (name, info) in unit.arrays {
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
) -> BTreeMap<String, ModuleExports> {
    let mut out = BTreeMap::new();
    for decl in decls {
        if let Some(exports) = checked_modules.get(&decl.module) {
            out.insert(decl.module.clone(), exports.clone());
        }
    }
    out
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
    let empty_vars: BTreeMap<String, VarInfo> = BTreeMap::new();
    let empty_modules: BTreeMap<String, ModuleExports> = BTreeMap::new();

    let (math_funcs, math_vars) = match crate::library::collect_used_math(&all_programs) {
        Some(math_prog) => {
            let unit = check_unit(
                &math_prog.items,
                &mut tables,
                UnitBase {
                    funcs: &empty_funcs,
                    vars: &empty_vars,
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
        let mod_imports = direct_imports(&mod_prog.imports, &checked_modules);
        let unit = check_unit(
            &mod_prog.items,
            &mut tables,
            UnitBase {
                funcs: &math_funcs,
                vars: &math_vars,
                modules: &mod_imports,
                current_module: Some(mod_name),
                allow_lib_public: false,
            },
        )
        .map_err(|r| Refusal::in_module(mod_name, r.text()))?;
        let exports = build_exports(unit, &math_funcs, &math_vars);
        checked_modules.insert(mod_name.clone(), exports);
    }

    let main_imports = direct_imports(&program.imports, &checked_modules);
    let _ = check_unit(
        &program.items,
        &mut tables,
        UnitBase {
            funcs: &math_funcs,
            vars: &math_vars,
            modules: &main_imports,
            current_module: None,
            allow_lib_public: false,
        },
    )?;

    let user_has_stmt = program
        .items
        .iter()
        .any(|i| matches!(i, parse::TopItem::Stmt(_)));
    if !user_has_stmt {
        return Err(Refusal::NothingRuns);
    }

    Ok(tables.into_program())
}
