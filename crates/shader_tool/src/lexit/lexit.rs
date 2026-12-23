// SPDX-FileCopyrightText: 2026 Clement Foucault
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MIT
//
// Ported from source/blender/gpu/shader_tool/lexit/lexit.cc (v5.3.1).

//! The bodies of `TokenBuffer`: cutting a text into tokens, merging literals and comments, numbering words.
//!
//! The original handles 64 characters (or tokens) at a time with SIMD and the rest with scalar loops that give the
//! same result; here there are only the scalar loops. They differ for bytes over 0x7F alone, which the original does
//! not support: its SIMD lookup gives them the class None, its scalar loop reads outside the table. They are None
//! here, a token of one byte each. As a token's text is a `str`, that of a lone part of a character reads as empty,
//! but strings and comments that hold such characters are whole.

use super::identifier::{IdentifierMap, KeywordTable};
use super::{CharClass, TokenBuffer, TokenType};

/// `std::string::npos`.
const NPOS: usize = usize::MAX;

/// Write to a place that `TokenBuffer::reserve` made.
fn set<T>(array: &mut [T], index: u32, value: T) {
    if let Some(place) = array.get_mut(index as usize) {
        *place = value;
    }
}

fn offset_at(offsets: &[u32], index: u32) -> u32 {
    offsets.get(index as usize).copied().unwrap_or(0)
}

/// The type of a token; the end of the stream for what is past it.
fn type_at(types: &[TokenType], index: u32) -> TokenType {
    types.get(index as usize).copied().unwrap_or(TokenType::EndOfFile)
}

/// A character of the text; the original's text ends with a zero.
fn char_at(str_: &[u8], index: u32) -> u8 {
    str_.get(index as usize).copied().unwrap_or(0)
}

/// `std::string_view::find`.
fn find(str_: &[u8], pattern: &[u8], start: usize) -> usize {
    str_.get(start..)
        .and_then(|rest| rest.windows(pattern.len()).position(|part| part == pattern))
        .map_or(NPOS, |pos| start + pos)
}

/// A class turned into a token's type: itself if it is a class of words or numbers, else the character.
fn select(char_value: u8, char_class: CharClass) -> TokenType {
    TokenType(if char_class.0 > CharClass::ClassToTypeThreshold.0 { char_class.0 } else { char_value })
}

// NOT PORTED: divide_ceil (u32::div_ceil), realloc_aligned_array (Vec::resize), and shuffle_table_8, mask_popcount,
// shuffle_indices_from_emit_mask with simd.hh: they are the SIMD paths' tools.

/// What `tokenize_scalar` carries from one character to the next.
struct Cursor {
    offset: u32,
    begin: u32,
    end: u32,
    prev_char_class: CharClass,
    prev_whitespace: bool,
}

impl TokenBuffer {
    /// Discard all currently held data. Does not reallocate.
    pub fn clear(&mut self) {
        self.size = 0;
    }

    /// Make room for the given number of tokens and the terminating one. Does nothing if there is enough.
    pub fn reserve(&mut self, count: u32) {
        if self.allocated_size > count {
            return;
        }
        self.allocated_size = count.saturating_add(1);
        let size = self.allocated_size as usize;
        self.types.resize(size, TokenType::EndOfFile);
        self.offsets.resize(size, 0);
        self.offsets_end.resize(size, 0);
        self.atoms.resize(size, 0);
        self.lengths.resize(size, 0);
    }

