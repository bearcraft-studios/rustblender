// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Python source to tokens, with indentation as tokens of its own.

use std::rc::Rc;

#[derive(Clone, PartialEq, Debug)]
pub enum Token {
    Name(Rc<str>),
    Int(i64),
    Float(f64),
    Str(Rc<str>),
    Bytes(Rc<[u8]>),
    /// Operators, brackets and other signs.
    Op(&'static str),
    Newline,
    Indent,
    Dedent,
    End,
}

/// What is wrong and in which line.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SyntaxError {
    pub line: u32,
    pub message: String,
}

impl std::fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for SyntaxError {}

/// Longest first, so that the first match is the right one.
const OPS: &[&str] = &[
    "**=", "//=", ">>=", "<<=", "...", "!=", "==", "<=", ">=", "->", ":=", "+=", "-=", "*=", "/=", "%=", "&=", "|=",
    "^=", "@=", "**", "//", "<<", ">>", "+", "-", "*", "/", "%", "@", "&", "|", "^", "~", "<", ">", "(", ")", "[", "]",
    "{", "}", ",", ":", ".", ";", "=",
];

struct Lexer<'a> {
    source: &'a str,
    at: usize,
    line: u32,
    /// Open brackets: line ends inside them don't count.
    depth: u32,
    indents: Vec<u32>,
    tokens: Vec<(Token, u32)>,
}

/// Cuts source into tokens, each with its line.
pub fn tokenize(source: &str) -> Result<Vec<(Token, u32)>, SyntaxError> {
    let source = source.strip_prefix('\u{FEFF}').unwrap_or(source);
    let mut l = Lexer { source, at: 0, line: 1, depth: 0, indents: vec![0], tokens: Vec::new() };
    while l.line_start()? {
        while l.token()? {}
    }
    if !matches!(l.tokens.last(), None | Some((Token::Newline | Token::Dedent, _))) {
        l.push(Token::Newline);
    }
    while l.indents.len() > 1 {
        l.indents.pop();
        l.push(Token::Dedent);
    }
    l.push(Token::End);
    Ok(l.tokens)
}

