// rust-ast prints a Rust file's syntax tree, as rustc's own parser
// (`rustc_parse` + `rustc_ast`) sees it, in Shale's `--flat` v1 wire format
// (shared by roc-ast, go-ast, and ocaml-ast).
//
// Usage:
//   printf '%s\n' crates/kava-lower/src/inline.rs | rust-ast --flat
//
// Header:
//   rust-ast flat 1 <rustc version>
// Then per file:
//   == <path>
//   n<TAB>parent<TAB>kind<TAB>line<TAB>col<TAB>end_line<TAB>end_col
//   a<TAB>node<TAB>name<TAB>value
//
// Lines and columns are 1-based (columns in UTF-8 bytes), end_col exclusive.
// Values escape `\`, tab, newline, and carriage return as `\\`, `\t`, `\n`, `\r`.
//
// Built with `RUSTC_BOOTSTRAP=1` against the installed `rustc-dev` component
// (zero external crates).

#![feature(rustc_private)]
#![deny(dead_code, unused)]

extern crate rustc_ast;
extern crate rustc_ast_pretty;
#[allow(unused_extern_crates)]
extern crate rustc_driver;
extern crate rustc_parse;
extern crate rustc_session;
extern crate rustc_span;

use std::io::{self, BufRead, BufWriter, Write};

use rustc_ast::ast::{
    self, Arm, AssocItem, AssocItemKind, AttrKind, Attribute, Expr, ExprKind, GenericArg,
    GenericArgs, Item, ItemKind, Local, Pat, PatKind, Path, Stmt, StmtKind, Ty, TyKind, UseTree,
    UseTreeKind, VisibilityKind,
};
use rustc_ast::visit::{self, Visitor};
use rustc_ast_pretty::pprust;
use rustc_parse::lexer::StripTokens;
use rustc_session::parse::ParseSess;
use rustc_span::edition::Edition;
use rustc_span::{BytePos, FileName, SourceFile, Span};

const FLAT_FORMAT: u32 = 1;

fn escape_flat(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

fn path_text(path: &Path) -> String {
    let mut out = String::new();
    for (i, seg) in path.segments.iter().enumerate() {
        if i > 0 {
            out.push_str("::");
        }
        out.push_str(seg.ident.as_str());
    }
    out
}

fn vis_text(vis: &ast::Visibility) -> &'static str {
    match &vis.kind {
        VisibilityKind::Public => "pub",
        VisibilityKind::Restricted { path, .. } => {
            let p = path_text(path);
            match p.as_str() {
                "crate" => "pub(crate)",
                "super" => "pub(super)",
                "self" => "pub(self)",
                _ => "pub(in)",
            }
        }
        VisibilityKind::Inherited => "inherited",
    }
}

fn attrs_summary(attrs: &[Attribute]) -> String {
    let mut parts = Vec::new();
    for attr in attrs {
        if matches!(&attr.kind, AttrKind::Normal(_)) {
            let rendered = pprust::attribute_to_string(attr);
            let compact = rendered
                .trim()
                .trim_start_matches("#![")
                .trim_start_matches("#[")
                .trim_end_matches(']')
                .replace('\n', " ");
            parts.push(compact);
        }
    }
    parts.join("; ")
}

fn line_col(sf: &SourceFile, pos: BytePos) -> (usize, usize) {
    if pos < sf.start_pos || pos > sf.end_position() {
        return (0, 0);
    }
    let rel = sf.relative_position(pos);
    match sf.lookup_line(rel) {
        Some(line_idx) => {
            let line_start = sf.lines()[line_idx];
            let col = (rel - line_start).0 as usize + 1;
            (line_idx + 1, col)
        }
        None => (0, 0),
    }
}

struct FlatWriter<'a, W: Write> {
    sf: &'a SourceFile,
    out: &'a mut W,
    count: usize,
    parents: Vec<usize>,
}

impl<'a, W: Write> FlatWriter<'a, W> {
    fn current_parent(&self) -> usize {
        self.parents.last().copied().unwrap_or(0)
    }

