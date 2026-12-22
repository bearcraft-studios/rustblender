// SPDX-FileCopyrightText: 2017 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/string_utils.cc and the natural comparison of
// intern/string.cc (v5.3.1). Names have no length limit here; the caller cuts them to its field.

//! Names: numbers and sides at their ends, making them unique, and the order lists show them in.

use std::cmp::Ordering;

/// `BLI_string_split_name_number`: `"Cube.001"` is `("Cube", 1)`; without a number, the whole name
/// and 0.
#[must_use]
pub fn split_name_number(name: &str, delim: char) -> (&str, i32) {
    let Some((base, number)) = name.rsplit_once(delim) else { return (name, 0) };
    if number.is_empty() || !number.bytes().all(|c| c.is_ascii_digit()) {
        return (name, 0);
    }
    number.parse().map_or((name, 0), |n| (base, n))
}

/// `BLI_uniquename_cb`: `name`, or with the next free number at its end when it is taken.
#[must_use]
pub fn uniquename(name: &str, delim: char, is_taken: impl Fn(&str) -> bool) -> String {
    if !is_taken(name) {
        return name.to_owned();
    }
    let (left, mut number) = split_name_number(name, delim);
    loop {
        number = number.wrapping_add(1);
        let new = format!("{left}{delim}{number:03}");
        if !is_taken(&new) {
            return new;
        }
    }
}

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

/// `is_char_sep`.
fn is_char_sep(c: u8) -> bool {
    matches!(c, b'.' | b' ' | b'-' | b'_')
}

/// `BLI_string_split_suffix`: `"Bone.L"` is `("Bone", ".L")`.
#[must_use]
pub fn split_suffix(s: &str) -> (&str, &str) {
    let at = s.bytes().rposition(is_char_sep).filter(|&i| i > 0);
    at.and_then(|i| s.split_at_checked(i)).unwrap_or((s, ""))
}

/// `BLI_string_split_prefix`: `"L.Bone"` is `("L.", "Bone")`.
#[must_use]
pub fn split_prefix(s: &str) -> (&str, &str) {
    let at = s.bytes().skip(1).position(is_char_sep).map(|i| i + 2);
    at.and_then(|i| s.split_at_checked(i)).unwrap_or(("", s))
}

/// The other side's letter.
fn other_side(c: u8) -> Option<&'static str> {
    Some(match c {
        b'l' => "r",
        b'r' => "l",
        b'L' => "R",
        b'R' => "L",
        _ => return None,
    })
}

/// Where `word` starts in `s` (its first place, any case), when that is at the start or the end.
fn find_at_an_end(s: &[u8], word: &str) -> Option<usize> {
    let at = s.windows(word.len()).position(|w| w.eq_ignore_ascii_case(word.as_bytes()))?;
    (at == 0 || at + word.len() == s.len()).then_some(at)
}

/// `BLI_string_flip_side_name`: the name of the same thing on the other side (`.L` and `.R`, `l_` and
/// `r_`, `Left` and `Right`...); the name itself when it has no side. A number at the end
/// stays, or goes with `strip_number`.
#[must_use]
pub fn flip_side_name(name: &str, strip_number: bool) -> String {
    let all = name.as_bytes();
    if all.len() < 3 {
        return name.to_owned();
    }
    // The number apart.
    let number_at = if all.last().is_some_and(u8::is_ascii_digit) {
        all.iter().rposition(|&c| c == b'.').filter(|&i| all.get(i + 1).is_some_and(u8::is_ascii_digit))
    } else {
        None
    };
    let (body, number) = all.split_at(number_at.unwrap_or(all.len()));
    let number: &[u8] = if strip_number { &[] } else { number };
    let join = |prefix: &[u8], replace: &str, suffix: &[u8]| {
        String::from_utf8_lossy(&[prefix, replace.as_bytes(), suffix, number].concat()).into_owned()
    };
    // A letter after a separator at the end, or before one at the start.
    if let [prefix @ .., sep, side] = body
        && is_char_sep(*sep)
        && let Some(other) = other_side(*side)
    {
        return join(&[prefix, std::slice::from_ref(sep)].concat(), other, &[]);
    }
    if let [side, suffix @ ..] = body
        && suffix.first().is_some_and(|&c| is_char_sep(c))
        && let Some(other) = other_side(*side)
    {
        return join(&[], other, suffix);
    }
    if body.len() > 5 {
        // "left" in lower case, with a capital, or in capitals.
        for (word, others) in [("right", ["left", "LEFT", "Left"]), ("left", ["right", "RIGHT", "Right"])] {
            let Some(at) = find_at_an_end(body, word) else { continue };
            let (prefix, rest) = body.split_at(at);
            let (found, suffix) = rest.split_at(word.len());
            let other = match found {
                [first, ..] if first.is_ascii_lowercase() => others[0],
                [_, second, ..] if second.is_ascii_uppercase() => others[1],
                _ => others[2],
            };
            return join(prefix, other, suffix);
        }
    }
    join(body, "", &[])
}