    fn tokenize_scalar(&mut self, cursor: &mut Cursor, char_class_table: &[CharClass; 128]) {
        for &c in self.str_.as_bytes().iter().skip(cursor.offset as usize) {
            let curr_char_class = char_class_table.get(c as usize).copied().unwrap_or(CharClass::None);
            // Written for every character: what isn't the start or end of a token is overwritten by the next one.
            set(&mut self.types, cursor.begin, select(c, curr_char_class));
            set(&mut self.offsets, cursor.begin, cursor.offset);
            set(&mut self.offsets_end, cursor.end, cursor.offset);
            // Split if no class in common.
            // Example:
            // str  : i n t   i 2   =   0 . 0 f ;   i 2 + + ;
            // emit : 1 0 0 1 1 0 1 1 1 1 1 1 0 1 1 1 0 1 0 1
            let emit = curr_char_class.0 & cursor.prev_char_class.0 & CharClass::CanMerge.0 == 0;
            cursor.prev_char_class = curr_char_class;

            // These are the emit masks we want to achieve:
            // str          : i n t   i 2   =   0 . 0 f ;   i 2 + + ;
            // emit start   : 1 0 0 0 1 0 0 1 0 1 1 1 0 1 0 1 0 1 0 1
            // emit end     : 0 0 0 1 0 0 1 0 1 0 1 1 0 1 1 0 0 1 0 1
            let curr_ws = curr_char_class == CharClass::WhiteSpace;
            let emit_ws = emit && curr_ws;
            let emit_start = emit && !curr_ws;
            let follow_non_ws = emit_start && !cursor.prev_whitespace;
            let emit_end = emit_ws || follow_non_ws;
            cursor.prev_whitespace = curr_ws;

            cursor.begin += u32::from(emit_start);
            cursor.end += u32::from(emit_end);
            cursor.offset += 1;
        }
    }

    /// Cut the text into runs of characters of the same class.
    ///
    /// Only classes of `CharClass::CanMerge` run together. A run of a class over `ClassToTypeThreshold` has its class
    /// as type, any other its first character. Whitespace goes to the token before it: a token has its start, its
    /// end, and the start of the next one. Whitespace at the start of the text is an empty token of its own.
    pub fn tokenize(&mut self, char_class_table: &[CharClass; 128]) {
        // Enough space for the worst case, which is one token per character.
        let str_size = self.str_.len() as u32;
        self.reserve(str_size);

        let Some(&first) = self.str_.as_bytes().first() else {
            self.size = 0;
            set(&mut self.types, 0, TokenType::EndOfFile);
            // The original leaves these two as they were.
            set(&mut self.offsets, 0, 0);
            set(&mut self.offsets_end, 0, 0);
            return;
        };

        // The first character always starts a token.
        let curr = char_class_table.get(first as usize).copied().unwrap_or(CharClass::None);
        set(&mut self.types, 0, select(first, curr));
        set(&mut self.offsets, 0, 0);
        set(&mut self.offsets_end, 0, 0);
        let prev_whitespace = curr == CharClass::WhiteSpace;

        let mut cursor =
            Cursor { offset: 1, begin: 1, end: u32::from(prev_whitespace), prev_char_class: curr, prev_whitespace };
        self.tokenize_scalar(&mut cursor, char_class_table);

        debug_assert!(cursor.end == cursor.begin || cursor.end + 1 == cursor.begin);

        // Set end of last token.
        set(&mut self.offsets, cursor.begin, str_size);
        set(&mut self.offsets_end, cursor.end, str_size);
        // The end of the end of file token, which the original only sets if the text ends with whitespace.
        set(&mut self.offsets_end, cursor.begin, str_size);
        // Set end of file token.
        set(&mut self.types, cursor.begin, TokenType::EndOfFile);
        self.size = cursor.begin;
    }

    /// Compute the length of small tokens, for speeding up certain tasks.
    pub fn compute_lengths(&mut self) {
        let offsets = self.offsets.iter().zip(&self.offsets_end);
        for (length, (start, end)) in self.lengths.iter_mut().zip(offsets).take(self.size as usize) {
            // Saturate the size to the maximum of an i8.
            *length = end.wrapping_sub(*start).min(127) as u8;
        }
    }