    fn emit_node(&mut self, kind: &str, span: Span, role: Option<&str>) -> usize {
        self.count += 1;
        let id = self.count;
        let parent = self.current_parent();
        let (line, col) = line_col(self.sf, span.lo());
        let (end_line, end_col) = line_col(self.sf, span.hi());
        writeln!(
            self.out,
            "n\t{parent}\t{kind}\t{line}\t{col}\t{end_line}\t{end_col}"
        )
        .expect("write node");
        if let Some(r) = role {
            self.emit_attr(id, "role", r);
        }
        id
    }

    fn emit_attr(&mut self, node: usize, name: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        writeln!(self.out, "a\t{node}\t{name}\t{}", escape_flat(value)).expect("write attr");
    }

    fn with_node<F: FnOnce(&mut Self, usize)>(
        &mut self,
        kind: &str,
        span: Span,
        role: Option<&str>,
        f: F,
    ) {
        let id = self.emit_node(kind, span, role);
        self.parents.push(id);
        f(self, id);
        self.parents.pop();
    }

    fn emit_use_tree(&mut self, prefix: &str, tree: &UseTree) {
        let seg = path_text(&tree.prefix);
        let full = if prefix.is_empty() {
            seg
        } else if seg.is_empty() {
            prefix.to_owned()
        } else {
            format!("{prefix}::{seg}")
        };
        match &tree.kind {
            UseTreeKind::Simple(alias) => {
                let id = self.emit_node("UsePath", tree.span(), None);
                self.emit_attr(id, "path", &full);
                if let Some(ident) = alias {
                    self.emit_attr(id, "alias", ident.as_str());
                }
            }
            UseTreeKind::Glob(_) => {
                let id = self.emit_node("UsePath", tree.span(), None);
                let glob_path = if full.is_empty() {
                    "*".to_owned()
                } else {
                    format!("{full}::*")
                };
                self.emit_attr(id, "path", &glob_path);
            }
            UseTreeKind::Nested { items, .. } => {
                for (sub, _) in items {
                    self.emit_use_tree(&full, sub);
                }
            }
        }
    }

    fn visit_expr_with_role(&mut self, expr: &Expr, role: Option<&str>) {
        let kind = match &expr.kind {
            ExprKind::Match(_, _, _) => "ExprMatch",
            ExprKind::Call(_, _) => "ExprCall",
            ExprKind::MethodCall(_) => "ExprMethodCall",
            ExprKind::MacCall(_) => "ExprMacCall",
            ExprKind::Path(_, _) => "ExprPath",
            ExprKind::Field(_, _) => "ExprField",
            ExprKind::Index(_, _, _) => "ExprIndex",
            ExprKind::Binary(_, _, _) => "ExprBinary",
            ExprKind::Unary(_, _) => "ExprUnary",
            ExprKind::If(_, _, _) => "ExprIf",
            ExprKind::While(_, _, _) => "ExprWhile",
            ExprKind::ForLoop { .. } => "ExprForLoop",
            ExprKind::Loop(_, _, _) => "ExprLoop",
            ExprKind::Block(_, _) => "ExprBlock",
            ExprKind::Closure(_) => "ExprClosure",
            ExprKind::Ret(_) => "ExprReturn",
            ExprKind::Struct(_) => "ExprStruct",
            ExprKind::Lit(_) => "ExprLit",
            ExprKind::Assign(_, _, _) => "ExprAssign",
            ExprKind::AssignOp(_, _, _) => "ExprAssignOp",
            ExprKind::Let(_, _, _, _) => "ExprLet",
            ExprKind::Try(_) => "ExprTry",
            ExprKind::Tup(_) => "ExprTuple",
            ExprKind::Array(_) => "ExprArray",
            ExprKind::Cast(_, _) => "ExprCast",
            ExprKind::AddrOf(_, _, _) => "ExprAddrOf",
            ExprKind::Range(_, _, _) => "ExprRange",
            ExprKind::Break(_, _) => "ExprBreak",
            ExprKind::Continue(_) => "ExprContinue",
            ExprKind::Paren(_) => "ExprParen",
            _ => "ExprOther",
        };
        self.with_node(kind, expr.span, role, |w, id| match &expr.kind {
            ExprKind::Match(scrutinee, arms, _) => {
                w.visit_expr_with_role(scrutinee, Some("scrutinee"));
                for arm in arms {
                    w.visit_arm_node(arm);
                }
            }
            ExprKind::Call(callee, args) => {
                if let ExprKind::Path(_, path) = &callee.kind {
                    w.emit_attr(id, "callee", &path_text(path));
                }
                w.visit_expr_with_role(callee, Some("callee"));
                for arg in args {
                    w.visit_expr_with_role(arg, Some("arg"));
                }
            }
            ExprKind::MethodCall(call) => {
                w.emit_attr(id, "method", call.seg.ident.as_str());
                w.visit_expr_with_role(&call.receiver, Some("receiver"));
                for arg in &call.args {
                    w.visit_expr_with_role(arg, Some("arg"));
                }
            }
            ExprKind::MacCall(mac) => {
                w.emit_attr(id, "macro", &path_text(&mac.path));
            }
            ExprKind::Path(_, path) => {
                w.emit_attr(id, "path", &path_text(path));
                for seg in &path.segments {
                    if let Some(args) = &seg.args {
                        w.visit_generic_args_types(args);
                    }
                }
            }
            ExprKind::Field(base, ident) => {
                w.emit_attr(id, "field", ident.as_str());
                w.visit_expr_with_role(base, Some("base"));
            }
            ExprKind::Index(base, idx, _) => {
                w.visit_expr_with_role(base, Some("base"));
                w.visit_expr_with_role(idx, Some("index"));
            }
            ExprKind::Binary(op, lhs, rhs) => {
                w.emit_attr(id, "op", op.node.as_str());
                w.visit_expr_with_role(lhs, Some("lhs"));
                w.visit_expr_with_role(rhs, Some("rhs"));
            }
            ExprKind::Unary(op, inner) => {
                w.emit_attr(id, "op", op.as_str());
                w.visit_expr_with_role(inner, Some("operand"));
            }
            ExprKind::Struct(se) => {
                w.emit_attr(id, "path", &path_text(&se.path));
                for f in &se.fields {
                    w.visit_expr_with_role(&f.expr, Some("field_expr"));
                }
                if let ast::StructRest::Base(base) = &se.rest {
                    w.visit_expr_with_role(base, Some("rest"));
                }
            }
            ExprKind::Lit(lit) => {
                w.emit_attr(id, "lit", lit.symbol.as_str());
            }
            ExprKind::Let(pat, scrut, _, _) => {
                w.visit_pat_with_role(pat, Some("pat"));
                w.visit_expr_with_role(scrut, Some("scrutinee"));
            }
            _ => {
                visit::walk_expr(w, expr);
            }
        });
    }