impl Lexer<'_> {
    fn rest(&self) -> &str {
        self.source.get(self.at..).unwrap_or_default()
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn push(&mut self, token: Token) {
        self.tokens.push((token, self.line));
    }

    fn error<T>(&self, message: &str) -> Result<T, SyntaxError> {
        Err(SyntaxError { line: self.line, message: message.to_owned() })
    }

    fn skip_comment(&mut self) {
        if self.peek() == Some('#') {
            self.at += self.rest().find('\n').unwrap_or(self.rest().len());
        }
    }

    /// Takes a line's indentation; empty lines are skipped. False at the end.
    fn line_start(&mut self) -> Result<bool, SyntaxError> {
        loop {
            let mut width = 0;
            while let Some(c) = self.peek() {
                match c {
                    ' ' => width += 1,
                    '\t' => width = (width / 8 + 1) * 8,
                    '\x0C' => width = 0,
                    _ => break,
                }
                self.at += 1;
            }
            self.skip_comment();
            match self.peek() {
                None => return Ok(false),
                Some('\n') => {
                    self.at += 1;
                    self.line += 1;
                }
                Some('\r') => self.at += 1,
                Some(_) => {
                    let now = self.indents.last().copied().unwrap_or(0);
                    if width > now {
                        self.indents.push(width);
                        self.push(Token::Indent);
                    }
                    while self.indents.last().is_some_and(|i| *i > width) {
                        self.indents.pop();
                        self.push(Token::Dedent);
                    }
                    if self.indents.last() != Some(&width) {
                        return self.error("unindent does not match any outer indentation level");
                    }
                    return Ok(true);
                }
            }
        }
    }

    /// The next token of a logical line; false after its end.
    fn token(&mut self) -> Result<bool, SyntaxError> {
        let Some(c) = self.peek() else { return Ok(false) };
        match c {
            ' ' | '\t' | '\r' | '\x0C' => self.at += 1,
            '#' => self.skip_comment(),
            '\n' => {
                self.at += 1;
                if self.depth == 0 {
                    self.push(Token::Newline);
                    self.line += 1;
                    return Ok(false);
                }
                self.line += 1;
            }
            '\\' => {
                let rest = self.rest();
                let skip = if rest.starts_with("\\\r\n") { 3 } else { 2 };
                if !rest.starts_with("\\\n") && skip == 2 {
                    return self.error("unexpected character after line continuation character");
                }
                self.at += skip;
                self.line += 1;
            }
            '"' | '\'' => self.string("")?,
            '0'..='9' => self.number()?,
            '.' if self.rest().get(1..2).is_some_and(|c| c.starts_with(|c: char| c.is_ascii_digit())) => {
                self.number()?
            }
            c if c == '_' || c.is_alphabetic() => {
                let rest = self.rest();
                let end = rest.find(|c: char| c != '_' && !c.is_alphanumeric()).unwrap_or(rest.len());
                let name = rest.get(..end).unwrap_or_default().to_owned();
                let quote = rest.get(end..).is_some_and(|r| r.starts_with(['"', '\'']));
                if quote && name.len() <= 2 && name.chars().all(|c| "rRbBuUfF".contains(c)) {
                    self.at += end;
                    self.string(&name.to_lowercase())?;
                } else {
                    self.at += end;
                    self.push(Token::Name(name.into()));
                }
            }
            _ => {
                let Some(op) = OPS.iter().find(|op| self.rest().starts_with(**op)) else {
                    return self.error(&format!("invalid character {c:?}"));
                };
                self.at += op.len();
                match *op {
                    "(" | "[" | "{" => self.depth += 1,
                    ")" | "]" | "}" => self.depth = self.depth.saturating_sub(1),
                    _ => {}
                }
                self.push(Token::Op(op));
            }
        }
        Ok(true)
    }

    fn number(&mut self) -> Result<(), SyntaxError> {
        let rest = self.rest();
        let lower = rest.get(..2).unwrap_or_default().to_lowercase();
        let radix = match lower.as_str() {
            "0x" => 16,
            "0o" => 8,
            "0b" => 2,
            _ => 10,
        };
        if radix != 10 {
            let digits = rest.get(2..).unwrap_or_default();
            let end = digits.find(|c: char| c != '_' && !c.is_digit(radix)).unwrap_or(digits.len());
            let text = digits.get(..end).unwrap_or_default().replace('_', "");
            let Ok(v) = i64::from_str_radix(&text, radix) else {
                return self.error("a number this large is not supported");
            };
            self.at += 2 + end;
            self.push(Token::Int(v));
            return Ok(());
        }
        let b = rest.as_bytes();
        let digits = |mut i: usize| {
            while b.get(i).is_some_and(|c| c.is_ascii_digit() || *c == b'_') {
                i += 1;
            }
            i
        };
        let mut end = digits(0);
        let mut float = false;
        if b.get(end) == Some(&b'.') {
            float = true;
            end = digits(end + 1);
        }
        if matches!(b.get(end), Some(b'e' | b'E')) {
            let sign = usize::from(matches!(b.get(end + 1), Some(b'+' | b'-')));
            if b.get(end + 1 + sign).is_some_and(u8::is_ascii_digit) {
                float = true;
                end = digits(end + 1 + sign);
            }
        }
        let text = rest.get(..end).unwrap_or_default().replace('_', "");
        let token = if float { text.parse().ok().map(Token::Float) } else { text.parse().ok().map(Token::Int) };
        let Some(token) = token else { return self.error("a number this large is not supported") };
        self.at += end;
        self.push(token);
        Ok(())
    }

    fn string(&mut self, prefix: &str) -> Result<(), SyntaxError> {
        if prefix.contains('f') {
            return self.error("f-strings are not supported");
        }
        let (raw, bytes) = (prefix.contains('r'), prefix.contains('b'));
        let start = self.line;
        let quote = self.peek().unwrap_or('"');
        let triple: String = std::iter::repeat_n(quote, 3).collect();
        let long = self.rest().starts_with(&triple);
        self.at += if long { 3 } else { 1 };
        let mut out = String::new();
        loop {
            if long && self.rest().starts_with(&triple) {
                self.at += 3;
                break;
            }
            let Some(c) = self.peek() else { return self.error("unterminated string literal") };
            self.at += c.len_utf8();
            match c {
                c if c == quote && !long => break,
                '\n' if !long => return self.error("unterminated string literal"),
                '\n' => {
                    self.line += 1;
                    out.push('\n');
                }
                // Line ends are always one character.
                '\r' if self.peek() == Some('\n') => {}
                '\\' => self.escape(raw, bytes, &mut out)?,
                c => out.push(c),
            }
        }
        let token =
            if bytes { Token::Bytes(out.chars().map(|c| c as u32 as u8).collect()) } else { Token::Str(out.into()) };
        self.tokens.push((token, start));
        Ok(())
    }

    fn escape(&mut self, raw: bool, bytes: bool, out: &mut String) -> Result<(), SyntaxError> {
        let Some(c) = self.peek() else { return self.error("unterminated string literal") };
        self.at += c.len_utf8();
        if c == '\n' {
            self.line += 1;
        }
        if raw {
            out.push('\\');
            out.push(c);
            return Ok(());
        }
        let mut code = |digits: usize| {
            let text = self.rest().get(..digits).unwrap_or_default().to_owned();
            self.at += text.len();
            u32::from_str_radix(&text, 16).ok().filter(|_| text.len() == digits).and_then(char::from_u32)
        };
        let found = match c {
            '\n' => return Ok(()),
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            'a' => '\x07',
            'b' => '\x08',
            'f' => '\x0C',
            'v' => '\x0B',
            '\\' | '\'' | '"' => c,
            '0'..='7' => {
                let mut v = c.to_digit(8).unwrap_or(0);
                while let Some(d) = self.peek().and_then(|c| c.to_digit(8)).filter(|_| v < 64) {
                    v = v * 8 + d;
                    self.at += 1;
                }
                char::from_u32(v).unwrap_or('\0')
            }
            'x' | 'u' | 'U' if c == 'x' || !bytes => {
                let digits = match c {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                match code(digits) {
                    Some(c) => c,
                    None => return self.error("invalid escape in a string"),
                }
            }
            _ => {
                out.push('\\');
                c
            }
        };
        out.push(found);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<Token> {
        tokenize(source).unwrap().into_iter().map(|t| t.0).collect()
    }

    #[test]
    fn indentation_and_brackets() {
        let t = kinds("if a:\n    b = (1,\n  2)\n\n# no\nc\n");
        let n = |s: &str| Token::Name(s.into());
        let expected = [
            n("if"),
            n("a"),
            Token::Op(":"),
            Token::Newline,
            Token::Indent,
            n("b"),
            Token::Op("="),
            Token::Op("("),
            Token::Int(1),
            Token::Op(","),
            Token::Int(2),
            Token::Op(")"),
            Token::Newline,
            Token::Dedent,
            n("c"),
            Token::Newline,
            Token::End,
        ];
        assert_eq!(t, expected);
    }

    #[test]
    fn strings_and_numbers() {
        assert_eq!(kinds(r#"'a\n\x41\u00e9\'' "#)[0], Token::Str("a\nA\u{e9}'".into()));
        assert_eq!(kinds("r'\\d'")[0], Token::Str("\\d".into()));
        assert_eq!(kinds("\"\"\"two\nlines\"\"\"")[0], Token::Str("two\nlines".into()));
        assert_eq!(
            kinds("0x10 1_000 1.5 2e-3 .5")[..5],
            [Token::Int(16), Token::Int(1000), Token::Float(1.5), Token::Float(2e-3), Token::Float(0.5)]
        );
    }

    #[test]
    fn mistakes_have_a_line() {
        assert_eq!(tokenize("a\n'b\n").unwrap_err().line, 2);
        assert!(tokenize("if a:\n    b\n  c\n").is_err());
    }
}
