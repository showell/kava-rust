use std::collections::BTreeSet;

use kava_parse::{
    Expr, FuncDef, ImportDecl, ImportKind, MatchArm, MatchExprArm, MethodDef, MethodsDef, Program,
    ReturnType, SpaceRef, Stmt, TopItem, TypeName, TypeSpec,
};

struct Collector {
    module_aliases: BTreeSet<String>,
    bare_refs: BTreeSet<String>,
    qualified_refs: BTreeSet<(String, String)>,
    method_refs: BTreeSet<String>,
}

#[derive(Clone)]
struct Scope<'a> {
    locals: BTreeSet<String>,
    space_params: BTreeSet<String>,
    skip_bare: Option<&'a str>,
    skip_method: Option<&'a str>,
}

impl<'a> Scope<'a> {
    fn top(skip_bare: Option<&'a str>) -> Self {
        Self {
            locals: BTreeSet::new(),
            space_params: BTreeSet::new(),
            skip_bare,
            skip_method: None,
        }
    }

    fn is_local(&self, name: &str) -> bool {
        self.locals.contains(name)
    }

    fn is_space_param(&self, name: &str) -> bool {
        self.space_params.contains(name)
    }
}

impl Collector {
    fn new(imports: &[ImportDecl]) -> Self {
        let mut module_aliases = BTreeSet::new();
        for imp in imports {
            if let ImportKind::Module { alias } = &imp.kind {
                let bound = match alias {
                    Some((name, _)) => name.clone(),
                    None => imp.module.clone(),
                };
                module_aliases.insert(bound);
            }
        }
        Self {
            module_aliases,
            bare_refs: BTreeSet::new(),
            qualified_refs: BTreeSet::new(),
            method_refs: BTreeSet::new(),
        }
    }

    fn note_bare(&mut self, name: &str, scope: &Scope<'_>) {
        if scope.is_local(name) {
            return;
        }
        if scope.skip_bare == Some(name) {
            return;
        }
        self.bare_refs.insert(name.to_owned());
    }

    fn note_type_bare(&mut self, name: &str, scope: &Scope<'_>) {
        if scope.is_space_param(name) {
            return;
        }
        if scope.skip_bare == Some(name) {
            return;
        }
        self.bare_refs.insert(name.to_owned());
    }

    fn note_qualified(&mut self, module: &str, member: &str) {
        self.qualified_refs
            .insert((module.to_owned(), member.to_owned()));
    }

    fn note_method(&mut self, method: &str, scope: &Scope<'_>) {
        if scope.skip_method == Some(method) {
            return;
        }
        self.method_refs.insert(method.to_owned());
    }

    fn visit_space_ref(&mut self, sr: &SpaceRef, scope: &Scope<'_>) {
        match &sr.module {
            Some((m, _)) => self.note_qualified(m, &sr.name),
            None => self.note_type_bare(&sr.name, scope),
        }
    }

    fn visit_type_name(&mut self, ty: &TypeName, scope: &Scope<'_>) {
        match ty {
            TypeName::Scalar(_) | TypeName::Bool | TypeName::String => {}
            TypeName::Named {
                module,
                name,
                space_args,
                ..
            } => {
                match module {
                    Some((m, _)) => self.note_qualified(m, name),
                    None => self.note_type_bare(name, scope),
                }
                for sa in space_args {
                    self.visit_space_ref(sa, scope);
                }
            }
            TypeName::Affine {
                space_module,
                space_name,
                ..
            } => match space_module {
                Some((m, _)) => self.note_qualified(m, space_name),
                None => self.note_type_bare(space_name, scope),
            },
        }
    }

    fn visit_type_spec(&mut self, spec: &TypeSpec, scope: &Scope<'_>) {
        match spec {
            TypeSpec::Single(t) | TypeSpec::Array { elem: t, .. } => self.visit_type_name(t, scope),
        }
    }

    fn visit_return_type(&mut self, ret: &ReturnType, scope: &Scope<'_>) {
        match ret {
            ReturnType::Void => {}
            ReturnType::Value(t) => self.visit_type_name(t, scope),
        }
    }

