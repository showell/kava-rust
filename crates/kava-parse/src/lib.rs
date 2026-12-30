#![deny(dead_code, unused, unreachable_patterns)]

use kava_lex::{Kind, Magnitude, Position, Punctuation, Token, Tokens, TypeWord};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum IntType {
    U8,
    U32,
    I32,
    U64,
    I64,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Expr {
    Integer(Magnitude, Position),
    Name(String, Position),
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
        at: Position,
    },
    Less(Box<Expr>, Box<Expr>, Position),
    DoubleEqual(Box<Expr>, Box<Expr>, Position),
    Ternary {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
        at: Position,
    },
    Call {
        name: String,
        name_at: Position,
        arg: Box<Expr>,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct FuncDef {
    pub name: String,
    pub name_at: Position,
    pub param: String,
    pub param_ty: IntType,
    pub ret_ty: IntType,
    pub body: Expr,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    Const {
        name: String,
        name_at: Position,
        ty: IntType,
        value: Expr,
    },
    Let {
        name: String,
        name_at: Position,
        ty: IntType,
        value: Expr,
    },
    Assign {
        name: String,
        name_at: Position,
        value: Expr,
    },
    While {
        cond: Expr,
        cond_at: Position,
        body: Vec<Stmt>,
    },
    ExpectEq {
        left: Expr,
        right: Expr,
        at: Position,
    },
    PrintLine {
        value: Expr,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Program {
    pub funcs: Vec<FuncDef>,
    pub stmts: Vec<Stmt>,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    Expected { expected: &'static str, at: Position },
}

impl Refusal {
    pub fn text(&self) -> String {
        match self {
            Refusal::Expected { expected, at } => format!(
                "kava: refused: expected {expected} (line {}, column {})\n",
                at.line, at.column
            ),
        }
    }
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

    fn expect_int_type(&mut self) -> Result<IntType, Refusal> {
        match self.peek() {
            Some(tok) => match tok.kind {
                Kind::Type(TypeWord::U8) => {
                    self.pos += 1;
                    Ok(IntType::U8)
                }
                Kind::Type(TypeWord::U32) => {
                    self.pos += 1;
                    Ok(IntType::U32)
                }
                Kind::Type(TypeWord::I32) => {
                    self.pos += 1;
                    Ok(IntType::I32)
                }
                Kind::Type(TypeWord::U64) => {
                    self.pos += 1;
                    Ok(IntType::U64)
                }
                Kind::Type(TypeWord::I64) => {
                    self.pos += 1;
                    Ok(IntType::I64)
                }
                _ => Err(Refusal::Expected {
                    expected: "an integer type",
                    at: tok.at,
                }),
            },
            None => Err(Refusal::Expected {
                expected: "an integer type",
                at: self.end_at,
            }),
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

    fn parse_atom(&mut self) -> Result<Expr, Refusal> {
        match self.peek() {
            Some(tok) => match &tok.kind {
                Kind::Integer(n) => {
                    self.pos += 1;
                    Ok(Expr::Integer(*n, tok.at))
                }
                Kind::Name(name) => {
                    let name = name.clone();
                    let name_at = tok.at;
                    self.pos += 1;
                    if matches!(
                        self.peek(),
                        Some(Token {
                            kind: Kind::Punctuation(Punctuation::OpenParen),
                            ..
                        })
                    ) {
                        self.pos += 1;
                        let arg = self.parse_expr()?;
                        self.expect_punct(Punctuation::CloseParen, "`)`")?;
                        Ok(Expr::Call {
                            name,
                            name_at,
                            arg: Box::new(arg),
                        })
                    } else {
                        Ok(Expr::Name(name, name_at))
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

    fn parse_multiplicative(&mut self) -> Result<Expr, Refusal> {
        let mut left = self.parse_atom()?;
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
            let right = self.parse_atom()?;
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

    fn parse_comparison(&mut self) -> Result<Expr, Refusal> {
        let left = self.parse_additive()?;
        match self.peek() {
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Less),
                at,
            }) => {
                let at = *at;
                self.pos += 1;
                let right = self.parse_additive()?;
                Ok(Expr::Less(Box::new(left), Box::new(right), at))
            }
            Some(Token {
                kind: Kind::Punctuation(Punctuation::DoubleEqual),
                at,
            }) => {
                let at = *at;
                self.pos += 1;
                let right = self.parse_additive()?;
                Ok(Expr::DoubleEqual(Box::new(left), Box::new(right), at))
            }
            _ => Ok(left),
        }
    }

    fn parse_expr(&mut self) -> Result<Expr, Refusal> {
        let cond = self.parse_comparison()?;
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

    fn parse_func(&mut self) -> Result<FuncDef, Refusal> {
        self.expect_kind(Kind::Function, "`function`")?;
        let (name, name_at) = self.expect_name("a function name")?;
        self.expect_punct(Punctuation::OpenParen, "`(`")?;
        let (param, _) = self.expect_name("a parameter name")?;
        self.expect_punct(Punctuation::Colon, "`:`")?;
        let param_ty = self.expect_int_type()?;
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        self.expect_punct(Punctuation::Colon, "`:`")?;
        let ret_ty = self.expect_int_type()?;
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        self.expect_kind(Kind::Return, "`return`")?;
        let body = self.parse_expr()?;
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        Ok(FuncDef {
            name,
            name_at,
            param,
            param_ty,
            ret_ty,
            body,
        })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Refusal> {
        match self.peek() {
            Some(tok) if tok.kind == Kind::Const => {
                self.pos += 1;
                let (name, name_at) = self.expect_name("a name after `const`")?;
                self.expect_punct(Punctuation::Colon, "`:`")?;
                let ty = self.expect_int_type()?;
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
            Some(tok) if tok.kind == Kind::Let => {
                self.pos += 1;
                let (name, name_at) = self.expect_name("a name after `let`")?;
                self.expect_punct(Punctuation::Colon, "`:`")?;
                let ty = self.expect_int_type()?;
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
                self.expect_punct(Punctuation::DoubleEqual, "`==`")?;
                let right = self.parse_additive()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::ExpectEq { left, right, at })
            }
            Some(tok) if tok.kind == Kind::While => {
                self.pos += 1;
                self.expect_punct(Punctuation::OpenParen, "`(`")?;
                let cond_at = self.current_at();
                let cond = self.parse_expr()?;
                self.expect_punct(Punctuation::CloseParen, "`)`")?;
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
                    body.push(self.parse_stmt()?);
                }
                self.expect_punct(Punctuation::CloseBrace, "`}`")?;
                Ok(Stmt::While {
                    cond,
                    cond_at,
                    body,
                })
            }
            Some(tok) => match &tok.kind {
                Kind::Name(name) if name == "print_line" => {
                    self.pos += 1;
                    self.expect_punct(Punctuation::OpenParen, "`(`")?;
                    let value = self.parse_expr()?;
                    self.expect_punct(Punctuation::CloseParen, "`)`")?;
                    self.expect_punct(Punctuation::Semicolon, "`;`")?;
                    Ok(Stmt::PrintLine { value })
                }
                Kind::Name(name) => {
                    let name = name.clone();
                    let name_at = tok.at;
                    self.pos += 1;
                    self.expect_punct(Punctuation::Equals, "`=`")?;
                    let value = self.parse_expr()?;
                    self.expect_punct(Punctuation::Semicolon, "`;`")?;
                    Ok(Stmt::Assign {
                        name,
                        name_at,
                        value,
                    })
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

pub fn run(tokens: &Tokens) -> Result<Program, Refusal> {
    let mut parser = Parser {
        tokens: &tokens.tokens,
        end_at: tokens.end_at,
        pos: 0,
    };
    let mut funcs = Vec::new();
    let mut stmts = Vec::new();
    while let Some(tok) = parser.peek() {
        if tok.kind == Kind::Function && stmts.is_empty() {
            funcs.push(parser.parse_func()?);
        } else {
            stmts.push(parser.parse_stmt()?);
        }
    }
    Ok(Program { funcs, stmts })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mul_tighter_than_add_and_expect() {
        let src = b"expect a + b * 2 == 13;\n";
        let tokens = kava_lex::run(src).unwrap();
        let program = run(&tokens).unwrap();
        match &program.stmts[0] {
            Stmt::ExpectEq {
                left: Expr::Binary { op: BinOp::Add, right, .. },
                ..
            } => assert!(matches!(**right, Expr::Binary { op: BinOp::Mul, .. })),
            other => panic!("unexpected stmt: {other:?}"),
        }
    }
}
