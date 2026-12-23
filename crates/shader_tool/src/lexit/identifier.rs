// SPDX-FileCopyrightText: 2026 Clement Foucault
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MIT
//
// Ported from source/blender/gpu/shader_tool/lexit/identifier.hh (v5.3.1).

//! Identifiers and keywords by number: `IdentifierMap` gives every different word an atom, `KeywordTable` turns the
//! atoms of keywords into token types.
//!
//! An atom is the index of the identifier's first slot in the original's buffer of 8 byte slots (one for the header,
//! then the text), so atoms go up by two or more. The same numbers come out here, but the text is kept apart.

use super::{TokenAtom, TokenType};

// NOT PORTED: PaddedString and padded_string_masks. They only make the comparison of short words faster (whole
// 8 byte words instead of memcmp); the words found and the atoms given are the same with a plain comparison.

/// No identifier: the end of a list, or an empty place of the hash table.
const NONE: u16 = 0xFFFF;

/// `sizeof(IdentifierMap::Identifier)`: the size of a slot of the original's identifier buffer.
const SLOT_SIZE: usize = 8;

/// `lexit::Keyword`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Keyword<'s> {
    pub str: &'s str,
    pub type_: TokenType,
    pub atom: TokenAtom,
}

impl<'s> Keyword<'s> {
    pub fn new(str: &'s str, type_: TokenType, atom: TokenAtom) -> Self {
        Keyword { str, type_, atom }
    }
}

/// `IdentifierMap::Identifier`, at the index of its first slot. The slots its text takes in the original are
/// blank entries here.
#[derive(Clone, Copy, Debug)]
struct Identifier {
    next: u16,
    hash: u32,
    /// Where its text is in `IdentifierMap::text`.
    start: usize,
    end: usize,
}

const BLANK: Identifier = Identifier { next: NONE, hash: 0, start: 0, end: 0 };

/// `lexit::IdentifierMap`.
#[derive(Clone, Debug)]
pub struct IdentifierMap {
    identifier_buffer: Vec<Identifier>,
    /// The text of all identifiers, one after the other.
    text: String,
    /// First identifier of each hash.
    hash_table: Vec<u16>,
}

impl Default for IdentifierMap {
    fn default() -> Self {
        IdentifierMap::new()
    }
}

impl IdentifierMap {
    /// Must be a power of two.
    pub const HASH_TABLE_SIZE: u32 = 16384;
    const HASH_TABLE_INDEX_MASK: u32 = Self::HASH_TABLE_SIZE - 1;

    pub fn new() -> Self {
        IdentifierMap {
            identifier_buffer: Vec::new(),
            text: String::new(),
            hash_table: vec![NONE; Self::HASH_TABLE_SIZE as usize],
        }
    }

    pub fn reserve(&mut self, token_count: usize) {
        self.identifier_buffer.reserve(token_count.saturating_sub(self.identifier_buffer.len()));
    }

    /// The maximum value for the currently allocated atoms.
    pub fn max_atom_value(&self) -> TokenAtom {
        self.identifier_buffer.len() as TokenAtom
    }

    pub fn str_hash(s: &str) -> u32 {
        let s = s.as_bytes();
        let mut hash: u32 = 5381;
        let mut add = |value: u32| hash = (hash << 5).wrapping_add(hash).wrapping_add(value);
        add(s.len() as u32);
        add(s.first().copied().unwrap_or(0).into());
        add(s.get(s.len() / 2).copied().unwrap_or(0).into());
        add(s.last().copied().unwrap_or(0).into());
        hash & 0xFFFF
    }

    /// The atom of `str`, a new one if it was never seen.
    pub fn lookup_or_add(&mut self, str: &str) -> TokenAtom {
        let hash = Self::str_hash(str);
        let mut index = self.hash_table.get((hash & Self::HASH_TABLE_INDEX_MASK) as usize).copied().unwrap_or(NONE);

        let mut last = None;
        while let Some(id) = self.identifier_buffer.get(index as usize).filter(|_| index != NONE) {
            if id.hash == hash && self.text.get(id.start..id.end) == Some(str) {
                return index;
            }
            last = Some(index);
            index = id.next;
        }
        self.add_after(hash, str, last)
    }

    /// Add `str`, linked behind the identifier `id`, the last one of the same place of the table.
    fn add_after(&mut self, hash: u32, str: &str, id: Option<TokenAtom>) -> TokenAtom {
        let new_index = self.identifier_buffer.len();
        // Atoms are 16 bits. Past that the original writes over its own memory; here such a word is left out of the
        // lists (a wrapped index could close one into a ring) and only gets the wrapped number.
        debug_assert!(new_index < NONE as usize);
        if new_index < NONE as usize {
            let place = match id {
                // Update previous element in the list.
                Some(id) => self.identifier_buffer.get_mut(id as usize).map(|id| &mut id.next),
                // Update entry in table.
                None => self.hash_table.get_mut((hash & Self::HASH_TABLE_INDEX_MASK) as usize),
            };
            if let Some(place) = place {
                *place = new_index as u16;
            }
        }

        let start = self.text.len();
        self.text.push_str(str);
        self.identifier_buffer.push(Identifier { next: NONE, hash, start, end: self.text.len() });
        let str_as_id_size = str.len().div_ceil(SLOT_SIZE);
        self.identifier_buffer.resize(new_index + 1 + str_as_id_size, BLANK);
        new_index as TokenAtom
    }

    pub fn make_keyword<'s>(&mut self, str: &'s str, type_: TokenType) -> Keyword<'s> {
        Keyword::new(str, type_, self.lookup_or_add(str))
    }
}

/// `lexit::KeywordTable`: atoms to keyword types.
#[derive(Clone, Debug)]
pub struct KeywordTable {
    /// Indexed by half the atom.
    pub map: [TokenType; 64],
}

impl KeywordTable {
    /// Keywords need atoms from 1 to 127: put them into the map before any other word, but not as the very first.
    pub fn new(keywords: &[Keyword<'_>]) -> Self {
        // We only look up words, so a word mismatch changes nothing.
        let mut map = [TokenType::Word; 64];
        for keyword in keywords {
            // Check for overflow.
            debug_assert!(keyword.atom < 128);
            // Check default case not being overwritten.
            debug_assert!(keyword.atom != 0);
            if let Some(type_) = map.get_mut(keyword.atom as usize / 2) {
                *type_ = keyword.type_;
            }
        }
        KeywordTable { map }
    }

    /// `operator[]`: the keyword's type, or `Word`.
    pub fn get(&self, atom: TokenAtom) -> TokenType {
        // Identifiers take two slots or more, so half the atom is still a different number for each. An atom past the
        // table falls back to place 0, which is Word.
        let index = if atom < 128 { atom as usize / 2 } else { 0 };
        self.map.get(index).copied().unwrap_or(TokenType::Word)
    }
}