    fn visit_expr(&mut self, expr: &Expr, scope: &Scope<'_>) {
        match expr {
            Expr::Bool(_, _) | Expr::Integer(_, _) | Expr::F64(_, _) | Expr::String(_, _) => {}
            Expr::Negate(inner, _) | Expr::Not(inner, _) => self.visit_expr(inner, scope),
            Expr::Name(name, _) => self.note_bare(name, scope),
            Expr::Binary { left, right, .. }
            | Expr::Compare { left, right, .. }
            | Expr::And { left, right, .. }
            | Expr::Or { left, right, .. } => {
                self.visit_expr(left, scope);
                self.visit_expr(right, scope);
            }
            Expr::Ternary {
                cond,
                then_expr,
                else_expr,
                ..
            } => {
                self.visit_expr(cond, scope);
                self.visit_expr(then_expr, scope);
                self.visit_expr(else_expr, scope);
            }
            Expr::If {
                cond,
                then_branch,
                else_branch,
                ..
            } => {
                self.visit_expr(cond, scope);
                self.visit_expr_block(then_branch, scope);
                self.visit_expr_block(else_branch, scope);
            }
            Expr::Call {
                name,
                space_args,
                args,
                ..
            } => {
                self.note_bare(name, scope);
                for sa in space_args {
                    self.visit_space_ref(sa, scope);
                }
                for a in args {
                    self.visit_expr(a, scope);
                }
            }
            Expr::Index {
                module,
                array,
                index,
                ..
            } => {
                match module {
                    Some((m, _)) => self.note_qualified(m, array),
                    None => self.note_bare(array, scope),
                }
                self.visit_expr(index, scope);
            }
            Expr::Field { base, member, .. } => {
                if let Expr::Name(mod_name, _) = base.as_ref() {
                    if !scope.is_local(mod_name) && self.module_aliases.contains(mod_name) {
                        self.note_qualified(mod_name, member);
                        return;
                    }
                }
                self.visit_expr(base, scope);
            }
            Expr::MethodCall {
                receiver,
                method,
                args,
                ..
            } => {
                let mut is_mod_call = false;
                if let Expr::Name(mod_name, _) = receiver.as_ref() {
                    if !scope.is_local(mod_name) && self.module_aliases.contains(mod_name) {
                        self.note_qualified(mod_name, method);
                        is_mod_call = true;
                    }
                }
                if !is_mod_call {
                    self.visit_expr(receiver, scope);
                    self.note_method(method, scope);
                }
                for a in args {
                    self.visit_expr(a, scope);
                }
            }
            Expr::VariantCall {
                module,
                enum_name,
                variant,
                space_args,
                args,
                ..
            } => {
                match module {
                    Some((m, _)) => {
                        if !scope.is_local(m) && self.module_aliases.contains(m) {
                            self.note_qualified(m, enum_name);
                        } else {
                            self.note_bare(m, scope);
                        }
                        self.note_method(variant, scope);
                    }
                    None => {
                        if !scope.is_local(enum_name) && self.module_aliases.contains(enum_name) {
                            self.note_qualified(enum_name, variant);
                        } else {
                            self.note_bare(enum_name, scope);
                            self.note_method(variant, scope);
                        }
                    }
                }
                for sa in space_args {
                    self.visit_space_ref(sa, scope);
                }
                for a in args {
                    self.visit_expr(a, scope);
                }
            }
            Expr::RecordLit {
                module,
                name,
                space_args,
                base,
                fields,
                ..
            } => {
                match module {
                    Some((m, _)) => self.note_qualified(m, name),
                    None => self.note_type_bare(name, scope),
                }
                for sa in space_args {
                    self.visit_space_ref(sa, scope);
                }
                if let Some(b) = base {
                    self.visit_expr(b, scope);
                }
                for (_, _, fexpr) in fields {
                    self.visit_expr(fexpr, scope);
                }
            }
            Expr::AffineLit {
                space_module,
                space_name,
                base,
                fields,
                ..
            } => {
                match space_module {
                    Some((m, _)) => self.note_qualified(m, space_name),
                    None => self.note_type_bare(space_name, scope),
                }
                if let Some(b) = base {
                    self.visit_expr(b, scope);
                }
                for (_, _, fexpr) in fields {
                    self.visit_expr(fexpr, scope);
                }
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                self.visit_expr(scrutinee, scope);
                for arm in arms {
                    self.visit_match_expr_arm(arm, scope);
                }
            }
        }
    }

