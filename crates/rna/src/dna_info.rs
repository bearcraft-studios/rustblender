// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from rna_find_sdna_member and rna_default_data of
// source/blender/makesrna/intern/rna_define.cc (v5.3.1).

//! DNA members by the names the code uses, with their default values.

use crate::dna_renames::MEMBER_RENAMES;
use makesdna::{Member, Sdna};
use rustc_hash::FxHashMap;
use std::sync::LazyLock;

/// The default values of the DNA structs: what a new struct holds, as bytes.
pub struct DnaInfo {
    sdna: &'static Sdna,
    /// Struct indices by the name in the code.
    by_name: FxHashMap<&'static str, usize>,
    names: Vec<&'static str>,
    /// SDNA type index to struct index (0 for other types).
    struct_of_type: Vec<usize>,
    /// (struct index, member in the code) to the member's stored name.
    renames: FxHashMap<(usize, &'static str), &'static str>,
    /// (struct index, stored member) to the member's name in the code.
    aliases: FxHashMap<(usize, &'static str), &'static str>,
    defaults: FxHashMap<usize, Vec<u8>>,
}

/// A member found by path (`PropertyDefRNA`'s DNA part).
#[derive(Clone, Copy, Debug)]
pub struct FoundMember {
    /// The struct the member is in.
    pub struct_index: usize,
    pub member: &'static Member,
    /// The array length, or 0 when the path goes on after the member's name with an index.
    pub array_length: i32,
    pub pointer_level: i32,
    /// The struct whose default holds the member's, and the offset there.
    pub default: (u32, u32),
}

static INFO: LazyLock<Option<DnaInfo>> = LazyLock::new(DnaInfo::load);

fn le<const N: usize>(b: &[u8], at: usize) -> Option<[u8; N]> {
    b.get(at..at + N)?.try_into().ok()
}

impl DnaInfo {
    /// The current DNA; `None` only without one built in.
    #[must_use]
    pub fn get() -> Option<&'static DnaInfo> {
        INFO.as_ref()
    }

    fn load() -> Option<DnaInfo> {
        let sdna = dna::current()?;
        let mut names = vec![""];
        names.extend(dna::STRUCT_NAMES);
        let by_name: FxHashMap<_, _> = names.iter().enumerate().skip(1).map(|(i, &n)| (n, i)).collect();
        let mut struct_of_type = Vec::new();
        for (i, st) in sdna.structs.iter().enumerate() {
            if st.type_index >= struct_of_type.len() {
                struct_of_type.resize(st.type_index + 1, 0);
            }
            if let Some(t) = struct_of_type.get_mut(st.type_index) {
                *t = i;
            }
        }
        let mut renames = FxHashMap::default();
        let mut aliases = FxHashMap::default();
        for &(st, new, old) in MEMBER_RENAMES {
            if let Some(&i) = by_name.get(st) {
                renames.insert((i, new), old);
                aliases.insert((i, old), new);
            }
        }
        let mut defaults = FxHashMap::default();
        let bytes: &[u8] = include_bytes!("dna_defaults.bin");
        let mut at = 0;
        while at < bytes.len() {
            let index = usize::from(u16::from_le_bytes(le(bytes, at)?));
            let count = u32::from_le_bytes(le(bytes, at + 2)?);
            at += 6;
            let mut data = vec![0; sdna.structs.get(index)?.size];
            for _ in 0..count {
                let offset = u32::from_le_bytes(le(bytes, at)?) as usize;
                let len = usize::from(u16::from_le_bytes(le(bytes, at + 4)?));
                at += 6;
                data.get_mut(offset..offset + len)?.copy_from_slice(bytes.get(at..at + len)?);
                at += len;
            }
            defaults.insert(index, data);
        }
        Some(DnaInfo { sdna, by_name, names, struct_of_type, renames, aliases, defaults })
    }

    #[must_use]
    pub fn sdna(&self) -> &'static Sdna {
        self.sdna
    }

    #[must_use]
    pub fn struct_index(&self, name: &str) -> Option<usize> {
        self.by_name.get(name).copied()
    }

