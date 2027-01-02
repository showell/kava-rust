use kava_lex::{Kind, Punctuation, Token};

use crate::fmt_markers::collect_token_marks;

#[derive(Copy, Clone, Eq, PartialEq)]
enum TokRole {
    Word,
    ControlKw,
    PrefixKw,
    LogicOp,
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    OpenBrace,
    CloseBrace,
    GenLess,
    GenGreater,
    BinOp,
    UnaryMinus,
    Question,
    TernaryColon,
    TypeColon,
    Comma,
    Semi,
    Dot,
    DotDotDot,
}

#[derive(Clone)]
struct FmtTok {
    role: TokRole,
    text: String,
    line: usize,
}

fn classify_tokens(
    tokens: &[Token],
    generic_angles: &[bool],
    unary_minus: &[bool],
) -> Vec<FmtTok> {
    let mut out = Vec::with_capacity(tokens.len());
    let mut ternary_stack: Vec<usize> = vec![0];

    for (idx, tok) in tokens.iter().enumerate() {
        let role = match &tok.kind {
            Kind::If | Kind::While | Kind::For | Kind::Match => TokRole::ControlKw,
            Kind::And | Kind::Or => TokRole::LogicOp,
            Kind::Return
            | Kind::Expect
            | Kind::Ensure
            | Kind::Not
            | Kind::Else
            | Kind::Of
            | Kind::Let
            | Kind::Const
            | Kind::Import
            | Kind::Function
            | Kind::Enum
            | Kind::Record
            | Kind::Space
            | Kind::Break
            | Kind::Continue => TokRole::PrefixKw,
            Kind::Void
            | Kind::BoolType
            | Kind::StringType
            | Kind::Type(_)
            | Kind::Name(_)
            | Kind::BoolLiteral(_)
            | Kind::Integer(_)
            | Kind::F64(_)
            | Kind::StringLiteral(_) => TokRole::Word,
            Kind::Punctuation(p) => match p {
                Punctuation::OpenParen => {
                    ternary_stack.push(0);
                    TokRole::OpenParen
                }
                Punctuation::CloseParen => {
                    if ternary_stack.len() > 1 {
                        ternary_stack.pop();
                    }
                    TokRole::CloseParen
                }
                Punctuation::OpenBracket => {
                    ternary_stack.push(0);
                    TokRole::OpenBracket
                }
                Punctuation::CloseBracket => {
                    if ternary_stack.len() > 1 {
                        ternary_stack.pop();
                    }
                    TokRole::CloseBracket
                }
                Punctuation::OpenBrace => {
                    ternary_stack.push(0);
                    TokRole::OpenBrace
                }
                Punctuation::CloseBrace => {
                    if ternary_stack.len() > 1 {
                        ternary_stack.pop();
                    }
                    TokRole::CloseBrace
                }
                Punctuation::Less => {
                    if generic_angles[idx] {
                        TokRole::GenLess
                    } else {
                        TokRole::BinOp
                    }
                }
                Punctuation::Greater => {
                    if generic_angles[idx] {
                        TokRole::GenGreater
                    } else {
                        TokRole::BinOp
                    }
                }
                Punctuation::Minus => {
                    if unary_minus[idx] {
                        TokRole::UnaryMinus
                    } else {
                        TokRole::BinOp
                    }
                }
                Punctuation::Equals
                | Punctuation::Plus
                | Punctuation::Star
                | Punctuation::Slash
                | Punctuation::Percent
                | Punctuation::LessEqual
                | Punctuation::GreaterEqual
                | Punctuation::DoubleEqual
                | Punctuation::NotEqual
                | Punctuation::FatArrow
                | Punctuation::Pipe => TokRole::BinOp,
                Punctuation::Question => {
                    if let Some(top) = ternary_stack.last_mut() {
                        *top += 1;
                    }
                    TokRole::Question
                }
                Punctuation::Colon => {
                    if let Some(top) = ternary_stack.last_mut() {
                        if *top > 0 {
                            *top -= 1;
                            TokRole::TernaryColon
                        } else {
                            TokRole::TypeColon
                        }
                    } else {
                        TokRole::TypeColon
                    }
                }
                Punctuation::Comma => TokRole::Comma,
                Punctuation::Semicolon => TokRole::Semi,
                Punctuation::Dot => TokRole::Dot,
                Punctuation::DotDotDot => TokRole::DotDotDot,
            },
        };
        out.push(FmtTok {
            role,
            text: tok.kind.text(),
            line: tok.at.line,
        });
    }
    out
}

