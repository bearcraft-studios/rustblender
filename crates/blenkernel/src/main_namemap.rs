// SPDX-FileCopyrightText: 2022-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/main_namemap.cc and, of intern/lib_id.cc, the new name and
// the place in the list of an ID (BKE_id_new_name_validate, id_sort_by_name) (v5.3.1). The original
// keeps its map with the Main; here it is made of the names each time, so names are only added to it and
// what takes them out isn't there.

//! The names of IDs: which are free, and where an ID stands in its list.

use blenlib::string_utils::split_name_number;
use rustc_hash::{FxHashMap, FxHashSet};

/// The longest name of an ID, with the ending zero (`MAX_ID_NAME - 2`).
pub const MAX_ID_NAME: usize = 256;
/// The suffix number never goes beyond 1 billion.
const MAX_NUMBER: i32 = 999_999_999;

/// `UniqueName_Value`: the numbers used after a base name.
#[derive(Default)]
struct UniqueNameValue {
    max_value_in_use: Option<i32>,
    mask: Vec<bool>,
}

impl UniqueNameValue {
    const MAX_EXACT_TRACKING: usize = 1023;

    fn mark_used(&mut self, number: i32) {
        if let Some(n) = usize::try_from(number).ok().filter(|n| *n <= Self::MAX_EXACT_TRACKING) {
            if self.mask.len() <= n {
                self.mask.resize(n + 1, false);
            }
            if let Some(m) = self.mask.get_mut(n) {
                *m = true;
            }
        }
        if number <= MAX_NUMBER {
            self.max_value_in_use = Some(self.max_value_in_use.map_or(number, |m| m.max(number)));
        }
    }

    /// The smallest free number above 0 as far as they are kept one by one, else the one after the highest.
    fn smallest_unused(&self) -> Option<i32> {
        if self.mask.len() < 2 {
            return Some(1);
        }
        let free = self.mask.iter().skip(1).position(|used| !used).map(|i| i + 1);
        if let Some(n) = free.or_else(|| Some(self.mask.len()).filter(|n| *n <= Self::MAX_EXACT_TRACKING)) {
            return i32::try_from(n).ok();
        }
        self.max_value_in_use.map_or(Some(1), |m| (m < MAX_NUMBER).then_some(m + 1))
    }
}

/// `UniqueName_TypeMap`: the names of the IDs of one type and library.
#[derive(Default)]
struct NameMap<'a> {
    full_names: FxHashSet<&'a str>,
    base_name_to_num_suffix: FxHashMap<&'a str, UniqueNameValue>,
}

impl NameMap<'_> {
    fn has_numbers_left(&self, base: &str) -> bool {
        self.base_name_to_num_suffix.get(base).is_none_or(|v| v.max_value_in_use.unwrap_or(0) < MAX_NUMBER)
    }

    /// `id_name_final_build`: the name with its number, or another base name to look for a number for.
    fn final_name(&self, base: &str, number: Option<i32>) -> Result<String, String> {
        if let Some(number) = number {
            let name = format!("{base}.{number:03}");
            if name.len() < MAX_ID_NAME {
                return Ok(name);
            }
        }
        // A long base name is made shorter by a character until there are numbers for it.
        let mut name = base.to_owned();
        while name.len() > 8 {
            name.pop();
            if self.has_numbers_left(&name) {
                return Err(name);
            }
        }
        // Else a number is added to it.
        let mut suffix = 1u64;
        loop {
            let new = format!("{name}_{suffix:03}");
            if self.has_numbers_left(&new) {
                return Err(new);
            }
            suffix += 1;
        }
    }
}

/// `BKE_main_namemap_get_unique_name`: `name`, or the nearest to it none of `others` has.
#[must_use]
pub fn unique_name<'a>(name: &str, others: impl Iterator<Item = &'a str>) -> String {
    let mut map = NameMap::default();
    for other in others {
        if map.full_names.insert(other) {
            let (base, number) = split_name_number(other, '.');
            map.base_name_to_num_suffix.entry(base).or_default().mark_used(number);
        }
    }
    let mut name = name.to_owned();
    while map.full_names.contains(name.as_str()) {
        let (base, _) = split_name_number(&name, '.');
        let number = map.base_name_to_num_suffix.get(base).map_or(Some(1), UniqueNameValue::smallest_unused);
        match map.final_name(base, number) {
            Ok(done) => return done,
            Err(other_base) => name = other_base,
        }
    }
    name
}