    /// A struct's name in the code.
    #[must_use]
    pub fn struct_name(&self, index: usize) -> &'static str {
        self.names.get(index).copied().unwrap_or("")
    }

    /// The name in the code of a member's type.
    #[must_use]
    pub fn type_name(&self, member: &Member) -> &'static str {
        match self.member_struct(member) {
            Some(i) => self.struct_name(i),
            None => self.sdna.type_name(member.type_index),
        }
    }

    /// The SDNA struct a member's type is.
    #[must_use]
    pub fn member_struct(&self, member: &Member) -> Option<usize> {
        self.struct_of_type.get(member.type_index).copied().filter(|&i| i > 0)
    }

    /// The bytes of a new struct; `None` when they are all zero.
    #[must_use]
    pub fn default_bytes(&self, index: usize) -> Option<&[u8]> {
        self.defaults.get(&index).map(Vec::as_slice)
    }

    /// `len` default bytes at a place [`FoundMember::default`] names.
    #[must_use]
    pub fn default_at(&self, (index, offset): (u32, u32), len: usize) -> Vec<u8> {
        let mut out = vec![0; len];
        if let Some(d) = self.default_bytes(index as usize).and_then(|d| d.get(offset as usize..)) {
            for (o, b) in out.iter_mut().zip(d) {
                *o = *b;
            }
        }
        out
    }

    /// `rna_find_sdna_member`: the member a path like `r.engine` or `ed->seqbasep` names, from a
    /// struct (by its name in the code).
    ///
    /// As the original: a struct named in the path that doesn't have the next member still counts
    /// as found, with the DNA type left empty, so `Err(true)`; `Err(false)` is not found.
    pub fn find_member(
        &'static self,
        structname: &str,
        path: &str,
        base_default: Option<(u32, u32)>,
    ) -> Result<FoundMember, bool> {
        let index = self.struct_index(structname).ok_or(false)?;
        let st = self.sdna.structs.get(index).ok_or(false)?;
        // Only a whole name can match: what follows it must be nothing, `[`, `.` or `->`.
        let end = path.find(['[', '.', '-']).unwrap_or(path.len());
        let (name, rest) = path.split_at(end);
        let stored = match self.renames.get(&(index, name)) {
            Some(s) => s,
            // A stored name that the code has given up isn't a name of the code.
            None if self.aliases.contains_key(&(index, name)) => return Err(false),
            None => name,
        };
        let member = st.member(stored).ok_or(false)?;
        let offset = member.offset as u32;
        let default = base_default.map_or((index as u32, offset), |(s, o)| (s, o + offset));
        if rest.is_empty() || rest.starts_with('[') {
            return Ok(FoundMember {
                struct_index: index,
                member,
                array_length: if rest.is_empty() { member.array_len as i32 } else { 0 },
                pointer_level: member.full_name.bytes().take_while(|&b| b == b'*').count() as i32,
                default,
            });
        }
        let found = if let Some(rest) = rest.strip_prefix('.') {
            self.find_member(self.type_name(member), rest, Some(default))
        } else if let Some(rest) = rest.strip_prefix("->") {
            self.find_member(self.type_name(member), rest, None)
        } else {
            return Err(false);
        };
        found.map_err(|_| true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f32_at(info: &DnaInfo, m: &FoundMember) -> f32 {
        f32::from_le_bytes(info.default_at(m.default, 4).try_into().unwrap())
    }

    #[test]
    fn members_by_the_names_of_the_code() {
        let info = DnaInfo::get().unwrap();
        // `Object.size` in files is `scale` in the code, and `Lamp` is `Light`.
        let m = info.find_member("Object", "scale", None).unwrap();
        assert_eq!((m.member.name.as_str(), m.array_length), ("size", 3));
        assert!(info.find_member("Object", "size", None).is_err());
        assert!(info.find_member("Light", "energy", None).is_ok());
        assert!(info.find_member("Lamp", "energy", None).is_err());
        // Through a struct, a pointer and an array element.
        let m = info.find_member("Scene", "r.xsch", None).unwrap();
        assert_eq!(info.type_name(m.member), "int");
        let m = info.find_member("Scene", "ed->seqbase", None).unwrap();
        assert_eq!(info.type_name(m.member), "ListBase");
        assert_eq!(info.find_member("Object", "loc[1]", None).unwrap().array_length, 0);
        assert_eq!(info.find_member("Scene", "r.nothing", None).err(), Some(true));
        assert_eq!(info.find_member("Scene", "nothing", None).err(), Some(false));
    }

    #[test]
    fn defaults_of_the_headers() {
        let info = DnaInfo::get().unwrap();
        let lens = info.find_member("Camera", "lens", None).unwrap();
        assert_eq!(f32_at(info, &lens), 50.0);
        let scale = info.find_member("Object", "scale", None).unwrap();
        assert_eq!(f32_at(info, &scale), 1.0);
        let fps = info.find_member("Scene", "r.frs_sec", None).unwrap();
        assert_eq!(info.default_at(fps.default, 2), [24, 0]);
    }
}
