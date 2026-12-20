// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenlib/intern/path_utils.cc (v5.3.1): the same results, worked out on whole
// path components instead of in place.

//! Paths as files store them: `//` at the start means "beside the .blend file", `#` stands for a digit
//! of the frame number. Paths here use forward slashes; [`to_native`] turns them for Windows, whose
//! files have backslashes in them.

/// `BLI_path_is_rel`.
#[must_use]
pub fn is_rel(path: &str) -> bool {
    path.starts_with("//")
}

/// `BLI_path_is_win32_drive`.
#[must_use]
pub fn is_win32_drive(path: &str) -> bool {
    matches!(path.as_bytes(), [c, b':', ..] if c.is_ascii_alphabetic())
}

/// `BLI_path_slash_native`: backslashes on Windows, after the `//` of a relative path.
#[must_use]
pub fn to_native(path: &str) -> String {
    if !cfg!(windows) {
        return path.to_owned();
    }
    match path.strip_prefix("//") {
        Some(rest) => format!("//{}", rest.replace('/', "\\")),
        None => path.replace('/', "\\"),
    }
}

/// `BLI_path_normalize`: without `.`, double slashes, and folders that are left again through `..`.
#[must_use]
pub fn normalize(path: &str) -> String {
    let (prefix, rest) = if let Some(rest) = path.strip_prefix("//") {
        ("//", rest.trim_start_matches('/'))
    } else if cfg!(windows) && is_win32_drive(path) {
        path.split_at(2)
    } else {
        ("", path)
    };
    let absolute = rest.starts_with('/');
    let parts: Vec<&str> = rest.split('/').collect();
    let mut trailing = rest.ends_with('/');
    let mut kept: Vec<&str> = Vec::with_capacity(parts.len());
    for (i, &part) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        match part {
            "" => {}
            // Only a dot before a slash goes.
            "." if !last => {}
            ".." => {
                if kept.last().is_some_and(|&k| k != "..") {
                    kept.pop();
                    trailing |= last;
                } else if !absolute {
                    kept.push(part);
                } else {
                    trailing |= last;
                }
            }
            _ => kept.push(part),
        }
    }
    let mut out = format!("{prefix}{}{}", if absolute { "/" } else { "" }, kept.join("/"));
    if kept.is_empty() {
        // Nothing is left of a relative path: the folder itself ("./" stays as written).
        if out.is_empty() && !rest.is_empty() {
            out.push('.');
            if trailing && parts.iter().all(|p| matches!(*p, "" | ".")) {
                out.push('/');
            }
        }
    } else if trailing {
        out.push('/');
    }
    out
}

/// `BLI_path_abs`: a `//` path put beside `basepath` (the .blend file); and whether it was one.
/// Without a base it becomes relative to nowhere, as in a file never saved.
#[must_use]
pub fn abs(path: &str, basepath: &str) -> (String, bool) {
    let clean = path.replace('\\', "/");
    let Some(rest) = path.starts_with("//").then(|| clean.get(2..).unwrap_or("")) else {
        return (normalize(&clean), false);
    };
    let base = normalize(&basepath.replace('\\', "/"));
    let full = match base.rfind('/') {
        Some(slash) => format!("{}{rest}", base.get(..=slash).unwrap_or("")),
        None => rest.trim_start_matches('/').to_owned(),
    };
    (normalize(&full), true)
}

/// `BLI_path_rel`: a path as it is seen from `basepath` (a file), starting with `//`. A path that can't
/// be reached from there (another drive), is relative already or has no base stays as it is.
#[must_use]
pub fn rel(path: &str, basepath: &str) -> String {
    let (clean, base) = (path.replace('\\', "/"), basepath.replace('\\', "/"));
    if is_rel(path) || base.is_empty() {
        return path.to_owned();
    }
    let same = |a: &str, b: &str| if cfg!(windows) { a.eq_ignore_ascii_case(b) } else { a == b };
    let (clean, base) = (normalize(&clean), normalize(&base));
    let Some(slash) = base.rfind('/') else { return path.to_owned() };
    let folders: Vec<&str> = base.get(..slash).unwrap_or("").split('/').collect();
    let parts: Vec<&str> = clean.split('/').collect();
    // The last part of the path is a file (or nothing), not a folder both share.
    let shared = folders.iter().zip(&parts).take_while(|(a, b)| same(a, b)).count();
    if shared == 0 {
        return path.to_owned();
    }
    let up = "../".repeat(folders.len() - shared);
    let rest = parts.get(shared..).unwrap_or(&[]).join("/");
    format!("//{up}{rest}")
}

