use std::collections::BTreeSet;
use std::fmt::Write as _;

use kava_parse::Program;

use crate::ast_facts::{collect_facts, DeclFact, ImportFactKind};

fn push_json_str(out: &mut String, s: &str) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_decl(out: &mut String, first: &mut bool, decl: &DeclFact) {
    if !*first {
        out.push(',');
    }
    *first = false;
    out.push_str("{\"kind\":");
    push_json_str(out, decl.kind.as_str());
    out.push_str(",\"name\":");
    push_json_str(out, &decl.name);
    out.push_str(",\"owner\":");
    match &decl.owner {
        Some(o) => push_json_str(out, o),
        None => out.push_str("null"),
    }
    let _ = write!(
        out,
        ",\"line\":{},\"private\":{}}}",
        decl.line, decl.is_private
    );
}

fn write_json_str_list(out: &mut String, items: &BTreeSet<String>) {
    out.push('[');
    for (i, s) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_json_str(out, s);
    }
    out.push(']');
}

pub fn emit_program_json(path: &str, program: &Program, total_lines: usize) -> String {
    let facts = collect_facts(program, total_lines);

    let mut out = String::new();
    out.push_str("{\"path\":");
    push_json_str(&mut out, path);
    let _ = write!(
        out,
        ",\"lines\":{},\"has_top_exec\":{},\"imports\":[",
        facts.total_lines, facts.has_top_exec
    );
    for (i, imp) in facts.imports.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "{{\"line\":{},\"module\":", imp.line);
        push_json_str(&mut out, &imp.module);
        match &imp.kind {
            ImportFactKind::Module { alias } => {
                out.push_str(",\"kind\":\"module\",\"alias\":");
                match alias {
                    Some(a) => push_json_str(&mut out, a),
                    None => out.push_str("null"),
                }
                out.push_str(",\"items\":[]}");
            }
            ImportFactKind::Items(items) => {
                out.push_str(",\"kind\":\"items\",\"alias\":null,\"items\":[");
                for (j, it) in items.iter().enumerate() {
                    if j > 0 {
                        out.push(',');
                    }
                    out.push_str("{\"name\":");
                    push_json_str(&mut out, &it.name);
                    out.push_str(",\"alias\":");
                    match &it.alias {
                        Some(a) => push_json_str(&mut out, a),
                        None => out.push_str("null"),
                    }
                    let _ = write!(out, ",\"line\":{}}}", it.line);
                }
                out.push_str("]}");
            }
        }
    }
    out.push_str("],\"decls\":[");
    let mut first_decl = true;
    for decl in &facts.decls {
        write_decl(&mut out, &mut first_decl, decl);
    }
    out.push_str("],\"bare_refs\":");
    write_json_str_list(&mut out, &facts.bare_refs);
    out.push_str(",\"qualified_refs\":[");
    for (i, (m, mem)) in facts.qualified_refs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('[');
        push_json_str(&mut out, m);
        out.push(',');
        push_json_str(&mut out, mem);
        out.push(']');
    }
    out.push_str("],\"method_refs\":");
    write_json_str_list(&mut out, &facts.method_refs);
    out.push('}');
    out
}

#[cfg(test)]
mod tests {
    use super::emit_program_json;

    fn facts_of(src: &str) -> String {
        let tokens = kava_lex::run(src.as_bytes()).expect("lex");
        let prog = kava_parse::run(&tokens).expect("parse");
        emit_program_json("test.kava", &prog, src.lines().count())
    }

    #[test]
    fn field_method_call_on_var_records_bare_ref_not_module() {
        let json = facts_of(
            "record Inner { x: i64 }\n\
             methods Inner { function get(self): i64 { return self.x; } }\n\
             record Outer { inner: Inner }\n\
             const MY_RIG: Outer = Outer { inner: Inner { x: 1 } };\n\
             print_line(MY_RIG.inner.get());\n",
        );
        assert!(json.contains("\"bare_refs\":[\"Inner\",\"MY_RIG\",\"Outer\"]"), "{json}");
        assert!(json.contains("\"qualified_refs\":[]"), "{json}");
        assert!(json.contains("\"method_refs\":[\"get\"]"), "{json}");
    }

    #[test]
    fn module_qualified_field_array_and_methods_on_dead_record() {
        let json = facts_of(
            "import m as a;\n\
             record DeadRec { x: i64 }\n\
             methods DeadRec { function ping(self): void { print_line(self.x); } }\n\
             const v: i64 = a.ARR[0].get();\n\
             print_line(a.REC.field + v);\n",
        );
        assert!(json.contains("\"qualified_refs\":[[\"a\",\"ARR\"],[\"a\",\"REC\"]]"), "{json}");
        assert!(json.contains("\"method_refs\":[\"get\"]"), "{json}");
        assert!(json.contains("\"bare_refs\":[\"v\"]"), "{json}");
    }

    #[test]
    fn json_escapes_quotes_and_backslashes_in_path() {
        let tokens = kava_lex::run(b"print_line(1);\n").expect("lex");
        let prog = kava_parse::run(&tokens).expect("parse");
        let json = emit_program_json("dir\\\"a\"\n.kava", &prog, 1);
        assert!(json.starts_with("{\"path\":\"dir\\\\\\\"a\\\"\\n.kava\""), "{json}");
    }

    #[test]
    fn exported_function_emits_export_func_kind() {
        let json = facts_of("export function step(dt: f64): void { print_line(dt); }\n");
        assert!(json.contains("\"kind\":\"export_func\",\"name\":\"step\""), "{json}");
        assert!(json.contains("\"has_top_exec\":true"), "{json}");
    }
}
