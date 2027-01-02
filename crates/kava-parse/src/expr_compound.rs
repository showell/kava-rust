use kava_lex::{Kind, Position, Punctuation, Token};
use kava_vocab::MAX_STMT_NESTING;

use crate::ast::{
    AffineKind, Expr, ExprBlock, ExprConstBind, MatchExprArm, MatchPattern, Refusal, SpaceRef,
    VariantPattern,
};
use crate::parser::Parser;

impl<'a> Parser<'a> {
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

    pub(crate) fn parse_if_expr(&mut self, at: Position) -> Result<Expr, Refusal> {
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

    pub(crate) fn parse_match_expr(&mut self, at: Position) -> Result<Expr, Refusal> {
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

    pub(crate) fn peek_affine_lit(&self) -> bool {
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

    pub(crate) fn parse_affine_lit(&mut self, kind: AffineKind, at: Position) -> Result<Expr, Refusal> {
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

    pub(crate) fn parse_record_lit(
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
}