/// `BLI_path_basename`: what follows the last slash of either kind.
#[must_use]
pub fn basename(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// `BLI_path_extension_or_end`: where the extension starts, dot included, or the length of the path. A
/// file that is only dots or starts with one has none there.
#[must_use]
pub fn extension_or_end(path: &str) -> usize {
    let name = basename(path);
    let dots = name.len() - name.trim_start_matches('.').len();
    match name.rfind('.') {
        Some(dot) if dot >= dots && dots < name.len() => path.len() - name.len() + dot,
        _ => path.len(),
    }
}

/// `BLI_path_extension`: with its dot.
#[must_use]
pub fn extension(path: &str) -> Option<&str> {
    path.get(extension_or_end(path)..).filter(|e| !e.is_empty())
}

/// A frame number in the name of a file (`BLI_path_sequence_decode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sequence<'a> {
    /// What comes before the digits.
    pub head: &'a str,
    /// What comes after them.
    pub tail: &'a str,
    /// How many there are; none when the name has no number.
    pub digits: usize,
    pub number: i32,
}

/// `BLI_path_sequence_decode`: the last number of a file's name.
#[must_use]
pub fn sequence_decode(path: &str) -> Sequence<'_> {
    let end = extension_or_end(path);
    let (stem, ext) = path.split_at(end);
    let name_start = path.len() - basename(path).len();
    let bytes = stem.as_bytes();
    let last = bytes.iter().skip(name_start).rposition(u8::is_ascii_digit).map(|i| i + name_start);
    let found = last.and_then(|last| {
        let digits = bytes.iter().take(last + 1).skip(name_start).rev().take_while(|c| c.is_ascii_digit()).count();
        let (head, rest) = path.split_at_checked(last + 1 - digits)?;
        let (number, tail) = rest.split_at_checked(digits)?;
        Some(Sequence { head, tail, digits, number: number.parse().ok()? })
    });
    found.unwrap_or(Sequence { head: stem, tail: ext, digits: 0, number: 0 })
}

/// `BLI_path_sequence_encode`.
#[must_use]
pub fn sequence_encode(head: &str, tail: &str, digits: usize, number: i32) -> String {
    format!("{head}{:0digits$}{tail}", number.max(0))
}

/// `path_frame_chars_find_range`: the last run of `#` in the name of the file.
fn frame_chars(path: &str) -> Option<std::ops::Range<usize>> {
    let start = path.len() - basename(path).len();
    let end = path.get(start..)?.rfind('#')? + start + 1;
    let run = path.get(start..end)?.bytes().rev().take_while(|&c| c == b'#').count();
    Some(end - run..end)
}

/// `BLI_path_frame_check_chars`.
#[must_use]
pub fn has_frame_chars(path: &str) -> bool {
    frame_chars(path).is_some()
}

/// Replaces the `#`s of a path by what `number` makes of their count; with `digits`, so many are added
/// when there are none.
fn replace_frame(path: &str, digits: usize, number: impl Fn(usize) -> String) -> Option<String> {
    let mut path = path.to_owned();
    if digits > 0 && !basename(&path).contains('#') {
        path.push_str(&"#".repeat(digits));
    }
    let range = frame_chars(&path)?;
    let text = number(range.len());
    path.replace_range(range, &text);
    Some(path)
}

/// `%.*d`: digits without counting the sign.
fn zeros(number: i32, width: usize) -> String {
    format!("{}{:0width$}", if number < 0 { "-" } else { "" }, number.unsigned_abs())
}

/// `BLI_path_frame`: the frame number in place of the `#`s; `None` when there are none (and `digits`
/// is 0).
#[must_use]
pub fn frame(path: &str, frame: i32, digits: usize) -> Option<String> {
    replace_frame(path, digits, |n| zeros(frame, n))
}

/// `BLI_path_frame_range`.
#[must_use]
pub fn frame_range(path: &str, start: i32, end: i32, digits: usize) -> Option<String> {
    replace_frame(path, digits, |n| format!("{}-{}", zeros(start, n), zeros(end, n)))
}

