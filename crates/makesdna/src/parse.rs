// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2002-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/intern/dna_parse.cc (v5.3.1): the parser `makesdna` runs
// over the DNA headers. It understands the small subset of C/C++ the headers use for structs and
// their members; code inside `#ifdef __cplusplus` is skipped.

//! Parsing DNA headers (`DNA_*_types.h`) into structs, members and enums.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ParseError {}

/// One member declaration (`ParsedMember`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedMember {
    /// Single-identifier type name, e.g. `int`, `float`, `Material`.
    pub type_name: String,
    /// Canonical full member name, e.g. `*var`, `arr[4]`, `(*func)()`.
    pub member_name: String,
    /// The C++ member name, before renames.
    pub alias_member_name: String,
    /// The C++ type name before renames (kept by this port for the Rust structs).
    pub alias_type_name: String,
    /// The type after enum substitution but before integer types were mapped to SDNA names
    /// (`uint32_t` stays `uint32_t` here, `int` in `type_name`; `unsigned int` becomes it). Kept by
    /// this port so the Rust structs use the code's signedness.
    pub code_type_name: String,
    /// Declared with the keyword `unsigned`, which the SDNA drops.
    pub unsigned: bool,
    /// The C++ vector or matrix type the member had (`float4x4`...), when it was one.
    pub cpp_vector_type: Option<String>,
    /// For `ListBaseT<T>` members: `T`.
    pub list_element: Option<String>,
    /// Required alignment in bytes (0: the type's own).
    pub alignment: usize,
}

/// One struct (`ParsedStruct`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedStruct {
    pub type_name: String,
    /// The C++ type name, before renames.
    pub alias_type_name: String,
    pub members: Vec<ParsedMember>,
    /// The header it was found in (kept by this port for the generated docs).
    pub header: String,
}

/// One enum with its underlying type (`ParsedEnum`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedEnum {
    pub type_name: String,
    /// Underlying integer type, e.g. `int8_t`; empty when none was given.
    pub underlying_type: String,
}

const TOKEN_IDENTIFIER: u32 = 256;
const TOKEN_NUMBER: u32 = 257;
const TOKEN_END: u32 = 258;

#[derive(Debug, Clone, Copy)]
struct Token<'a> {
    kind: u32,
    text: &'a str,
}

/// `TokenStream`.
struct TokenStream<'a> {
    tokens: Vec<Token<'a>>,
    pos: usize,
}

const END_TOKEN: Token<'static> = Token { kind: TOKEN_END, text: "" };

impl<'a> TokenStream<'a> {
    fn new(tokens: Vec<Token<'a>>) -> Self {
        TokenStream { tokens, pos: 0 }
    }

    fn at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn kind_at(&self, offset: usize) -> u32 {
        self.tokens.get(self.pos + offset).map_or(TOKEN_END, |t| t.kind)
    }

    fn kind(&self) -> u32 {
        self.kind_at(0)
    }

    fn peek(&self, offset: usize) -> Token<'a> {
        self.tokens.get(self.pos + offset).copied().unwrap_or(END_TOKEN)
    }

    fn consume(&mut self) -> Token<'a> {
        let t = self.peek(0);
        self.pos += 1;
        t
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn consume_kind(&mut self, k: u32) -> bool {
        if self.kind() == k {
            self.pos += 1;
            return true;
        }
        false
    }

    fn consume_keyword(&mut self, kw: &str) -> bool {
        if self.kind() == TOKEN_IDENTIFIER && self.peek(0).text == kw {
            self.pos += 1;
            return true;
        }
        false
    }

    /// Consumes the tokens spelling `expr` (spaces in `expr` separate tokens and are skipped).
    fn consume_expression(&mut self, mut expr: &str) -> bool {
        let mut n = 0;
        while !expr.is_empty() {
            if self.kind_at(n) == TOKEN_END {
                return false;
            }
            if let Some(rest) = expr.strip_prefix(' ') {
                expr = rest;
                continue;
            }
            let text = self.peek(n).text;
            match expr.strip_prefix(text) {
                Some(rest) => expr = rest,
                None => return false,
            }
            n += 1;
        }
        self.pos += n;
        true
    }
}

fn ch(c: char) -> u32 {
    u32::from(c)
}

