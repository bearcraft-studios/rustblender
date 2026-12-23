// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After the read path of source/blender/blenloader/intern/readfile.cc (`read_struct`: every
// block rebuilt in the current DNA) and the version numbers of
// source/blender/blenkernel/BKE_blender_version.h (v5.3.1).

//! An old file's blocks in the current DNA, ready to be written as a current file.
//!
//! The same blocks, each struct rebuilt in the current layout, their values as they were. What
//! reading resets and versioning (the `versioning_*` steps) changes follows in
//! [`crate::versioning::read_file`], which is how a program opens a file; written out with the
//! current version numbers, the file opens in the original with nothing left to convert.

use crate::writefile::BlockOut;
use crate::{BlendError, BlendFile, Compare, Header};
use std::borrow::Cow;

/// `BLENDER_FILE_VERSION`.
pub const FILE_VERSION: u32 = 503;
/// `BLENDER_FILE_SUBVERSION`.
pub const FILE_SUBVERSION: i16 = 31;
/// `BLENDER_FILE_MIN_VERSION`.
pub const FILE_MIN_VERSION: i16 = 405;
/// `BLENDER_FILE_MIN_SUBVERSION`.
pub const FILE_MIN_SUBVERSION: i16 = 85;

/// The header of a current file (`BLENDER17-01v0503`).
#[must_use]
pub fn current_header() -> Header {
    Header { pointer_size: 8, version: FILE_VERSION, format_version: 1, size: 17 }
}

/// Sets the version numbers in a `FileGlobal` (current layout), as `write_global` does.
fn set_global_versions(data: &mut [u8], sdna: &makesdna::Sdna) {
    let Some(st) = sdna.struct_by_name("FileGlobal") else { return };
    let mut put = |member: &str, bytes: &[u8]| {
        if let Some(m) = st.member(member)
            && let Some(d) = data.get_mut(m.offset..m.offset + bytes.len().min(m.size))
        {
            d.copy_from_slice(bytes.get(..d.len()).unwrap_or(&[]));
        }
    };
    put("subvstr", format!("{FILE_SUBVERSION:4}").as_bytes());
    put("subversion", &FILE_SUBVERSION.to_le_bytes());
    put("minversion", &FILE_MIN_VERSION.to_le_bytes());
    put("minsubversion", &FILE_MIN_SUBVERSION.to_le_bytes());
}

/// Counts of what [`upgraded_blocks`] did.
#[derive(Debug, Clone, Copy, Default)]
pub struct UpgradeStats {
    /// Blocks whose struct had the current layout already.
    pub equal: usize,
    /// Blocks rebuilt in the current layout.
    pub rebuilt: usize,
    /// Blocks dropped: their struct no longer exists.
    pub removed: usize,
    /// Raw data blocks, copied.
    pub raw: usize,
}

/// Every block of `file` in the current DNA: struct indices renumbered, structs rebuilt where
/// the layout changed, removed structs dropped, the current SDNA in place of the file's, and the
/// `GLOB` block carrying the current version numbers. Values are not versioned.
pub fn upgraded_blocks(file: &BlendFile) -> Result<(Vec<BlockOut<'_>>, UpgradeStats), BlendError> {
    let plan = file.reconstruct().ok_or_else(|| BlendError::Unsupported("no current DNA built in".into()))?;
    let current = dna::current().ok_or_else(|| BlendError::Unsupported("no current DNA built in".into()))?;
    let mut stats = UpgradeStats::default();
    let mut out = Vec::with_capacity(file.blocks().len());
    for (i, b) in file.blocks().iter().enumerate() {
        let Some(r) = file.block(i as u32) else { continue };
        if &b.code == b"DNA1" {
            out.push(BlockOut { code: b.code, sdna_index: 0, old: b.old, nr: 1, data: Cow::Borrowed(dna::SDNA) });
            continue;
        }
        let old = b.sdna_index as usize;
        // Struct 0 is raw data, written and read without a struct.
        if old == 0 {
            stats.raw += 1;
            out.push(BlockOut { code: b.code, sdna_index: 0, old: b.old, nr: b.nr, data: Cow::Borrowed(r.data()) });
            continue;
        }
        let (Some(&compare), Some(&new_index)) = (plan.compare.get(old), plan.new_index.get(old)) else { continue };
        let Some(new_index) = new_index.filter(|_| compare != Compare::Removed) else {
            stats.removed += 1;
            continue;
        };
        // The structs the block's data really holds (a damaged header can claim more).
        let old_size = file.sdna.structs.get(old).map_or(0, |s| s.size);
        let nr = r.data().len().checked_div(old_size).map_or(0, |held| b.nr.min(held));
        let mut data = if compare == Compare::Equal {
            stats.equal += 1;
            Cow::Borrowed(r.data())
        } else {
            stats.rebuilt += 1;
            match plan.reconstruct(old, nr, r.data()) {
                Some(v) => Cow::Owned(v),
                None => continue,
            }
        };
        if &b.code == b"GLOB" {
            set_global_versions(data.to_mut(), current);
        }
        out.push(BlockOut { code: b.code, sdna_index: new_index as u32, old: b.old, nr, data });
    }
    Ok((out, stats))
}
