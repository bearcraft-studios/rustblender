// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib: BLI_map.hh, BLI_hash_tables.hh, BLI_probing_strategies.hh and
// BLI_hash.hh (v5.3.1), as far as the order of the keys goes.

//! The order the original's hash tables have their keys in, for where it shows in what is made.

/// The order the original's `Map` and `Set` give their keys back in: for each place in the table the number
/// of the key there. `hashes` are the keys' in the order they were added, after room for
/// `reserved` was made.
#[must_use]
pub fn map_order(hashes: &[u64], reserved: usize) -> Vec<usize> {
    const EMPTY: usize = usize::MAX;
    let mut table = vec![EMPTY; (2 * reserved).next_power_of_two()];
    let insert = |table: &mut [usize], i: usize| {
        let Some(&hash) = hashes.get(i) else { return };
        let mask = table.len() as u64 - 1;
        // `PythonProbingStrategy`.
        let (mut at, mut perturb) = (hash, hash);
        loop {
            if let Some(slot @ &mut EMPTY) = table.get_mut((at & mask) as usize) {
                *slot = i;
                return;
            }
            perturb >>= 5;
            at = at.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb);
        }
    };
    for i in 0..hashes.len() {
        // Half full it grows, and the keys go into the new table in the order of the old one.
        if 2 * i >= table.len() {
            let old = std::mem::take(&mut table);
            table = vec![EMPTY; 2 * old.len()];
            old.into_iter().filter(|&i| i != EMPTY).for_each(|i| insert(&mut table, i));
        }
        insert(&mut table, i);
    }
    table.retain(|&i| i != EMPTY);
    table
}

/// `get_default_hash` of two numbers.
#[must_use]
pub fn hash_pair(a: i32, b: i32) -> u64 {
    i64::from(a).cast_unsigned() ^ 19_349_669_u64.wrapping_mul(i64::from(b).cast_unsigned())
}
