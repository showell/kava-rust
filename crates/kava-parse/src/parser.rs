use kava_lex::{Kind, Position, Punctuation, Token, Tokens};
use kava_vocab::{BinOp, Relation};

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

struct Parser<'a> {
    tokens: &'a [Token],
    end_at: Position,
    pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&'a Token> {
        self.tokens.get(self.pos)
    }

    fn current_at(&self) -> Position {
        self.peek().map_or(self.end_at, |tok| tok.at)
    }

    fn expect_kind(&mut self, want: Kind, label: &'static str) -> Result<(), Refusal> {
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

    fn expect_punct(&mut self, want: Punctuation, label: &'static str) -> Result<(), Refusal> {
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

    fn expect_name(&mut self, label: &'static str) -> Result<(String, Position), Refusal> {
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

    fn parse_args(&mut self) -> Result<Vec<Expr>, Refusal> {
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let mut args = Vec::new();
        if !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseParen),
                ..
            })
        ) {
            loop {
                args.push(self.parse_expr()?);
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
        Ok(args)
    }

    fn parse_atom(&mut self) -> Result<Expr, Refusal> {
        match self.peek() {
            Some(tok) => match &tok.kind {
                Kind::Integer(n) => {
                    self.pos += 1;
                    Ok(Expr::Integer(*n, tok.at))
                }
                Kind::F64(f) => {
                    let f = f.clone();
                    let at = tok.at;
                    self.pos += 1;
                    Ok(Expr::F64(f, at))
                }
                Kind::StringLiteral(s) => {
                    let s = s.clone();
                    let at = tok.at;
                    self.pos += 1;
                    Ok(Expr::String(s, at))
                }
                Kind::Punctuation(Punctuation::OpenParen) => {
                    self.pos += 1;
                    let expr = self.parse_expr()?;
                    self.expect_punct(Punctuation::CloseParen, "`)`")?;
                    Ok(expr)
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
                            Ok(Expr::Call {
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
                            Ok(Expr::Index {
                                array: name,
                                array_at: name_at,
                                index: Box::new(index),
                                at,
                            })
                        }
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::OpenBrace),
                            at,
                        }) => {
                            let at = *at;
                            self.parse_record_lit(name, name_at, at)
                        }
                        _ => Ok(Expr::Name(name, name_at)),
                    }
                }
                _ => Err(Refusal::Expected {
                    expected: "an expression",
                    at: tok.at,
                }),
            },
            None => Err(Refusal::Expected {
                expected: "an expression",
                at: self.end_at,
            }),
        }
    }

    fn parse_record_lit(
        &mut self,
        name: String,
        name_at: Position,
        at: Position,
    ) -> Result<Expr, Refusal> {
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        let mut base = None;
        if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::DotDotDot),
                ..
            })
        ) {
            self.pos += 1;
            let base_expr = self.parse_expr()?;
            base = Some(Box::new(base_expr));
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::CloseBrace),
                    ..
                })
            ) {
                return Err(Refusal::EmptyRecordUpdate {
                    at: self.current_at(),
                });
            }
            self.expect_punct(Punctuation::Comma, "`,`")?;
        }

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
            let fval = self.parse_expr()?;
            fields.push((fname, fname_at, fval));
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
            return Err(if base.is_some() {
                Refusal::EmptyRecordUpdate { at: close_at }
            } else {
                Refusal::EmptyRecord { at: close_at }
            });
        }
        Ok(Expr::RecordLit {
            name,
            name_at,
            base,
            fields,
            at,
        })
    }

    fn parse_postfix(&mut self) -> Result<Expr, Refusal> {
        let mut expr = self.parse_atom()?;
        while let Some(Token {
            kind: Kind::Punctuation(Punctuation::Dot),
            at,
        }) = self.peek()
        {
            let at = *at;
            self.pos += 1;
            let (member, member_at) = self.expect_name("a member name")?;
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::OpenParen),
                    ..
                })
            ) {
                if let Expr::Name(enum_name, enum_at) = expr {
                    let args = self.parse_args()?;
                    expr = Expr::VariantCall {
                        enum_name,
                        enum_at,
                        variant: member,
                        variant_at: member_at,
                        args,
                        at,
                    };
                    continue;
                }
            }
            expr = Expr::Field {
                base: Box::new(expr),
                member,
                member_at,
                at,
            };
        }
        Ok(expr)
    }

    fn parse_unary(&mut self) -> Result<Expr, Refusal> {
        if let Some(Token {
            kind: Kind::Punctuation(Punctuation::Minus),
            at,
        }) = self.peek()
        {
            let at = *at;
            self.pos += 1;
            if let Some(Token {
                kind: Kind::Punctuation(Punctuation::Minus),
                at: second_at,
            }) = self.peek()
            {
                return Err(Refusal::DoubleNegation { at: *second_at });
            }
            let inner = self.parse_postfix()?;
            Ok(Expr::Negate(Box::new(inner), at))
        } else {
            self.parse_postfix()
        }
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, Refusal> {
        let mut left = self.parse_unary()?;
        loop {
            let (op, at) = match self.peek() {
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Star),
                    at,
                }) => (BinOp::Mul, *at),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Slash),
                    at,
                }) => (BinOp::Div, *at),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Percent),
                    at,
                }) => (BinOp::Rem, *at),
                _ => break,
            };
            self.pos += 1;
            let right = self.parse_unary()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                at,
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, Refusal> {
        let mut left = self.parse_multiplicative()?;
        loop {
            let (op, at) = match self.peek() {
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Plus),
                    at,
                }) => (BinOp::Add, *at),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Minus),
                    at,
                }) => (BinOp::Sub, *at),
                _ => break,
            };
            self.pos += 1;
            if op == BinOp::Sub {
                if let Some(Token {
                    kind: Kind::Punctuation(Punctuation::Minus),
                    at: neg_at,
                }) = self.peek()
                {
                    return Err(Refusal::SubtractNegation { at: *neg_at });
                }
            }
            let right = self.parse_multiplicative()?;
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                at,
            };
        }
        Ok(left)
    }

    fn peek_relation(&self) -> Option<(Relation, Position)> {
        let tok = self.peek()?;
        let rel = match tok.kind {
            Kind::Punctuation(Punctuation::Less) => Relation::Less,
            Kind::Punctuation(Punctuation::LessEqual) => Relation::LessEqual,
            Kind::Punctuation(Punctuation::Greater) => Relation::Greater,
            Kind::Punctuation(Punctuation::GreaterEqual) => Relation::GreaterEqual,
            Kind::Punctuation(Punctuation::DoubleEqual) => Relation::Equal,
            Kind::Punctuation(Punctuation::NotEqual) => Relation::NotEqual,
            _ => return None,
        };
        Some((rel, tok.at))
    }

    fn parse_comparison(&mut self) -> Result<Expr, Refusal> {
        let left = self.parse_additive()?;
        if let Some((rel, at)) = self.peek_relation() {
            self.pos += 1;
            let right = self.parse_additive()?;
            Ok(Expr::Compare {
                rel,
                left: Box::new(left),
                right: Box::new(right),
                at,
            })
        } else {
            Ok(left)
        }
    }

    fn parse_not(&mut self) -> Result<Expr, Refusal> {
        if let Some(Token {
            kind: Kind::Not,
            at,
        }) = self.peek()
        {
            let at = *at;
            self.pos += 1;
            if let Some(Token {
                kind: Kind::Not,
                at: second_at,
            }) = self.peek()
            {
                return Err(Refusal::DoubleNot { at: *second_at });
            }
            let inner = self.parse_comparison()?;
            Ok(Expr::Not(Box::new(inner), at))
        } else {
            self.parse_comparison()
        }
    }

    fn parse_and(&mut self) -> Result<Expr, Refusal> {
        let mut left = self.parse_not()?;
        while let Some(Token {
            kind: Kind::And,
            at,
        }) = self.peek()
        {
            let at = *at;
            self.pos += 1;
            let right = self.parse_not()?;
            left = Expr::And {
                left: Box::new(left),
                right: Box::new(right),
                at,
            };
        }
        Ok(left)
    }

    fn parse_or(&mut self) -> Result<Expr, Refusal> {
        let mut left = self.parse_and()?;
        while let Some(Token { kind: Kind::Or, at }) = self.peek() {
            let at = *at;
            self.pos += 1;
            let right = self.parse_and()?;
            left = Expr::Or {
                left: Box::new(left),
                right: Box::new(right),
                at,
            };
        }
        Ok(left)
    }

    fn parse_expr(&mut self) -> Result<Expr, Refusal> {
        let cond = self.parse_or()?;
        if let Some(Token {
            kind: Kind::Punctuation(Punctuation::Question),
            at,
        }) = self.peek()
        {
            let at = *at;
            self.pos += 1;
            let then_expr = self.parse_expr()?;
            self.expect_punct(Punctuation::Colon, "`:`")?;
            let else_expr = self.parse_expr()?;
            Ok(Expr::Ternary {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
                at,
            })
        } else {
            Ok(cond)
        }
    }

    fn parse_block(&mut self, ctx: StmtCtx) -> Result<(Vec<Stmt>, Position), Refusal> {
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        let mut body = Vec::new();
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
            body.push(self.parse_stmt(ctx)?);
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
            if matches!(self.peek(), Some(Token { kind: Kind::If, .. })) {
                vec![self.parse_if()?]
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