    fn visit_match_pattern<'a>(&mut self, pattern: &kava_parse::MatchPattern, outer: &Scope<'a>) -> Scope<'a> {
        let mut inner = outer.clone();
        if let kava_parse::MatchPattern::Variants(pats) = pattern {
            for pat in pats {
                match &pat.module {
                    Some((m, _)) => self.note_qualified(m, &pat.enum_name),
                    None => self.note_type_bare(&pat.enum_name, outer),
                }
                for (b, _) in &pat.bindings {
                    if b != "_" {
                        inner.locals.insert(b.clone());
                    }
                }
            }
        }
        inner
    }

    fn visit_expr_block(&mut self, block: &kava_parse::ExprBlock, scope: &Scope<'_>) {
        let mut child = scope.clone();
        for b in &block.binds {
            if let Some(t) = &b.ty {
                self.visit_type_name(t, &child);
            }
            self.visit_expr(&b.value, &child);
            child.locals.insert(b.name.clone());
        }
        self.visit_expr(&block.tail, &child);
    }

    fn visit_match_expr_arm(&mut self, arm: &MatchExprArm, outer: &Scope<'_>) {
        let inner = self.visit_match_pattern(&arm.pattern, outer);
        self.visit_expr_block(&arm.value, &inner);
    }

    fn visit_match_arm(&mut self, arm: &MatchArm, outer: &Scope<'_>) {
        let mut inner = self.visit_match_pattern(&arm.pattern, outer);
        self.visit_stmts(&arm.body, &mut inner, true);
    }

    fn visit_stmts(&mut self, stmts: &[Stmt], scope: &mut Scope<'_>, is_local_scope: bool) {
        for stmt in stmts {
            self.visit_stmt(stmt, scope, is_local_scope);
        }
    }

    fn visit_stmt(&mut self, stmt: &Stmt, scope: &mut Scope<'_>, is_local_scope: bool) {
        match stmt {
            Stmt::Const { name, ty, value, .. } => {
                if let Some(t) = ty {
                    self.visit_type_name(t, scope);
                }
                self.visit_expr(value, scope);
                if is_local_scope {
                    scope.locals.insert(name.clone());
                }
            }
            Stmt::Let { name, ty, value, .. } => {
                self.visit_type_name(ty, scope);
                self.visit_expr(value, scope);
                if is_local_scope {
                    scope.locals.insert(name.clone());
                }
            }
            Stmt::ConstArray {
                name,
                elem_ty,
                elements,
                ..
            } => {
                self.visit_type_name(elem_ty, scope);
                for el in elements {
                    self.visit_expr(el, scope);
                }
                if is_local_scope {
                    scope.locals.insert(name.clone());
                }
            }
            Stmt::Assign { name, value, .. } => {
                self.note_bare(name, scope);
                self.visit_expr(value, scope);
            }
            Stmt::StoreIndex {
                array,
                index,
                value,
                ..
            } => {
                self.note_bare(array, scope);
                self.visit_expr(index, scope);
                self.visit_expr(value, scope);
            }
            Stmt::While { cond, body, .. } => {
                self.visit_expr(cond, scope);
                let mut inner = scope.clone();
                self.visit_stmts(body, &mut inner, true);
            }
            Stmt::ForRange {
                name,
                ty,
                lo,
                hi,
                body,
                ..
            } => {
                if let Some((t, _)) = ty {
                    self.visit_type_name(t, scope);
                }
                self.visit_expr(lo, scope);
                self.visit_expr(hi, scope);
                let mut inner = scope.clone();
                inner.locals.insert(name.clone());
                self.visit_stmts(body, &mut inner, true);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                self.visit_expr(cond, scope);
                let mut then_scope = scope.clone();
                self.visit_stmts(then_body, &mut then_scope, true);
                let mut else_scope = scope.clone();
                self.visit_stmts(else_body, &mut else_scope, true);
            }
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                self.visit_expr(scrutinee, scope);
                for arm in arms {
                    self.visit_match_arm(arm, scope);
                }
            }
            Stmt::Expect { left, right, .. } => {
                self.visit_expr(left, scope);
                self.visit_expr(right, scope);
            }
            Stmt::Ensure { cond, msg, .. } => {
                self.visit_expr(cond, scope);
                self.visit_expr(msg, scope);
            }
            Stmt::Return { value, .. } => {
                if let Some(v) = value {
                    self.visit_expr(v, scope);
                }
            }
            Stmt::Break { .. } | Stmt::Continue { .. } => {}
            Stmt::CallStmt {
                module,
                name,
                space_args,
                args,
                ..
            } => {
                match module {
                    Some((m, _)) => {
                        if !scope.is_local(m) && self.module_aliases.contains(m) {
                            self.note_qualified(m, name);
                        } else {
                            self.note_bare(m, scope);
                            self.note_method(name, scope);
                        }
                    }
                    None => self.note_bare(name, scope),
                }
                for sa in space_args {
                    self.visit_space_ref(sa, scope);
                }
                for a in args {
                    self.visit_expr(a, scope);
                }
            }
            Stmt::MethodCallStmt {
                receiver,
                method,
                args,
                ..
            } => {
                let mut is_mod_call = false;
                if let Expr::Name(mod_name, _) = receiver {
                    if !scope.is_local(mod_name) && self.module_aliases.contains(mod_name) {
                        self.note_qualified(mod_name, method);
                        is_mod_call = true;
                    }
                }
                if !is_mod_call {
                    self.visit_expr(receiver, scope);
                    self.note_method(method, scope);
                }
                for a in args {
                    self.visit_expr(a, scope);
                }
            }
            Stmt::Print { value, .. } => self.visit_expr(value, scope),
        }
    }

    fn visit_func(&mut self, func: &FuncDef) {
        let mut scope = Scope::top(Some(&func.name));
        for (sp, _) in &func.space_params {
            scope.space_params.insert(sp.clone());
        }
        for p in &func.params {
            self.visit_type_spec(&p.ty, &scope);
            scope.locals.insert(p.name.clone());
        }
        self.visit_return_type(&func.ret_ty, &scope);
        self.visit_stmts(&func.body, &mut scope, true);
    }

    fn visit_method(&mut self, owner: &MethodsDef, method: &MethodDef) {
        let mut scope = Scope {
            locals: BTreeSet::new(),
            space_params: BTreeSet::new(),
            skip_bare: Some(&owner.record_name),
            skip_method: Some(&method.name),
        };
        scope.locals.insert("self".to_owned());
        for (sp, _) in &owner.space_params {
            scope.space_params.insert(sp.clone());
        }
        for p in &method.params {
            self.visit_type_spec(&p.ty, &scope);
            scope.locals.insert(p.name.clone());
        }
        self.visit_return_type(&method.ret_ty, &scope);
        self.visit_stmts(&method.body, &mut scope, true);
    }
}