fn needs_space(prev: TokRole, cur: TokRole) -> bool {
    if matches!(
        prev,
        TokRole::OpenParen
            | TokRole::OpenBracket
            | TokRole::GenLess
            | TokRole::UnaryMinus
            | TokRole::Dot
            | TokRole::DotDotDot
    ) {
        return false;
    }
    if matches!(
        cur,
        TokRole::CloseParen
            | TokRole::CloseBracket
            | TokRole::GenLess
            | TokRole::GenGreater
            | TokRole::TypeColon
            | TokRole::Comma
            | TokRole::Semi
            | TokRole::Dot
    ) {
        return false;
    }
    if prev == TokRole::OpenBrace && cur == TokRole::CloseBrace {
        return false;
    }
    if cur == TokRole::OpenParen {
        return !matches!(prev, TokRole::Word | TokRole::GenGreater);
    }
    if cur == TokRole::OpenBracket {
        return !matches!(
            prev,
            TokRole::Word | TokRole::GenGreater | TokRole::CloseParen | TokRole::CloseBracket
        );
    }
    true
}

fn extract_comments(text: &str) -> Vec<Option<String>> {
    let mut comments = Vec::new();
    for line in text.split('\n') {
        let bytes = line.as_bytes();
        let mut i = 0;
        let mut in_string = false;
        let mut found = None;
        while i < bytes.len() {
            let b = bytes[i];
            if in_string {
                if b == b'\\' && i + 1 < bytes.len() {
                    i += 2;
                    continue;
                }
                if b == b'"' {
                    in_string = false;
                }
                i += 1;
                continue;
            }
            if b == b'"' {
                in_string = true;
                i += 1;
                continue;
            }
            if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
                found = Some(line[i..].trim_end().to_owned());
                break;
            }
            i += 1;
        }
        comments.push(found);
    }
    comments
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum DelimKind {
    Brace,
    Paren,
    Bracket,
}

#[derive(Copy, Clone)]
struct IndentFrame {
    kind: DelimKind,
    opener_indent: usize,
    outer_base: usize,
    outer_cont: bool,
}

fn is_closer(role: TokRole) -> bool {
    matches!(
        role,
        TokRole::CloseBrace | TokRole::CloseParen | TokRole::CloseBracket
    )
}

fn opener_kind(role: TokRole) -> Option<DelimKind> {
    match role {
        TokRole::OpenBrace => Some(DelimKind::Brace),
        TokRole::OpenParen => Some(DelimKind::Paren),
        TokRole::OpenBracket => Some(DelimKind::Bracket),
        TokRole::Word
        | TokRole::ControlKw
        | TokRole::PrefixKw
        | TokRole::LogicOp
        | TokRole::CloseParen
        | TokRole::CloseBracket
        | TokRole::CloseBrace
        | TokRole::GenLess
        | TokRole::GenGreater
        | TokRole::BinOp
        | TokRole::UnaryMinus
        | TokRole::Question
        | TokRole::TernaryColon
        | TokRole::TypeColon
        | TokRole::Comma
        | TokRole::Semi
        | TokRole::Dot
        | TokRole::DotDotDot => None,
    }
}

fn render_tokens(toks: &[FmtTok]) -> String {
    let mut line = String::new();
    for (i, tok) in toks.iter().enumerate() {
        if i > 0 && needs_space(toks[i - 1].role, tok.role) {
            line.push(' ');
        }
        line.push_str(&tok.text);
    }
    line
}

fn starts_continuation(role: TokRole) -> bool {
    matches!(
        role,
        TokRole::BinOp
            | TokRole::LogicOp
            | TokRole::Question
            | TokRole::TernaryColon
            | TokRole::Dot
    )
}

fn ends_continuation(role: TokRole) -> bool {
    matches!(
        role,
        TokRole::Semi | TokRole::OpenBrace | TokRole::CloseBrace | TokRole::Comma
    )
}

