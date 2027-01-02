use std::collections::BTreeSet;

use kava_lex::{Kind, Position, Punctuation, Token, Tokens};
use kava_vocab::MAX_STMT_NESTING;

use crate::ast::{
    AffineKind, Expr, FuncDef, ImportKind, MatchArm, Param, Program, Refusal, ReturnType, Stmt,
    TopItem, TypeName, TypeSpec,
};

#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) enum StmtCtx {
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

    pub(crate) fn expect_type_name(&mut self) -> Result<TypeName, Refusal> {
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
                kind: Kind::BoolType,
                ..
            }) => {
                self.pos += 1;
                Ok(TypeName::Bool)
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
                let (module, name, at) = if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Dot),
                        ..
                    })
                ) {
                    self.pos += 1;
                    let (name, at) = self.expect_name("a type name")?;
                    (Some((first, first_at)), name, at)
                } else {
                    (None, first, first_at)
                };
                let space_args = if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Less),
                        ..
                    })
                ) {
                    self.parse_space_args()?
                } else {
                    Vec::new()
                };
                Ok(TypeName::Named {
                    module,
                    name,
                    space_args,
                    at,
                })
            }
            _ => Err(Refusal::Expected {
                expected: "a type",
                at: self.current_at(),
            }),
        }
    }

    pub(crate) fn expect_type_spec(&mut self) -> Result<TypeSpec, Refusal> {
        let mut readonly_at = None;
        if let Some(Token {
            kind: Kind::Name(name),
            at,
        }) = self.peek()
        {
            if name == "readonly"
                && matches!(
                    self.tokens.get(self.pos + 1),
                    Some(Token {
                        kind: Kind::Type(_) | Kind::BoolType | Kind::StringType | Kind::Name(_),
                        ..
                    })
                )
            {
                readonly_at = Some(*at);
                self.pos += 1;
            }
        }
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
            Ok(TypeSpec::Array {
                elem: ty,
                readonly: readonly_at.is_some(),
            })
        } else if let Some(at) = readonly_at {
            Err(Refusal::ReadonlyNonArray { at })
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

    pub(crate) fn expect_return_type(&mut self) -> Result<ReturnType, Refusal> {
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

    pub(crate) fn parse_block(&mut self, ctx: StmtCtx) -> Result<(Vec<Stmt>, Position), Refusal> {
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
            let pattern = self.parse_match_arm_head()?;
            let (body, _) = self.parse_block(StmtCtx::MatchArm)?;
            arms.push(MatchArm { pattern, body });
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

    fn parse_func(&mut self, exported: Option<Position>) -> Result<FuncDef, Refusal> {
        self.expect_kind(Kind::Function, "`function`")?;
        let (name, name_at) = self.expect_name("a function name")?;
        let space_params = self.parse_space_params()?;
        let params = self.parse_params()?;
        self.expect_punct(Punctuation::Colon, "`:`")?;
        let ret_ty = self.expect_return_type()?;
        let (body, end_at) = self.parse_block(StmtCtx::FuncBody)?;
        Ok(FuncDef {
            name,
            name_at,
            exported,
            space_params,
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
            TypeSpec::Array {
                elem: elem_ty,
                readonly,
            } => {
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let elements = self.parse_array_lit()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::ConstArray {
                    name,
                    name_at,
                    elem_ty,
                    readonly,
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
        let ty = if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Colon),
                ..
            })
        ) {
            self.pos += 1;
            let ty_at = self.current_at();
            Some((self.expect_type_name()?, ty_at))
        } else {
            None
        };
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
            ty,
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
                if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Dot),
                        ..
                    })
                ) {
                    let initial = Expr::Call {
                        name,
                        name_at,
                        space_args: Vec::new(),
                        args,
                    };
                    return self.parse_chained_method_call_stmt(initial);
                }
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::CallStmt {
                    module: None,
                    name,
                    name_at,
                    space_args: Vec::new(),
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
                    let receiver = Expr::Index {
                        module: None,
                        array: name,
                        array_at: name_at,
                        index: Box::new(index),
                        at,
                    };
                    return self.parse_chained_method_call_stmt(receiver);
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
                let is_space_call =
                    !is_call && self.peek_space_args_before(Punctuation::OpenParen);
                if is_call || is_space_call {
                    let space_args = if is_space_call {
                        self.parse_space_args()?
                    } else {
                        Vec::new()
                    };
                    let args = self.parse_args()?;
                    if matches!(
                        self.peek(),
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::Dot),
                            ..
                        })
                    ) {
                        let initial = Expr::VariantCall {
                            module: None,
                            enum_name: name,
                            enum_at: name_at,
                            variant: method,
                            variant_at: method_at,
                            space_args,
                            args,
                            at,
                        };
                        return self.parse_chained_method_call_stmt(initial);
                    }
                    self.expect_punct(Punctuation::Semicolon, "`;`")?;
                    Ok(Stmt::CallStmt {
                        module: Some((name, name_at)),
                        name: method,
                        name_at: method_at,
                        space_args,
                        args,
                    })
                } else if let Some(Token {
                    kind: Kind::Punctuation(Punctuation::OpenBracket),
                    at: bracket_at,
                }) = self.peek()
                {
                    let bracket_at = *bracket_at;
                    self.pos += 1;
                    let index = self.parse_expr()?;
                    self.expect_punct(Punctuation::CloseBracket, "`]`")?;
                    let initial = Expr::Index {
                        module: Some((name, name_at)),
                        array: method,
                        array_at: method_at,
                        index: Box::new(index),
                        at: bracket_at,
                    };
                    self.parse_chained_method_call_stmt(initial)
                } else if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Dot),
                        ..
                    })
                ) {
                    let initial = Expr::Field {
                        base: Box::new(Expr::Name(name, name_at)),
                        member: method,
                        member_at: method_at,
                        at,
                    };
                    self.parse_chained_method_call_stmt(initial)
                } else if is_mod {
                    Err(Refusal::Expected {
                        expected: "`(`",
                        at: self.current_at(),
                    })
                } else {
                    let after_method_at = self.current_at();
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
                if self.peek_space_args_before(Punctuation::OpenParen) {
                    let space_args = self.parse_space_args()?;
                    let args = self.parse_args()?;
                    if matches!(
                        self.peek(),
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::Dot),
                            ..
                        })
                    ) {
                        let initial = Expr::Call {
                            name,
                            name_at,
                            space_args,
                            args,
                        };
                        return self.parse_chained_method_call_stmt(initial);
                    }
                    self.expect_punct(Punctuation::Semicolon, "`;`")?;
                    return Ok(Stmt::CallStmt {
                        module: None,
                        name,
                        name_at,
                        space_args,
                        args,
                    });
                }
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

    fn parse_chained_method_call_stmt(&mut self, mut receiver: Expr) -> Result<Stmt, Refusal> {
        loop {
            let dot_at = self.current_at();
            self.expect_punct(Punctuation::Dot, "`.`")?;
            let (member, member_at) = self.expect_name("a member name")?;
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::OpenParen),
                    ..
                })
            ) {
                let args = self.parse_args()?;
                if matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Dot),
                        ..
                    })
                ) {
                    receiver = Expr::MethodCall {
                        receiver: Box::new(receiver),
                        method: member,
                        method_at: member_at,
                        args,
                        at: dot_at,
                    };
                    continue;
                }
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                return Ok(Stmt::MethodCallStmt {
                    receiver,
                    method: member,
                    method_at: member_at,
                    args,
                    at: dot_at,
                });
            }
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Dot),
                    ..
                })
            ) {
                receiver = Expr::Field {
                    base: Box::new(receiver),
                    member,
                    member_at,
                    at: dot_at,
                };
                continue;
            }
            if let Some(Token {
                kind: Kind::Punctuation(Punctuation::Equals),
                at: eq_at,
            }) = self.peek()
            {
                return Err(Refusal::ImmutableRecordField { at: *eq_at });
            }
            return Err(Refusal::Expected {
                expected: "`(`",
                at: self.current_at(),
            });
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
        if let ImportKind::Module { alias } = &decl.kind {
            let ns = alias.as_ref().map_or(&decl.module, |(a, _)| a);
            parser.imported_modules.insert(ns.clone());
        }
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
        } else if parser.is_methods_decl() {
            items.push(TopItem::Methods(parser.parse_methods()?));
        } else if tok.kind == Kind::Space {
            items.push(TopItem::Space(parser.parse_space()?));
        } else if matches!(&tok.kind, Kind::Name(s) if s == "export")
            && matches!(
                parser.tokens.get(parser.pos + 1).map(|t| &t.kind),
                Some(
                    Kind::Function
                        | Kind::Const
                        | Kind::Let
                        | Kind::Record
                        | Kind::Enum
                        | Kind::Space
                )
            )
        {
            let export_at = tok.at;
            parser.pos += 1;
            if !matches!(parser.peek().map(|t| &t.kind), Some(Kind::Function)) {
                return Err(Refusal::ExportNotFunction { at: export_at });
            }
            items.push(TopItem::Func(parser.parse_func(Some(export_at))?));
        } else if tok.kind == Kind::Function {
            items.push(TopItem::Func(parser.parse_func(None)?));
        } else {
            items.push(TopItem::Stmt(parser.parse_stmt(StmtCtx::TopLevel)?));
        }
    }
    Ok(Program { imports, items })
}
