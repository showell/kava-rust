use kava_lex::{Kind, Position, Punctuation, Token};

use crate::ast::{
    EnumDef, EnumVariantDef, Expr, ImportDecl, ImportItem, ImportKind, MethodDef, MethodsDef,
    Param, RecordDef, RecordFieldDef, Refusal, SpaceAxes, SpaceDef, SpaceRef, Stmt, TypeSpec,
};
use crate::parser::{Parser, StmtCtx};

impl<'a> Parser<'a> {
    pub(crate) fn parse_enum(&mut self) -> Result<EnumDef, Refusal> {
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

    pub(crate) fn parse_space_params(&mut self) -> Result<Vec<(String, Position)>, Refusal> {
        if !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Less),
                ..
            })
        ) {
            return Ok(Vec::new());
        }
        self.pos += 1;
        let mut params = Vec::new();
        while !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Greater),
                ..
            })
        ) {
            if self.peek().is_none() {
                return Err(Refusal::Expected {
                    expected: "`>`",
                    at: self.end_at,
                });
            }
            self.expect_kind(Kind::Space, "`space`")?;
            params.push(self.expect_name("a space parameter name")?);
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
        self.expect_punct(Punctuation::Greater, "`>`")?;
        if params.is_empty() {
            return Err(Refusal::EmptySpaceParams { at: close_at });
        }
        Ok(params)
    }

    pub(crate) fn parse_space_args(&mut self) -> Result<Vec<SpaceRef>, Refusal> {
        self.expect_punct(Punctuation::Less, "`<`")?;
        let mut args = Vec::new();
        while !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Greater),
                ..
            })
        ) {
            if self.peek().is_none() {
                return Err(Refusal::Expected {
                    expected: "`>`",
                    at: self.end_at,
                });
            }
            let (module, name, at) = self.parse_space_ref()?;
            args.push(SpaceRef { module, name, at });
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
        self.expect_punct(Punctuation::Greater, "`>`")?;
        if args.is_empty() {
            return Err(Refusal::EmptySpaceParams { at: close_at });
        }
        Ok(args)
    }

    pub(crate) fn peek_space_args_before(&self, follow: Punctuation) -> bool {
        let rest = &self.tokens[self.pos..];
        if !matches!(
            rest.first(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Less),
                ..
            })
        ) {
            return false;
        }
        let mut i = 1;
        let mut count = 0;
        loop {
            if !matches!(rest.get(i), Some(Token { kind: Kind::Name(_), .. })) {
                return false;
            }
            i += 1;
            if matches!(
                rest.get(i),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Dot),
                    ..
                })
            ) {
                i += 1;
                if !matches!(rest.get(i), Some(Token { kind: Kind::Name(_), .. })) {
                    return false;
                }
                i += 1;
            }
            count += 1;
            if matches!(
                rest.get(i),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Comma),
                    ..
                })
            ) {
                i += 1;
                if matches!(
                    rest.get(i),
                    Some(Token {
                        kind: Kind::Punctuation(Punctuation::Greater),
                        ..
                    })
                ) {
                    break;
                }
            } else if matches!(
                rest.get(i),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Greater),
                    ..
                })
            ) {
                break;
            } else {
                return false;
            }
        }
        count > 0
            && matches!(
                rest.get(i),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Greater),
                    ..
                })
            )
            && matches!(
                rest.get(i + 1),
                Some(Token {
                    kind: Kind::Punctuation(p),
                    ..
                }) if *p == follow
            )
    }

    pub(crate) fn parse_record(&mut self) -> Result<RecordDef, Refusal> {
        self.expect_kind(Kind::Record, "`record`")?;
        let (name, name_at) = self.expect_name("a record name")?;
        let space_params = self.parse_space_params()?;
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
            space_params,
            fields,
        })
    }

    pub(crate) fn is_methods_decl(&self) -> bool {
        let rest = &self.tokens[self.pos..];
        let is_methods = matches!(rest.first(), Some(Token { kind: Kind::Name(s), .. }) if s == "methods");
        let is_target = matches!(rest.get(1), Some(Token { kind: Kind::Name(_), .. }));
        let is_head = matches!(
            rest.get(2),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenBrace | Punctuation::Less),
                ..
            })
        );
        is_methods && is_target && is_head
    }

    fn parse_method_params(&mut self) -> Result<(Position, Vec<Param>), Refusal> {
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let (self_name, self_at) = self.expect_name("`self`")?;
        if self_name != "self" {
            return Err(Refusal::Expected {
                expected: "`self`",
                at: self_at,
            });
        }
        let mut params = Vec::new();
        if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Comma),
                ..
            })
        ) {
            self.pos += 1;
            while !matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::CloseParen),
                    ..
                })
            ) {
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
        Ok((self_at, params))
    }

    pub(crate) fn parse_methods(&mut self) -> Result<MethodsDef, Refusal> {
        let (kw, kw_at) = self.expect_name("`methods`")?;
        debug_assert_eq!(kw, "methods");
        let _ = kw_at;
        let (record_name, record_at) = self.expect_name("a record name")?;
        let space_params = self.parse_space_params()?;
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        let mut methods = Vec::new();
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
            self.expect_kind(Kind::Function, "`function`")?;
            let (name, name_at) = self.expect_name("a method name")?;
            let (self_at, params) = self.parse_method_params()?;
            self.expect_punct(Punctuation::Colon, "`:`")?;
            let ret_ty = self.expect_return_type()?;
            let (body, end_at) = self.parse_block(StmtCtx::FuncBody)?;
            methods.push(MethodDef {
                name,
                name_at,
                self_at,
                params,
                ret_ty,
                body,
                end_at,
            });
        }
        let close_at = self.current_at();
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        if methods.is_empty() {
            return Err(Refusal::EmptyBlock { at: close_at });
        }
        Ok(MethodsDef {
            record_name,
            record_at,
            space_params,
            methods,
        })
    }

    pub(crate) fn parse_space(&mut self) -> Result<SpaceDef, Refusal> {
        self.expect_kind(Kind::Space, "`space`")?;
        let (name, name_at) = self.expect_name("a space name")?;
        let axes = if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenParen),
                ..
            })
        ) {
            self.pos += 1;
            let a0 = self.expect_name("an axis name")?;
            self.expect_punct(Punctuation::Comma, "`,`")?;
            let a1 = self.expect_name("a second axis name")?;
            let axes = if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Comma),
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
                    SpaceAxes::Two([a0, a1])
                } else {
                    let a2 = self.expect_name("a third axis name")?;
                    if matches!(
                        self.peek(),
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::Comma),
                            ..
                        })
                    ) {
                        self.pos += 1;
                    }
                    SpaceAxes::Three([a0, a1, a2])
                }
            } else {
                SpaceAxes::Two([a0, a1])
            };
            self.expect_punct(Punctuation::CloseParen, "`)`")?;
            Some(axes)
        } else {
            None
        };
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        Ok(SpaceDef {
            name,
            name_at,
            axes,
        })
    }

    fn is_contextual_as(&self) -> bool {
        matches!(self.peek(), Some(Token { kind: Kind::Name(s), .. }) if s == "as")
    }

    pub(crate) fn parse_import(&mut self) -> Result<ImportDecl, Refusal> {
        let at = self.current_at();
        self.expect_kind(Kind::Import, "`import`")?;
        let (module, module_at) = self.expect_name("a module name")?;
        if !is_valid_module_name(&module) {
            return Err(Refusal::InvalidModuleName {
                name: module,
                at: module_at,
            });
        }
        let kind = if self.is_contextual_as() {
            self.pos += 1;
            let (alias, alias_at) = self.expect_name("a module alias")?;
            if !is_valid_module_name(&alias) {
                return Err(Refusal::InvalidModuleName {
                    name: alias,
                    at: alias_at,
                });
            }
            ImportKind::Module {
                alias: Some((alias, alias_at)),
            }
        } else if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::OpenBrace),
                ..
            })
        ) {
            self.pos += 1;
            let mut items = Vec::new();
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
                let (name, name_at) = self.expect_name("an imported symbol name")?;
                let alias = if self.is_contextual_as() {
                    self.pos += 1;
                    Some(self.expect_name("an alias name")?)
                } else {
                    None
                };
                items.push(ImportItem {
                    name,
                    name_at,
                    alias,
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
            if items.is_empty() {
                return Err(Refusal::EmptyImportList { at: close_at });
            }
            ImportKind::Items(items)
        } else {
            ImportKind::Module { alias: None }
        };
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        Ok(ImportDecl {
            module,
            module_at,
            kind,
            at,
        })
    }

    pub(crate) fn parse_array_lit(&mut self) -> Result<Vec<Expr>, Refusal> {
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

    pub(crate) fn parse_const_stmt(&mut self, ctx: StmtCtx) -> Result<Stmt, Refusal> {
        self.pos += 1;
        let (name, name_at) = self.expect_name("a name after `const`")?;
        if ctx != StmtCtx::TopLevel
            && matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Equals),
                    ..
                })
            )
        {
            self.pos += 1;
            if matches!(
                self.peek(),
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::OpenBracket),
                    ..
                })
            ) {
                return Err(Refusal::UntypedArrayConst { at: name_at });
            }
            let value = self.parse_expr()?;
            self.expect_punct(Punctuation::Semicolon, "`;`")?;
            return Ok(Stmt::Const {
                name,
                name_at,
                ty: None,
                value,
            });
        }
        self.expect_punct(Punctuation::Colon, "`:`")?;
        match self.expect_type_spec()? {
            TypeSpec::Single(ty) => {
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let value = self.parse_expr()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::Const {
                    name,
                    name_at,
                    ty: Some(ty),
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
