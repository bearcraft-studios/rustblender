// SPDX-FileCopyrightText: 2017 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/string_utils.cc (v5.3.1): `BLI_uniquename_cb` for names
// kept in a fixed number of bytes.

//! Names that have to fit into the bytes the file keeps for them (until blenlib has it).

use blenlib::string_utils::split_name_number;

/// `MAXBONENAME` and the length of a bone collection's name, with the ending zero.
pub const MAX_NAME: usize = 64;

/// `STRNCPY_UTF8`: as much of `s` as fits into `max` bytes with the ending zero, never half a
/// character.
#[must_use]
pub fn fit(s: &str, max: usize) -> &str {
    let mut end = s.len().min(max.saturating_sub(1));
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s.get(..end).unwrap_or(s)
}

/// `BLI_uniquename_cb`: `name`, or `default` when it is empty, with the next free number at its end
/// when it is taken. The number always fits; the name before it is cut.
#[must_use]
pub fn uniquename_fit(name: &str, default: &str, delim: char, max: usize, is_taken: impl Fn(&str) -> bool) -> String {
    let name = if name.is_empty() { fit(default, max) } else { name };
    if !is_taken(name) {
        return name.to_owned();
    }
    let (left, mut number) = split_name_number(name, delim);
    loop {
        number = number.wrapping_add(1);
        let num = format!("{delim}{number:03}");
        let new = if left.is_empty() || num.len() + 1 >= max {
            fit(&num, max).to_owned()
        } else {
            format!("{}{num}", fit(left, max - num.len()))
        };
        if !is_taken(&new) {
            return new;
        }
    }
}
