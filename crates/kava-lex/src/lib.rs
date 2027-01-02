#![deny(dead_code, unused, unreachable_patterns)]

use std::fmt;

use kava_vocab::{IntegerType, ScalarType};

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Punctuation {
    Equals,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    DoubleEqual,
    NotEqual,
    FatArrow,
    Question,
    Colon,
    Semicolon,
    Comma,
    OpenParen,
    CloseParen,
    OpenBrace,
    CloseBrace,
    OpenBracket,
    CloseBracket,
    Dot,
    DotDotDot,
    Pipe,
}

impl Punctuation {
    pub fn as_str(self) -> &'static str {
        match self {
            Punctuation::Equals => "=",
            Punctuation::Plus => "+",
            Punctuation::Minus => "-",
            Punctuation::Star => "*",
            Punctuation::Slash => "/",
            Punctuation::Percent => "%",
            Punctuation::Less => "<",
            Punctuation::LessEqual => "<=",
            Punctuation::Greater => ">",
            Punctuation::GreaterEqual => ">=",
            Punctuation::DoubleEqual => "==",
            Punctuation::NotEqual => "!=",
            Punctuation::FatArrow => "=>",
            Punctuation::Question => "?",
            Punctuation::Colon => ":",
            Punctuation::Semicolon => ";",
            Punctuation::Comma => ",",
            Punctuation::OpenParen => "(",
            Punctuation::CloseParen => ")",
            Punctuation::OpenBrace => "{",
            Punctuation::CloseBrace => "}",
            Punctuation::OpenBracket => "[",
            Punctuation::CloseBracket => "]",
            Punctuation::Dot => ".",
            Punctuation::DotDotDot => "...",
            Punctuation::Pipe => "|",
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct Magnitude(u64);

impl Magnitude {
    pub const LARGEST: u64 = u64::MAX;

    pub fn of_digits(digits: &[u8]) -> Option<Self> {
        if digits.is_empty() {
            return None;
        }
        let mut acc: u64 = 0;
        for &b in digits {
            let digit = u64::from(b.checked_sub(b'0').filter(|&d| d <= 9)?);
            if acc > (Self::LARGEST - digit) / 10 {
                return None;
            }
            acc = acc * 10 + digit;
        }
        Some(Self(acc))
    }

    pub fn bits(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Magnitude {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct F64Literal {
    spelling: String,
    bits: u64,
}

impl F64Literal {
    pub fn of_spelling(spelling: &str) -> Option<Self> {
        let value: f64 = spelling.parse().ok()?;
        if value.is_finite() {
            Some(Self {
                spelling: spelling.to_owned(),
                bits: value.to_bits(),
            })
        } else {
            None
        }
    }

    pub fn spelling(&self) -> &str {
        &self.spelling
    }

    pub fn bits(&self) -> u64 {
        self.bits
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Kind {
    Let,
    Const,
    Import,
    Function,
    Enum,
    Record,
    Space,
    Match,
    Return,
    Break,
    Continue,
    While,
    For,
    Of,
    If,
    Else,
    And,
    Or,
    Not,
    Expect,
    Ensure,
    Void,
    BoolType,
    StringType,
    Type(ScalarType),
    Name(String),
    BoolLiteral(bool),
    Integer(Magnitude),
    F64(F64Literal),
    StringLiteral(String),
    Punctuation(Punctuation),
}

fn format_string_literal(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

impl Kind {
    pub fn text(&self) -> String {
        match self {
            Kind::Let => "let".to_owned(),
            Kind::Const => "const".to_owned(),
            Kind::Import => "import".to_owned(),
            Kind::Function => "function".to_owned(),
            Kind::Enum => "enum".to_owned(),
            Kind::Record => "record".to_owned(),
            Kind::Space => "space".to_owned(),
            Kind::Match => "match".to_owned(),
            Kind::Return => "return".to_owned(),
            Kind::Break => "break".to_owned(),
            Kind::Continue => "continue".to_owned(),
            Kind::While => "while".to_owned(),
            Kind::For => "for".to_owned(),
            Kind::Of => "of".to_owned(),
            Kind::If => "if".to_owned(),
            Kind::Else => "else".to_owned(),
            Kind::And => "and".to_owned(),
            Kind::Or => "or".to_owned(),
            Kind::Not => "not".to_owned(),
            Kind::Expect => "expect".to_owned(),
            Kind::Ensure => "ensure".to_owned(),
            Kind::Void => "void".to_owned(),
            Kind::BoolType => "bool".to_owned(),
            Kind::StringType => "string".to_owned(),
            Kind::Type(w) => w.as_str().to_owned(),
            Kind::Name(s) => s.clone(),
            Kind::BoolLiteral(b) => if *b { "true" } else { "false" }.to_owned(),
            Kind::Integer(n) => n.to_string(),
            Kind::F64(f) => f.spelling().to_owned(),
            Kind::StringLiteral(s) => format_string_literal(s),
            Kind::Punctuation(p) => p.as_str().to_owned(),
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Token {
    pub kind: Kind,
    pub at: Position,
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct Tokens {
    pub tokens: Vec<Token>,
    pub end_at: Position,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    UnexpectedCharacter(u8, Position),
    UnexpectedDoubleDot(Position),
    UnexpectedDoublePipe(Position),
    IntegerTooLarge(Position),
    LeadingZero(Position),
    F64TooLarge(Position),
    UnterminatedString(Position),
    UnknownEscape(u8, Position),
    InvalidUtf8(Position),
}

fn ocaml_char_escaped(b: u8) -> String {
    match b {
        b'\'' => "\\'".to_owned(),
        b'\\' => "\\\\".to_owned(),
        b'\n' => "\\n".to_owned(),
        b'\t' => "\\t".to_owned(),
        b'\r' => "\\r".to_owned(),
        0x08 => "\\b".to_owned(),
        32..=126 => (b as char).to_string(),
        _ => format!("\\{b:03}"),
    }
}

fn refused_at(what: &str, at: Position) -> String {
    format!(
        "kava: refused: {what} (line {}, column {})\n",
        at.line, at.column
    )
}

impl Refusal {
    pub fn text(self) -> String {
        match self {
            Refusal::UnexpectedCharacter(b, at) => refused_at(
                &format!("the character `{}` is not in kava", ocaml_char_escaped(b)),
                at,
            ),
            Refusal::UnexpectedDoubleDot(at) => refused_at(
                "unexpected `..`; use `...` for record update or `.` for field access",
                at,
            ),
            Refusal::UnexpectedDoublePipe(at) => refused_at(
                "unexpected `||`; use `or` for logical disjunction",
                at,
            ),
            Refusal::IntegerTooLarge(at) => refused_at(
                &format!(
                    "this integer is past the largest kava reads, {}",
                    Magnitude::LARGEST
                ),
                at,
            ),
            Refusal::LeadingZero(at) => {
                refused_at("a number starts with 0 only when its whole part is 0", at)
            }
            Refusal::F64TooLarge(at) => {
                refused_at("this f64 literal is past the largest f64", at)
            }
            Refusal::UnterminatedString(at) => refused_at("unterminated string literal", at),
            Refusal::UnknownEscape(b, at) => {
                let shown = if (32..=126).contains(&b) {
                    (b as char).to_string()
                } else {
                    format!("x{b:02x}")
                };
                refused_at(
                    &format!("unknown escape sequence `\\{shown}` in string literal"),
                    at,
                )
            }
            Refusal::InvalidUtf8(at) => refused_at("string literal is not valid UTF-8", at),
        }
    }
}

fn is_digit(b: u8) -> bool {
    b.is_ascii_digit()
}

fn is_word_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_'
}

fn is_word(b: u8) -> bool {
    is_word_start(b) || is_digit(b)
}

fn scan(source: &[u8], mut i: usize, keep: fn(u8) -> bool) -> usize {
    while i < source.len() && keep(source[i]) {
        i += 1;
    }
    i
}

fn line_end(source: &[u8], mut i: usize) -> usize {
    while i < source.len() && source[i] != b'\n' {
        i += 1;
    }
    i
}

fn word(spelling: &[u8]) -> Kind {
    match spelling {
        b"let" => Kind::Let,
        b"const" => Kind::Const,
        b"import" => Kind::Import,
        b"function" => Kind::Function,
        b"enum" => Kind::Enum,
        b"record" => Kind::Record,
        b"space" => Kind::Space,
        b"match" => Kind::Match,
        b"return" => Kind::Return,
        b"break" => Kind::Break,
        b"continue" => Kind::Continue,
        b"while" => Kind::While,
        b"for" => Kind::For,
        b"of" => Kind::Of,
        b"if" => Kind::If,
        b"else" => Kind::Else,
        b"and" => Kind::And,
        b"or" => Kind::Or,
        b"not" => Kind::Not,
        b"expect" => Kind::Expect,
        b"ensure" => Kind::Ensure,
        b"void" => Kind::Void,
        b"bool" => Kind::BoolType,
        b"true" => Kind::BoolLiteral(true),
        b"false" => Kind::BoolLiteral(false),
        b"string" => Kind::StringType,
        b"u8" => Kind::Type(ScalarType::Int(IntegerType::U8)),
        b"u32" => Kind::Type(ScalarType::Int(IntegerType::U32)),
        b"u64" => Kind::Type(ScalarType::Int(IntegerType::U64)),
        b"i32" => Kind::Type(ScalarType::Int(IntegerType::I32)),
        b"i64" => Kind::Type(ScalarType::Int(IntegerType::I64)),
        b"f64" => Kind::Type(ScalarType::F64),
        _ => {
            // is_word guarantees ASCII bytes.
            let owned = String::from_utf8(spelling.to_vec()).expect("word bytes are ASCII");
            Kind::Name(owned)
        }
    }
}

pub fn run(source: &[u8]) -> Result<Tokens, Refusal> {
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;
    let mut column = 1;

    while i < source.len() {
        let at = Position { line, column };
        let b = source[i];
        let next = source.get(i + 1).copied();

        match (b, next) {
            (b' ', _) => {
                i += 1;
                column += 1;
            }
            (b'\n', _) => {
                i += 1;
                line += 1;
                column = 1;
            }
            (b'/', Some(b'/')) => {
                let stop = line_end(source, i);
                column += stop - i;
                i = stop;
            }
            (b'=', Some(b'=')) => {
                tokens.push(Token {
                    kind: Kind::Punctuation(Punctuation::DoubleEqual),
                    at,
                });
                i += 2;
                column += 2;
            }
            (b'=', Some(b'>')) => {
                tokens.push(Token {
                    kind: Kind::Punctuation(Punctuation::FatArrow),
                    at,
                });
                i += 2;
                column += 2;
            }
            (b'<', Some(b'=')) => {
                tokens.push(Token {
                    kind: Kind::Punctuation(Punctuation::LessEqual),
                    at,
                });
                i += 2;
                column += 2;
            }
            (b'>', Some(b'=')) => {
                tokens.push(Token {
                    kind: Kind::Punctuation(Punctuation::GreaterEqual),
                    at,
                });
                i += 2;
                column += 2;
            }
            (b'!', Some(b'=')) => {
                tokens.push(Token {
                    kind: Kind::Punctuation(Punctuation::NotEqual),
                    at,
                });
                i += 2;
                column += 2;
            }
            (b'=', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Equals), at });
                i += 1;
                column += 1;
            }
            (b'>', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Greater), at });
                i += 1;
                column += 1;
            }
            (b'+', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Plus), at });
                i += 1;
                column += 1;
            }
            (b'-', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Minus), at });
                i += 1;
                column += 1;
            }
            (b'*', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Star), at });
                i += 1;
                column += 1;
            }
            (b'/', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Slash), at });
                i += 1;
                column += 1;
            }
            (b'%', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Percent), at });
                i += 1;
                column += 1;
            }
            (b'<', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Less), at });
                i += 1;
                column += 1;
            }
            (b'?', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Question), at });
                i += 1;
                column += 1;
            }
            (b':', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Colon), at });
                i += 1;
                column += 1;
            }
            (b';', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Semicolon), at });
                i += 1;
                column += 1;
            }
            (b',', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Comma), at });
                i += 1;
                column += 1;
            }
            (b'(', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::OpenParen), at });
                i += 1;
                column += 1;
            }
            (b')', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::CloseParen), at });
                i += 1;
                column += 1;
            }
            (b'{', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::OpenBrace), at });
                i += 1;
                column += 1;
            }
            (b'}', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::CloseBrace), at });
                i += 1;
                column += 1;
            }
            (b'[', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::OpenBracket), at });
                i += 1;
                column += 1;
            }
            (b']', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::CloseBracket), at });
                i += 1;
                column += 1;
            }
            (b'|', Some(b'|')) => return Err(Refusal::UnexpectedDoublePipe(at)),
            (b'|', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Pipe), at });
                i += 1;
                column += 1;
            }
            (b'.', Some(b'.')) => {
                if source.get(i + 2).copied() == Some(b'.') {
                    tokens.push(Token {
                        kind: Kind::Punctuation(Punctuation::DotDotDot),
                        at,
                    });
                    i += 3;
                    column += 3;
                } else {
                    return Err(Refusal::UnexpectedDoubleDot(at));
                }
            }
            (b'.', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Dot), at });
                i += 1;
                column += 1;
            }
            (b'"', _) => {
                let mut bytes = Vec::new();
                let mut j = i + 1;
                let mut col = column + 1;
                loop {
                    let Some(&c) = source.get(j) else {
                        return Err(Refusal::UnterminatedString(at));
                    };
                    match c {
                        b'"' => {
                            j += 1;
                            col += 1;
                            break;
                        }
                        b'\n' | b'\r' => return Err(Refusal::UnterminatedString(at)),
                        b'\\' => {
                            let esc_at = Position { line, column: col };
                            let Some(&esc) = source.get(j + 1) else {
                                return Err(Refusal::UnterminatedString(at));
                            };
                            let decoded = match esc {
                                b'\\' => b'\\',
                                b'"' => b'"',
                                b'n' => b'\n',
                                b't' => b'\t',
                                b'r' => b'\r',
                                b'\n' | b'\r' => return Err(Refusal::UnterminatedString(at)),
                                _ => return Err(Refusal::UnknownEscape(esc, esc_at)),
                            };
                            bytes.push(decoded);
                            j += 2;
                            col += 2;
                        }
                        c if c < 0x20 || c == 0x7f => {
                            return Err(Refusal::UnexpectedCharacter(
                                c,
                                Position { line, column: col },
                            ));
                        }
                        _ => {
                            bytes.push(c);
                            j += 1;
                            col += 1;
                        }
                    }
                }
                let s = String::from_utf8(bytes).map_err(|_| Refusal::InvalidUtf8(at))?;
                tokens.push(Token {
                    kind: Kind::StringLiteral(s),
                    at,
                });
                i = j;
                column = col;
            }
            (c, _) if is_digit(c) => {
                let stop = scan(source, i, is_digit);
                if c == b'0' && stop > i + 1 {
                    return Err(Refusal::LeadingZero(at));
                }
                if stop + 1 < source.len() && source[stop] == b'.' && is_digit(source[stop + 1]) {
                    let fraction = scan(source, stop + 1, is_digit);
                    let spelling = std::str::from_utf8(&source[i..fraction])
                        .expect("number bytes are ASCII");
                    let f = F64Literal::of_spelling(spelling)
                        .ok_or(Refusal::F64TooLarge(at))?;
                    tokens.push(Token {
                        kind: Kind::F64(f),
                        at,
                    });
                    column += fraction - i;
                    i = fraction;
                } else {
                    let n = Magnitude::of_digits(&source[i..stop])
                        .ok_or(Refusal::IntegerTooLarge(at))?;
                    tokens.push(Token {
                        kind: Kind::Integer(n),
                        at,
                    });
                    column += stop - i;
                    i = stop;
                }
            }
            (c, _) if is_word_start(c) => {
                let stop = scan(source, i, is_word);
                let kind = word(&source[i..stop]);
                tokens.push(Token { kind, at });
                column += stop - i;
                i = stop;
            }
            (c, _) => return Err(Refusal::UnexpectedCharacter(c, at)),
        }
    }

    Ok(Tokens {
        tokens,
        end_at: Position { line, column },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_positions_and_skips_comments() {
        let res = run(b"// hi\nconst x: i64 = 42;\n").unwrap();
        assert_eq!(res.end_at, Position { line: 3, column: 1 });
        let rendered: Vec<String> = res
            .tokens
            .iter()
            .map(|t| format!("{}:{} {}", t.at.line, t.at.column, t.kind.text()))
            .collect();
        assert_eq!(
            rendered,
            vec![
                "2:1 const",
                "2:7 x",
                "2:8 :",
                "2:10 i64",
                "2:14 =",
                "2:16 42",
                "2:18 ;",
            ]
        );
    }

    #[test]
    fn handles_two_char_operators_and_single_bang_refusal() {
        let res = run(b"== != <= >= < > =").unwrap();
        let texts: Vec<String> = res.tokens.iter().map(|t| t.kind.text()).collect();
        assert_eq!(texts, vec!["==", "!=", "<=", ">=", "<", ">", "="]);

        let err = run(b"!x").unwrap_err();
        assert_eq!(
            err.text(),
            "kava: refused: the character `!` is not in kava (line 1, column 1)\n"
        );
    }

    #[test]
    fn checks_number_bounds_and_leading_zero() {
        let max = Magnitude::of_digits(b"18446744073709551615").unwrap();
        assert_eq!(max.bits(), u64::MAX);
        assert!(Magnitude::of_digits(b"18446744073709551616").is_none());

        assert_eq!(
            run(b"01").unwrap_err(),
            Refusal::LeadingZero(Position { line: 1, column: 1 })
        );
        assert_eq!(
            run(b"00.5").unwrap_err(),
            Refusal::LeadingZero(Position { line: 1, column: 1 })
        );
        assert_eq!(run(b"0.5").unwrap().tokens[0].kind.text(), "0.5");
        assert!(F64Literal::of_spelling("1.0").unwrap().bits() == 1.0f64.to_bits());
    }

    #[test]
    fn matches_ocaml_char_escaped_rules() {
        assert_eq!(ocaml_char_escaped(b'"'), "\"");
        assert_eq!(ocaml_char_escaped(b'\''), "\\'");
        assert_eq!(ocaml_char_escaped(b'\\'), "\\\\");
        assert_eq!(ocaml_char_escaped(b'\t'), "\\t");
        assert_eq!(ocaml_char_escaped(b'\r'), "\\r");
        assert_eq!(ocaml_char_escaped(0x08), "\\b");
        assert_eq!(ocaml_char_escaped(0xc3), "\\195");
    }

    #[test]
    fn lexes_logical_and_enum_keywords() {
        let res = run(b"and or not enum match =>").unwrap();
        let kinds: Vec<Kind> = res.tokens.into_iter().map(|t| t.kind).collect();
        assert_eq!(
            kinds,
            vec![
                Kind::And,
                Kind::Or,
                Kind::Not,
                Kind::Enum,
                Kind::Match,
                Kind::Punctuation(Punctuation::FatArrow),
            ]
        );
    }
}
