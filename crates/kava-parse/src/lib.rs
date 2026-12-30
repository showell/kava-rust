#![deny(dead_code, unused, unreachable_patterns)]

use kava_lex::{Kind, Magnitude, Position, Punctuation, Token, Tokens, TypeWord};

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Expr {
    Integer(Magnitude, Position),
    Name(String, Position),
    Add(Box<Expr>, Box<Expr>),
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Stmt {
    ConstI64 {
        name: String,
        name_at: Position,
        value: Expr,
    },
    PrintLine {
        value: Expr,
    },
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Program {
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

    fn expect_punct(&mut self, want: Punctuation, label: &'static str) -> Result<(), Refusal> {
        match self.peek() {
            Some(tok) if tok.kind == Kind::Punctuation(want) => {
                self.pos += 1;
                Ok(())
            }
            _ => Err(Refusal::Expected {
                expected: label,
                at: self.current_at(),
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
                    self.pos += 1;
                    Ok(Expr::Name(name.clone(), tok.at))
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

    fn parse_expr(&mut self) -> Result<Expr, Refusal> {
        let mut left = self.parse_atom()?;
        while matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Punctuation(Punctuation::Plus),
                ..
            })
        ) {
            self.pos += 1;
            let right = self.parse_atom()?;
            left = Expr::Add(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_stmt(&mut self) -> Result<Stmt, Refusal> {
        match self.peek() {
            Some(tok) if tok.kind == Kind::Const => {
                self.pos += 1;
                let (name, name_at) = self.expect_name("a name after `const`")?;
                self.expect_punct(Punctuation::Colon, "`:`")?;
                match self.peek() {
                    Some(ty_tok) if ty_tok.kind == Kind::Type(TypeWord::I64) => {
                        self.pos += 1;
                    }
                    _ => {
                        return Err(Refusal::Expected {
                            expected: "`i64`",
                            at: self.current_at(),
                        });
                    }
                }
                self.expect_punct(Punctuation::Equals, "`=`")?;
                let value = self.parse_expr()?;
                self.expect_punct(Punctuation::Semicolon, "`;`")?;
                Ok(Stmt::ConstI64 {
                    name,
                    name_at,
                    value,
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
    let mut stmts = Vec::new();
    while parser.peek().is_some() {
        stmts.push(parser.parse_stmt()?);
    }
    Ok(Program { stmts })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_j11_i64() {
        let src = b"const i: i64 = 1;\nconst ten: i64 = 10;\nconst j: i64 = ten + i;\nprint_line(j);\n";
        let tokens = kava_lex::run(src).unwrap();
        let program = run(&tokens).unwrap();
        assert_eq!(program.stmts.len(), 4);
    }
}