    /// Assign keyword types and atoms for a small set of identifiers. Needs `compute_lengths` to be up to date.
    pub fn atomize_words(&mut self, identifiers: &mut IdentifierMap, keywords: &KeywordTable) {
        const STRIDE: u32 = 64;

        // Words get their atoms in this order: 64 tokens at a time, and of those first the words of up to 8
        // characters, then up to 16, 24, 32, then the longer ones. The atoms' values depend on it.
        let mut chunk = 0;
        while chunk < self.size {
            let chunk_end = (chunk + STRIDE).min(self.size);
            // The words are picked before any of them turns into a keyword.
            let mut masks = [0u64; 5];
            for tok_id in chunk..chunk_end {
                if type_at(&self.types, tok_id) != TokenType::Word {
                    continue;
                }
                let class = match self.lengths.get(tok_id as usize).copied().unwrap_or(0) {
                    0..=8 => 0,
                    9..=16 => 1,
                    17..=24 => 2,
                    25..=32 => 3,
                    _ => 4,
                };
                if let Some(mask) = masks.get_mut(class) {
                    *mask |= 1 << (tok_id - chunk);
                }
            }
            for mask in masks {
                self.atomize_tokens_in_mask(mask, chunk, identifiers, keywords);
            }
            chunk = chunk_end;
        }
    }

    // NOT PORTED: atomize_short_tokens_in_mask, the same as atomize_tokens_in_mask with a faster comparison.
    fn atomize_tokens_in_mask(
        &mut self,
        mut mask: u64,
        tok_id_base: u32,
        id_map: &mut IdentifierMap,
        kw_table: &KeywordTable,
    ) {
        while mask != 0 {
            let tok_id = tok_id_base + mask.trailing_zeros();
            let i = tok_id as usize;
            let atom = id_map.lookup_or_add(self.slice(self.offset(i), self.offset_end(i)));
            set(&mut self.atoms, tok_id, atom);
            set(&mut self.types, tok_id, kw_table.get(atom));
            // Pop last bit.
            mask &= mask - 1;
        }
    }

    /// Merge complex literals such as floats, strings and comments.
    ///
    /// `bsl_template_angle_bracket_lexing`: an angle bracket without a whitespace before it is a template bracket and
    /// stays alone; the others are merged back into `<<`, `<=`, `<<=` and so on (for a class table that has the
    /// brackets as separators).
    pub fn merge_complex_literals(&mut self, bsl_template_angle_bracket_lexing: bool) {
        let str_ = self.str_.as_bytes();
        let str_size = str_.len() as u32;
        // The arrays are read at `i` and written at `out`, which is never past `i`.
        let mut out: u32 = 0;
        let mut i: u32 = 0;
        while i < self.size {
            let type_ = type_at(&self.types, i);
            let offset = offset_at(&self.offsets, i);
            let offset_end = offset_at(&self.offsets_end, i);
            set(&mut self.types, out, type_);
            set(&mut self.offsets, out, offset);
            set(&mut self.offsets_end, out, offset_end);

            let merged = match type_ {
                TokenType::String => {
                    lex_string(&self.types, self.size, &mut i);
                    true
                }
                TokenType::Number => {
                    lex_float(str_, &self.types, &self.offsets, &self.offsets_end, &mut i);
                    true
                }
                TokenType::Slash => {
                    lex_comment(str_, &mut self.types, &self.offsets, &mut i, out);
                    true
                }
                TokenType::GThan | TokenType::LThan => {
                    if bsl_template_angle_bracket_lexing {
                        lex_angle(str_, &self.types, &self.offsets, &self.offsets_end, &mut i, out);
                    }
                    true
                }
                _ => false,
            };
            if merged {
                // Set the correct end for the complex token that has just been lexed. A string without an end goes to
                // the end of the text (in the original only if the text ends with whitespace, else it is undefined).
                let end = if i < self.size { offset_at(&self.offsets_end, i) } else { str_size };
                set(&mut self.offsets_end, out, end);
            }
            i += 1;
            out += 1;
        }

        self.size = out;
        set(&mut self.types, out, TokenType::EndOfFile);
        set(&mut self.offsets, out, str_size);
    }
}

fn lex_string(types: &[TokenType], size: u32, cursor: &mut u32) {
    loop {
        *cursor += 1;
        // An escape at the end of the text skips the end of file token: what is behind it is the end too.
        let type_ = if *cursor < size { type_at(types, *cursor) } else { TokenType::EndOfFile };
        if type_ == TokenType::Backslash {
            // Escaped character. Skip next.
            *cursor += 1;
            continue;
        }
        if type_ == TokenType::String || type_ == TokenType::EndOfFile {
            return;
        }
    }
}