    fn visit_arm_node(&mut self, arm: &Arm) {
        self.with_node("Arm", arm.span, Some("arm"), |w, _id| {
            w.visit_pat_with_role(&arm.pat, Some("pat"));
            if let Some(guard) = &arm.guard {
                w.visit_expr_with_role(&guard.cond, Some("guard"));
            }
            if let Some(body) = &arm.body {
                w.visit_expr_with_role(body, Some("body"));
            }
        });
    }

    fn visit_pat_with_role(&mut self, pat: &Pat, role: Option<&str>) {
        let kind = match &pat.kind {
            PatKind::Wild => "PatWild",
            PatKind::Ident(_, _, _) => "PatIdent",
            PatKind::Path(_, _) => "PatPath",
            PatKind::TupleStruct(_, _, _) => "PatTupleStruct",
            PatKind::Struct(_, _, _, _) => "PatStruct",
            PatKind::Or(_) => "PatOr",
            PatKind::Tuple(_) => "PatTuple",
            PatKind::Slice(_) => "PatSlice",
            PatKind::Expr(_) => "PatLit",
            PatKind::Range(_, _, _) => "PatRange",
            PatKind::Rest => "PatRest",
            PatKind::Ref(_, _, _) => "PatRef",
            PatKind::Paren(_) => "PatParen",
            _ => "PatOther",
        };
        self.with_node(kind, pat.span, role, |w, id| match &pat.kind {
            PatKind::Ident(_, ident, sub) => {
                w.emit_attr(id, "name", ident.as_str());
                if let Some(sub) = sub {
                    w.visit_pat_with_role(sub, Some("subpat"));
                }
            }
            PatKind::Path(_, path) => {
                w.emit_attr(id, "path", &path_text(path));
            }
            PatKind::TupleStruct(_, path, pats) => {
                w.emit_attr(id, "path", &path_text(path));
                for p in pats {
                    w.visit_pat_with_role(p, None);
                }
            }
            PatKind::Struct(_, path, fields, _) => {
                w.emit_attr(id, "path", &path_text(path));
                for f in fields {
                    w.visit_pat_with_role(&f.pat, None);
                }
            }
            PatKind::Or(pats) => {
                for p in pats {
                    w.visit_pat_with_role(p, None);
                }
            }
            _ => {
                visit::walk_pat(w, pat);
            }
        });
    }