/// The name `BKE_id_new_name_validate` looks for: as much of `name` as fits, without what isn't UTF-8, or
/// that of the type for none.
#[must_use]
pub fn valid_name(name: &[u8], type_name: &str) -> String {
    if name.is_empty() {
        return type_name.to_owned();
    }
    name.get(..MAX_ID_NAME - 1).unwrap_or(name).utf8_chunks().map(|c| c.valid()).collect()
}

/// An ID in its list, as sorting looks at it: which library it is from, and its name.
#[derive(Clone, Copy)]
pub struct Listed<'a, L> {
    pub lib: L,
    pub name: &'a [u8],
}

/// `id_sort_by_name`: before which of `list` (which `id` isn't in) it comes; the length is the end.
#[must_use]
pub fn sorted_place<L: PartialEq + Copy>(list: &[Listed<'_, L>], id: Listed<'_, L>, is_linked: bool) -> usize {
    /// `ID_SORT_STEP_SIZE`.
    const STEP: usize = 512;
    let is_greater = |other: &[u8]| {
        let lower = |n: &[u8]| n.to_ascii_lowercase();
        lower(other) > lower(id.name)
    };
    // Backwards by steps until one starts with a name that isn't greater. The IDs of a library stand together.
    let Some(last) = list.iter().rposition(|o| o.lib == id.lib) else {
        return if is_linked { list.len() } else { 0 };
    };
    let start = list.iter().take(last).rposition(|o| o.lib != id.lib).map_or(0, |i| i + 1);
    let mut end = last + 1;
    loop {
        let begin = end.saturating_sub(STEP).max(start);
        let step = list.get(begin..end).unwrap_or(&[]);
        let is_whole = step.len() == STEP;
        if is_whole && step.first().is_some_and(|o| is_greater(o.name)) && begin > start {
            end = begin;
            continue;
        }
        // Then forwards within that step.
        return step.iter().position(|o| is_greater(o.name)).map_or(end, |i| begin + i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_taken_name_gets_the_smallest_free_number() {
        let names = ["Cube", "Cube.001", "Cube.003", "Cube.2000", "A.1", "Long"];
        let of = |n: &str| unique_name(n, names.into_iter());
        assert_eq!(
            [of("Cube"), of("Cube.001"), of("New"), of("Cube.002")],
            ["Cube.002", "Cube.002", "New", "Cube.002"]
        );
        // `A.1` uses number 1 of `A`.
        assert_eq!([of("A"), of("A.1")], ["A", "A.002"]);
        let long = "ü".repeat(127);
        let shorter = unique_name(&long, [long.as_str()].into_iter());
        assert_eq!(shorter, "ü".repeat(126));
        let both = [long.as_str(), shorter.as_str()];
        assert_eq!(unique_name(&long, both.into_iter()), "ü".repeat(125));
    }

    #[test]
    fn names_are_cut_and_made_valid() {
        assert_eq!(valid_name(b"", "Mesh"), "Mesh");
        assert_eq!(valid_name(b"a\xffb\xc3", "Mesh"), "ab");
        assert_eq!(valid_name("ü".repeat(200).as_bytes(), "Mesh"), "ü".repeat(127));
    }

    #[test]
    fn ids_are_sorted_within_their_library() {
        let listed = |lib: u8, name: &'static str| Listed { lib, name: name.as_bytes() };
        let list = [listed(0, "OBa"), listed(0, "OBC"), listed(0, "OBe"), listed(1, "OBb"), listed(1, "OBd")];
        let place = |lib, name| sorted_place(&list, listed(lib, name), lib != 0);
        assert_eq!([place(0, "OBA"), place(0, "OBb"), place(0, "OBz"), place(1, "OBa")], [1, 1, 3, 3]);
        assert_eq!([place(1, "OBz"), place(2, "OBa")], [5, 5]);
        let numbers: Vec<String> = (0..2000).map(|i| format!("OB{i:05}")).collect();
        let many: Vec<_> = numbers.iter().map(|n| Listed { lib: 0, name: n.as_bytes() }).collect();
        assert_eq!(sorted_place(&many, listed(0, "OB00700x"), false), 701);
        assert_eq!(sorted_place(&many, listed(0, "OB"), false), 0);
    }
}
