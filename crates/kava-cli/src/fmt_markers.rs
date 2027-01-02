use kava_lex::{Kind, Position, Punctuation, Token};
use kava_parse::{
    Expr, ExprBlock, MatchArm, MatchExprArm, Program, SpaceRef, Stmt, TopItem, TypeName, TypeSpec,
};

pub(crate) struct TokenMarks {
    pub generic_angles: Vec<bool>,
    pub unary_minus: Vec<bool>,
}

struct AstMarkers<'a> {
    tokens: &'a [Token],
    generic_angles: Vec<bool>,
    unary_minus: Vec<bool>,
}

impl<'a> AstMarkers<'a> {
    fn new(tokens: &'a [Token]) -> Self {
        let n = tokens.len();
        Self {
            tokens,
            generic_angles: vec![false; n],
            unary_minus: vec![false; n],
        }
    }

    fn index_at(&self, pos: Position) -> Option<usize> {
        self.tokens
            .binary_search_by_key(&(pos.line, pos.column), |t| (t.at.line, t.at.column))
            .ok()
    }

    fn mark_angle_pair(&mut self, first: Position, last: Position) {
        if let Some(start_idx) = self.index_at(first) {
            let mut open_idx = start_idx;
            if open_idx > 0 && matches!(self.tokens[open_idx - 1].kind, Kind::Space) {
                open_idx -= 1;
            }
            if open_idx > 0
                && matches!(
                    self.tokens[open_idx - 1].kind,
                    Kind::Punctuation(Punctuation::Less)
                )
            {
                self.generic_angles[open_idx - 1] = true;
            }
        }
        if let Some(end_idx) = self.index_at(last) {
            let mut j = end_idx + 1;
            if matches!(
                self.tokens.get(j).map(|t| &t.kind),
                Some(Kind::Punctuation(Punctuation::Comma))
            ) {
                j += 1;
            }
            if matches!(
                self.tokens.get(j).map(|t| &t.kind),
                Some(Kind::Punctuation(Punctuation::Greater))
            ) {
                self.generic_angles[j] = true;
            }
        }
    }

    fn mark_space_params(&mut self, params: &[(String, Position)]) {
        if let (Some(first), Some(last)) = (params.first(), params.last()) {
            self.mark_angle_pair(first.1, last.1);
        }
    }

    fn mark_space_args(&mut self, args: &[SpaceRef]) {
        if let (Some(first), Some(last)) = (args.first(), args.last()) {
            let first_pos = first.module.as_ref().map(|(_, p)| *p).unwrap_or(first.at);
            self.mark_angle_pair(first_pos, last.at);
        }
    }

    fn mark_affine_space(&mut self, module: &Option<(String, Position)>, space_at: Position) {
        let first_pos = module.as_ref().map(|(_, p)| *p).unwrap_or(space_at);
        self.mark_angle_pair(first_pos, space_at);
    }

    fn visit_type_name(&mut self, ty: &TypeName) {
        match ty {
            TypeName::Scalar(_) | TypeName::Bool | TypeName::String => {}
            TypeName::Named { space_args, .. } => self.mark_space_args(space_args),
            TypeName::Affine {
                space_module,
                space_at,
                ..
            } => self.mark_affine_space(space_module, *space_at),
        }
    }

    fn visit_type_spec(&mut self, spec: &TypeSpec) {
        match spec {
            TypeSpec::Single(t) | TypeSpec::Array { elem: t, .. } => self.visit_type_name(t),
        }
    }

    fn visit_expr_block(&mut self, block: &ExprBlock) {
        for b in &block.binds {
            if let Some(ty) = &b.ty {
                self.visit_type_name(ty);
            }
            self.visit_expr(&b.value);
        }
        self.visit_expr(&block.tail);
    }

