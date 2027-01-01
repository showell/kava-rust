use std::collections::BTreeSet;

use kava_lex::{Kind, Position, Punctuation, Token, Tokens};
use kava_vocab::MAX_STMT_NESTING;

use crate::ast::{
    AffineKind, EnumDef, EnumVariantDef, Expr, FuncDef, ImportDecl, MatchArm, Param, Program,
    RecordDef, RecordFieldDef, Refusal, ReturnType, SpaceDef, Stmt, TopItem, TypeName, TypeSpec,
};

#[derive(Copy, Clone, Eq, PartialEq)]
enum StmtCtx {
    TopLevel,
    FuncBody,
    LoopBody,
    IfBody,
    MatchArm,
}

pub(crate) struct Parser<'a> {
    pub(crate) tokens: &'a [Token],
    pub(crate) end_at: Position,
    pub(crate) pos: usize,
    pub(crate) stmt_depth: usize,
    pub(crate) expr_depth: usize,
    pub(crate) imported_modules: BTreeSet<String>,
}

impl<'a> Parser<'a> {
    pub(crate) fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos)
    }

    pub(crate) fn current_at(&self) -> Position {
        self.peek().map_or(self.end_at, |tok| tok.at)
    }

    pub(crate) fn expect_kind(&mut self, want: Kind, label: &'static str) -> Result<(), Refusal> {
        match self.peek() {
            Some(tok) if tok.kind == want => {
                self.pos += 1;
                Ok(())
            }
            _ => Err(Refusal::Expected {
                expected: label,
                at: self.current_at(),
            }),
        }
    }

    pub(crate) fn expect_punct(
        &mut self,
        want: Punctuation,
        label: &'static str,
    ) -> Result<(), Refusal> {
        self.expect_kind(Kind::Punctuation(want), label)
    }

    pub(crate) fn parse_space_ref(
        &mut self,
    ) -> Result<(Option<(String, Position)>, String, Position), Refusal> {
        let (first, first_at) = self.expect_name("a space name")?;
        if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Dot),
                ..
            })
        ) {
            self.pos += 1;
            let (name, at) = self.expect_name("a space name")?;
            Ok((Some((first, first_at)), name, at))
        } else {
            Ok((None, first, first_at))
        }
    }

    fn expect_type_name(&mut self) -> Result<TypeName, Refusal> {
        match self.peek() {
            Some(Token {
                kind: Kind::Type(ty),
                ..
            }) => {
                let ty = *ty;
                self.pos += 1;
                Ok(TypeName::Scalar(ty))
            }
            Some(Token {
                kind: Kind::StringType,
                ..
            }) => {
                self.pos += 1;
                Ok(TypeName::String)
            }
            Some(Token {
                kind: Kind::Name(first),
                at: first_at,
            }) => {
                let first = first.clone();
                let first_at = *first_at;
                self.pos += 1;
                if let Some(kind) = AffineKind::from_name(&first) {
                    if matches!(
                        self.peek(),
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::Less),
                            ..
                        })
                    ) {
                        self.pos += 1;
                        let (space_module, space_name, space_at) = self.parse_space_ref()?;
                        self.expect_punct(Punctuation::Greater, "`>`")?;
                        return Ok(TypeName::Affine {
                            kind,
                            space_module,
                            space_name,
                            space_at,
                            at: first_at,
                        });
                    }
                }
                if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Dot),
                        ..
                    })
                ) {
                    self.pos += 1;
                    let (name, at) = self.expect_name("a type name")?;
                    Ok(TypeName::Named {
                        module: Some((first, first_at)),
                        name,
                        at,
                    })
                } else {
                    Ok(TypeName::Named {
                        module: None,
                        name: first,
                        at: first_at,
                    })
                }
            }
            _ => Err(Refusal::Expected {
                expected: "a type",
                at: self.current_at(),
            }),
        }
    }

    fn expect_type_spec(&mut self) -> Result<TypeSpec, Refusal> {
        let ty = self.expect_type_name()?;
        if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenBracket),
                ..
            })
        ) {
            self.pos += 1;
            self.expect_punct(Punctuation::CloseBracket, "`]`")?;
            Ok(TypeSpec::Array(ty))
        } else {
            Ok(TypeSpec::Single(ty))
        }
    }

    fn parse_array_lit(&mut self) -> Result<Vec<Expr>, Refusal> {
        self.expect_punct(Punctuation::OpenBracket, "`[`")?;
        let mut elements = Vec::new();
        while !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseBracket),
                ..
            })
        ) {
            elements.push(self.parse_expr()?);
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Comma),
                    ..
                })
            ) {
                self.pos += 1;
            } else {
                break;
            }
        }
        self.expect_punct(Punctuation::CloseBracket, "`]`")?;
        Ok(elements)
    }

    fn expect_return_type(&mut self) -> Result<ReturnType, Refusal> {
        if matches!(self.peek(), Some(Token { kind: Kind::Void, .. })) {
            self.pos += 1;
            Ok(ReturnType::Void)
        } else {
            Ok(ReturnType::Value(self.expect_type_name()?))
        }
    }

    pub(crate) fn expect_name(&mut self, label: &'static str) -> Result<(String, Position), Refusal> {
        match self.peek() {
            Some(tok) => match &tok.kind {
                Kind::Name(name) => {
                    let out = (name.clone(), tok.at);
                    self.pos += 1;
                    Ok(out)
                }
                _ => Err(Refusal::Expected {
                    expected: label,
                    at: tok.at,
                }),
            },
            None => Err(Refusal::Expected {
                expected: label,
                at: self.end_at,
            }),
        }
    }

    fn parse_block(&mut self, ctx: StmtCtx) -> Result<(Vec<Stmt>, Position), Refusal> {
        let open_at = self.current_at();
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        let counted = ctx != StmtCtx::FuncBody;
        if counted {
            if self.stmt_depth >= MAX_STMT_NESTING {
                return Err(Refusal::TooDeeplyNested { at: open_at });
            }
            self.stmt_depth += 1;
        }
        let mut body = Vec::new();
        while !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseBrace),
                ..
            })
        ) {
            if self.peek().is_none() {
                if counted {
                    self.stmt_depth -= 1;
                }
                return Err(Refusal::Expected {
                    expected: "`}`",
                    at: self.end_at,
                });
            }
            match self.parse_stmt(ctx) {
                Ok(stmt) => body.push(stmt),
                Err(e) => {
                    if counted {
                        self.stmt_depth -= 1;
                    }
                    return Err(e);
                }
            }
        }
        if counted {
            self.stmt_depth -= 1;
        }
        let close_at = self.current_at();
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        if ctx != StmtCtx::FuncBody && body.is_empty() {
            return Err(Refusal::EmptyBlock { at: close_at });
        }
        Ok((body, close_at))
    }

    fn parse_if(&mut self) -> Result<Stmt, Refusal> {
        self.expect_kind(Kind::If, "`if`")?;
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let cond_at = self.current_at();
        let cond = self.parse_expr()?;
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        let (then_body, _) = self.parse_block(StmtCtx::IfBody)?;
        let else_body = if matches!(self.peek(), Some(Token { kind: Kind::Else, .. })) {
            self.pos += 1;
            if let Some(Token {
                kind: Kind::If,
                at: elif_at,
            }) = self.peek()
            {
                let elif_at = *elif_at;
                if self.stmt_depth >= MAX_STMT_NESTING {
                    return Err(Refusal::TooDeeplyNested { at: elif_at });
                }
                self.stmt_depth += 1;
                let res = self.parse_if();
                self.stmt_depth -= 1;
                vec![res?]
            } else {
                self.parse_block(StmtCtx::IfBody)?.0
            }
        } else {
            Vec::new()
        };
        Ok(Stmt::If {
            cond,
            cond_at,
            then_body,
            else_body,
        })
    }

    fn parse_params(&mut self) -> Result<Vec<Param>, Refusal> {
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let mut params = Vec::new();
        if !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseParen),
                ..
            })
        ) {
            loop {
                let (name, at) = self.expect_name("a parameter name")?;
                self.expect_punct(Punctuation::Colon, "`:`")?;
                let ty = self.expect_type_spec()?;
                params.push(Param { name, at, ty });
                if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Comma),
                        ..
                    })
                ) {
                    self.pos += 1;
                } else {
                    break;
                }
            }
        }
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        Ok(params)
    }

    fn parse_enum(&mut self) -> Result<EnumDef, Refusal> {
        self.expect_kind(Kind::Enum, "`enum`")?;
        let (name, name_at) = self.expect_name("an enum name")?;
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        let mut variants = Vec::new();
        while !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseBrace),
                ..
            })
        ) {
            if self.peek().is_none() {
                return Err(Refusal::Expected {
                    expected: "`}`",
                    at: self.end_at,
                });
            }
            let (vname, vat) = self.expect_name("a variant name")?;
            let mut fields = Vec::new();
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::OpenParen),
                    ..
                })
            ) {
                self.pos += 1;
                if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::CloseParen),
                        ..
                    })
                ) {
                    return Err(Refusal::EmptyVariantPayload {
                        at: self.current_at(),
                    });
                }
                loop {
                    let ty = self.expect_type_name()?;
                    if let Some(Token {
                        kind: Kind::Punctuation(Punctuation::OpenBracket),
                        at,
                    }) = self.peek()
                    {
                        return Err(Refusal::ArrayFieldInEnum { at: *at });
                    }
                    fields.push(ty);
                    if matches!(
                        self.peek(),
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::Comma),
                            ..
                        })
                    ) {
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                self.expect_punct(Punctuation::CloseParen, "`)`")?;
            }
            variants.push(EnumVariantDef {
                name: vname,
                name_at: vat,
                fields,
            });
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Comma),
                    ..
                })
            ) {
                self.pos += 1;
            } else {
                break;
            }
        }
        let close_at = self.current_at();
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        if variants.is_empty() {
            return Err(Refusal::EmptyBlock { at: close_at });
        }
        Ok(EnumDef {
            name,
            name_at,
            variants,
        })
    }

    fn parse_match(&mut self) -> Result<Stmt, Refusal> {
        let at = self.current_at();
        self.expect_kind(Kind::Match, "`match`")?;
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let scrutinee_at = self.current_at();
        let scrutinee = self.parse_expr()?;
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        let mut arms = Vec::new();
        while !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseBrace),
                ..
            })
        ) {
            if self.peek().is_none() {
                return Err(Refusal::Expected {
                    expected: "`}`",
                    at: self.end_at,
                });
            }
            let (module, enum_name, enum_at, variant, variant_at, bindings) =
                self.parse_match_arm_head()?;
            let (body, _) = self.parse_block(StmtCtx::MatchArm)?;
            arms.push(MatchArm {
                module,
                enum_name,
                enum_at,
                variant,
                variant_at,
                bindings,
                body,
            });
        }
        let close_at = self.current_at();
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        if arms.is_empty() {
            return Err(Refusal::EmptyBlock { at: close_at });
        }
        Ok(Stmt::Match {
            scrutinee,
            scrutinee_at,
            arms,
            at,
        })
    }

    fn parse_record(&mut self) -> Result<RecordDef, Refusal> {
        self.expect_kind(Kind::Record, "`record`")?;
        let (name, name_at) = self.expect_name("a record name")?;
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        let mut fields = Vec::new();
        while !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseBrace),
                ..
            })
        ) {
            if self.peek().is_none() {
                return Err(Refusal::Expected {
                    expected: "`}`",
                    at: self.end_at,
                });
            }
            let (fname, fname_at) = self.expect_name("a field name")?;
            self.expect_punct(Punctuation::Colon, "`:`")?;
            let ty = self.expect_type_name()?;
            if let Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenBracket),
                at,
            }) = self.peek()
            {
                return Err(Refusal::ArrayFieldInRecord { at: *at });
            }
            fields.push(RecordFieldDef {
                name: fname,
                name_at: fname_at,
                ty,
            });
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Comma),
                    ..
                })
            ) {
                self.pos += 1;
            } else {
                break;
            }
        }
        let close_at = self.current_at();
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        if fields.is_empty() {
            return Err(Refusal::EmptyRecord { at: close_at });
        }
        Ok(RecordDef {
            name,
            name_at,
            fields,
        })
    }

    fn parse_space(&mut self) -> Result<SpaceDef, Refusal> {
        self.expect_kind(Kind::Space, "`space`")?;
        let (name, name_at) = self.expect_name("a space name")?;
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        Ok(SpaceDef { name, name_at })
    }

    fn parse_func(&mut self) -> Result<FuncDef, Refusal> {
        self.expect_kind(Kind::Function, "`function`")?;
        let (name, name_at) = self.expect_name("a function name")?;
        let params = self.parse_params()?;
        self.expect_punct(Punctuation::Colon, "`:`")?;
        let ret_ty = self.expect_return_type()?;
        let (body, end_at) = self.parse_block(StmtCtx::FuncBody)?;
        Ok(FuncDef {
            name,
            name_at,
            params,
            ret_ty,
            body,
            end_at,
        })
    }

    fn parse_const_stmt(&mut self) -> Result<Stmt, Refusal> {
        self.pos += 1;
        let (name, name_at) = self.expect_name("a name after `const`")?;
        self.expect_punct(Punctuation::Colon, "`:`")?;
        match self.expect_type_spec()? {
            TypeSpec::Single(ty) => {
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let value = self.parse_expr()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::Const {
                    name,
                    name_at,
                    ty,
                    value,
                })
            }
            TypeSpec::Array(elem_ty) => {
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let elements = self.parse_array_lit()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::ConstArray {
                    name,
                    name_at,
                    elem_ty,
                    elements,
                })
            }
        }
    }

    fn parse_let_stmt(&mut self, ctx: StmtCtx, at: Position) -> Result<Stmt, Refusal> {
        if ctx == StmtCtx::MatchArm {
            return Err(Refusal::LetInMatch { at });
        }
        if matches!(ctx, StmtCtx::LoopBody | StmtCtx::IfBody) {
            return Err(Refusal::LetInBlock { at });
        }
        self.pos += 1;
        let (name, name_at) = self.expect_name("a name after `let`")?;
        self.expect_punct(Punctuation::Colon, "`:`")?;
        let ty = self.expect_type_name()?;
        self.expect_punct(Punctuation::Equals, "`=`")?;
        let value = self.parse_expr()?;
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        Ok(Stmt::Let {
            name,
            name_at,
            ty,
            value,
        })
    }

    fn parse_expect_stmt(&mut self, at: Position) -> Result<Stmt, Refusal> {
        self.pos += 1;
        let left = self.parse_additive()?;
        let (rel, _) = self.peek_relation().ok_or_else(|| Refusal::Expected {
            expected: "a comparison operator",
            at: self.current_at(),
        })?;
        self.pos += 1;
        let right = self.parse_additive()?;
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        Ok(Stmt::Expect {
            rel,
            left,
            right,
            at,
        })
    }

    fn parse_ensure_stmt(&mut self, at: Position) -> Result<Stmt, Refusal> {
        self.pos += 1;
        let cond_at = self.current_at();
        let cond = self.parse_expr()?;
        self.expect_kind(Kind::Else, "`else`")?;
        let msg = self.parse_expr()?;
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        Ok(Stmt::Ensure {
            cond,
            cond_at,
            msg,
            at,
        })
    }

    fn parse_return_stmt(&mut self, at: Position) -> Result<Stmt, Refusal> {
        self.pos += 1;
        let value = if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Semicolon),
                ..
            })
        ) {
            None
        } else {
            Some(self.parse_expr()?)
        };
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        Ok(Stmt::Return { value, at })
    }

    fn parse_while_stmt(&mut self) -> Result<Stmt, Refusal> {
        self.pos += 1;
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let cond_at = self.current_at();
        let cond = self.parse_expr()?;
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        let (body, _) = self.parse_block(StmtCtx::LoopBody)?;
        Ok(Stmt::While {
            cond,
            cond_at,
            body,
        })
    }

    fn parse_for_stmt(&mut self) -> Result<Stmt, Refusal> {
        self.pos += 1;
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        self.expect_kind(Kind::Const, "`const`")?;
        let (name, name_at) = self.expect_name("a loop variable name")?;
        self.expect_kind(Kind::Of, "`of`")?;
        let (range_name, range_at) = self.expect_name("`range`")?;
        if range_name != "range" {
            return Err(Refusal::Expected {
                expected: "`range`",
                at: range_at,
            });
        }
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let lo = self.parse_expr()?;
        self.expect_punct(Punctuation::Comma, "`,`")?;
        let hi = self.parse_expr()?;
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        let (body, _) = self.parse_block(StmtCtx::LoopBody)?;
        Ok(Stmt::ForRange {
            name,
            name_at,
            lo,
            hi,
            body,
        })
    }

    fn parse_name_stmt(&mut self, name: String, name_at: Position) -> Result<Stmt, Refusal> {
        if name == "print_line" || name == "print" {
            let newline = name == "print_line";
            self.pos += 1;
            self.expect_punct(Punctuation::OpenParen, "`(`")?;
            let value = self.parse_expr()?;
            self.expect_punct(Punctuation::CloseParen, "`)`")?;
            self.expect_punct(Punctuation::Semicolon, "`;`")?;
            return Ok(Stmt::Print { value, newline });
        }
        self.pos += 1;
        match self.peek() {
            Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenParen),
                ..
            }) => {
                let args = self.parse_args()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::CallStmt {
                    module: None,
                    name,
                    name_at,
                    args,
                })
            }
            Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenBracket),
                at,
            }) => {
                let at = *at;
                self.pos += 1;
                let index = self.parse_expr()?;
                self.expect_punct(Punctuation::CloseBracket, "`]`")?;
                if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Dot),
                        ..
                    })
                ) {
                    while matches!(
                        self.peek(),
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::Dot),
                            ..
                        })
                    ) {
                        self.pos += 1;
                        let _ = self.expect_name("a field name")?;
                    }
                    if let Some(Token {
                        kind: Kind::Punctuation(Punctuation::Equals),
                        at: eq_at,
                    }) = self.peek()
                    {
                        return Err(Refusal::ImmutableRecordField { at: *eq_at });
                    }
                }
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let value = self.parse_expr()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::StoreIndex {
                    array: name,
                    array_at: name_at,
                    index,
                    value,
                    at,
                })
            }
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Dot),
                at,
            }) => {
                let at = *at;
                self.pos += 1;
                let is_mod = self.imported_modules.contains(&name);
                let (method, method_at) = self.expect_name(if is_mod {
                    "a module member name"
                } else {
                    "`push`, `pop`, or `clear`"
                })?;
                let is_call = matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::OpenParen),
                        ..
                    })
                );
                if is_call
                    && (is_mod || (method != "push" && method != "pop" && method != "clear"))
                {
                    let args = self.parse_args()?;
                    self.expect_punct(Punctuation::Semicolon, "`;`")?;
                    Ok(Stmt::CallStmt {
                        module: Some((name, name_at)),
                        name: method,
                        name_at: method_at,
                        args,
                    })
                } else if method == "push" && is_call {
                    self.expect_punct(Punctuation::OpenParen, "`(`")?;
                    let value = self.parse_expr()?;
                    self.expect_punct(Punctuation::CloseParen, "`)`")?;
                    self.expect_punct(Punctuation::Semicolon, "`;`")?;
                    Ok(Stmt::Push {
                        array: name,
                        array_at: name_at,
                        value,
                        at,
                    })
                } else if (method == "pop" || method == "clear") && is_call {
                    self.expect_punct(Punctuation::OpenParen, "`(`")?;
                    self.expect_punct(Punctuation::CloseParen, "`)`")?;
                    self.expect_punct(Punctuation::Semicolon, "`;`")?;
                    if method == "pop" {
                        Ok(Stmt::Pop {
                            array: name,
                            array_at: name_at,
                            at,
                        })
                    } else {
                        Ok(Stmt::Clear {
                            array: name,
                            array_at: name_at,
                            at,
                        })
                    }
                } else if is_mod {
                    Err(Refusal::Expected {
                        expected: "`(`",
                        at: self.current_at(),
                    })
                } else {
                    let after_method_at = self.current_at();
                    while matches!(
                        self.peek(),
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::Dot),
                            ..
                        })
                    ) {
                        self.pos += 1;
                        let _ = self.expect_name("a field name")?;
                    }
                    if let Some(Token {
                        kind: Kind::Punctuation(Punctuation::Equals),
                        at: eq_at,
                    }) = self.peek()
                    {
                        return Err(Refusal::ImmutableRecordField { at: *eq_at });
                    }
                    if method != "push" && method != "pop" && method != "clear" {
                        return Err(Refusal::Expected {
                            expected: "`push`, `pop`, or `clear`",
                            at: method_at,
                        });
                    }
                    Err(Refusal::Expected {
                        expected: "`(`",
                        at: after_method_at,
                    })
                }
            }
            _ => {
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let value = self.parse_expr()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::Assign {
                    name,
                    name_at,
                    value,
                })
            }
        }
    }

    fn parse_stmt(&mut self, ctx: StmtCtx) -> Result<Stmt, Refusal> {
        match self.peek() {
            Some(tok) if tok.kind == Kind::Const => self.parse_const_stmt(),
            Some(tok) if tok.kind == Kind::Let => self.parse_let_stmt(ctx, tok.at),
            Some(tok) if tok.kind == Kind::Expect => self.parse_expect_stmt(tok.at),
            Some(tok) if tok.kind == Kind::Ensure => self.parse_ensure_stmt(tok.at),
            Some(tok) if tok.kind == Kind::Return => self.parse_return_stmt(tok.at),
            Some(tok) if tok.kind == Kind::Break => {
                let at = tok.at;
                self.pos += 1;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::Break { at })
            }
            Some(tok) if tok.kind == Kind::Continue => {
                let at = tok.at;
                self.pos += 1;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::Continue { at })
            }
            Some(tok) if tok.kind == Kind::If => self.parse_if(),
            Some(tok) if tok.kind == Kind::Match => self.parse_match(),
            Some(tok) if tok.kind == Kind::While => self.parse_while_stmt(),
            Some(tok) if tok.kind == Kind::For => self.parse_for_stmt(),
            Some(tok) => match &tok.kind {
                Kind::Name(name) => self.parse_name_stmt(name.clone(), tok.at),
                Kind::Import => Err(Refusal::ImportNotAtTop { at: tok.at }),
                _ => Err(Refusal::Expected {
                    expected: "a statement",
                    at: tok.at,
                }),
            },
            None => Err(Refusal::Expected {
                expected: "a statement",
                at: self.end_at,
            }),
        }
    }

    fn parse_import(&mut self) -> Result<ImportDecl, Refusal> {
        let at = self.current_at();
        self.expect_kind(Kind::Import, "`import`")?;
        let (module, module_at) = self.expect_name("a module name")?;
        if !is_valid_module_name(&module) {
            return Err(Refusal::InvalidModuleName {
                name: module,
                at: module_at,
            });
        }
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        Ok(ImportDecl {
            module,
            module_at,
            at,
        })
    }
}