#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) enum DeclKind {
    Space,
    Enum,
    Record,
    Func,
    ExportFunc,
    Method,
    Const,
    ConstArray,
    Let,
}

impl DeclKind {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            DeclKind::Space => "space",
            DeclKind::Enum => "enum",
            DeclKind::Record => "record",
            DeclKind::Func => "func",
            DeclKind::ExportFunc => "export_func",
            DeclKind::Method => "method",
            DeclKind::Const => "const",
            DeclKind::ConstArray => "const_array",
            DeclKind::Let => "let",
        }
    }
}

pub(crate) struct DeclFact {
    pub kind: DeclKind,
    pub name: String,
    pub owner: Option<String>,
    pub line: usize,
    pub is_private: bool,
}

pub(crate) struct ImportItemFact {
    pub name: String,
    pub alias: Option<String>,
    pub line: usize,
}

pub(crate) enum ImportFactKind {
    Module { alias: Option<String> },
    Items(Vec<ImportItemFact>),
}

pub(crate) struct ImportFact {
    pub line: usize,
    pub module: String,
    pub kind: ImportFactKind,
}

pub(crate) struct ProgramFacts {
    pub total_lines: usize,
    pub has_top_exec: bool,
    pub imports: Vec<ImportFact>,
    pub decls: Vec<DeclFact>,
    pub bare_refs: BTreeSet<String>,
    pub qualified_refs: BTreeSet<(String, String)>,
    pub method_refs: BTreeSet<String>,
}

