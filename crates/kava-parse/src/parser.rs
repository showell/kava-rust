use kava_lex::{Kind, Position, Punctuation, Token, Tokens};
use kava_vocab::MAX_STMT_NESTING;

use crate::ast::{
    EnumDef, EnumVariantDef, Expr, FuncDef, MatchArm, Param, Program, RecordDef, RecordFieldDef,
    Refusal, ReturnType, Stmt, TopItem, TypeName, TypeSpec,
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
                kind: Kind::Name(name),
                at,
            }) => {
                let out = TypeName::Named(name.clone(), *at);
                self.pos += 1;
                Ok(out)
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
        if !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseBracket),
                ..
            })
        ) {
            loop {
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
            let (enum_name, enum_at) = self.expect_name("an enum name")?;
            self.expect_punct(Punctuation::Dot, "`.`")?;
            let (variant, variant_at) = self.expect_name("a variant name")?;
            let mut bindings = Vec::new();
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
                    bindings.push(self.expect_name("a binding name")?);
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
            self.expect_punct(Punctuation::FatArrow, "`=>`")?;
            let (body, _) = self.parse_block(StmtCtx::MatchArm)?;
            arms.push(MatchArm {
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

    fn parse_stmt(&mut self, ctx: StmtCtx) -> Result<Stmt, Refusal> {
        match self.peek() {
            Some(tok) if tok.kind == Kind::Const => {
                if ctx == StmtCtx::IfBody {
                    return Err(Refusal::ConstInIf { at: tok.at });
                }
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
            Some(tok) if tok.kind == Kind::Let => {
                if ctx == StmtCtx::MatchArm {
                    return Err(Refusal::LetInMatch { at: tok.at });
                }
                if matches!(ctx, StmtCtx::LoopBody | StmtCtx::IfBody) {
                    return Err(Refusal::LetInBlock { at: tok.at });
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
            Some(tok) if tok.kind == Kind::Expect => {
                let at = tok.at;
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
            Some(tok) if tok.kind == Kind::Return => {
                let at = tok.at;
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
            Some(tok) if tok.kind == Kind::While => {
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
            Some(tok) if tok.kind == Kind::For => {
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
            Some(tok) => match &tok.kind {
                Kind::Name(name) if name == "print_line" || name == "print" => {
                    let newline = name == "print_line";
                    self.pos += 1;
                    self.expect_punct(Punctuation::OpenParen, "`(`")?;
                    let value = self.parse_expr()?;
                    self.expect_punct(Punctuation::CloseParen, "`)`")?;
                    self.expect_punct(Punctuation::Semicolon, "`;`")?;
                    Ok(Stmt::Print { value, newline })
                }
                Kind::Name(name) => {
                    let name = name.clone();
                    let name_at = tok.at;
                    self.pos += 1;
                    match self.peek() {
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::OpenParen),
                            ..
                        }) => {
                            let args = self.parse_args()?;
                            self.expect_punct(Punctuation::Semicolon, "`;`")?;
                            Ok(Stmt::CallStmt {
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
                            let (method, method_at) = self.expect_name("`push`, `pop`, or `clear`")?;
                            if method == "push"
                                && matches!(
                                    self.peek(),
                                    Some(Token {
                                        kind: Kind::Punctuation(Punctuation::OpenParen),
                                        ..
                                    })
                                )
                            {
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
                            } else if (method == "pop" || method == "clear")
                                && matches!(
                                    self.peek(),
                                    Some(Token {
                                        kind: Kind::Punctuation(Punctuation::OpenParen),
                                        ..
                                    })
                                )
                            {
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
                            } else {
                                let after_method_at = self.current_at();
                                // Check for chained `.field = ...` to give a clean immutability refusal.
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
                                return Err(Refusal::Expected {
                                    expected: "`(`",
                                    at: after_method_at,
                                });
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
}

pub(crate) fn run(tokens: &Tokens) -> Result<Program, Refusal> {
    let mut parser = Parser {
        tokens: &tokens.tokens,
        end_at: tokens.end_at,
        pos: 0,
        stmt_depth: 0,
        expr_depth: 0,
    };
    let mut items = Vec::new();
    while let Some(tok) = parser.peek() {
        if tok.kind == Kind::Enum {
            items.push(TopItem::Enum(parser.parse_enum()?));
        } else if tok.kind == Kind::Record {
            items.push(TopItem::Record(parser.parse_record()?));
        } else if tok.kind == Kind::Function {
            items.push(TopItem::Func(parser.parse_func()?));
        } else {
            items.push(TopItem::Stmt(parser.parse_stmt(StmtCtx::TopLevel)?));
        }
    }
    Ok(Program { items })
}