fn is_identifier_start(c: u8) -> bool {
    c.is_ascii_alphabetic() || c == b'_'
}

fn is_identifier_continuation(c: u8) -> bool {
    is_identifier_start(c) || c.is_ascii_digit()
}

/// `tokenize_dna_header`.
fn tokenize(source: &str) -> Vec<Token<'_>> {
    let b = source.as_bytes();
    let end = b.len();
    let at = |i: usize| b.get(i).copied().unwrap_or(0);
    let text = |s: usize, e: usize| source.get(s..e).unwrap_or("");
    let mut tokens = Vec::new();
    let mut cur = 0usize;
    while cur < end {
        let c = at(cur);
        if matches!(c, b' ' | b'\t' | b'\n' | b'\r') {
            cur += 1;
            continue;
        }
        // C++ style comment.
        if c == b'/' && cur + 1 < end && at(cur + 1) == b'/' {
            cur += 2;
            while cur < end && at(cur) != b'\n' {
                cur += 1;
            }
            continue;
        }
        // C style comment.
        if c == b'/' && cur + 1 < end && at(cur + 1) == b'*' {
            cur += 2;
            while cur + 1 < end && !(at(cur) == b'*' && at(cur + 1) == b'/') {
                cur += 1;
            }
            if cur + 1 < end {
                cur += 2;
            }
            continue;
        }
        // String literal.
        if c == b'"' {
            cur += 1;
            while cur < end && at(cur) != b'"' {
                if at(cur) == b'\\' && cur + 1 < end {
                    cur += 1;
                }
                cur += 1;
            }
            if cur < end {
                cur += 1;
            }
            continue;
        }
        // Identifier; `::` scope separators are part of it.
        if is_identifier_start(c) {
            let begin = cur;
            while cur < end && is_identifier_continuation(at(cur)) {
                cur += 1;
            }
            while cur + 1 < end && at(cur) == b':' && at(cur + 1) == b':' {
                cur += 2;
                while cur < end && is_identifier_continuation(at(cur)) {
                    cur += 1;
                }
            }
            tokens.push(Token { kind: TOKEN_IDENTIFIER, text: text(begin, cur) });
            continue;
        }
        if c.is_ascii_digit() {
            let begin = cur;
            while cur < end && at(cur).is_ascii_digit() {
                cur += 1;
            }
            tokens.push(Token { kind: TOKEN_NUMBER, text: text(begin, cur) });
            continue;
        }
        // Anything else is a one-character token (a whole UTF-8 sequence for non-ASCII).
        let len = source.get(cur..).and_then(|s| s.chars().next()).map_or(1, char::len_utf8);
        tokens.push(Token { kind: u32::from(c), text: text(cur, cur + len) });
        cur += len;
    }
    tokens
}