pub fn format_source(source: &[u8]) -> Result<String, String> {
    let text = std::str::from_utf8(source)
        .map_err(|_| "kava: refused: source is not valid UTF-8\n".to_owned())?;
    let tokens = kava_lex::run(source).map_err(|r| r.text())?;
    let program = kava_parse::run(&tokens).map_err(|r| r.text())?;

    let marks = collect_token_marks(&tokens.tokens, &program);
    let classified = classify_tokens(
        &tokens.tokens,
        &marks.generic_angles,
        &marks.unary_minus,
    );
    let comments = extract_comments(text);
    let total_lines = comments.len();
    let mut by_line: Vec<Vec<FmtTok>> = vec![Vec::new(); total_lines];
    for tok in classified {
        if tok.line >= 1 && tok.line <= total_lines {
            by_line[tok.line - 1].push(tok);
        }
    }

    let mut out_lines: Vec<String> = Vec::new();
    let mut stack: Vec<IndentFrame> = Vec::new();
    let mut base: usize = 0;
    let mut cont = false;
    let mut pending_blank = false;

    for (toks, comment) in by_line.iter().zip(comments.iter()) {
        if toks.is_empty() && comment.is_none() {
            if !out_lines.is_empty() {
                pending_blank = true;
            }
            continue;
        }
        if pending_blank {
            out_lines.push(String::new());
            pending_blank = false;
        }

        if toks.is_empty() {
            let Some(c) = comment else {
                continue;
            };
            let mut s = String::with_capacity(base * 2 + c.len());
            for _ in 0..base {
                s.push_str("  ");
            }
            s.push_str(c);
            out_lines.push(s);
            continue;
        }

        let inside_paren_or_bracket_before = matches!(
            stack.last().map(|f| f.kind),
            Some(DelimKind::Paren | DelimKind::Bracket)
        );
        let leading_closers = toks.iter().take_while(|t| is_closer(t.role)).count();
        let line_indent = if leading_closers > 0 {
            let mut popped_indent = base;
            for _ in 0..leading_closers {
                if let Some(frame) = stack.pop() {
                    popped_indent = frame.opener_indent;
                    base = frame.outer_base;
                    cont = frame.outer_cont;
                }
            }
            popped_indent
        } else if toks[0].role == TokRole::OpenBrace {
            base
        } else if cont || (!inside_paren_or_bracket_before && starts_continuation(toks[0].role)) {
            base + 1
        } else {
            base
        };

        let mut rendered = String::with_capacity(line_indent * 2 + 64);
        for _ in 0..line_indent {
            rendered.push_str("  ");
        }
        rendered.push_str(&render_tokens(toks));
        if let Some(c) = comment {
            rendered.push(' ');
            rendered.push_str(c);
        }
        out_lines.push(rendered);

        let mut cur_indent = line_indent;
        for tok in toks.iter().skip(leading_closers) {
            if let Some(kind) = opener_kind(tok.role) {
                stack.push(IndentFrame {
                    kind,
                    opener_indent: cur_indent,
                    outer_base: base,
                    outer_cont: cont,
                });
                base = cur_indent + 1;
                cont = false;
            } else if is_closer(tok.role) {
                if let Some(frame) = stack.pop() {
                    cur_indent = frame.opener_indent;
                    base = frame.outer_base;
                    cont = frame.outer_cont;
                }
            }
        }

        let inside_paren_or_bracket = matches!(
            stack.last().map(|f| f.kind),
            Some(DelimKind::Paren | DelimKind::Bracket)
        );
        if inside_paren_or_bracket {
            cont = false;
        } else if let Some(last) = toks.last() {
            cont = !ends_continuation(last.role);
        }
    }

    if out_lines.is_empty() {
        return Ok(String::new());
    }
    let mut out = out_lines.join("\n");
    out.push('\n');
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::format_source;

    fn assert_fmt_invariants(src: &str, expected: &str) {
        let once = format_source(src.as_bytes()).expect("first format");
        assert_eq!(once, expected, "formatted output mismatch");
        let twice = format_source(once.as_bytes()).expect("second format");
        assert_eq!(twice, once, "formatter is not idempotent");

        let orig_kinds: Vec<_> = kava_lex::run(src.as_bytes())
            .expect("orig lex")
            .tokens
            .into_iter()
            .map(|t| t.kind)
            .collect();
        let fmt_kinds: Vec<_> = kava_lex::run(once.as_bytes())
            .expect("fmt lex")
            .tokens
            .into_iter()
            .map(|t| t.kind)
            .collect();
        assert_eq!(orig_kinds, fmt_kinds, "token stream changed during format");
    }

    #[test]
    fn formats_spacing_indentation_comments_and_blanks() {
        let src = "\n\n// header  \n\n\nimport   m  {  Foo ,  Bar as B } ;   // note  \n\n\nfunction  add( a:i64,b:i64 ):i64{\n  const   x:i64=a+b;\n  // keep\n  return  -x;\n}\n\n\n";
        let expected = "// header\n\nimport m { Foo, Bar as B }; // note\n\nfunction add(a: i64, b: i64): i64 {\n  const x: i64 = a + b;\n  // keep\n  return -x;\n}\n";
        assert_fmt_invariants(src, expected);
    }

    #[test]
    fn distinguishes_generics_from_comparisons_and_ternary_from_types() {
        let src = "\
space World(x, y, z);
record Box<space S> { p: Point3<S>, n: i64 }
function pick<space S>(a: i64, b: i64, p: Point3<S>): Box<S> {
  const ok: bool = a < b and b > 0;
  const x: i64 = ok ? Box<S> { p: p, n: -1 }.n : (a < b ? 2 : 3);
  expect a < b;
  ensure ok else \"bad\";
  return Box<S> { p: p, n: x };
}
";
        let expected = "\
space World(x, y, z);
record Box<space S> { p: Point3<S>, n: i64 }
function pick<space S>(a: i64, b: i64, p: Point3<S>): Box<S> {
  const ok: bool = a < b and b > 0;
  const x: i64 = ok ? Box<S> { p: p, n: -1 }.n : (a < b ? 2 : 3);
  expect a < b;
  ensure ok else \"bad\";
  return Box<S> { p: p, n: x };
}
";
        assert_fmt_invariants(src, expected);
    }

    #[test]
    fn formats_match_or_patterns_and_multiline_continuations() {
        let src = "\
enum E { A, B, C(i64) }
function f(e: E): i64 {
    const v: i64 =
  match(e){
      E.A|E.B => 1,
    E.C(n)=>if(n>0){n}else{-n},
    };
  return v;
}
";
        let expected = "\
enum E { A, B, C(i64) }
function f(e: E): i64 {
  const v: i64 =
    match (e) {
      E.A | E.B => 1,
      E.C(n) => if (n > 0) { n } else { -n },
    };
  return v;
}
";
        assert_fmt_invariants(src, expected);
    }

    #[test]
    fn preserves_string_escapes_and_comment_like_strings() {
        let src = "const s: string = \"a // b \\\"c\\\" \\n\"; // real comment\nprint_line(s);\n";
        assert_fmt_invariants(src, src);
    }

    #[test]
    fn preserves_continuation_indent_after_inline_record_literal() {
        let src = "\
space World(x, y, z);
function f(flag: bool): Vec3<World> {
  const ref_v: Vec3<World> = flag
    ? Vec3<World> { x: 0.0, y: 1.0, z: 0.0 }
    : Vec3<World> { x: 1.0, y: 0.0, z: 0.0 };
  const sum: Vec3<World> =
    Vec3<World> { x: 1.0, y: 0.0, z: 0.0 }
    + ref_v;
  return sum;
}
";
        assert_fmt_invariants(src, src);
    }

    #[test]
    fn handles_midline_closer_followed_by_opener() {
        let src = "\
function add(
  a: i64,
  b: i64): i64 {
  return a + b;
}

function f(a: bool, b: bool): void {
  if (a
    and b) {
    print_line(1);
  }
}
";
        assert_fmt_invariants(src, src);
    }

    #[test]
    fn refuses_invalid_syntax_without_formatting() {
        assert!(format_source(b"const x: = 1;").is_err());
    }
}
