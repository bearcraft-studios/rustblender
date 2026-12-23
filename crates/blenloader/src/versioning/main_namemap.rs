// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `namemap_get_name` and `id_name_final_build` of
// source/blender/blenkernel/intern/main_namemap.cc (v5.3.1).

//! Names for new IDs. Unlike other names (`BLI_uniquename_cb`), a taken one gets the smallest
//! number that no ID of that base name has, not the next after its own: `Foo.005` becomes `Foo.001`.

use super::attributes::split_name_number;
use crate::bmain::Main;
use rustc_hash::FxHashSet;

/// `MAX_ID_NAME - 2`: with the NUL.
const MAX_NAME: usize = 256;
/// `UniqueName_Value::max_exact_tracking`: larger numbers are only known by the largest.
const MAX_EXACT_TRACKING: i32 = 1023;

/// `get_smallest_unused` among the names of a base name.
fn smallest_unused(taken: &[String], base: &str) -> i32 {
    let of_base = taken.iter().map(|t| split_name_number(t, '.')).filter(|(b, _)| *b == base).map(|(_, n)| n);
    let used: FxHashSet<i32> = of_base.collect();
    let free = (1..=MAX_EXACT_TRACKING).find(|n| !used.contains(n));
    free.unwrap_or_else(|| used.iter().max().map_or(1, |m| m.saturating_add(1)))
}

/// `name`, or the name the original gives instead when it is among `taken`.
pub(super) fn unique_name_among(taken: &[String], name: &str) -> String {
    let mut name = name.to_owned();
    while taken.contains(&name) {
        let (base, _) = split_name_number(&name, '.');
        let numbered = format!("{base}.{:03}", smallest_unused(taken, base));
        if numbered.len() < MAX_NAME {
            return numbered;
        }
        // Too long: a character less, which can be free without a number.
        let mut shorter = base.to_owned();
        shorter.pop();
        name = shorter;
    }
    name
}

/// `BKE_main_namemap_get_unique_name` for a new ID of this file.
pub(super) fn unique_id_name(main: &Main<'_>, code: [u8; 2], name: &str) -> String {
    let taken: Vec<String> = main.ids(code).into_iter().filter_map(|i| main.local_id_name(i)).collect();
    unique_name_among(&taken, name)
}

#[cfg(test)]
mod tests {
    use super::unique_name_among;

    #[test]
    fn taken_names_get_the_smallest_free_number() {
        let names = |n: &[&str]| n.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        for (taken, name, new) in [
            (&["Foo.005"][..], "Foo.005", "Foo.001"),
            (&["Foo.005", "Foo", "Foo.001", "Foo.003"], "Foo.005", "Foo.002"),
            (&["Foo.005"], "Foo", "Foo"),
            (&["Foo"], "Foo", "Foo.001"),
            // Written otherwise, the same number.
            (&["Foo", "Foo.1"], "Foo", "Foo.002"),
            (&["foo.001", "Foo"], "Foo", "Foo.001"),
        ] {
            assert_eq!(unique_name_among(&names(taken), name), new, "{name} among {taken:?}");
        }
        let long = "x".repeat(255);
        assert_eq!(unique_name_among(&names(&[&long]), &long), "x".repeat(254));
    }
}
