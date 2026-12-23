// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/utils.hh (v5.3.1).

//! Error reports, a small index range, and where in the source (file, line, column) a position is.
//!
//! The original defines the functions declared in `utils.hh` in `intermediate.cc`; they stand here.

use std::cell::RefCell;

use crate::token::Token;

/// `ErrorHandler::Error`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Error {
    /// Contain only the message passed to the report function.
    pub message: String,
    /// Contains filename, token location, source line and cursor.
    pub full_report: String,
}

/// Keeps the first error reported to it. Reports go through `&self`, so a step can hold tokens and scopes meanwhile.
#[derive(Clone, Debug, Default)]
pub struct ErrorHandler {
    pub default_filename: String,
    pub err: RefCell<Option<Error>>,
}

impl ErrorHandler {
    pub fn new(default_filename: &str) -> Self {
        ErrorHandler { default_filename: default_filename.to_string(), err: RefCell::new(None) }
    }

    /// `err.has_value()`.
    pub fn has_error(&self) -> bool {
        self.err.borrow().is_some()
    }

    /// A copy of the error, if one was reported.
    pub fn error(&self) -> Option<Error> {
        self.err.borrow().clone()
    }

    pub fn reset(&self) {
        self.err.replace(None);
    }

    /// `report(Token, message)`.
    pub fn report(&self, tok: Token<'_>, message: &str) {
        // Only log the first error.
        if self.has_error() {
            return;
        }

        let token_filename = tok.filename();
        let char_number = tok.char_number();
        let mut full_report = if token_filename.is_empty() { self.default_filename.clone() } else { token_filename };
        full_report += &format!(":{}:{}: {message}", tok.line_number(), char_number + 1);
        if tok.is_valid() {
            full_report += "\n";
            full_report += &tok.line_str();
            full_report += "\n";
            if !tok.str().is_empty() {
                full_report += &" ".repeat(char_number);
                full_report += "^";
                full_report += &"~".repeat(tok.str().len() - 1);
            }
        }
        self.err.replace(Some(Error { message: message.to_string(), full_report }));
    }

    /// `report(row, column, line, message)`.
    pub fn report_at(&self, row: i32, column: i32, line: &str, message: &str) {
        // Only log the first error.
        if self.has_error() {
            return;
        }

        let full_report = format!("{}:{row}:{}: {message}\n{line}", self.default_filename, column.wrapping_add(1));
        self.err.replace(Some(Error { message: message.to_string(), full_report }));
    }

    /// `report(reports)`: a series of errors and notes counted as a single error.
    pub fn report_all(&self, reports: &[(Token<'_>, String)]) {
        // Only log the first error.
        if self.has_error() {
            return;
        }
        let Some((_, message)) = reports.first() else {
            debug_assert!(false, "a report without a message");
            return;
        };

        let mut full_report = String::new();
        for (tok, msg) in reports {
            self.report(*tok, msg);
            if let Some(err) = self.err.take() {
                full_report += "\n";
                full_report += &err.full_report;
            }
        }
        self.err.replace(Some(Error { message: message.clone(), full_report }));
    }
}

/// Poor man's IndexRange.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct IndexRange {
    pub start: i64,
    pub size: i64,
}

impl IndexRange {
    pub fn new(start: i64, size: i64) -> Self {
        IndexRange { start, size }
    }

    pub fn overlaps(&self, other: IndexRange) -> bool {
        if self.start == other.start && self.size == other.size {
            return true;
        }
        ((self.start < other.start) && (other.start < (self.start + self.size)))
            || ((other.start < self.start) && (self.start < (other.start + other.size)))
    }

