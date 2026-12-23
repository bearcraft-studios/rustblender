// SPDX-FileCopyrightText: 1991, 1992, 1993, 1996, 1997 Free Software Foundation, Inc.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Names matched against patterns with `*`, `?` and `[...]`, as a shell does. Ported from
//! blenlib/intern/fnmatch.cc (v5.3.1).

fn fold(c: u8) -> i8 {
    c.to_ascii_lowercase() as i8
}

/// `fnmatch` with `FNM_CASEFOLD | FNM_NOESCAPE`: whether the whole of `name` fits `pattern`, capital letters
/// or not; `\` is a letter like any other.
#[must_use]
pub fn fnmatch_casefold(pattern: &[u8], name: &[u8]) -> bool {
    let (mut p, mut n) = (pattern, name);
    while let Some((&c, rest)) = p.split_first() {
        p = rest;
        match c {
            b'?' if n.is_empty() => return false,
            b'?' => {}
            b'*' => {
                while let Some((&c @ (b'?' | b'*'), rest)) = p.split_first() {
                    p = rest;
                    if c == b'?' {
                        // One letter of the name is used up.
                        let Some((_, rest)) = n.split_first() else { return false };
                        n = rest;
                    }
                }
                let Some(&c) = p.first() else { return true };
                return (0..n.len()).any(|i| {
                    let from = n.get(i..).unwrap_or_default();
                    (c == b'[' || from.first().map(|n| fold(*n)) == Some(fold(c))) && fnmatch_casefold(p, from)
                });
            }
            b'[' => match bracket(p, n.first().copied()) {
                Some(rest) => p = rest,
                None => return false,
            },
            c if n.first().map(|n| fold(*n)) != Some(fold(c)) => return false,
            _ => {}
        }
        n = n.get(1..).unwrap_or_default();
    }
    n.is_empty()
}

/// A letter against the letters in brackets, `p` from behind the `[` on; what follows the brackets if it fits.
fn bracket(p: &[u8], letter: Option<u8>) -> Option<&[u8]> {
    let letter = fold(letter?);
    let is_not = matches!(p.first(), Some(b'!' | b'^'));
    let mut p = p.get(usize::from(is_not)..).unwrap_or_default();
    let mut found = false;
    let (&(mut c), rest) = p.split_first()?;
    p = rest;
    loop {
        let start = fold(c);
        let mut end = start;
        if let [b'-', to, rest @ ..] = p
            && *to != b']'
        {
            (end, p) = (fold(*to), rest);
        }
        found |= (start..=end).contains(&letter);
        let (&next, rest) = p.split_first()?;
        (c, p) = (next, rest);
        if c == b']' {
            return (found != is_not).then_some(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fnmatch_casefold;

    #[test]
    fn patterns_fit_as_in_a_shell() {
        let fits = |p: &str, n: &str| fnmatch_casefold(p.as_bytes(), n.as_bytes());
        for (p, n) in [
            ("*arm*", "Left ARM"),
            ("*a?m", "arm"),
            ("[a-c]*", "Bone"),
            ("[!a-c]x", "dX"),
            ("a[]]", "a]"),
            ("\\*", "\\b"),
        ] {
            assert!(fits(p, n), "{p} {n}");
        }
        for (p, n) in [("arm", "Left ARM"), ("*??", "a"), ("[a-c]*", "dog"), ("[!a-c]", "B"), ("[ab", "a"), ("a", "")] {
            assert!(!fits(p, n), "{p} {n}");
        }
    }
}