/// `strip_ignored_tokens`.
fn strip_ignored_tokens(mut stream: TokenStream<'_>) -> TokenStream<'_> {
    let mut out = Vec::with_capacity(stream.tokens.len());
    while !stream.at_end() {
        if stream.consume_expression("#ifdef __cplusplus") || stream.consume_expression("#if defined(__cplusplus)") {
            while !stream.at_end() && !stream.consume_expression("#endif") {
                stream.advance();
            }
            continue;
        }
        if stream.consume_keyword("DNA_DEPRECATED") {
            continue;
        }
        if stream.consume_keyword("DNA_DEFINE_CXX_METHODS") {
            while !stream.at_end() && stream.kind() != ch(')') {
                stream.advance();
            }
            if !stream.at_end() {
                stream.advance();
            }
            continue;
        }
        out.push(stream.consume());
    }
    TokenStream::new(out)
}

/// `is_valid_type_name`.
fn check_type_name(type_name: &str, path: &str) -> Result<(), ParseError> {
    if type_name.is_empty() {
        return Err(ParseError(format!("File '{path}' contains struct we can't parse \"{type_name}\"")));
    }
    if matches!(type_name, "long" | "ulong") {
        return Err(ParseError(format!(
            "File '{path}' contains use of \"{type_name}\" in DNA struct which is not allowed"
        )));
    }
    Ok(())
}

/// `is_valid_member_name`.
fn check_member_name(name: &str, path: &str) -> Result<(), ParseError> {
    let strip = crate::member_id(name);
    if strip.starts_with('_') && !strip.starts_with("_pad") {
        return Err(ParseError(format!(
            "File '{path}': only '_pad' variables can start with an underscore, found '{name}'"
        )));
    }
    if let Some(rest) = strip.strip_prefix("pad") {
        if rest.as_bytes().first().is_some_and(u8::is_ascii_lowercase) {
            return Ok(());
        }
        if rest.bytes().all(|c| c.is_ascii_digit() || c == b'_') {
            return Err(ParseError(format!(
                "File '{path}': padding variables must be formatted '_pad[number]', found '{name}'"
            )));
        }
    }
    Ok(())
}

/// `skip_balanced`: consumes a balanced `open ... close` group starting at `open`.
fn skip_balanced(stream: &mut TokenStream<'_>, open: u32, close: u32) {
    stream.advance();
    let mut depth = 1;
    while !stream.at_end() && depth > 0 {
        let k = stream.consume().kind;
        if k == open {
            depth += 1;
        } else if k == close {
            depth -= 1;
        }
    }
}

/// `skip_initializer`: from after `=` up to the `,` or `;` that ends the declaration.
fn skip_initializer(stream: &mut TokenStream<'_>) {
    let mut depth = 0i32;
    while !stream.at_end() {
        let k = stream.kind();
        if depth == 0 && (k == ch(',') || k == ch(';')) {
            return;
        }
        if k == ch('{') || k == ch('(') {
            depth += 1;
        } else if k == ch('}') || k == ch(')') {
            depth -= 1;
        }
        stream.advance();
    }
}

/// `append_array_suffix`.
fn append_array_suffix(stream: &mut TokenStream<'_>, out: &mut String) {
    while !stream.at_end() && stream.kind() == ch('[') {
        out.push('[');
        stream.advance();
        let mut depth = 1;
        while !stream.at_end() && depth > 0 {
            let t = stream.consume();
            out.push_str(t.text);
            if t.kind == ch('[') {
                depth += 1;
            } else if t.kind == ch(']') {
                depth -= 1;
            }
        }
    }
}

/// `append_template_suffix`.
fn append_template_suffix(stream: &mut TokenStream<'_>, out: &mut String) {
    if !stream.consume_kind(ch('<')) {
        return;
    }
    out.push('<');
    let mut depth = 1;
    while !stream.at_end() && depth > 0 {
        let t = stream.consume();
        out.push_str(t.text);
        if t.kind == ch('<') {
            depth += 1;
        } else if t.kind == ch('>') {
            depth -= 1;
        }
    }
}

/// `parse_paren_declaration`: `(*name)(args)` or `(*name)[N][M]`, both stored as `(*name)()`.
fn parse_paren_declaration(stream: &mut TokenStream<'_>, out: &mut String) -> bool {
    stream.advance();
    out.push('(');
    while stream.consume_kind(ch('*')) {
        out.push('*');
    }
    if stream.at_end() || stream.kind() != TOKEN_IDENTIFIER {
        return false;
    }
    out.push_str(stream.consume().text);
    if !stream.consume_kind(ch(')')) {
        return false;
    }
    out.push(')');
    if !stream.at_end() && stream.kind() == ch('(') {
        skip_balanced(stream, ch('('), ch(')'));
    } else {
        while !stream.at_end() && stream.kind() == ch('[') {
            skip_balanced(stream, ch('['), ch(']'));
        }
    }
    out.push_str("()");
    true
}

/// `parse_member_declaration`.
fn parse_member_declaration(stream: &mut TokenStream<'_>, out: &mut String) -> bool {
    out.clear();
    while stream.consume_kind(ch('*')) {
        out.push('*');
    }
    if !stream.at_end() && stream.kind() == ch('(') {
        return parse_paren_declaration(stream, out);
    }
    if stream.at_end() || stream.kind() != TOKEN_IDENTIFIER {
        return false;
    }
    out.push_str(stream.consume().text);
    append_array_suffix(stream, out);
    true
}

/// `parse_struct_body`.
fn parse_struct_body(stream: &mut TokenStream<'_>, path: &str, st: &mut ParsedStruct) -> Result<(), ParseError> {
    let unparseable = || ParseError(format!("File '{path}' contains a member declaration that can't be parsed"));
    while !stream.at_end() && stream.kind() != ch('}') {
        let mut unsigned = false;
        loop {
            if stream.consume_keyword("unsigned") {
                unsigned = true;
            } else if !stream.consume_keyword("struct") && !stream.consume_keyword("const") {
                break;
            }
        }
        if stream.at_end() || stream.kind() != TOKEN_IDENTIFIER {
            return Err(unparseable());
        }
        let mut type_name = stream.consume().text.to_owned();
        append_template_suffix(stream, &mut type_name);
        check_type_name(&type_name, path)?;
        loop {
            let mut member_name = String::new();
            if !parse_member_declaration(stream, &mut member_name) {
                return Err(unparseable());
            }
            check_member_name(&member_name, path)?;
            st.members.push(ParsedMember { type_name: type_name.clone(), member_name, unsigned, ..Default::default() });
            if stream.consume_kind(ch('=')) {
                skip_initializer(stream);
            }
            if stream.consume_kind(ch(';')) {
                break;
            }
            if !stream.consume_kind(ch(',')) {
                return Err(unparseable());
            }
        }
    }
    if !stream.consume_kind(ch('}')) {
        return Err(ParseError(format!("File '{path}' contains a struct without a closing brace")));
    }
    Ok(())
}

/// `skip_struct_body`.
fn skip_struct_body(stream: &mut TokenStream<'_>) {
    let mut depth = 1;
    while !stream.at_end() && depth > 0 {
        let k = stream.consume().kind;
        if k == ch('{') {
            depth += 1;
        } else if k == ch('}') {
            depth -= 1;
        }
    }
}

/// `parse_enum_declaration`.
fn parse_enum_declaration(
    stream: &mut TokenStream<'_>,
    path: &str,
    enums: &mut Vec<ParsedEnum>,
) -> Result<(), ParseError> {
    stream.consume_keyword("class");
    stream.consume_keyword("struct");
    let mut name = String::new();
    if !stream.at_end() && stream.kind() == TOKEN_IDENTIFIER {
        name = stream.consume().text.to_owned();
    }
    let mut underlying_type = String::new();
    if stream.consume_kind(ch(':')) {
        if stream.at_end() || stream.kind() != TOKEN_IDENTIFIER {
            return Err(ParseError(format!("File '{path}' contains enum '{name}' with unparseable underlying type")));
        }
        underlying_type = stream.consume().text.to_owned();
    }
    if !stream.consume_kind(ch(';')) {
        if stream.at_end() || stream.kind() != ch('{') {
            return Ok(());
        }
        skip_balanced(stream, ch('{'), ch('}'));
    }
    if !name.is_empty() {
        enums.push(ParsedEnum { type_name: name, underlying_type });
    }
    Ok(())
}

/// `parse_dna_header`: the structs and enums of one header's text; `path` names it in errors.
pub fn parse_header(
    source: &str,
    path: &str,
    structs: &mut Vec<ParsedStruct>,
    enums: &mut Vec<ParsedEnum>,
) -> Result<(), ParseError> {
    let mut stream = strip_ignored_tokens(TokenStream::new(tokenize(source)));
    let header = path.rsplit(['/', '\\']).next().unwrap_or(path).to_owned();
    let mut skip_next_struct = false;
    while !stream.at_end() {
        // `# #` markers flag the next struct definition to be skipped.
        if stream.kind() == ch('#') && stream.kind_at(1) == ch('#') {
            stream.advance();
            stream.advance();
            skip_next_struct = true;
            continue;
        }
        if stream.consume_keyword("enum") {
            parse_enum_declaration(&mut stream, path, enums)?;
            continue;
        }
        if !stream.consume_keyword("struct") {
            stream.advance();
            continue;
        }
        if stream.kind() != TOKEN_IDENTIFIER {
            continue;
        }
        let name = stream.consume().text;
        if !stream.consume_kind(ch('{')) {
            continue;
        }
        if skip_next_struct {
            skip_next_struct = false;
            skip_struct_body(&mut stream);
            continue;
        }
        check_type_name(name, path)?;
        let mut st = ParsedStruct { type_name: name.to_owned(), header: header.clone(), ..Default::default() };
        parse_struct_body(&mut stream, path, &mut st)?;
        structs.push(st);
    }
    Ok(())
}

/// A C++ vector or matrix type and the C array it stands for (`CppVectorMatrixTypeMap`).
struct VectorMatrixType {
    cpp_type: &'static str,
    scalar: &'static str,
    dimensions: [usize; 2],
    alignment: usize,
}

/// `cpp_array_type_mappings`, with the alignments of the original's types: vectors are aligned as
/// their scalar; matrices whose size is a multiple of four components are aligned to four of
/// them (`MatBase`'s default).
const VECTOR_MATRIX_TYPES: [VectorMatrixType; 9] = [
    VectorMatrixType { cpp_type: "int2", scalar: "int", dimensions: [2, 0], alignment: 4 },
    VectorMatrixType { cpp_type: "int3", scalar: "int", dimensions: [3, 0], alignment: 4 },
    VectorMatrixType { cpp_type: "int4", scalar: "int", dimensions: [4, 0], alignment: 4 },
    VectorMatrixType { cpp_type: "float2", scalar: "float", dimensions: [2, 0], alignment: 4 },
    VectorMatrixType { cpp_type: "float3", scalar: "float", dimensions: [3, 0], alignment: 4 },
    VectorMatrixType { cpp_type: "float4", scalar: "float", dimensions: [4, 0], alignment: 4 },
    VectorMatrixType { cpp_type: "float2x2", scalar: "float", dimensions: [2, 2], alignment: 16 },
    VectorMatrixType { cpp_type: "float3x3", scalar: "float", dimensions: [3, 3], alignment: 4 },
    VectorMatrixType { cpp_type: "float4x4", scalar: "float", dimensions: [4, 4], alignment: 16 },
];

/// `substitute_cpp_types`: `ListBaseT<T>` to `ListBase`, vectors and matrices to arrays, enums
/// to their underlying type, `stdint.h` names to the SDNA names.
pub fn substitute_cpp_types(structs: &mut [ParsedStruct], enums: &[ParsedEnum]) -> Result<(), ParseError> {
    let enum_map: std::collections::HashMap<&str, &ParsedEnum> =
        enums.iter().map(|e| (e.type_name.as_str(), e)).collect();
    for st in structs.iter_mut() {
        for m in &mut st.members {
            // `substitute_listbase_t`.
            if let Some(inner) = m.type_name.strip_prefix("ListBaseT<").and_then(|t| t.strip_suffix('>')) {
                let inner = inner.strip_prefix("struct").filter(|r| !r.is_empty()).unwrap_or(inner);
                m.list_element = Some(inner.to_owned());
                m.type_name = "ListBase".to_owned();
            }
            // `substitute_vector_or_matrix`.
            if let Some(map) = VECTOR_MATRIX_TYPES.iter().find(|v| v.cpp_type == m.type_name)
                && !m.member_name.is_empty()
            {
                m.cpp_vector_type = Some(m.type_name.clone());
                m.type_name = map.scalar.to_owned();
                m.alignment = map.alignment;
                if !m.member_name.starts_with('*') && !m.member_name.starts_with('(') {
                    m.member_name.push_str(&format!("[{}]", map.dimensions[0]));
                    if map.dimensions[1] != 0 {
                        m.member_name.push_str(&format!("[{}]", map.dimensions[1]));
                    }
                }
            }
            // `substitute_enum`.
            if let Some(e) = enum_map.get(m.type_name.as_str()) {
                if e.underlying_type.is_empty() {
                    return Err(ParseError(format!(
                        "Struct '{}' member '{}' uses enum '{}' without an explicit underlying type",
                        st.type_name, m.member_name, e.type_name
                    )));
                }
                m.type_name = e.underlying_type.clone();
            }
            m.code_type_name = match m.type_name.as_str() {
                "char" if m.unsigned => "uint8_t".to_owned(),
                "short" if m.unsigned => "uint16_t".to_owned(),
                "int" if m.unsigned => "uint32_t".to_owned(),
                other => other.to_owned(),
            };
            // `substitute_sdna_integer_type`.
            let sdna = match m.type_name.as_str() {
                "uint8_t" => Some("uchar"),
                "int16_t" => Some("short"),
                "uint16_t" => Some("ushort"),
                "int32_t" | "uint32_t" => Some("int"),
                _ => None,
            };
            if let Some(s) = sdna {
                m.type_name = s.to_owned();
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_structs_members_and_enums() {
        let src = r#"
/* A comment with struct Fake { int a; } inside. */
#pragma once
#include "DNA_listBase.h"
enum eKind : uint8_t { KIND_A = 0, KIND_B = 1 };
struct Other;
#ifdef __cplusplus
struct Skipped { int x; };
#endif
typedef struct Thing {
  DNA_DEFINE_CXX_METHODS(Thing)
  struct Thing *next, *prev;
  ListBaseT<struct Other> others = {nullptr, nullptr};
  char name[64] = "";
  eKind kind = KIND_A;
  unsigned int flag DNA_DEPRECATED;
  float3 location = {0.0f, 0.0f, 0.0f};
  float4x4 matrix;
  void (*callback)(struct Thing *t, int x);
  float (*coords)[3];
  uint32_t count;
  char _pad[3];
} Thing;
#
#
struct Runtime {
  int not_in_dna;
};
"#;
        let mut structs = Vec::new();
        let mut enums = Vec::new();
        parse_header(src, "DNA_test_types.h", &mut structs, &mut enums).unwrap();
        assert_eq!(structs.len(), 1, "Skipped and Runtime are not parsed");
        assert_eq!(enums, vec![ParsedEnum { type_name: "eKind".into(), underlying_type: "uint8_t".into() }]);
        substitute_cpp_types(&mut structs, &enums).unwrap();
        let got: Vec<(&str, &str)> =
            structs[0].members.iter().map(|m| (m.type_name.as_str(), m.member_name.as_str())).collect();
        assert_eq!(
            got,
            vec![
                ("Thing", "*next"),
                ("Thing", "*prev"),
                ("ListBase", "others"),
                ("char", "name[64]"),
                ("uchar", "kind"),
                ("int", "flag"),
                ("float", "location[3]"),
                ("float", "matrix[4][4]"),
                ("void", "(*callback)()"),
                ("float", "(*coords)()"),
                ("int", "count"),
                ("char", "_pad[3]"),
            ]
        );
        let m = &structs[0].members;
        assert_eq!(m[2].list_element.as_deref(), Some("Other"));
        assert_eq!(m[4].code_type_name, "uint8_t");
        assert_eq!(m[5].code_type_name, "uint32_t");
        assert_eq!(m[7].alignment, 16);
        assert_eq!(m[10].code_type_name, "uint32_t");
    }

    /// The SDNA has no word for it, the Rust structs do.
    #[test]
    fn the_keyword_unsigned_is_kept() {
        let src = "struct Numbers {\n  unsigned short a, b[2];\n  short c;\n  unsigned char d;\n  char e;\n  int8_t f;\n  \
                   const unsigned int g;\n  int h;\n};\n";
        let (mut structs, mut enums) = (Vec::new(), Vec::new());
        parse_header(src, "DNA_test_types.h", &mut structs, &mut enums).unwrap();
        substitute_cpp_types(&mut structs, &enums).unwrap();
        let got: Vec<_> =
            structs[0].members.iter().map(|m| (m.type_name.as_str(), m.code_type_name.as_str())).collect();
        let wanted = [
            ("short", "uint16_t"),
            ("short", "uint16_t"),
            ("short", "short"),
            ("char", "uint8_t"),
            ("char", "char"),
            ("int8_t", "int8_t"),
            ("int", "uint32_t"),
            ("int", "int"),
        ];
        assert_eq!(got, wanted);
    }

    #[test]
    fn rejects_bad_padding_names() {
        let mut s = Vec::new();
        let mut e = Vec::new();
        assert!(parse_header("struct A { char pad[4]; };", "x.h", &mut s, &mut e).is_err());
        assert!(parse_header("struct A { char _x[4]; };", "x.h", &mut s, &mut e).is_err());
        assert!(parse_header("struct A { long x; };", "x.h", &mut s, &mut e).is_err());
        assert!(parse_header("struct A { char padding_x; char _pad1[3]; };", "x.h", &mut s, &mut e).is_ok());
    }
}