    fn visit_generic_args_types(&mut self, args: &GenericArgs) {
        if let GenericArgs::AngleBracketed(ab) = args {
            for arg in &ab.args {
                if let ast::AngleBracketedArg::Arg(GenericArg::Type(ty)) = arg {
                    self.visit_ty_with_role(ty, Some("type_arg"));
                }
            }
        }
    }

    fn visit_ty_with_role(&mut self, ty: &Ty, role: Option<&str>) {
        let kind = match &ty.kind {
            TyKind::Path(_, _) => "TyPath",
            TyKind::Ref(_, _) => "TyRef",
            TyKind::Slice(_) => "TySlice",
            TyKind::Tup(_) => "TyTuple",
            TyKind::Array(_, _) => "TyArray",
            TyKind::Ptr(_) => "TyPtr",
            TyKind::FnPtr(_) => "TyBareFn",
            TyKind::Infer => "TyInfer",
            TyKind::Never => "TyNever",
            _ => "TyOther",
        };
        self.with_node(kind, ty.span, role, |w, id| match &ty.kind {
            TyKind::Path(_, path) => {
                w.emit_attr(id, "path", &path_text(path));
                for seg in &path.segments {
                    if let Some(args) = &seg.args {
                        w.visit_generic_args_types(args);
                    }
                }
            }
            _ => {
                visit::walk_ty(w, ty);
            }
        });
    }

    fn emit_fn_sig(&mut self, sig: &ast::FnSig, parent_id: usize) {
        let param_count = sig.decl.inputs.iter().filter(|p| !p.is_self()).count();
        self.emit_attr(parent_id, "params", &param_count.to_string());
        for param in &sig.decl.inputs {
            self.with_node("Param", param.span, Some("param"), |w, pid| {
                if let PatKind::Ident(_, ident, _) = &param.pat.kind {
                    w.emit_attr(pid, "name", ident.as_str());
                }
                w.emit_attr(pid, "ty", &pprust::ty_to_string(&param.ty));
                w.visit_ty_with_role(&param.ty, Some("ty"));
            });
        }
        if let ast::FnRetTy::Ty(ret_ty) = &sig.decl.output {
            self.visit_ty_with_role(ret_ty, Some("ret_ty"));
        }
    }

    fn emit_fields(&mut self, vd: &ast::VariantData) {
        for field in vd.fields() {
            self.with_node("FieldDef", field.span, Some("field"), |w, fid| {
                if let Some(ident) = field.ident {
                    w.emit_attr(fid, "name", ident.as_str());
                }
                w.emit_attr(fid, "vis", vis_text(&field.vis));
                w.emit_attr(fid, "ty", &pprust::ty_to_string(&field.ty));
                w.visit_ty_with_role(&field.ty, Some("ty"));
            });
        }
    }
}

