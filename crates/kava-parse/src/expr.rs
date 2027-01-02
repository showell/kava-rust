use kava_lex::{Kind, Position, Punctuation, Token};
use kava_vocab::{BinOp, Relation, MAX_STMT_NESTING};

use crate::ast::{
    AffineKind, Expr, ExprBlock, ExprConstBind, MatchExprArm, MatchPattern, Refusal, SpaceRef,
    VariantPattern,
};
use crate::parser::Parser;

impl<'a> Parser<'a> {
    pub(crate) fn parse_args(&mut self) -> Result<Vec<Expr>, Refusal> {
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
                Kind::BoolLiteral(b) => {
                    let b = *b;
                    let at = tok.at;
                    self.pos += 1;
                    Ok(Expr::Bool(b, at))
                }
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
                Kind::Match => self.parse_match_expr(tok.at),
                Kind::If => self.parse_if_expr(tok.at),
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
                            Ok(Expr::Index {
                                module: None,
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
                            self.parse_record_lit(None, name, name_at, Vec::new(), at)
                        }
                        _ => {
                            if let Some(kind) = AffineKind::from_name(&name) {
                                if self.peek_affine_lit() {
                                    return self.parse_affine_lit(kind, name_at);
                                }
                            }
                            if self.peek_space_args_before(Punctuation::OpenBrace) {
                                let space_args = self.parse_space_args()?;
                                let brace_at = self.current_at();
                                return self.parse_record_lit(
                                    None, name, name_at, space_args, brace_at,
                                );
                            }
                            if self.peek_space_args_before(Punctuation::OpenParen) {
                                let space_args = self.parse_space_args()?;
                                let args = self.parse_args()?;
                                return Ok(Expr::Call {
                                    name,
                                    name_at,
                                    space_args,
                                    args,
                                });
                            }
                            Ok(Expr::Name(name, name_at))
                        }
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

    fn parse_variant_pattern(
        &mut self,
        first: String,
        first_at: Position,
    ) -> Result<VariantPattern, Refusal> {
        self.expect_punct(Punctuation::Dot, "`.`")?;
        let (second, second_at) = self.expect_name("a variant name")?;
        let (module, enum_name, enum_at, variant, variant_at) = if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Dot),
                ..
            })
        ) {
            self.pos += 1;
            let (vname, vat) = self.expect_name("a variant name")?;
            (Some((first, first_at)), second, second_at, vname, vat)
        } else {
            (None, first, first_at, second, second_at)
        };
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
        Ok(VariantPattern {
            module,
            enum_name,
            enum_at,
            variant,
            variant_at,
            bindings,
        })
    }

    pub(crate) fn parse_match_arm_head(&mut self) -> Result<MatchPattern, Refusal> {
        let (first, first_at) = self.expect_name("an enum name or `_`")?;
        if first == "_"
            && !matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Dot),
                    ..
                })
            )
        {
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Pipe),
                    ..
                })
            ) {
                return Err(Refusal::WildcardInOrPattern { at: first_at });
            }
            self.expect_punct(Punctuation::FatArrow, "`=>`")?;
            return Ok(MatchPattern::Wildcard { at: first_at });
        }
        let mut pats = vec![self.parse_variant_pattern(first, first_at)?];
        while matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Pipe),
                ..
            })
        ) {
            self.pos += 1;
            let (next_first, next_at) = self.expect_name("an enum variant")?;
            if next_first == "_"
                && !matches!(
                    self.peek(),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Dot),
                        ..
                    })
                )
            {
                return Err(Refusal::WildcardInOrPattern { at: next_at });
            }
            pats.push(self.parse_variant_pattern(next_first, next_at)?);
        }
        self.expect_punct(Punctuation::FatArrow, "`=>`")?;
        Ok(MatchPattern::Variants(pats))
    }

    fn parse_expr_block(&mut self) -> Result<ExprBlock, Refusal> {
        let open_at = self.current_at();
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        let mut binds = Vec::new();
        while matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Const,
                ..
            })
        ) {
            self.pos += 1;
            let (name, name_at) = self.expect_name("a name after `const`")?;
            let ty = if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Colon),
                    ..
                })
            ) {
                self.pos += 1;
                Some(self.expect_type_name()?)
            } else {
                None
            };
            self.expect_punct(Punctuation::Equals, "`=`")?;
            let value = self.parse_expr()?;
            self.expect_punct(Punctuation::Semicolon, "`;`")?;
            binds.push(ExprConstBind {
                name,
                name_at,
                ty,
                value,
            });
        }
        if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::CloseBrace),
                ..
            })
        ) {
            return Err(Refusal::EmptyBlock {
                at: self.current_at(),
            });
        }
        let tail = self.parse_expr()?;
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        Ok(ExprBlock {
            binds,
            tail: Box::new(tail),
            at: open_at,
        })
    }

    fn parse_if_expr(&mut self, at: Position) -> Result<Expr, Refusal> {
        const MAX_EXPR_NESTING: usize = 128;
        if self.expr_depth >= MAX_EXPR_NESTING || self.stmt_depth >= MAX_STMT_NESTING {
            return Err(Refusal::TooDeeplyNested { at });
        }
        self.expr_depth += 1;
        self.stmt_depth += 1;
        let res = self.parse_if_expr_inner(at);
        self.stmt_depth -= 1;
        self.expr_depth -= 1;
        res
    }

    fn parse_if_expr_inner(&mut self, at: Position) -> Result<Expr, Refusal> {
        self.pos += 1;
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let cond = self.parse_expr()?;
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        let then_branch = self.parse_expr_block()?;
        self.expect_kind(Kind::Else, "`else`")?;
        let else_branch = if let Some(Token {
            kind: Kind::If,
            at: else_if_at,
        }) = self.peek()
        {
            let else_if_at = *else_if_at;
            let nested = self.parse_if_expr(else_if_at)?;
            ExprBlock {
                binds: Vec::new(),
                tail: Box::new(nested),
                at: else_if_at,
            }
        } else {
            self.parse_expr_block()?
        };
        Ok(Expr::If {
            cond: Box::new(cond),
            then_branch,
            else_branch,
            at,
        })
    }

    fn parse_match_expr(&mut self, at: Position) -> Result<Expr, Refusal> {
        const MAX_EXPR_NESTING: usize = 128;
        // `emit_match_dispatch` lowers an N-variant match (up to 256) into a
        // binary tree of at most 8 nested `IfStmt`s.
        const MATCH_DISPATCH_DEPTH: usize = 8;
        if self.expr_depth >= MAX_EXPR_NESTING
            || self.stmt_depth + MATCH_DISPATCH_DEPTH > MAX_STMT_NESTING
        {
            return Err(Refusal::TooDeeplyNested { at });
        }
        self.expr_depth += 1;
        self.stmt_depth += MATCH_DISPATCH_DEPTH;
        let res = self.parse_match_expr_inner(at);
        self.stmt_depth -= MATCH_DISPATCH_DEPTH;
        self.expr_depth -= 1;
        res
    }

    fn parse_match_expr_inner(&mut self, at: Position) -> Result<Expr, Refusal> {
        self.pos += 1;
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
            }) | None
        ) {
            let pattern = self.parse_match_arm_head()?;
            let (value, is_block) = if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::OpenBrace),
                    ..
                })
            ) {
                (self.parse_expr_block()?, true)
            } else {
                let val_at = self.current_at();
                let expr = self.parse_expr()?;
                (
                    ExprBlock {
                        binds: Vec::new(),
                        tail: Box::new(expr),
                        at: val_at,
                    },
                    false,
                )
            };
            arms.push(MatchExprArm { pattern, value });
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Comma),
                    ..
                })
            ) {
                self.pos += 1;
            } else if !is_block {
                break;
            }
        }
        let close_at = self.current_at();
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        if arms.is_empty() {
            return Err(Refusal::EmptyBlock { at: close_at });
        }
        Ok(Expr::Match {
            scrutinee: Box::new(scrutinee),
            scrutinee_at,
            arms,
            at,
        })
    }

    fn peek_affine_lit(&self) -> bool {
        let rest = &self.tokens[self.pos..];
        let is_less = |t: &Token| matches!(t.kind, Kind::Punctuation(Punctuation::Less));
        let is_name = |t: &Token| matches!(t.kind, Kind::Name(_));
        let is_dot = |t: &Token| matches!(t.kind, Kind::Punctuation(Punctuation::Dot));
        let is_greater = |t: &Token| matches!(t.kind, Kind::Punctuation(Punctuation::Greater));
        let is_brace = |t: &Token| matches!(t.kind, Kind::Punctuation(Punctuation::OpenBrace));
        (rest.len() >= 4
            && is_less(&rest[0])
            && is_name(&rest[1])
            && is_greater(&rest[2])
            && is_brace(&rest[3]))
            || (rest.len() >= 6
                && is_less(&rest[0])
                && is_name(&rest[1])
                && is_dot(&rest[2])
                && is_name(&rest[3])
                && is_greater(&rest[4])
                && is_brace(&rest[5]))
    }

    fn parse_brace_fields(
        &mut self,
    ) -> Result<(Option<Box<Expr>>, Vec<(String, Position, Expr)>), Refusal> {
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
        Ok((base, fields))
    }

    fn parse_affine_lit(&mut self, kind: AffineKind, at: Position) -> Result<Expr, Refusal> {
        self.expect_punct(Punctuation::Less, "`<`")?;
        let (space_module, space_name, space_at) = self.parse_space_ref()?;
        self.expect_punct(Punctuation::Greater, "`>`")?;
        let (base, fields) = self.parse_brace_fields()?;
        Ok(Expr::AffineLit {
            kind,
            space_module,
            space_name,
            space_at,
            base,
            fields,
            at,
        })
    }

    fn parse_record_lit(
        &mut self,
        module: Option<(String, Position)>,
        name: String,
        name_at: Position,
        space_args: Vec<SpaceRef>,
        at: Position,
    ) -> Result<Expr, Refusal> {
        let (base, fields) = self.parse_brace_fields()?;
        Ok(Expr::RecordLit {
            module,
            name,
            name_at,
            space_args,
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
            if let Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenBrace),
                at: brace_at,
            }) = self.peek()
            {
                if let Expr::Name(mod_name, mod_at) = expr {
                    let brace_at = *brace_at;
                    expr = self.parse_record_lit(
                        Some((mod_name, mod_at)),
                        member,
                        member_at,
                        Vec::new(),
                        brace_at,
                    )?;
                    continue;
                }
            }
            if self.peek_space_args_before(Punctuation::OpenBrace) {
                if let Expr::Name(mod_name, mod_at) = expr {
                    let space_args = self.parse_space_args()?;
                    let brace_at = self.current_at();
                    expr = self.parse_record_lit(
                        Some((mod_name, mod_at)),
                        member,
                        member_at,
                        space_args,
                        brace_at,
                    )?;
                    continue;
                }
            }
            if let Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenBracket),
                at: bracket_at,
            }) = self.peek()
            {
                if let Expr::Name(mod_name, mod_at) = expr {
                    let bracket_at = *bracket_at;
                    self.pos += 1;
                    let index = self.parse_expr()?;
                    self.expect_punct(Punctuation::CloseBracket, "`]`")?;
                    expr = Expr::Index {
                        module: Some((mod_name, mod_at)),
                        array: member,
                        array_at: member_at,
                        index: Box::new(index),
                        at: bracket_at,
                    };
                    continue;
                }
            }
            let has_call_paren = matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::OpenParen),
                    ..
                })
            );
            let has_space_call = !has_call_paren && self.peek_space_args_before(Punctuation::OpenParen);
            if has_call_paren || has_space_call {
                match expr {
                    Expr::Name(enum_name, enum_at) => {
                        let space_args = if has_space_call {
                            self.parse_space_args()?
                        } else {
                            Vec::new()
                        };
                        let args = self.parse_args()?;
                        expr = Expr::VariantCall {
                            module: None,
                            enum_name,
                            enum_at,
                            variant: member,
                            variant_at: member_at,
                            space_args,
                            args,
                            at,
                        };
                        continue;
                    }
                    Expr::Field {
                        base,
                        member: enum_name,
                        member_at: enum_at,
                        ..
                    } if matches!(base.as_ref(), Expr::Name(_, _)) => {
                        let Expr::Name(mod_name, mod_at) = *base else {
                            unreachable!();
                        };
                        let space_args = if has_space_call {
                            self.parse_space_args()?
                        } else {
                            Vec::new()
                        };
                        let args = self.parse_args()?;
                        expr = Expr::VariantCall {
                            module: Some((mod_name, mod_at)),
                            enum_name,
                            enum_at,
                            variant: member,
                            variant_at: member_at,
                            space_args,
                            args,
                            at,
                        };
                        continue;
                    }
                    other => {
                        if has_call_paren {
                            let args = self.parse_args()?;
                            expr = Expr::MethodCall {
                                receiver: Box::new(other),
                                method: member,
                                method_at: member_at,
                                args,
                                at,
                            };
                            continue;
                        }
                        expr = other;
                    }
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

    pub(crate) fn parse_additive(&mut self) -> Result<Expr, Refusal> {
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

    pub(crate) fn peek_relation(&self) -> Option<(Relation, Position)> {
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

    pub(crate) fn parse_expr(&mut self) -> Result<Expr, Refusal> {
        const MAX_EXPR_NESTING: usize = 128;
        if self.expr_depth >= MAX_EXPR_NESTING {
            return Err(Refusal::TooDeeplyNested {
                at: self.current_at(),
            });
        }
        self.expr_depth += 1;
        let res = self.parse_expr_inner();
        self.expr_depth -= 1;
        res
    }

    fn parse_expr_inner(&mut self) -> Result<Expr, Refusal> {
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
}
