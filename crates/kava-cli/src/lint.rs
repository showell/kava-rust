use std::collections::{BTreeMap, BTreeSet};

use kava_parse::Program;

use crate::ast_facts::{collect_facts, DeclKind, ImportFactKind};

pub(crate) const DEFAULT_MAX_LOC: usize = 600;
const DUAL_IMPORT_LIMIT: usize = 4;

#[derive(Clone, Eq, PartialEq, Debug)]
pub(crate) struct LintFinding {
    pub line: usize,
    pub kind: &'static str,
    pub detail: String,
}

pub(crate) fn lint_program(program: &Program, total_lines: usize) -> Vec<LintFinding> {
    let facts = collect_facts(program, total_lines);
    let mut findings = Vec::new();

    let mut qual_by_mod: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (m, mem) in &facts.qualified_refs {
        qual_by_mod.entry(m.as_str()).or_default().insert(mem.as_str());
    }

    let mut mod_imports: BTreeMap<&str, (usize, &str, usize)> = BTreeMap::new();
    let mut item_imports: BTreeSet<&str> = BTreeSet::new();

    for imp in &facts.imports {
        match &imp.kind {
            ImportFactKind::Module { alias } => {
                let bound = alias.as_deref().unwrap_or(imp.module.as_str());
                let n_used = qual_by_mod.get(bound).map_or(0, BTreeSet::len);
                mod_imports.insert(imp.module.as_str(), (imp.line, bound, n_used));
                if n_used == 0 {
                    findings.push(LintFinding {
                        line: imp.line,
                        kind: "unused_import",
                        detail: format!(
                            "import `{}` (as `{bound}`) is never referenced",
                            imp.module
                        ),
                    });
                }
            }
            ImportFactKind::Items(items) => {
                item_imports.insert(imp.module.as_str());
                for it in items {
                    let local_name = it.alias.as_deref().unwrap_or(it.name.as_str());
                    if !facts.bare_refs.contains(local_name) {
                        findings.push(LintFinding {
                            line: it.line,
                            kind: "unused_selective_import",
                            detail: format!(
                                "`{local_name}` imported from `{}` is never referenced",
                                imp.module
                            ),
                        });
                    }
                }
            }
        }
    }

    for (module, (line, bound, n_used)) in &mod_imports {
        if item_imports.contains(module) && *n_used > 0 && *n_used <= DUAL_IMPORT_LIMIT {
            findings.push(LintFinding {
                line: *line,
                kind: "redundant_dual_import",
                detail: format!(
                    "`{module}` imported both as `{bound}` ({n_used} member(s) used) and via `{{ ... }}`"
                ),
            });
        }
    }

    for d in &facts.decls {
        let used = match d.kind {
            DeclKind::Method => facts.method_refs.contains(&d.name),
            DeclKind::Space
            | DeclKind::Enum
            | DeclKind::Record
            | DeclKind::Func
            | DeclKind::ExportFunc
            | DeclKind::Const
            | DeclKind::ConstArray
            | DeclKind::Let => facts.bare_refs.contains(&d.name),
        };
        if used {
            continue;
        }
        let label = match &d.owner {
            Some(o) => format!("{o}.{}", d.name),
            None => d.name.clone(),
        };
        if d.is_private {
            findings.push(LintFinding {
                line: d.line,
                kind: "unused_private_decl",
                detail: format!("private {} `{label}` is never referenced", d.kind.as_str()),
            });
        } else if facts.has_top_exec {
            findings.push(LintFinding {
                line: d.line,
                kind: "unused_scene_decl",
                detail: format!(
                    "top-level {} `{label}` is never referenced",
                    d.kind.as_str()
                ),
            });
        }
    }

    if facts.total_lines > DEFAULT_MAX_LOC {
        findings.push(LintFinding {
            line: 1,
            kind: "long_kava_file",
            detail: format!("{} lines (soft cap {DEFAULT_MAX_LOC})", facts.total_lines),
        });
    }

    findings.sort_by(|a, b| {
        a.line
            .cmp(&b.line)
            .then_with(|| a.kind.cmp(b.kind))
            .then_with(|| a.detail.cmp(&b.detail))
    });
    findings
}

#[cfg(test)]
mod tests {
    use super::lint_program;

    fn lint_src(src: &str) -> Vec<(usize, &'static str)> {
        let tokens = kava_lex::run(src.as_bytes()).expect("lex");
        let program = kava_parse::run(&tokens).expect("parse");
        let lines = src.lines().count();
        lint_program(&program, lines)
            .into_iter()
            .map(|f| (f.line, f.kind))
            .collect()
    }

    #[test]
    fn flags_unused_imports_and_private_and_scene_decls() {
        let src = "\
import foo;
import bar { alpha, beta };
import baz as b;
import baz { gamma };
const _DEAD: i64 = 1;
const UNUSED_TOP: i64 = 2;
print_line(alpha + b.one() + gamma);
";
        let got = lint_src(src);
        assert_eq!(
            got,
            vec![
                (1, "unused_import"),
                (2, "unused_selective_import"),
                (3, "redundant_dual_import"),
                (5, "unused_private_decl"),
                (6, "unused_scene_decl"),
            ]
        );
    }

    #[test]
    fn allows_public_exports_in_library_modules() {
        let src = "\
const PUBLIC_VAL: i64 = 7;
const _PRIVATE_USED: i64 = 3;
function helper(): i64 {
  return PUBLIC_VAL + _PRIVATE_USED;
}
";
        assert!(lint_src(src).is_empty());
    }

    #[test]
    fn flags_long_files() {
        let mut src = String::from("const x: i64 = 1;\n");
        for _ in 0..605 {
            src.push_str("// pad\n");
        }
        src.push_str("print_line(x);\n");
        assert_eq!(lint_src(&src), vec![(1, "long_kava_file")]);
    }
}