impl<'ast, W: Write> Visitor<'ast> for FlatWriter<'_, W> {
    fn visit_item(&mut self, item: &'ast Item) {
        let kind = match &item.kind {
            ItemKind::Use(_) => "ItemUse",
            ItemKind::Static(_) => "ItemStatic",
            ItemKind::Const(_) => "ItemConst",
            ItemKind::Fn(_) => "ItemFn",
            ItemKind::Mod(_, _, _) => "ItemMod",
            ItemKind::TyAlias(_) => "ItemTyAlias",
            ItemKind::Enum(_, _, _) => "ItemEnum",
            ItemKind::Struct(_, _, _) => "ItemStruct",
            ItemKind::Union(_, _, _) => "ItemUnion",
            ItemKind::Trait(_) => "ItemTrait",
            ItemKind::Impl(_) => "ItemImpl",
            ItemKind::MacroDef(_, _) => "ItemMacroDef",
            ItemKind::MacCall(_) => "ItemMacCall",
            _ => "ItemOther",
        };
        self.with_node(kind, item.span, None, |w, id| {
            w.emit_attr(id, "vis", vis_text(&item.vis));
            let attr_s = attrs_summary(&item.attrs);
            w.emit_attr(id, "attrs", &attr_s);
            match &item.kind {
                ItemKind::Use(tree) => {
                    w.emit_use_tree("", tree);
                }
                ItemKind::Fn(f) => {
                    w.emit_attr(id, "name", f.ident.as_str());
                    w.emit_fn_sig(&f.sig, id);
                    if let Some(body) = &f.body {
                        w.visit_block(body);
                    }
                }
                ItemKind::Const(c) => {
                    w.emit_attr(id, "name", c.ident.as_str());
                    visit::walk_item(w, item);
                }
                ItemKind::Static(s) => {
                    w.emit_attr(id, "name", s.ident.as_str());
                    w.visit_ty_with_role(&s.ty, Some("ty"));
                    if let Some(expr) = &s.expr {
                        w.visit_expr_with_role(expr, Some("init"));
                    }
                }
                ItemKind::TyAlias(ta) => {
                    w.emit_attr(id, "name", ta.ident.as_str());
                    if let Some(ty) = &ta.ty {
                        w.visit_ty_with_role(ty, Some("ty"));
                    }
                }
                ItemKind::Struct(ident, _, vd) => {
                    w.emit_attr(id, "name", ident.as_str());
                    w.emit_fields(vd);
                }
                ItemKind::Enum(ident, _, def) => {
                    w.emit_attr(id, "name", ident.as_str());
                    for var in &def.variants {
                        w.with_node("Variant", var.span, Some("variant"), |w, vid| {
                            w.emit_attr(vid, "name", var.ident.as_str());
                            w.emit_fields(&var.data);
                        });
                    }
                }
                ItemKind::Mod(_, ident, mod_kind) => {
                    w.emit_attr(id, "name", ident.as_str());
                    if let ast::ModKind::Loaded(items, _, _) = mod_kind {
                        for sub in items {
                            w.visit_item(sub);
                        }
                    }
                }
                ItemKind::Impl(imp) => {
                    w.emit_attr(id, "self_ty", &pprust::ty_to_string(&imp.self_ty));
                    if let Some(of_trait) = &imp.of_trait {
                        w.emit_attr(id, "trait_ref", &path_text(&of_trait.trait_ref.path));
                    }
                    w.visit_ty_with_role(&imp.self_ty, Some("self_ty"));
                    for assoc in &imp.items {
                        w.visit_assoc_item(assoc, visit::AssocCtxt::Impl { of_trait: imp.of_trait.is_some() });
                    }
                }
                ItemKind::Trait(tr) => {
                    w.emit_attr(id, "name", tr.ident.as_str());
                    for assoc in &tr.items {
                        w.visit_assoc_item(assoc, visit::AssocCtxt::Trait);
                    }
                }
                ItemKind::MacCall(mac) => {
                    w.emit_attr(id, "macro", &path_text(&mac.path));
                }
                _ => {
                    visit::walk_item(w, item);
                }
            }
        });
    }

    fn visit_assoc_item(&mut self, item: &'ast AssocItem, _ctxt: visit::AssocCtxt) {
        let kind = match &item.kind {
            AssocItemKind::Fn(_) => "AssocFn",
            AssocItemKind::Const(_) => "AssocConst",
            AssocItemKind::Type(_) => "AssocType",
            AssocItemKind::MacCall(_) => "AssocMacCall",
            _ => "AssocOther",
        };
        self.with_node(kind, item.span, None, |w, id| {
            w.emit_attr(id, "vis", vis_text(&item.vis));
            let attr_s = attrs_summary(&item.attrs);
            w.emit_attr(id, "attrs", &attr_s);
            match &item.kind {
                AssocItemKind::Fn(f) => {
                    w.emit_attr(id, "name", f.ident.as_str());
                    w.emit_fn_sig(&f.sig, id);
                    if let Some(body) = &f.body {
                        w.visit_block(body);
                    }
                }
                AssocItemKind::Const(c) => {
                    w.emit_attr(id, "name", c.ident.as_str());
                    visit::walk_assoc_item(w, item, _ctxt);
                }
                AssocItemKind::Type(ta) => {
                    w.emit_attr(id, "name", ta.ident.as_str());
                    if let Some(ty) = &ta.ty {
                        w.visit_ty_with_role(ty, Some("ty"));
                    }
                }
                _ => {
                    visit::walk_assoc_item(w, item, _ctxt);
                }
            }
        });
    }

    fn visit_stmt(&mut self, stmt: &'ast Stmt) {
        match &stmt.kind {
            StmtKind::Let(local) => self.visit_local(local),
            StmtKind::Item(item) => self.visit_item(item),
            StmtKind::Expr(expr) | StmtKind::Semi(expr) => self.visit_expr_with_role(expr, None),
            StmtKind::MacCall(mac) => {
                let id = self.emit_node("ExprMacCall", stmt.span, None);
                self.emit_attr(id, "macro", &path_text(&mac.mac.path));
            }
            StmtKind::Empty => {}
        }
    }

    fn visit_local(&mut self, local: &'ast Local) {
        self.with_node("Local", local.span, None, |w, id| {
            w.visit_pat_with_role(&local.pat, Some("pat"));
            if let Some(ty) = &local.ty {
                w.emit_attr(id, "ty", &pprust::ty_to_string(ty));
                w.visit_ty_with_role(ty, Some("ty"));
            }
            if let Some(init) = local.kind.init() {
                w.visit_expr_with_role(init, Some("init"));
            }
            if let Some((_, els)) = local.kind.init_else_opt() {
                if let Some(els) = els {
                    w.visit_block(els);
                }
            }
        });
    }

    fn visit_expr(&mut self, expr: &'ast Expr) {
        self.visit_expr_with_role(expr, None);
    }

    fn visit_pat(&mut self, pat: &'ast Pat) {
        self.visit_pat_with_role(pat, None);
    }

    fn visit_ty(&mut self, ty: &'ast Ty) {
        self.visit_ty_with_role(ty, None);
    }
}

