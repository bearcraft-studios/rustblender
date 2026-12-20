// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/intern/dna_genfile.cc (v5.3.1): comparing a file's SDNA
// with the current one (`DNA_struct_get_compareflags`), the reconstruct steps
// (`DNA_reconstruct_info_create`) and running them (`DNA_struct_reconstruct`), the primitive and
// pointer casts, and patching an old SDNA's names before that (`DNA_sdna_patch_struct_by_name`,
// `DNA_sdna_patch_struct_member_by_name`).

//! Reading structs written with another version's layout.
//!
//! A file's struct is used as it is when its layout equals the current one. Otherwise it is
//! rebuilt member by member, matched by name: same members copied, numbers cast to the new type,
//! pointers widened or narrowed, nested structs rebuilt the same way, new members left zero.

use crate::{Sdna, Struct};
use std::collections::HashMap;

/// `eSDNA_StructCompare`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compare {
    /// The struct no longer exists in the current DNA.
    Removed,
    Equal,
    NotEqual,
}

/// `eSDNA_Type`: built-in types are the first type indices of every SDNA.
const TYPE_CHAR: usize = 0;
const TYPE_UCHAR: usize = 1;
const TYPE_SHORT: usize = 2;
const TYPE_USHORT: usize = 3;
const TYPE_INT: usize = 4;
const TYPE_FLOAT: usize = 7;
const TYPE_DOUBLE: usize = 8;
const TYPE_INT64: usize = 9;
const TYPE_UINT64: usize = 10;
const TYPE_INT8: usize = 12;

/// `DNA_elem_type_size`.
fn elem_type_size(t: usize) -> Option<usize> {
    match t {
        TYPE_CHAR | TYPE_UCHAR | TYPE_INT8 => Some(1),
        TYPE_SHORT | TYPE_USHORT => Some(2),
        TYPE_INT | TYPE_FLOAT => Some(4),
        TYPE_DOUBLE | TYPE_INT64 | TYPE_UINT64 => Some(8),
        _ => None,
    }
}