fn is_valid_module_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    let Some(&first) = bytes.first() else {
        return false;
    };
    first.is_ascii_lowercase()
        && bytes[1..]
            .iter()
            .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub(crate) fn run(tokens: &Tokens) -> Result<Program, Refusal> {
    let mut parser = Parser {
        tokens: &tokens.tokens,
        end_at: tokens.end_at,
        pos: 0,
        stmt_depth: 0,
        expr_depth: 0,
        imported_modules: BTreeSet::new(),
    };
    let mut imports = Vec::new();
    while matches!(parser.peek(), Some(Token { kind: Kind::Import, .. })) {
        let decl = parser.parse_import()?;
        parser.imported_modules.insert(decl.module.clone());
        imports.push(decl);
    }
    let mut items = Vec::new();
    while let Some(tok) = parser.peek() {
        if tok.kind == Kind::Import {
            return Err(Refusal::ImportNotAtTop { at: tok.at });
        } else if tok.kind == Kind::Enum {
            items.push(TopItem::Enum(parser.parse_enum()?));
        } else if tok.kind == Kind::Record {
            items.push(TopItem::Record(parser.parse_record()?));
        } else if tok.kind == Kind::Space {
            items.push(TopItem::Space(parser.parse_space()?));
        } else if tok.kind == Kind::Function {
            items.push(TopItem::Func(parser.parse_func()?));
        } else {
            items.push(TopItem::Stmt(parser.parse_stmt(StmtCtx::TopLevel)?));
        }
    }
    Ok(Program { imports, items })
}
