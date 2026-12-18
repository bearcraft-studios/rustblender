// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After read_file_dna and the struct conversion in read_struct of
// source/blender/blenloader/intern/readfile.cc (v5.3.1).

//! Blocks read as the current DNA structs (crate `dna`).
//!
//! A block written with the current layout is borrowed in place; one written by another version
//! is rebuilt in the current layout first, member by member, as the original does when it reads
//! every block (`DNA_struct_reconstruct`). Versioning of the values themselves comes after.

use crate::{BlendFile, BlockRef, versioning_dna};
use dna::DnaStruct;
use makesdna::genfile::{Compare, Reconstruct};
use std::borrow::Cow;

/// `atoi` on the four characters of `FileGlobal.subvstr`.
fn atoi(s: &[u8]) -> i32 {
    let s = s.iter().skip_while(|c| c.is_ascii_whitespace());
    let mut neg = false;
    let mut v: i32 = 0;
    for (i, &c) in s.enumerate() {
        match c {
            b'-' if i == 0 => neg = true,
            b'+' if i == 0 => {}
            b'0'..=b'9' => v = v.saturating_mul(10).saturating_add(i32::from(c - b'0')),
            _ => break,
        }
    }
    if neg { -v } else { v }
}

impl BlendFile {
    /// The file's subversion, read from the first four characters of its `GLOB` block as the
    /// original does before the SDNA is decoded (0 up to 2.42 and when there is none).
    #[must_use]
    pub fn subversion(&self) -> i32 {
        if self.header.version <= 242 {
            return 0;
        }
        self.blocks()
            .iter()
            .enumerate()
            .filter(|(_, b)| &b.code == b"GLOB")
            .filter_map(|(i, _)| self.block(i as u32))
            .filter_map(|b| b.data().get(..4).map(atoi))
            .next_back()
            .unwrap_or(0)
    }

    /// How this file's structs compare with the current DNA and how to rebuild them in its
    /// layout: the file's SDNA after the renames for old versions (`blo_do_versions_dna`).
    /// `None` without a current DNA (the generated structs are missing).
    #[must_use]
    pub fn reconstruct(&self) -> Option<&Reconstruct> {
        self.reconstruct
            .get_or_init(|| {
                let current = dna::current()?;
                let mut sdna = self.sdna.clone();
                versioning_dna::do_versions_dna(&mut sdna, self.header.version, self.subversion());
                Some(Reconstruct::new(&sdna, current))
            })
            .as_ref()
    }
}

impl<'a> BlockRef<'a> {
    /// The block's structs as the current DNA struct `T`: borrowed when the file stores `T` in
    /// the current layout and the data is aligned for it, else rebuilt in the current layout.
    /// `None` when the block doesn't hold a `T` (or `T` no longer exists in the file's sense).
    #[must_use]
    pub fn typed<T: DnaStruct>(&self) -> Option<Cow<'a, [T]>> {
        let b = self.bhead();
        let plan = self.file.reconstruct()?;
        let old = b.sdna_index as usize;
        if (*plan.new_index.get(old)?)? != T::SDNA_INDEX {
            return None;
        }
        let data = self.data();
        match plan.compare.get(old)? {
            Compare::Equal => {
                let size = size_of::<T>();
                let n = b.nr.min(data.len() / size.max(1));
                let bytes = data.get(..n * size)?;
                Some(match bytemuck::try_cast_slice::<u8, T>(bytes) {
                    Ok(s) => Cow::Borrowed(s),
                    Err(_) => Cow::Owned(bytemuck::pod_collect_to_vec(bytes)),
                })
            }
            Compare::NotEqual => {
                let v = plan.reconstruct(old, b.nr, data)?;
                Some(Cow::Owned(bytemuck::pod_collect_to_vec(&v)))
            }
            Compare::Removed => None,
        }
    }

    /// The block's first struct as `T` (a copy).
    #[must_use]
    pub fn typed_first<T: DnaStruct>(&self) -> Option<T> {
        self.typed::<T>()?.first().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::atoi;

    #[test]
    fn subversion_strings() {
        assert_eq!(atoi(b"  31"), 31);
        assert_eq!(atoi(b"   5"), 5);
        assert_eq!(atoi(b"12ab"), 12);
        assert_eq!(atoi(b""), 0);
    }
}