/// `BLI_strcasecmp_natural`: case aside and numbers by value, a dot before anything else.
#[must_use]
pub fn strcasecmp_natural(a: &str, b: &str) -> Ordering {
    let (mut s1, mut s2) = (a.as_bytes(), b.as_bytes());
    let mut tiebreaker = Ordering::Equal;
    let digits = |s: &[u8]| s.iter().take_while(|c| c.is_ascii_digit()).count();
    loop {
        let (n1, n2) = (digits(s1), digits(s2));
        if n1 > 0 && n2 > 0 {
            // `left_number_strcmp`.
            let ((d1, rest1), (d2, rest2)) = (s1.split_at(n1), s2.split_at(n2));
            let value = |d: &[u8]| {
                let zeros = d.iter().take_while(|&&c| c == b'0').count();
                (zeros, d.iter().copied().skip(zeros).collect::<Vec<u8>>())
            };
            let ((zeros1, v1), (zeros2, v2)) = (value(d1), value(d2));
            let order = v1.len().cmp(&v2.len()).then_with(|| v1.cmp(&v2));
            if order.is_ne() {
                return order;
            }
            tiebreaker = tiebreaker.then(zeros1.cmp(&zeros2));
            (s1, s2) = (rest1, rest2);
        }
        let (Some((c1, rest1)), Some((c2, rest2))) = (s1.split_first(), s2.split_first()) else { break };
        let (c1, c2) = (c1.to_ascii_lowercase(), c2.to_ascii_lowercase());
        if c1 != c2 {
            return match (c1, c2) {
                (b'.', _) => Ordering::Less,
                (_, b'.') => Ordering::Greater,
                _ => c1.cmp(&c2),
            };
        }
        (s1, s2) = (rest1, rest2);
    }
    // One ends where the other goes on: the plain comparison of the whole names decides.
    tiebreaker.then_with(|| a.as_bytes().cmp(b.as_bytes()))
}

#[cfg(test)]
mod tests {
    // Cases from source/blender/blenlib/tests/BLI_string_utils_test.cc and BLI_string_test.cc
    // (v5.3.1), SPDX-FileCopyrightText: 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    #[test]
    fn names_and_numbers() {
        for (name, want) in [
            ("Cube.001", ("Cube", 1)),
            ("Cube", ("Cube", 0)),
            ("Cube.", ("Cube.", 0)),
            ("Cube.1x", ("Cube.1x", 0)),
            ("a.b.12", ("a.b", 12)),
            (".5", ("", 5)),
            ("x.99999999999", ("x.99999999999", 0)),
        ] {
            assert_eq!(split_name_number(name, '.'), want, "{name}");
        }
        let taken = ["Cube", "Cube.001", "Cube.003", ".001"];
        let unique = |n: &str| uniquename(n, '.', |x| taken.contains(&x));
        assert_eq!(["Cube", "Cube.003", "New", ".001"].map(unique), ["Cube.002", "Cube.004", "New", ".002"]);
    }

    #[test]
    fn prefixes_and_suffixes() {
        assert_eq!(split_suffix("Bone.L"), ("Bone", ".L"));
        assert_eq!((split_suffix("Bone"), split_suffix(".Bone")), (("Bone", ""), (".Bone", "")));
        assert_eq!(split_prefix("L.Bone.x"), ("L.", "Bone.x"));
        assert_eq!((split_prefix("Bone"), split_prefix("_Bone")), (("", "Bone"), ("", "_Bone")));
    }

    #[test]
    fn natural_order() {
        let sorted = ["abc.000", "abc.001", "ABC2", "abc10", "abc010", "abd", "x"];
        for w in sorted.windows(2) {
            assert_eq!(strcasecmp_natural(w[0], w[1]), Ordering::Less, "{w:?}");
            assert_eq!(strcasecmp_natural(w[1], w[0]), Ordering::Greater, "{w:?}");
        }
        assert_eq!(strcasecmp_natural("a1b", "a1b"), Ordering::Equal);
    }
}
