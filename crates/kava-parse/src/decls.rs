use kava_lex::{Kind, Punctuation, Token};

use crate::ast::{
    EnumDef, EnumVariantDef, RecordDef, RecordFieldDef, Refusal, SpaceAxes, SpaceDef,
};
use crate::parser::Parser;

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

    pub(crate) fn parse_record(&mut self) -> Result<RecordDef, Refusal> {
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
}