/// `elem_streq`: names equal, ignoring any array size. (Kept as the reference the faster
/// [`streq_key`] is tested against.)
#[cfg(test)]
fn elem_streq(name: &str, oname: &str) -> bool {
    for (a, b) in name.bytes().zip(oname.bytes()) {
        if a != b {
            return false;
        }
        if a == b'[' || b == b'[' {
            return true;
        }
    }
    name.len() == oname.len()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Category {
    Pointer,
    Struct,
    Primitive,
}

/// `get_struct_member_category`.
fn category(sdna: &Sdna, m: &crate::Member) -> Category {
    if m.is_pointer {
        Category::Pointer
    } else if sdna.struct_for_type(m.type_index).is_some() {
        Category::Struct
    } else {
        Category::Primitive
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Flag {
    Unknown,
    InProgress,
    Done(Compare),
}

/// `set_compare_flags_for_struct`.
fn set_compare_flag(old: &Sdna, new: &Sdna, flags: &mut [Flag], i: usize) -> Compare {
    match flags.get(i) {
        Some(Flag::Done(c)) => return *c,
        // A struct holding itself by value only happens in a damaged SDNA.
        Some(Flag::InProgress) | None => return Compare::NotEqual,
        Some(Flag::Unknown) => {}
    }
    let Some(old_struct) = old.structs.get(i) else { return Compare::NotEqual };
    let Some(new_struct) = new.struct_by_name(&old_struct.name) else {
        if let Some(f) = flags.get_mut(i) {
            *f = Flag::Done(Compare::Removed);
        }
        return Compare::Removed;
    };
    if let Some(f) = flags.get_mut(i) {
        *f = Flag::InProgress;
    }
    let result = compare_members(old, new, flags, old_struct, new_struct);
    if let Some(f) = flags.get_mut(i) {
        *f = Flag::Done(result);
    }
    result
}

fn compare_members(old: &Sdna, new: &Sdna, flags: &mut [Flag], os: &Struct, ns: &Struct) -> Compare {
    if os.members.len() != ns.members.len() || os.size != ns.size {
        return Compare::NotEqual;
    }
    for (om, nm) in os.members.iter().zip(&ns.members) {
        if old.type_name(om.type_index) != new.type_name(nm.type_index) || om.full_name != nm.full_name {
            return Compare::NotEqual;
        }
        if om.is_pointer {
            if old.pointer_size != new.pointer_size {
                return Compare::NotEqual;
            }
        } else if let Some(sub) = old.struct_index_by_name(old.type_name(om.type_index))
            && set_compare_flag(old, new, flags, sub) != Compare::Equal
        {
            return Compare::NotEqual;
        }
    }
    Compare::Equal
}

/// `DNA_struct_get_compareflags`: per struct of `old`, how it compares with `new`.
#[must_use]
pub fn compare_flags(old: &Sdna, new: &Sdna) -> Vec<Compare> {
    let mut flags = vec![Flag::Unknown; old.structs.len()];
    for i in 0..old.structs.len() {
        set_compare_flag(old, new, &mut flags, i);
    }
    let mut out: Vec<Compare> =
        flags.into_iter().map(|f| if let Flag::Done(c) = f { c } else { Compare::NotEqual }).collect();
    // Struct 0 is raw data (`raw_data`, earlier `Link`): always equal by definition.
    if let Some(first) = out.first_mut() {
        *first = Compare::Equal;
    }
    out
}

/// `ReconstructStep`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Memcpy { old_offset: usize, new_offset: usize, size: usize },
    CastPrimitive { old_offset: usize, new_offset: usize, array_len: usize, old_type: usize, new_type: usize },
    CastPointerTo32 { old_offset: usize, new_offset: usize, array_len: usize },
    CastPointerTo64 { old_offset: usize, new_offset: usize, array_len: usize },
    Substruct { old_offset: usize, new_offset: usize, array_len: usize, old_struct: usize, new_struct: usize },
}

/// `DNA_ReconstructInfo`: what it takes to rebuild each struct of a file in the current layout.
/// Holds no reference to either SDNA, so a file can keep it.
#[derive(Debug, Clone)]
pub struct Reconstruct {
    /// Per struct of the old SDNA.
    pub compare: Vec<Compare>,
    /// Per struct of the old SDNA: the matching struct of the new SDNA.
    pub new_index: Vec<Option<usize>>,
    old_sizes: Vec<usize>,
    new_sizes: Vec<usize>,
    /// Per struct of the new SDNA (`None` when the old SDNA has no such struct).
    steps: Vec<Option<Vec<Step>>>,
}

/// What [`elem_streq`] compares: the name up to its first `[`, and whether there is one. Two
/// names are `elem_streq` exactly when their keys are equal.
fn streq_key(name: &str) -> (&str, bool) {
    match name.find('[') {
        Some(p) => (name.get(..p).unwrap_or(name), true),
        None => (name, false),
    }
}

/// `init_reconstruct_step_for_member` (`find_member_with_matching_name` through `old_members`:
/// the old struct's members by [`streq_key`], the first of equal keys kept).
fn step_for_member(
    old: &Sdna,
    new: &Sdna,
    compare: &[Compare],
    old_members: &HashMap<(&str, bool), &crate::Member>,
    nm: &crate::Member,
) -> Option<Step> {
    let om = *old_members.get(&streq_key(&nm.full_name))?;
    let new_category = category(new, nm);
    if new_category != category(old, om) {
        return None;
    }
    let shared = nm.array_len.min(om.array_len);
    let new_type_name = new.type_name(nm.type_index);
    let old_type_name = old.type_name(om.type_index);
    match new_category {
        Category::Struct => {
            if new_type_name != old_type_name {
                return None;
            }
            let old_struct_index = old.struct_index_by_name(old_type_name)?;
            match compare.get(old_struct_index)? {
                Compare::Equal => Some(Step::Memcpy {
                    old_offset: om.offset,
                    new_offset: nm.offset,
                    size: new.type_sizes.get(nm.type_index)? * shared,
                }),
                Compare::NotEqual => Some(Step::Substruct {
                    old_offset: om.offset,
                    new_offset: nm.offset,
                    array_len: shared,
                    old_struct: old_struct_index,
                    new_struct: new.struct_index_by_name(new_type_name)?,
                }),
                Compare::Removed => None,
            }
        }
        Category::Primitive => {
            if new_type_name == old_type_name {
                Some(Step::Memcpy {
                    old_offset: om.offset,
                    new_offset: nm.offset,
                    size: new.type_sizes.get(nm.type_index)? * shared,
                })
            } else {
                // The original casts by type index: built-ins have the same indices in every SDNA.
                elem_type_size(nm.type_index)?;
                elem_type_size(om.type_index)?;
                Some(Step::CastPrimitive {
                    old_offset: om.offset,
                    new_offset: nm.offset,
                    array_len: shared,
                    old_type: om.type_index,
                    new_type: nm.type_index,
                })
            }
        }
        Category::Pointer => match (old.pointer_size, new.pointer_size) {
            (o, n) if o == n => Some(Step::Memcpy { old_offset: om.offset, new_offset: nm.offset, size: n * shared }),
            (4, 8) => Some(Step::CastPointerTo64 { old_offset: om.offset, new_offset: nm.offset, array_len: shared }),
            (8, 4) => Some(Step::CastPointerTo32 { old_offset: om.offset, new_offset: nm.offset, array_len: shared }),
            _ => None,
        },
    }
}

/// `compress_reconstruct_steps`: adjacent copies merged (zero-inits were never kept).
fn compress(steps: Vec<Step>) -> Vec<Step> {
    let mut out: Vec<Step> = Vec::with_capacity(steps.len());
    for step in steps {
        if let Step::Memcpy { old_offset, new_offset, size } = step
            && let Some(Step::Memcpy { old_offset: po, new_offset: pn, size: ps }) = out.last_mut()
            && *po + *ps == old_offset
            && *pn + *ps == new_offset
        {
            *ps += size;
            continue;
        }
        out.push(step);
    }
    out
}

impl Reconstruct {
    /// `DNA_reconstruct_info_create` (with the compare flags computed here).
    #[must_use]
    pub fn new(old: &Sdna, new: &Sdna) -> Reconstruct {
        let compare = compare_flags(old, new);
        let new_index = old.structs.iter().map(|s| new.struct_index_by_name(&s.name)).collect();
        let steps = new
            .structs
            .iter()
            .map(|ns| {
                let os = old.struct_by_name(&ns.name)?;
                let mut old_members = HashMap::with_capacity(os.members.len());
                for m in &os.members {
                    old_members.entry(streq_key(&m.full_name)).or_insert(m);
                }
                let steps =
                    ns.members.iter().filter_map(|nm| step_for_member(old, new, &compare, &old_members, nm)).collect();
                Some(compress(steps))
            })
            .collect();
        Reconstruct {
            compare,
            new_index,
            old_sizes: old.structs.iter().map(|s| s.size).collect(),
            new_sizes: new.structs.iter().map(|s| s.size).collect(),
            steps,
        }
    }

    /// `DNA_struct_reconstruct`: `count` structs of old struct `old_struct`, rebuilt in the new
    /// layout. `None` when the struct no longer exists. A count larger than `old_data` holds (a
    /// damaged block header) is cut to what is there, so no output is sized from it alone.
    #[must_use]
    pub fn reconstruct(&self, old_struct: usize, count: usize, old_data: &[u8]) -> Option<Vec<u8>> {
        let new_struct = (*self.new_index.get(old_struct)?)?;
        let new_size = *self.new_sizes.get(new_struct)?;
        let old_size = *self.old_sizes.get(old_struct)?;
        let count = old_data.len().checked_div(old_size).map_or(0, |held| count.min(held));
        let mut out = vec![0u8; new_size.checked_mul(count)?];
        self.reconstruct_structs(count, old_struct, new_struct, old_data, &mut out, 0);
        Some(out)
    }

    /// `reconstruct_structs`.
    fn reconstruct_structs(&self, count: usize, os: usize, ns: usize, old: &[u8], new: &mut [u8], depth: usize) {
        let (Some(&old_size), Some(&new_size)) = (self.old_sizes.get(os), self.new_sizes.get(ns)) else { return };
        for a in 0..count {
            let (Some(o), Some(n)) =
                (old.get(a * old_size..(a + 1) * old_size), new.get_mut(a * new_size..(a + 1) * new_size))
            else {
                return;
            };
            self.reconstruct_struct(ns, o, n, depth);
        }
    }

    /// `reconstruct_struct`.
    fn reconstruct_struct(&self, ns: usize, old: &[u8], new: &mut [u8], depth: usize) {
        let Some(Some(steps)) = self.steps.get(ns) else { return };
        for step in steps {
            match *step {
                Step::Memcpy { old_offset, new_offset, size } => {
                    if let (Some(s), Some(d)) =
                        (old.get(old_offset..old_offset + size), new.get_mut(new_offset..new_offset + size))
                    {
                        d.copy_from_slice(s);
                    }
                }
                Step::CastPrimitive { old_offset, new_offset, array_len, old_type, new_type } => {
                    cast_primitive(
                        old_type,
                        new_type,
                        array_len,
                        old.get(old_offset..).unwrap_or(&[]),
                        new.get_mut(new_offset..).unwrap_or_default(),
                    );
                }
                Step::CastPointerTo64 { old_offset, new_offset, array_len } => {
                    for i in 0..array_len {
                        let Some(v) = read::<4>(old, old_offset + 4 * i) else { break };
                        write(new, new_offset + 8 * i, &u64::from(u32::from_le_bytes(v)).to_le_bytes());
                    }
                }
                Step::CastPointerTo32 { old_offset, new_offset, array_len } => {
                    for i in 0..array_len {
                        let Some(v) = read::<8>(old, old_offset + 8 * i) else { break };
                        // Pointers may lose uniqueness here, as in the original.
                        write(new, new_offset + 4 * i, &((u64::from_le_bytes(v) >> 3) as u32).to_le_bytes());
                    }
                }
                Step::Substruct { old_offset, new_offset, array_len, old_struct, new_struct } => {
                    if depth < 64 {
                        self.reconstruct_structs(
                            array_len,
                            old_struct,
                            new_struct,
                            old.get(old_offset..).unwrap_or(&[]),
                            new.get_mut(new_offset..).unwrap_or_default(),
                            depth + 1,
                        );
                    }
                }
            }
        }
    }
}

fn read<const N: usize>(d: &[u8], at: usize) -> Option<[u8; N]> {
    d.get(at..at.checked_add(N)?)?.try_into().ok()
}

fn write(d: &mut [u8], at: usize, v: &[u8]) {
    if let Some(dst) = d.get_mut(at..at + v.len()) {
        dst.copy_from_slice(v);
    }
}

/// `cast_primitive_type`: integers keep their bits through a 64-bit integer (signed values sign
/// extended; `char` is unsigned, as the original is built), floats go through a double;
/// `char`/`uchar` to float divides by 255.
fn cast_primitive(old_type: usize, new_type: usize, array_len: usize, old: &[u8], new: &mut [u8]) {
    let (Some(old_len), Some(new_len)) = (elem_type_size(old_type), elem_type_size(new_type)) else { return };
    for a in 0..array_len {
        let at = a * old_len;
        let (vi, mut vf): (u64, f64) = match old_type {
            TYPE_INT8 => match read::<1>(old, at) {
                Some(b) => {
                    let v = i8::from_le_bytes(b);
                    (v as i64 as u64, f64::from(v))
                }
                None => return,
            },
            TYPE_CHAR | TYPE_UCHAR => match read::<1>(old, at) {
                Some(b) => {
                    let v = u8::from_le_bytes(b);
                    (u64::from(v), f64::from(v))
                }
                None => return,
            },
            TYPE_SHORT => match read::<2>(old, at) {
                Some(b) => {
                    let v = i16::from_le_bytes(b);
                    (v as i64 as u64, f64::from(v))
                }
                None => return,
            },
            TYPE_USHORT => match read::<2>(old, at) {
                Some(b) => {
                    let v = u16::from_le_bytes(b);
                    (u64::from(v), f64::from(v))
                }
                None => return,
            },
            TYPE_INT => match read::<4>(old, at) {
                Some(b) => {
                    let v = i32::from_le_bytes(b);
                    (v as i64 as u64, f64::from(v))
                }
                None => return,
            },
            TYPE_FLOAT => match read::<4>(old, at) {
                Some(b) => {
                    let v = f32::from_le_bytes(b);
                    (v as i64 as u64, f64::from(v))
                }
                None => return,
            },
            TYPE_DOUBLE => match read::<8>(old, at) {
                Some(b) => {
                    let v = f64::from_le_bytes(b);
                    (v as i64 as u64, v)
                }
                None => return,
            },
            TYPE_INT64 => match read::<8>(old, at) {
                Some(b) => {
                    let v = i64::from_le_bytes(b);
                    (v as u64, v as f64)
                }
                None => return,
            },
            TYPE_UINT64 => match read::<8>(old, at) {
                Some(b) => {
                    let v = u64::from_le_bytes(b);
                    (v, v as f64)
                }
                None => return,
            },
            _ => return,
        };
        let to = a * new_len;
        match new_type {
            TYPE_CHAR | TYPE_INT8 => write(new, to, &(vi as i8).to_le_bytes()),
            TYPE_UCHAR => write(new, to, &(vi as u8).to_le_bytes()),
            TYPE_SHORT => write(new, to, &(vi as i16).to_le_bytes()),
            TYPE_USHORT => write(new, to, &(vi as u16).to_le_bytes()),
            TYPE_INT => write(new, to, &(vi as i32).to_le_bytes()),
            TYPE_FLOAT => {
                if old_type < 2 {
                    vf /= 255.0;
                }
                write(new, to, &(vf as f32).to_le_bytes());
            }
            TYPE_DOUBLE => {
                if old_type < 2 {
                    vf /= 255.0;
                }
                write(new, to, &vf.to_le_bytes());
            }
            TYPE_INT64 => write(new, to, &(vi as i64).to_le_bytes()),
            TYPE_UINT64 => write(new, to, &vi.to_le_bytes()),
            _ => return,
        }
    }
}

impl Sdna {
    /// `DNA_sdna_patch_struct_by_name`: renames a struct in this (old) SDNA so it matches the
    /// current name. Returns whether it was found.
    pub fn patch_struct_name(&mut self, old_name: &str, new_name: &str) -> bool {
        let Some(i) = self.struct_index_by_name(old_name) else { return false };
        let Some(st) = self.structs.get_mut(i) else { return false };
        if let Some(t) = self.types.get_mut(st.type_index) {
            *t = new_name.to_owned();
        }
        st.name = new_name.to_owned();
        self.rebuild_name_index();
        true
    }

    /// `DNA_sdna_patch_struct_member_by_name`: renames a member of a struct in this (old) SDNA.
    /// As in the original, the members are searched from the end and the first one is never
    /// renamed (its loop runs from `members_num` down to 1).
    pub fn patch_struct_member_name(&mut self, struct_name: &str, old_member: &str, new_member: &str) -> bool {
        let Some(i) = self.struct_index_by_name(struct_name) else { return false };
        let Some(st) = self.structs.get_mut(i) else { return false };
        for k in (1..=st.members.len()).rev() {
            let Some(m) = st.members.get_mut(k) else { continue };
            if m.name == old_member {
                let start = crate::member_id_offset(&m.full_name);
                let end = start + old_member.len();
                let mut full = m.full_name.clone();
                full.replace_range(start..end.min(full.len()), new_member);
                m.full_name = full;
                m.name = new_member.to_owned();
                st.rebuild_member_index();
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An SDNA from a list of structs `(name, [(type, member)])`, with the built-ins first and a
    /// raw-data struct 0 (always equal) before the given ones.
    fn sdna(pointer_size: usize, given: &[(&str, &[(&str, &str)])]) -> Sdna {
        let raw: (&str, &[(&str, &str)]) = ("raw_data", &[("char", "byte")]);
        let structs: Vec<(&str, &[(&str, &str)])> = std::iter::once(raw).chain(given.iter().copied()).collect();
        let mut types: Vec<String> = [
            "char", "uchar", "short", "ushort", "int", "long", "ulong", "float", "double", "int64_t", "uint64_t",
            "void", "int8_t",
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();
        let mut sizes = vec![1u16, 1, 2, 2, 4, 4, 4, 4, 8, 8, 8, 0, 1];
        let mut names: Vec<String> = Vec::new();
        for (n, _) in &structs {
            types.push((*n).to_owned());
            sizes.push(0);
        }
        // Sizes: computed in order (nested structs listed first).
        let type_index = |types: &[String], t: &str| types.iter().position(|x| x == t).unwrap();
        for (si, (_, members)) in structs.iter().enumerate() {
            let mut size = 0usize;
            for (t, m) in *members {
                let n = crate::member_array_num(m) as usize;
                let elem = if m.starts_with('*') { pointer_size } else { sizes[type_index(&types, t)] as usize };
                size += elem * n;
            }
            sizes[13 + si] = size as u16;
        }
        let mut d = Vec::new();
        d.extend_from_slice(b"SDNANAME");
        for (_, members) in &structs {
            for (_, m) in *members {
                if !names.iter().any(|x| x == m) {
                    names.push((*m).to_owned());
                }
            }
        }
        d.extend_from_slice(&(names.len() as i32).to_le_bytes());
        for n in &names {
            d.extend_from_slice(n.as_bytes());
            d.push(0);
        }
        while d.len() % 4 != 0 {
            d.push(0);
        }
        d.extend_from_slice(b"TYPE");
        d.extend_from_slice(&(types.len() as i32).to_le_bytes());
        for t in &types {
            d.extend_from_slice(t.as_bytes());
            d.push(0);
        }
        while d.len() % 4 != 0 {
            d.push(0);
        }
        d.extend_from_slice(b"TLEN");
        for s in &sizes {
            d.extend_from_slice(&s.to_le_bytes());
        }
        if sizes.len() % 2 == 1 {
            d.extend_from_slice(&[0, 0]);
        }
        d.extend_from_slice(b"STRC");
        d.extend_from_slice(&(structs.len() as i32).to_le_bytes());
        for (si, (_, members)) in structs.iter().enumerate() {
            d.extend_from_slice(&((13 + si) as u16).to_le_bytes());
            d.extend_from_slice(&(members.len() as u16).to_le_bytes());
            for (t, m) in *members {
                d.extend_from_slice(&(type_index(&types, t) as u16).to_le_bytes());
                d.extend_from_slice(&(names.iter().position(|x| x == m).unwrap() as u16).to_le_bytes());
            }
        }
        Sdna::parse(&d, pointer_size).unwrap()
    }

    #[test]
    fn rebuilds_a_struct_in_a_new_layout() {
        let old = sdna(
            4,
            &[
                ("Vec", &[("float", "x"), ("float", "y")]),
                (
                    "Thing",
                    &[
                        ("Vec", "v"),
                        ("int", "flag"),
                        ("short", "count"),
                        ("char", "c"),
                        ("char", "gone"),
                        ("void", "*next"),
                        ("int", "co[2]"),
                    ],
                ),
            ],
        );
        let new = sdna(
            8,
            &[
                ("Vec", &[("float", "x"), ("float", "y"), ("float", "z")]),
                (
                    "Thing",
                    &[
                        ("void", "*next"),
                        ("Vec", "v"),
                        ("float", "count"),
                        ("float", "c"),
                        ("int", "flag"),
                        ("int", "co[3]"),
                        ("int", "added"),
                    ],
                ),
            ],
        );
        let flags = compare_flags(&old, &new);
        assert_eq!(flags, vec![Compare::Equal, Compare::NotEqual, Compare::NotEqual]);
        let r = Reconstruct::new(&old, &new);
        // Old Thing: v(8) flag(4) count(2) c(1) gone(1) next(4) co(8) = 28 bytes.
        let mut d = Vec::new();
        d.extend_from_slice(&1.5f32.to_le_bytes());
        d.extend_from_slice(&2.5f32.to_le_bytes());
        d.extend_from_slice(&7i32.to_le_bytes());
        d.extend_from_slice(&(-3i16).to_le_bytes());
        d.push(255); // a char, which is unsigned: /255 when cast to float
        d.push(9);
        d.extend_from_slice(&0xABCD_u32.to_le_bytes());
        d.extend_from_slice(&11i32.to_le_bytes());
        d.extend_from_slice(&12i32.to_le_bytes());
        let out = r.reconstruct(2, 1, &d).unwrap();
        // New Thing: next(8) v(12) count(4) c(4) flag(4) co(12) added(4) = 48 bytes.
        assert_eq!(out.len(), 48);
        let f = |at: usize| f32::from_le_bytes(out[at..at + 4].try_into().unwrap());
        let i = |at: usize| i32::from_le_bytes(out[at..at + 4].try_into().unwrap());
        assert_eq!(u64::from_le_bytes(out[0..8].try_into().unwrap()), 0xABCD);
        assert_eq!((f(8), f(12), f(16)), (1.5, 2.5, 0.0));
        assert_eq!(f(20), -3.0);
        assert_eq!(f(24), 1.0);
        assert_eq!(i(28), 7);
        assert_eq!((i(32), i(36), i(40)), (11, 12, 0));
        assert_eq!(i(44), 0, "a new member starts zero");
    }

    #[test]
    fn chars_above_127_stay_positive_when_widened() {
        let old = sdna(8, &[("Thing", &[("char", "a"), ("uchar", "b"), ("int8_t", "c"), ("char", "d")])]);
        let new = sdna(8, &[("Thing", &[("short", "a"), ("int", "b"), ("int", "c"), ("int64_t", "d")])]);
        let out = Reconstruct::new(&old, &new).reconstruct(1, 1, &[200, 201, 202, 255]).unwrap();
        assert_eq!(out[0..2], 200i16.to_le_bytes());
        assert_eq!(out[2..6], 201i32.to_le_bytes());
        assert_eq!(out[6..10], (-54i32).to_le_bytes());
        assert_eq!(out[10..18], 255i64.to_le_bytes());
    }

    #[test]
    fn streq_keys_agree_with_elem_streq() {
        let names = ["co", "co[3]", "co[4]", "cox", "*co", "a[2][3]", "a[4]", "ab[2]", "abc", "(*f)()"];
        for a in names {
            for b in names {
                assert_eq!(elem_streq(a, b), streq_key(a) == streq_key(b), "{a} {b}");
            }
        }
    }

    #[test]
    fn a_damaged_count_is_cut_to_the_data() {
        let old = sdna(8, &[("Vec", &[("float", "x")])]);
        let new = sdna(8, &[("Vec", &[("float", "x"), ("float", "y")])]);
        let r = Reconstruct::new(&old, &new);
        // Two structs of data, a header claiming four billion.
        let out = r.reconstruct(1, 4_000_000_000, &[0u8; 8]).unwrap();
        assert_eq!(out.len(), 16);
    }

    #[test]
    fn equal_layouts_compare_equal() {
        let a = sdna(8, &[("Vec", &[("float", "x"), ("float", "y")]), ("Thing", &[("Vec", "v"), ("void", "*p")])]);
        let b = sdna(8, &[("Vec", &[("float", "x"), ("float", "y")]), ("Thing", &[("Vec", "v"), ("void", "*p")])]);
        assert_eq!(compare_flags(&a, &b), vec![Compare::Equal, Compare::Equal, Compare::Equal]);
        let c = sdna(8, &[("Vec", &[("float", "x"), ("float", "y")])]);
        assert_eq!(compare_flags(&a, &c), vec![Compare::Equal, Compare::Equal, Compare::Removed]);
    }

    #[test]
    fn patches_old_names() {
        let mut a = sdna(8, &[("Old", &[("int", "a"), ("int", "b[2]")])]);
        assert!(a.patch_struct_name("Old", "New"));
        assert!(a.struct_by_name("New").is_some());
        assert!(!a.patch_struct_member_name("New", "a", "first"), "the first member is never renamed");
        assert!(a.patch_struct_member_name("New", "b", "second"));
        let m = a.struct_by_name("New").unwrap().member("second").unwrap();
        assert_eq!((m.full_name.as_str(), m.offset), ("second[2]", 4));
    }
}