    pub fn last(&self) -> i64 {
        self.start + self.size - 1
    }
}

// NOT PORTED: MutableSpan, nothing in the original uses it (a `&mut [T]` does the same).

/// `str.substr(0, pos)`.
fn substr_to(str_: &str, pos: usize) -> &str {
    str_.get(..str_.floor_char_boundary(pos)).unwrap_or("")
}

/// `std::stoll`: the number a text starts with. 0 where there is none (the original stops with an exception).
fn stoll(str_: &str) -> i64 {
    let text = str_.trim_start_matches([' ', '\t', '\n', '\r', '\x0b', '\x0c']);
    let sign = usize::from(text.starts_with(['+', '-']));
    let digits = text.bytes().skip(sign).take_while(u8::is_ascii_digit).count();
    text.get(..sign + digits).and_then(|number| number.parse().ok()).unwrap_or(0)
}

/// Return the line number this token is found at. Take into account the `#line` directives.
pub fn line_number(str_: &str, pos: usize) -> usize {
    let directive = "#line ";
    // String to count the number of line.
    let mut sub_str = substr_to(str_, pos);
    let mut line_count: usize = 1;
    if let Some((_, after_directive)) = sub_str.rsplit_once(directive) {
        sub_str = after_directive;
        line_count = stoll(sub_str).wrapping_sub(1) as usize;
    }
    line_count.wrapping_add(sub_str.bytes().filter(|c| *c == b'\n').count())
}

/// Return the offset to the start of the line.
pub fn char_number(str_: &str, pos: usize) -> usize {
    let sub_str = substr_to(str_, pos);
    match sub_str.rfind('\n') {
        None => sub_str.len(),
        Some(line_break) => sub_str.len() - line_break - 1,
    }
}

/// Return the filename at this position. Take into account the `#line` directives.
pub fn filename(str_: &str, pos: usize) -> String {
    let directive = "#line ";
    let mut sub_str = substr_to(str_, pos);

    // If no directive is found, return an empty string.
    while let Some((before_directive, after_directive)) = sub_str.rsplit_once(directive) {
        // Extract just the line containing the directive.
        let directive_line = after_directive.split('\n').next().unwrap_or("");
        // Look for the quotes containing the filepath.
        if let Some((_, quoted)) = directive_line.split_once('"')
            && let Some((path, _)) = quoted.split_once('"')
        {
            return path.to_string();
        }
        // If this directive didn't have a filename, shrink the search space to look further up.
        sub_str = before_directive;
    }
    String::new()
}

/// `str.rfind(c, pos)`: the last `c` at or before `pos`.
pub(crate) fn rfind_from(str_: &str, c: u8, pos: usize) -> Option<usize> {
    let end = pos.saturating_add(1).min(str_.len());
    str_.as_bytes().get(..end)?.iter().rposition(|b| *b == c)
}

/// `str.find(c, pos)`: the first `c` at or after `pos`.
pub(crate) fn find_from(str_: &str, c: u8, pos: usize) -> Option<usize> {
    str_.as_bytes().get(pos..)?.iter().position(|b| *b == c).map(|i| i + pos)
}

/// Returns a string of the line containing the character at the given position.
/// As in the original, a position on a line break gives everything after it.
pub fn line_str(str_: &str, pos: usize) -> String {
    let start = rfind_from(str_, b'\n', pos).map_or(0, |i| i + 1);
    let end = find_from(str_, b'\n', pos).filter(|end| *end >= start).unwrap_or(str_.len());
    str_.get(start..end).unwrap_or("").to_string()
}

/// Return size padded to the given alignment.
pub fn pad(size: i32, align: i32) -> i32 {
    ((size + align - 1) / align) * align
}

/// The number at the start of `text` as `strtoull(text, nullptr, 0)` reads it: hexadecimal after `0x`, octal after `0`,
/// and what follows the digits is ignored. `None` if it doesn't fit.
pub fn integer_prefix(text: &str) -> Option<u64> {
    let (digits, radix) = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(hex) if hex.starts_with(|c: char| c.is_ascii_hexdigit()) => (hex, 16),
        _ if text.starts_with('0') => (text, 8),
        _ => (text, 10),
    };
    let count = digits.bytes().take_while(|c| char::from(*c).is_digit(radix)).count();
    u64::from_str_radix(digits.get(..count)?, radix).ok()
}

/// A file's text as the original reads it: its streams are opened in text mode, which on Windows turns each
/// carriage return and line feed pair into a line feed.
pub fn text_mode(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).replace("\r\n", "\n")
}

/// Whether a token's text (with the white space after it) ends a line, and not only with a `\` before the break.
pub fn has_unescaped_new_line(tok_str: &str) -> bool {
    let bytes = tok_str.as_bytes();
    bytes.iter().enumerate().any(|(i, c)| *c == b'\n' && (i == 0 || bytes.get(i - 1) != Some(&b'\\')))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token_stream::tests::parser_from;

    #[test]
    fn positions() {
        let text = "a\nb c\n";
        assert_eq!(line_number(text, 0), 1);
        assert_eq!(line_number(text, 4), 2);
        assert_eq!(char_number(text, 0), 0);
        assert_eq!(char_number(text, 4), 2);
        assert_eq!(filename(text, 4), "");
        assert_eq!(line_str(text, 4), "b c");
        // On a line break: everything after it.
        assert_eq!(line_str(text, 1), "b c\n");
    }

    #[test]
    fn positions_after_line_directive() {
        let text = "x\n#line 40 \"a/b.hh\"\ny\n#line 7\nz w\n";
        let y = text.find('y').unwrap();
        let w = text.find('w').unwrap();
        assert_eq!(line_number(text, y), 40);
        assert_eq!(filename(text, y), "a/b.hh");
        assert_eq!(line_number(text, w), 7);
        // The nearest directive has no file name: the one above it gives it.
        assert_eq!(filename(text, w), "a/b.hh");
        assert_eq!(char_number(text, w), 2);
        assert_eq!(filename(text, 0), "");
    }

    #[test]
    fn index_range() {
        let a = IndexRange::new(2, 3);
        assert_eq!(a.last(), 4);
        assert!(a.overlaps(a));
        assert!(a.overlaps(IndexRange::new(4, 5)));
        assert!(!a.overlaps(IndexRange::new(5, 5)));
        // Two insertions at the same place count as overlapping, one at the start of a range doesn't.
        assert!(IndexRange::new(2, 0).overlaps(IndexRange::new(2, 0)));
        assert!(!a.overlaps(IndexRange::new(2, 0)));
        assert_eq!(pad(5, 4), 8);
        assert_eq!(pad(8, 4), 8);
    }

    #[test]
    fn report_keeps_the_first_error() {
        let parser = parser_from("int a;\nfoo bar;\n");
        let handler = ErrorHandler::new("file.bsl");
        handler.report(parser.get(4), "Wrong");
        handler.report(parser.get(0), "Later");
        let err = handler.error().unwrap();
        assert_eq!(err.message, "Wrong");
        assert_eq!(err.full_report, "file.bsl:2:5: Wrong\nfoo bar;\n    ^~~");

        handler.reset();
        handler.report(Token::invalid(&parser), "No place");
        assert_eq!(handler.error().unwrap().full_report, "file.bsl:0:1: No place");

        handler.reset();
        handler.report_at(3, 4, "some line", "Text");
        assert_eq!(handler.error().unwrap().full_report, "file.bsl:3:5: Text\nsome line");

        handler.reset();
        handler.report_all(&[(parser.get(0), "One".to_string()), (parser.get(2), "Two".to_string())]);
        let err = handler.error().unwrap();
        assert_eq!(err.message, "One");
        assert_eq!(err.full_report, "\nfile.bsl:1:1: One\nint a;\n^~~\nfile.bsl:1:6: Two\nint a;\n     ^");
    }
}