    fn visit_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Bool(_, _)
            | Expr::Integer(_, _)
            | Expr::F64(_, _)
            | Expr::String(_, _)
            | Expr::Name(_, _) => {}
            Expr::Negate(inner, at) => {
                if let Some(idx) = self.index_at(*at) {
                    self.unary_minus[idx] = true;
                }
                self.visit_expr(inner);
            }
            Expr::Not(inner, _) => self.visit_expr(inner),
            Expr::Binary { left, right, .. }
            | Expr::Compare { left, right, .. }
            | Expr::And { left, right, .. }
            | Expr::Or { left, right, .. } => {
                self.visit_expr(left);
                self.visit_expr(right);
            }
            Expr::Ternary {
                cond,
                then_expr,
                else_expr,
                ..
            } => {
                self.visit_expr(cond);
                self.visit_expr(then_expr);
                self.visit_expr(else_expr);
            }
            Expr::If {
                cond,
                then_branch,
                else_branch,
                ..
            } => {
                self.visit_expr(cond);
                self.visit_expr_block(then_branch);
                self.visit_expr_block(else_branch);
            }
            Expr::Call {
                space_args, args, ..
            } => {
                self.mark_space_args(space_args);
                for a in args {
                    self.visit_expr(a);
                }
            }
            Expr::Index { index, .. } => self.visit_expr(index),
            Expr::Field { base, .. } => self.visit_expr(base),
            Expr::MethodCall { receiver, args, .. } => {
                self.visit_expr(receiver);
                for a in args {
                    self.visit_expr(a);
                }
            }
            Expr::VariantCall {
                space_args, args, ..
            } => {
                self.mark_space_args(space_args);
                for a in args {
                    self.visit_expr(a);
                }
            }
            Expr::RecordLit {
                space_args,
                base,
                fields,
                ..
            } => {
                self.mark_space_args(space_args);
                if let Some(b) = base {
                    self.visit_expr(b);
                }
                for (_, _, fexpr) in fields {
                    self.visit_expr(fexpr);
                }
            }
            Expr::AffineLit {
                space_module,
                space_at,
                base,
                fields,
                ..
            } => {
                self.mark_affine_space(space_module, *space_at);
                if let Some(b) = base {
                    self.visit_expr(b);
                }
                for (_, _, fexpr) in fields {
                    self.visit_expr(fexpr);
                }
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                self.visit_expr(scrutinee);
                for MatchExprArm { value, .. } in arms {
                    self.visit_expr_block(value);
                }
            }
        }
    }

    fn visit_stmts(&mut self, stmts: &[Stmt]) {
        for stmt in stmts {
            self.visit_stmt(stmt);
        }
    }

    fn visit_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Const { ty, value, .. } => {
                if let Some(t) = ty {
                    self.visit_type_name(t);
                }
                self.visit_expr(value);
            }
            Stmt::Let { ty, value, .. } => {
                self.visit_type_name(ty);
                self.visit_expr(value);
            }
            Stmt::ConstArray {
                elem_ty, elements, ..
            } => {
                self.visit_type_name(elem_ty);
                for el in elements {
                    self.visit_expr(el);
                }
            }
            Stmt::Assign { value, .. } | Stmt::Print { value, .. } => self.visit_expr(value),
            Stmt::StoreIndex { index, value, .. } => {
                self.visit_expr(index);
                self.visit_expr(value);
            }
            Stmt::While { cond, body, .. } => {
                self.visit_expr(cond);
                self.visit_stmts(body);
            }
            Stmt::ForRange {
                ty, lo, hi, body, ..
            } => {
                if let Some((t, _)) = ty {
                    self.visit_type_name(t);
                }
                self.visit_expr(lo);
                self.visit_expr(hi);
                self.visit_stmts(body);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
                ..
            } => {
                self.visit_expr(cond);
                self.visit_stmts(then_body);
                self.visit_stmts(else_body);
            }
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                self.visit_expr(scrutinee);
                for MatchArm { body, .. } in arms {
                    self.visit_stmts(body);
                }
            }
            Stmt::Expect { left, right, .. } => {
                self.visit_expr(left);
                self.visit_expr(right);
            }
            Stmt::Ensure { cond, msg, .. } => {
                self.visit_expr(cond);
                self.visit_expr(msg);
            }
            Stmt::Return { value, .. } => {
                if let Some(v) = value {
                    self.visit_expr(v);
                }
            }
            Stmt::Break { .. } | Stmt::Continue { .. } => {}
            Stmt::CallStmt {
                space_args, args, ..
            } => {
                self.mark_space_args(space_args);
                for a in args {
                    self.visit_expr(a);
                }
            }
            Stmt::MethodCallStmt { receiver, args, .. } => {
                self.visit_expr(receiver);
                for a in args {
                    self.visit_expr(a);
                }
            }
        }
    }

    fn visit_program(&mut self, program: &Program) {
        for item in &program.items {
            match item {
                TopItem::Space(_) => {}
                TopItem::Enum(e) => {
                    for v in &e.variants {
                        for f in &v.fields {
                            self.visit_type_name(f);
                        }
                    }
                }
                TopItem::Record(r) => {
                    self.mark_space_params(&r.space_params);
                    for f in &r.fields {
                        self.visit_type_name(&f.ty);
                    }
                }
                TopItem::Methods(ms) => {
                    self.mark_space_params(&ms.space_params);
                    for m in &ms.methods {
                        for p in &m.params {
                            self.visit_type_spec(&p.ty);
                        }
                        if let kava_parse::ReturnType::Value(t) = &m.ret_ty {
                            self.visit_type_name(t);
                        }
                        self.visit_stmts(&m.body);
                    }
                }
                TopItem::Func(f) => {
                    self.mark_space_params(&f.space_params);
                    for p in &f.params {
                        self.visit_type_spec(&p.ty);
                    }
                    if let kava_parse::ReturnType::Value(t) = &f.ret_ty {
                        self.visit_type_name(t);
                    }
                    self.visit_stmts(&f.body);
                }
                TopItem::Stmt(s) => self.visit_stmt(s),
            }
        }
    }
}

pub(crate) fn collect_token_marks(tokens: &[Token], program: &Program) -> TokenMarks {
    let mut markers = AstMarkers::new(tokens);
    markers.visit_program(program);
    TokenMarks {
        generic_angles: markers.generic_angles,
        unary_minus: markers.unary_minus,
    }
}
