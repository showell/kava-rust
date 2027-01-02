use std::collections::BTreeSet;

use kava_lex::{Kind, Position, Punctuation, Token, Tokens};
use kava_vocab::MAX_STMT_NESTING;

use crate::ast::{
    AffineKind, FuncDef, ImportKind, Param, Program, Refusal, ReturnType, Stmt, TopItem, TypeName,
    TypeSpec,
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