fn parse_one_file<W: Write>(path_str: &str, out: &mut W) -> Result<(), String> {
    let source = std::fs::read_to_string(path_str).map_err(|e| format!("{path_str}: {e}"))?;
    let psess = ParseSess::new();
    let file_name = FileName::anon_source_code(path_str);
    let mut parser = rustc_parse::new_parser_from_source_str(
        &psess,
        file_name,
        source,
        StripTokens::Nothing,
    )
    .map_err(|diags| format!("{path_str}: {} lex error(s)", diags.len()))?;
    let krate = parser.parse_crate_mod().map_err(|diag| {
        let msg = format!("{path_str}: parse error");
        diag.cancel();
        msg
    })?;
    if psess.dcx().has_errors().is_some() {
        return Err(format!("{path_str}: parse error"));
    }
    let sf = psess.source_map().lookup_source_file(krate.spans.inner_span.lo());

    writeln!(out, "== {path_str}").expect("write file header");
    let mut writer = FlatWriter {
        sf: &sf,
        out,
        count: 0,
        parents: Vec::new(),
    };
    let crate_id = writer.emit_node("Crate", krate.spans.inner_span, None);
    let crate_attrs = attrs_summary(&krate.attrs);
    writer.emit_attr(crate_id, "attrs", &crate_attrs);
    writer.parents.push(crate_id);
    for item in &krate.items {
        writer.visit_item(item);
    }
    writer.parents.pop();
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.as_slice() != ["--flat"] {
        eprintln!("usage: rust-ast --flat < paths.txt");
        std::process::exit(2);
    }

    let stdin = io::stdin();
    let paths: Vec<String> = stdin
        .lock()
        .lines()
        .filter_map(|l| l.ok())
        .map(|l| l.trim().to_owned())
        .filter(|l| !l.is_empty())
        .collect();

    let version = option_env!("RUST_AST_VERSION").unwrap_or("rustc");
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    writeln!(out, "rust-ast flat {FLAT_FORMAT} {version}").expect("write header");

    let mut had_err = false;
    rustc_span::create_session_globals_then(Edition::Edition2021, &[], None, || {
        for path in &paths {
            if let Err(msg) = parse_one_file(path, &mut out) {
                let _ = out.flush();
                eprintln!("{msg}");
                had_err = true;
            }
        }
    });
    let _ = out.flush();
    if had_err {
        std::process::exit(1);
    }
}