fn make_decl(kind: DeclKind, name: &str, owner: Option<&str>, line: usize) -> DeclFact {
    DeclFact {
        kind,
        name: name.to_owned(),
        owner: owner.map(str::to_owned),
        line,
        is_private: name.starts_with('_'),
    }
}

pub(crate) fn collect_facts(program: &Program, total_lines: usize) -> ProgramFacts {
    let mut col = Collector::new(&program.imports);
    let mut has_top_exec = false;
    let mut decls = Vec::new();

    for item in &program.items {
        match item {
            TopItem::Space(s) => {
                decls.push(make_decl(DeclKind::Space, &s.name, None, s.name_at.line));
            }
            TopItem::Enum(e) => {
                decls.push(make_decl(DeclKind::Enum, &e.name, None, e.name_at.line));
                let scope = Scope::top(Some(&e.name));
                for v in &e.variants {
                    for f in &v.fields {
                        col.visit_type_name(f, &scope);
                    }
                }
            }
            TopItem::Record(r) => {
                decls.push(make_decl(DeclKind::Record, &r.name, None, r.name_at.line));
                let mut scope = Scope::top(Some(&r.name));
                for (sp, _) in &r.space_params {
                    scope.space_params.insert(sp.clone());
                }
                for f in &r.fields {
                    col.visit_type_name(&f.ty, &scope);
                }
            }
            TopItem::Methods(ms) => {
                for m in &ms.methods {
                    decls.push(make_decl(
                        DeclKind::Method,
                        &m.name,
                        Some(&ms.record_name),
                        m.name_at.line,
                    ));
                    col.visit_method(ms, m);
                }
            }
            TopItem::Func(f) => {
                let kind = if f.exported.is_some() {
                    has_top_exec = true;
                    col.bare_refs.insert(f.name.clone());
                    DeclKind::ExportFunc
                } else {
                    DeclKind::Func
                };
                decls.push(make_decl(kind, &f.name, None, f.name_at.line));
                col.visit_func(f);
            }
            TopItem::Stmt(s) => match s {
                Stmt::Const { name, name_at, .. } => {
                    decls.push(make_decl(DeclKind::Const, name, None, name_at.line));
                    let mut scope = Scope::top(Some(name));
                    col.visit_stmt(s, &mut scope, false);
                }
                Stmt::ConstArray { name, name_at, .. } => {
                    decls.push(make_decl(DeclKind::ConstArray, name, None, name_at.line));
                    let mut scope = Scope::top(Some(name));
                    col.visit_stmt(s, &mut scope, false);
                }
                Stmt::Let { name, name_at, .. } => {
                    decls.push(make_decl(DeclKind::Let, name, None, name_at.line));
                    let mut scope = Scope::top(Some(name));
                    col.visit_stmt(s, &mut scope, false);
                }
                Stmt::Assign { .. }
                | Stmt::StoreIndex { .. }
                | Stmt::While { .. }
                | Stmt::ForRange { .. }
                | Stmt::If { .. }
                | Stmt::Match { .. }
                | Stmt::Expect { .. }
                | Stmt::Ensure { .. }
                | Stmt::Return { .. }
                | Stmt::Break { .. }
                | Stmt::Continue { .. }
                | Stmt::CallStmt { .. }
                | Stmt::MethodCallStmt { .. }
                | Stmt::Print { .. } => {
                    has_top_exec = true;
                    let mut scope = Scope::top(None);
                    col.visit_stmt(s, &mut scope, false);
                }
            },
        }
    }

    let imports = program
        .imports
        .iter()
        .map(|imp| ImportFact {
            line: imp.at.line,
            module: imp.module.clone(),
            kind: match &imp.kind {
                ImportKind::Module { alias } => ImportFactKind::Module {
                    alias: alias.as_ref().map(|(a, _)| a.clone()),
                },
                ImportKind::Items(items) => ImportFactKind::Items(
                    items
                        .iter()
                        .map(|it| ImportItemFact {
                            name: it.name.clone(),
                            alias: it.alias.as_ref().map(|(a, _)| a.clone()),
                            line: it.name_at.line,
                        })
                        .collect(),
                ),
            },
        })
        .collect();

    ProgramFacts {
        total_lines,
        has_top_exec,
        imports,
        decls,
        bare_refs: col.bare_refs,
        qualified_refs: col.qualified_refs,
        method_refs: col.method_refs,
    }
}
