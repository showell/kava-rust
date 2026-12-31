#![deny(dead_code, unused, unreachable_patterns)]

use std::fmt;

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

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum TypeWord {
    U8,
    U32,
    I32,
    U64,
    I64,
    F64,
}

impl TypeWord {
    pub fn as_str(self) -> &'static str {
        match self {
            TypeWord::U8 => "u8",
            TypeWord::U32 => "u32",
            TypeWord::I32 => "i32",
            TypeWord::U64 => "u64",
            TypeWord::I64 => "i64",
            TypeWord::F64 => "f64",
        }
    }
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub enum Kind {
    Let,
    Const,
    Function,
    Return,
    While,
    For,
    Of,
    If,
    Else,
    Expect,
    Void,
    Type(TypeWord),
    Name(String),
    Integer(Magnitude),
    F64(F64Literal),
    Punctuation(Punctuation),
}

impl Kind {
    pub fn text(&self) -> String {
        match self {
            Kind::Let => "let".to_owned(),
            Kind::Const => "const".to_owned(),
            Kind::Function => "function".to_owned(),
            Kind::Return => "return".to_owned(),
            Kind::While => "while".to_owned(),
            Kind::For => "for".to_owned(),
            Kind::Of => "of".to_owned(),
            Kind::If => "if".to_owned(),
            Kind::Else => "else".to_owned(),
            Kind::Expect => "expect".to_owned(),
            Kind::Void => "void".to_owned(),
            Kind::Type(w) => w.as_str().to_owned(),
            Kind::Name(s) => s.clone(),
            Kind::Integer(n) => n.to_string(),
            Kind::F64(f) => f.spelling().to_owned(),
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
pub enum Unbuilt {
    And,
    Or,
    Not,
}

impl Unbuilt {
    pub fn as_str(self) -> &'static str {
        match self {
            Unbuilt::And => "and",
            Unbuilt::Or => "or",
            Unbuilt::Not => "not",
        }
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Refusal {
    UnbuiltWord(Unbuilt, Position),
    UnexpectedCharacter(u8, Position),
    IntegerTooLarge(Position),
    LeadingZero(Position),
    F64TooLarge(Position),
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
            Refusal::UnbuiltWord(word, at) => {
                refused_at(&format!("`{}` is not in kava yet", word.as_str()), at)
            }
            Refusal::UnexpectedCharacter(b, at) => refused_at(
                &format!("the character `{}` is not in kava", ocaml_char_escaped(b)),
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

fn word(spelling: &[u8], at: Position) -> Result<Kind, Refusal> {
    match spelling {
        b"let" => Ok(Kind::Let),
        b"const" => Ok(Kind::Const),
        b"function" => Ok(Kind::Function),
        b"return" => Ok(Kind::Return),
        b"while" => Ok(Kind::While),
        b"for" => Ok(Kind::For),
        b"of" => Ok(Kind::Of),
        b"if" => Ok(Kind::If),
        b"else" => Ok(Kind::Else),
        b"and" => Err(Refusal::UnbuiltWord(Unbuilt::And, at)),
        b"or" => Err(Refusal::UnbuiltWord(Unbuilt::Or, at)),
        b"not" => Err(Refusal::UnbuiltWord(Unbuilt::Not, at)),
        b"expect" => Ok(Kind::Expect),
        b"void" => Ok(Kind::Void),
        b"u8" => Ok(Kind::Type(TypeWord::U8)),
        b"u32" => Ok(Kind::Type(TypeWord::U32)),
        b"u64" => Ok(Kind::Type(TypeWord::U64)),
        b"i32" => Ok(Kind::Type(TypeWord::I32)),
        b"i64" => Ok(Kind::Type(TypeWord::I64)),
        b"f64" => Ok(Kind::Type(TypeWord::F64)),
        _ => {
            // is_word guarantees ASCII bytes.
            let owned = String::from_utf8(spelling.to_vec()).expect("word bytes are ASCII");
            Ok(Kind::Name(owned))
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
            (b'.', _) => {
                tokens.push(Token { kind: Kind::Punctuation(Punctuation::Dot), at });
                i += 1;
                column += 1;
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
                let kind = word(&source[i..stop], at)?;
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
    fn refuses_unbuilt_words() {
        assert_eq!(
            run(b"and").unwrap_err().text(),
            "kava: refused: `and` is not in kava yet (line 1, column 1)\n"
        );
        assert_eq!(
            run(b"or").unwrap_err().text(),
            "kava: refused: `or` is not in kava yet (line 1, column 1)\n"
        );
        assert_eq!(
            run(b"not").unwrap_err().text(),
            "kava: refused: `not` is not in kava yet (line 1, column 1)\n"
        );
    }
}
