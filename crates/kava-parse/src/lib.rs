#![deny(dead_code, unused, unreachable_patterns)]

use kava_lex::{Kind, Magnitude, Position, Punctuation, Token, Tokens, TypeWord};

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Expr {
    Integer(Magnitude, Position),
    Name(String, Position),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Less(Box<Expr>, Box<Expr>),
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
    pub param_at: Position,
    pub body: Expr,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    ConstI64 {
        name: String,
        name_at: Position,
        value: Expr,
    },
    LetI64 {
        name: String,
        name_at: Position,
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

    fn parse_additive(&mut self) -> Result<Expr, Refusal> {
        let mut left = self.parse_atom()?;
        loop {
            match self.peek() {
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Plus),
                    ..
                }) => {
                    self.pos += 1;
                    let right = self.parse_atom()?;
                    left = Expr::Add(Box::new(left), Box::new(right));
                }
                Some(Token {
                    kind: Kind::Punctuation(Punctuation::Minus),
                    ..
                }) => {
                    self.pos += 1;
                    let right = self.parse_atom()?;
                    left = Expr::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, Refusal> {
        let left = self.parse_additive()?;
        if matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Less),
                ..
            })
        ) {
            self.pos += 1;
            let right = self.parse_additive()?;
            Ok(Expr::Less(Box::new(left), Box::new(right)))
        } else {
            Ok(left)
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
        let (param, param_at) = self.expect_name("a parameter name")?;
        self.expect_punct(Punctuation::Colon, "`:`")?;
        self.expect_kind(Kind::Type(TypeWord::I64), "`i64`")?;
        self.expect_punct(Punctuation::CloseParen, "`)`")?;
        self.expect_punct(Punctuation::Colon, "`:`")?;
        self.expect_kind(Kind::Type(TypeWord::I64), "`i64`")?;
        self.expect_punct(Punctuation::OpenBrace, "`{`")?;
        self.expect_kind(Kind::Return, "`return`")?;
        let body = self.parse_expr()?;
        self.expect_punct(Punctuation::Semicolon, "`;`")?;
        self.expect_punct(Punctuation::CloseBrace, "`}`")?;
        Ok(FuncDef {
            name,
            name_at,
            param,
            param_at,
            body,
        })
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Refusal> {
        match self.peek() {
            Some(tok) if tok.kind == Kind::Const => {
                self.pos += 1;
                let (name, name_at) = self.expect_name("a name after `const`")?;
                self.expect_punct(Punctuation::Colon, "`:`")?;
                self.expect_kind(Kind::Type(TypeWord::I64), "`i64`")?;
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let value = self.parse_expr()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::ConstI64 {
                    name,
                    name_at,
                    value,
                })
            }
            Some(tok) if tok.kind == Kind::Let => {
                self.pos += 1;
                let (name, name_at) = self.expect_name("a name after `let`")?;
                self.expect_punct(Punctuation::Colon, "`:`")?;
                self.expect_kind(Kind::Type(TypeWord::I64), "`i64`")?;
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let value = self.parse_expr()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::LetI64 {
                    name,
                    name_at,
                    value,
                })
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
    fn parses_fib_recursive() {
        let src = b"function fib(n: i64): i64 {\n  return n < 2 ? n : fib(n - 1) + fib(n - 2);\n}\nprint_line(fib(15));\n";
        let tokens = kava_lex::run(src).unwrap();
        let program = run(&tokens).unwrap();
        assert_eq!(program.funcs.len(), 1);
        assert_eq!(program.stmts.len(), 1);
    }

    #[test]
    fn subtraction_is_left_associative() {
        let src = b"const least: i64 = 0 - 10 - 1;\n";
        let tokens = kava_lex::run(src).unwrap();
        let program = run(&tokens).unwrap();
        match &program.stmts[0] {
            Stmt::ConstI64 {
                value: Expr::Sub(left, _),
                ..
            } => assert!(matches!(**left, Expr::Sub(_, _))),
            other => panic!("unexpected stmt: {other:?}"),
        }
    }
}
