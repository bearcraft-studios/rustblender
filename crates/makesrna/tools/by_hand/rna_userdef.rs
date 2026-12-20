// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_userdef.cc (v5.3.1) by hand; tools/convert.py puts it in
// src/define/rna_userdef.rs.

/// `max_memory_in_megabytes_int`: the most memory a 64-bit program can use, in megabytes, as far
/// as an int holds it.
fn max_memory_in_megabytes_int() -> i32 {
    let limit_bytes: u64 = 1 << (size_of::<[u64; 8]>() - 1);
    i32::try_from(limit_bytes >> 20).unwrap_or(i32::MAX)
}