fn followed_by_whitespace(offsets: &[u32], offsets_end: &[u32], index: u32) -> bool {
    offset_at(offsets_end, index) != offset_at(offsets, index + 1)
}

fn lex_float(str_: &[u8], types: &[TokenType], offsets: &[u32], offsets_end: &[u32], cursor: &mut u32) {
    // If number is followed by whitespace itself.
    if followed_by_whitespace(offsets, offsets_end, *cursor) {
        return;
    }

    loop {
        *cursor += 1;
        let type_ = type_at(types, *cursor);

        let is_sign = type_ == TokenType::Plus || type_ == TokenType::Minus;
        // Check if the previous char was an exponent "e" char.
        if is_sign && char_at(str_, offset_at(offsets, *cursor).wrapping_sub(1)) != b'e' {
            break;
        }
        if !(type_ == TokenType::Word || type_ == TokenType::Number || type_ == TokenType::Dot || is_sign) {
            break;
        }
        // Stop if this token is part of the number but followed by a whitespace.
        if followed_by_whitespace(offsets, offsets_end, *cursor) {
            // No cursor roll back since we want to merge this token.
            return;
        }
    }
    // We need to evaluate the token we broke on.
    *cursor -= 1;
}

fn lex_comment(str_: &[u8], types: &mut [TokenType], offsets: &[u32], cursor: &mut u32, out: u32) {
    let start = offset_at(offsets, *cursor);

    let end_pos = match char_at(str_, start + 1) {
        // Single-line comment. Search for end of line.
        b'/' => find(str_, b"\n", start as usize + 2),
        // Multi-line comment. Search for the closing slash.
        b'*' => match find(str_, b"*/", start as usize + 2) {
            NPOS => NPOS,
            pos => pos + 1,
        },
        // Not a comment.
        _ => return,
    };

    set(types, out, TokenType::Comment);

    while type_at(types, *cursor) != TokenType::EndOfFile {
        // Skip tokens until we find the one that starts after the end of the comment.
        if offset_at(offsets, *cursor) as usize > end_pos {
            break;
        }
        *cursor += 1;
    }
    // We need to evaluate the token we broke on.
    *cursor -= 1;
}

fn is_whitespace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C)
}

/// The original sets the type of a template's bracket nowhere (a commented out line says why): it only leaves it alone.
fn lex_angle(str_: &[u8], types: &[TokenType], offsets: &[u32], offsets_end: &[u32], cursor: &mut u32, out: u32) {
    // If this is the very first token, it cannot be preceded by anything.
    if out == 0 {
        return;
    }
    let out_type = type_at(types, out);
    // The previously processed token type, directly from the output stream.
    let prev = type_at(types, out - 1);

    // Detect if preceded by whitespace by checking the literal char right before this token.
    let start = offset_at(offsets, *cursor);
    let preceded_by_space = start > 0 && is_whitespace(char_at(str_, start - 1));

    // Mimic the template token identification logic.
    if out_type == TokenType::LThan {
        if !preceded_by_space && prev != TokenType::AngleOpen {
            // This is a TemplateOpen.
            return;
        }
    } else if out_type == TokenType::GThan {
        if !preceded_by_space && prev != TokenType::Minus {
            if prev != TokenType::AngleClose {
                // This is a TemplateClose.
                return;
            }
            // The previous bracket isn't marked as a TemplateClose, so go back to what is before all of them.
            let before = str_.get(1..start as usize).and_then(|s| s.iter().rev().find(|c| **c != b'>'));
            if before.is_some_and(|c| !is_whitespace(*c)) {
                // This is a TemplateClose.
                return;
            }
        }
    } else {
        return;
    }

    // Merge back split multi-tokens: `<<` or `>>`, then `<<=`, `<=`, `>>=` or `>=`.
    for next in [out_type, TokenType::Assign] {
        if type_at(types, *cursor + 1) == next && !followed_by_whitespace(offsets, offsets_end, *cursor) {
            *cursor += 1;
        }
    }
}