#[cfg(test)]
mod tests {
    // Cases from source/blender/blenlib/tests/BLI_path_utils_test.cc (v5.3.1),
    // SPDX-FileCopyrightText: 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    #[test]
    fn normalizing() {
        for (path, want) in [
            (".", "."),
            ("./", "./"),
            ("/", "/"),
            ("//", "//"),
            ("//a", "//a"),
            ("..", ".."),
            ("../", "../"),
            ("../..", "../.."),
            ("../../", "../../"),
            ("/./", "/"),
            ("/a/./b/./c/./", "/a/b/c/"),
            ("/./././", "/"),
            ("/a/./././b/", "/a/b/"),
            ("/a/./b/./c/./.././.././", "/a/"),
            ("/a//.//b//.//c//.//..//.//..//.//", "/a/"),
            ("a/b/c/d/e/f/g/../a/../b/../../c/../../../d/../../../..", "."),
            ("a/b/c/d/e/f/g/../a/../../../../b/../../../c/../../d/..", "."),
            (".//", "./"),
            ("a////", "a/"),
            ("./a////", "a/"),
            ("/a/b/c/../../../", "/"),
            ("/a/../a/b/../b/c/../c/", "/a/b/c/"),
            ("/../", "/"),
            ("/../a", "/a"),
            ("/a/b/c/../../../../../d", "/d"),
            ("/a/b/c/../../../d", "/d"),
            ("./a/b/c/../../../", "."),
            ("a/b/c/../../../", "."),
            ("//a/b/c/../../../", "//"),
            ("./a/../../../", "../../"),
            ("///a/../../../", "//../../"),
            ("//./a/../../../", "//../../"),
            ("../a/../../../", "../../../"),
            ("a/b/../c/../../d/../../../e/../../../../f", "../../../../../f"),
            (".../.../a/.../b/../c/../../d/../../../e/../../../.../../f", "../f"),
            ("a/b/c/../../..", "."),
            ("//a/b/c/../../..", "//"),
            ("a/../../..", "../.."),
            ("///a/../../..", "//../.."),
            ("../a/../../..", "../../.."),
            ("/a/.X./b/../../c/c/d/..", "/a/c/c/"),
            ("", ""),
        ] {
            assert_eq!(normalize(path), want, "{path}");
        }
    }

    #[test]
    fn beside_the_file() {
        assert_eq!(abs("//tex/a.png", "/work/scene/x.blend"), ("/work/scene/tex/a.png".into(), true));
        assert_eq!(abs("//../a.png", "/work/scene/x.blend"), ("/work/a.png".into(), true));
        assert_eq!(abs("/a/b.png", "/work/x.blend"), ("/a/b.png".into(), false));
        assert_eq!(abs("//a.png", ""), ("a.png".into(), true));
        for (path, base, want) in [
            ("/foo/bar/blender.blend", "/foo/bar/", "//blender.blend"),
            ("/foo/bar/blender.blend", "/foo/bar", "//bar/blender.blend"),
            ("/foo/bar/a.png", "/foo/baz/x.blend", "//../bar/a.png"),
            ("/a", "/b/c/d/x.blend", "//../../../a"),
            ("//a.png", "/b/x.blend", "//a.png"),
            ("/a.png", "", "/a.png"),
        ] {
            assert_eq!(rel(path, base), want, "{path} {base}");
            if !is_rel(path) && !base.is_empty() {
                assert_eq!(abs(&rel(path, base), base).0, path);
            }
        }
        if cfg!(windows) {
            assert_eq!(rel("D:/a.png", "C:/x.blend"), "D:/a.png");
            assert_eq!(rel("c:\\Work\\a.png", "C:/work/x/y.blend"), "//../a.png");
            assert_eq!(to_native("//../a/b.png"), "//..\\a\\b.png");
        }
    }

    #[test]
    fn extensions_and_sequences() {
        for (path, want) in [
            ("a.png", Some(".png")),
            ("a.b/c", None),
            (".hidden", None),
            ("..a.b", Some(".b")),
            ("dir\\a.tar.gz", Some(".gz")),
            ("...", None),
            ("", None),
        ] {
            assert_eq!(extension(path), want, "{path}");
        }
        let s = sequence_decode("/a12/frame_0042b.png");
        assert_eq!(s, Sequence { head: "/a12/frame_", tail: "b.png", digits: 4, number: 42 });
        assert_eq!(sequence_encode(s.head, s.tail, s.digits, 7), "/a12/frame_0007b.png");
        assert_eq!(sequence_decode("/a12/b.png"), Sequence { head: "/a12/b", tail: ".png", digits: 0, number: 0 });
        assert_eq!(sequence_decode("99999999999.png").digits, 0);
    }

    #[test]
    fn frames() {
        for (path, start, end, digits, want) in [
            ("#", 1, 2, 0, "1-2"),
            ("##", 1, 2, 0, "01-02"),
            ("##", 1000, 2000, 0, "1000-2000"),
            ("###", 8, 9, 0, "008-009"),
            ("a", 1, 2, 3, "a001-002"),
        ] {
            assert_eq!(frame_range(path, start, end, digits).as_deref(), Some(want));
        }
        assert_eq!(frame("test_##_###.png", 123, 0).as_deref(), Some("test_##_123.png"));
        assert_eq!((frame("a##", -5, 0).as_deref(), frame("a#/b", 5, 0)), (Some("a-05"), None));
        for (path, has) in
            [("a#", true), ("####.abc#", true), ("path#/to#/chars#/$.h", false), ("..\\d\\path#/n.h", false)]
        {
            assert_eq!(has_frame_chars(path), has, "{path}");
        }
    }
}
