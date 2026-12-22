// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_modifier.cc, rna_constraint.cc and rna_sequencer.cc, and
// what they use of blenkernel/intern/modifier.cc, constraint.cc, editors/object/object_modifier.cc,
// object_constraint.cc, sequencer/intern/modifiers/modifier.cc and blenlib/intern/string_utils.cc (v5.3.1).

//! Names, the active one and the place of modifiers, strips' modifiers and constraints.

use super::anim_paths::{Rename, animdata_fix_paths, infix};
use super::{chars, rna_screen::links, strncpy};
use crate::consts::{ID_RECALC_GEOMETRY, NC_OBJECT, NC_SCENE, ND_MODIFIER, ND_SEQUENCER};
use blenlib::string_utils::split_name_number;
use dna::{
    Editing, ListBase, ModifierData, Object, Ptr, Scene, Strip, StripModifierData, bConstraint, bPose, bPoseChannel,
};
use rna::{DataPtr, Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

// DNA_modifier_types.h, DNA_sequence_types.h.
const MODIFIER_FLAG_ACTIVE: i16 = 1 << 2;
const MODIFIER_FLAG_PIN_LAST: i16 = 1 << 4;
const STRIP_MODIFIER_FLAG_ACTIVE: u32 = 1 << 2;

/// Of `ModifierTypeInfo`: the type's number and name, whether it only deforms
/// (`ModifierTypeType::OnlyDeform`) and `eModifierTypeFlag_RequiresOriginalData`.
static MODIFIERS: &[(i32, &str, bool, bool)] = &[
    (0, "None", false, false),
    (1, "Subdivision", false, false),
    (2, "Lattice", true, false),
    (3, "Curve", true, false),
    (4, "Build", false, false),
    (5, "Mirror", false, false),
    (6, "Decimate", false, false),
    (7, "Wave", true, false),
    (8, "Armature", true, false),
    (9, "Hook", true, false),
    (10, "Softbody", true, true),
    (11, "Boolean", false, false),
    (12, "Array", false, false),
    (13, "EdgeSplit", false, false),
    (14, "Displace", true, false),
    (15, "UVProject", false, false),
    (16, "Smooth", true, false),
    (17, "Cast", true, false),
    (18, "MeshDeform", true, false),
    (19, "ParticleSystem", true, false),
    (20, "ParticleInstance", false, false),
    (21, "Explode", false, false),
    (22, "Cloth", true, false),
    (23, "Collision", true, false),
    (24, "Bevel", false, false),
    (25, "Shrinkwrap", true, false),
    (27, "Mask", false, false),
    (28, "SimpleDeform", true, false),
    (29, "Multires", false, true),
    (30, "Surface", true, false),
    (32, "ShapeKey", true, false),
    (33, "Solidify", false, false),
    (34, "Screw", false, false),
    (35, "Warp", true, false),
    (36, "VertexWeightEdit", false, false),
    (37, "VertexWeightMix", false, false),
    (38, "VertexWeightProximity", false, false),
    (39, "Ocean", false, false),
    (40, "Dynamic Paint", false, false),
    (41, "Remesh", false, false),
    (42, "Skin", false, false),
    (43, "LaplacianSmooth", true, false),
    (44, "Triangulate", false, false),
    (45, "UVWarp", false, false),
    (46, "MeshCache", true, false),
    (47, "LaplacianDeform", true, false),
    (48, "Wireframe", false, false),
    (49, "DataTransfer", false, false),
    (50, "NormalEdit", false, false),
    (51, "CorrectiveSmooth", true, false),
    (52, "MeshSequenceCache", false, false),
    (53, "SurfaceDeform", true, false),
    (54, "WeightedNormal", false, false),
    (55, "Weld", false, false),
    (56, "Fluid", false, false),
    (57, "GeometryNodes", false, false),
    (58, "Mesh to Volume", false, false),
    (59, "Volume Displace", false, false),
    (60, "Volume to Mesh", false, false),
    (61, "Opacity", false, false),
    (62, "Subdivide", false, false),
    (63, "Color", false, false),
    (64, "Tint", false, false),
    (65, "Smooth", true, false),
    (66, "Offset", true, false),
    (67, "Noise", true, false),
    (68, "Mirror", false, false),
    (69, "Thickness", true, false),
    (70, "Lattice", true, false),
    (71, "Dot Dash", false, false),
    (72, "Multiple Strokes", false, false),
    (73, "Length", false, false),
    (74, "Weight Angle", false, false),
    (75, "Array", false, false),
    (76, "Weight Proximity", false, false),
    (77, "Hook", true, false),
    (78, "Lineart", false, false),
    (79, "Armature", true, false),
    (80, "TimeOffset", false, false),
    (81, "Envelope", false, false),
    (82, "Outline", false, false),
    (83, "Shrinkwrap", true, false),
    (84, "Build", false, false),
    (85, "Simplify", false, false),
    (86, "TextureMapping", false, false),
];

/// `StripModifierTypeInfo::name`, by the type's number.
static STRIP_MODIFIERS: [&str; 12] = [
    "None",
    "Color Balance",
    "Curves",
    "Hue Correct",
    "Brightness/Contrast",
    "Mask",
    "White Balance",
    "Tonemap",
    "Equalizer",
    "Compositor",
    "Pitch",
    "Echo",
];

fn info(type_: i32) -> (&'static str, bool, bool) {
    MODIFIERS.iter().find(|m| m.0 == type_).map_or(("Modifier", false, false), |m| (m.1, m.2, m.3))
}

/// The longest names of the lists here, with the ending zero.
const MAX_NAME: usize = 64;

/// As much of `s` as fits into `max` bytes with the ending zero, never half a character.
fn fit(s: &str, max: usize) -> &str {
    let mut end = s.len().min(max.saturating_sub(1));
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    s.get(..end).unwrap_or(s)
}

/// `BLI_uniquename_cb`.
fn unique_name(name: &str, default: &str, is_taken: impl Fn(&str) -> bool) -> String {
    let name = fit(if name.is_empty() { default } else { name }, MAX_NAME);
    if !is_taken(name) {
        return name.to_owned();
    }
    let (left, mut number) = split_name_number(name, '.');
    loop {
        number = number.wrapping_add(1);
        let num = format!(".{number:03}");
        let new = if left.is_empty() || num.len() + 1 >= MAX_NAME {
            num
        } else {
            format!("{}{num}", fit(left, MAX_NAME - num.len()))
        };
        if !is_taken(&new) {
            return new;
        }
    }
}

/// Gives the item at `at` of a list a name none of the others has (`BLI_uniquename`), `member` bytes into
/// it. The name it had, and the new one.
fn set_name(
    r: &mut Rna,
    list: &[DataPtr],
    at: DataPtr,
    member: usize,
    value: &[u8],
    default: &str,
) -> Res<[String; 2]> {
    let read = |r: &Rna, l: DataPtr| -> Res<String> {
        let name = r.main()?.slice(l.offset(member), MAX_NAME)?;
        Ok(String::from_utf8_lossy(&chars(name)).into_owned())
    };
    let old = read(r, at)?;
    let mut others = Vec::new();
    for l in list.iter().filter(|l| l.addr != at.addr) {
        others.push(read(r, *l)?);
    }
    let new = unique_name(&String::from_utf8_lossy(value), default, |n| others.iter().any(|o| o == n));
    let mut bytes = [0; MAX_NAME];
    strncpy(&mut bytes, new.as_bytes());
    r.main_mut()?.write(at.offset(member), bytes)?;
    Ok([old, new])
}

fn modifiers(ob: DataPtr) -> DataPtr {
    ob.offset(offset_of!(Object, modifiers))
}

/// `rna_Modifier_name_set`.
fn modifier_name_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let (ob, at) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    let list = links(r, modifiers(ob))?;
    let default = info(r.main()?.dna::<ModifierData>(at)?.r#type).0;
    let [old, new] = set_name(r, &list, at, offset_of!(ModifierData, name), value, default)?;
    animdata_fix_paths(r, ob, &Rename::new("modifiers", &old, &new))
}

/// `rna_Modifier_is_active_set`: never none.
fn modifier_is_active_set(r: &mut Rna, p: &PointerRna, value: bool) -> Res<()> {
    if !value {
        return Ok(());
    }
    let (ob, at) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    for md in links(r, modifiers(ob))? {
        let d: &mut ModifierData = r.main_mut()?.dna_mut(md)?;
        d.flag &= !MODIFIER_FLAG_ACTIVE;
        if md.addr == at.addr {
            d.flag |= MODIFIER_FLAG_ACTIVE;
        }
    }
    r.add_notifier(NC_OBJECT | ND_MODIFIER, Some(ob));
    Ok(())
}

/// `rna_Modifier_use_pin_to_last_set`: pinned ones are the last of the list.
fn modifier_pin_set(r: &mut Rna, p: &PointerRna, value: bool) -> Res<()> {
    let (ob, at) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    let d: &mut ModifierData = r.main_mut()?.dna_mut(at)?;
    d.flag = if value { d.flag | MODIFIER_FLAG_PIN_LAST } else { d.flag & !MODIFIER_FLAG_PIN_LAST };
    let list = links(r, modifiers(ob))?;
    let mut all = Vec::with_capacity(list.len());
    for md in &list {
        let d = r.main()?.dna::<ModifierData>(*md)?;
        all.push((d.flag & MODIFIER_FLAG_PIN_LAST != 0, d.r#type));
    }
    let from = list.iter().position(|l| l.addr == at.addr).ok_or(RnaError::NoData)?;
    let is_pinned = |i: usize| all.get(i).is_some_and(|m| m.0);
    let mut to = from;
    if value {
        while to + 1 < all.len() && !is_pinned(to + 1) {
            to += 1;
        }
    } else {
        while to > 0 && is_pinned(to - 1) {
            to -= 1;
        }
    }
    move_to_index(r, ob, &list, &all, from, to)
}

/// `modifier_move_to_index`, as far as it may go.
fn move_to_index(r: &mut Rna, ob: DataPtr, list: &[DataPtr], all: &[(bool, i32)], from: usize, to: usize) -> Res<()> {
    let Some(&(pinned, type_)) = all.get(from) else { return Ok(()) };
    let (_, only_deforms, needs_original) = info(type_);
    // `object_modifier_check_move_after`, `object_modifier_check_move_before`.
    let can_pass = |i: usize, down: bool| {
        let Some(&(other_pinned, other)) = all.get(i) else { return false };
        let (_, other_deforms, other_needs) = info(other);
        if down {
            !(other_pinned && !pinned) && !(needs_original && !other_deforms)
        } else {
            !(pinned && !other_pinned) && !(!only_deforms && other_needs)
        }
    };
    let mut at = from;
    while at != to {
        let next = if to > from { at + 1 } else { at - 1 };
        if !can_pass(next, to > from) {
            break;
        }
        at = next;
    }
    // Where it was to stay all is done; where it couldn't move at all nothing follows.
    if at == from {
        return Ok(());
    }
    let mut order = list.to_vec();
    let moved = order.remove(from);
    order.insert(at, moved);
    relink(r, modifiers(ob), &order)?;
    r.id_tag_update(ob, ID_RECALC_GEOMETRY);
    r.add_notifier(NC_OBJECT | ND_MODIFIER, Some(ob));
    Ok(())
}

/// Links the items of a list in another order.
fn relink(r: &mut Rna, list: DataPtr, order: &[DataPtr]) -> Res<()> {
    let main = r.main_mut()?;
    let addr = |i: Option<usize>| i.and_then(|i| order.get(i)).map_or(Ptr::NULL, |l| l.addr);
    for (i, l) in order.iter().enumerate() {
        main.write(*l, [addr(Some(i + 1)), addr(i.checked_sub(1))])?;
    }
    main.write(list, ListBase { first_: addr(Some(0)), last_: addr(order.len().checked_sub(1)) })
}

/// The constraints a constraint is among: the object's or a bone's (`constraint_list_from_constraint`).
fn constraint_list(r: &Rna, ob: DataPtr, con: DataPtr) -> Res<Option<Vec<DataPtr>>> {
    let own = links(r, ob.offset(offset_of!(Object, constraints)))?;
    if own.iter().any(|c| c.addr == con.addr) {
        return Ok(Some(own));
    }
    if let Some(pose) = r.main()?.follow(ob.offset(offset_of!(Object, pose)))? {
        for bone in links(r, pose.offset(offset_of!(bPose, chanbase)))? {
            let list = links(r, bone.offset(offset_of!(bPoseChannel, constraints)))?;
            if list.iter().any(|c| c.addr == con.addr) {
                return Ok(Some(list));
            }
        }
    }
    Ok(None)
}

/// `rna_Constraint_name_set`.
fn constraint_name_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let (ob, at) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    let list = constraint_list(r, ob, at)?.unwrap_or_default();
    // Only a name in a list has to be another than none.
    let default = if list.is_empty() { "" } else { "Const" };
    let [old, new] = set_name(r, &list, at, offset_of!(bConstraint, name), value, default)?;
    animdata_fix_paths(r, ob, &Rename::new("constraints", &old, &new))
}

/// The strip with a modifier (`strip_get_by_modifier`), those in meta strips too, and its modifiers.
fn strip_of_modifier(r: &Rna, list: DataPtr, smd: DataPtr) -> Res<Option<(DataPtr, Vec<DataPtr>)>> {
    for strip in links(r, list)? {
        let all = links(r, strip.offset(offset_of!(Strip, modifiers)))?;
        if all.iter().any(|m| m.addr == smd.addr) {
            return Ok(Some((strip, all)));
        }
        if let Some(found) = strip_of_modifier(r, strip.offset(offset_of!(Strip, seqbase)), smd)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

fn strip_modifiers(r: &Rna, scene: DataPtr, smd: DataPtr) -> Res<(DataPtr, Vec<DataPtr>)> {
    let ed = r.main()?.follow(scene.offset(offset_of!(Scene, ed)))?.ok_or(RnaError::NoData)?;
    strip_of_modifier(r, ed.offset(offset_of!(Editing, seqbase)), smd)?.ok_or(RnaError::NoData)
}

/// `rna_StripModifier_name_set`.
fn strip_modifier_name_set(r: &mut Rna, p: &PointerRna, value: &[u8]) -> Res<()> {
    let (scene, at) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    let (strip, list) = strip_modifiers(r, scene, at)?;
    let type_ = r.main()?.dna::<StripModifierData>(at)?.r#type;
    let default = usize::try_from(type_).ok().and_then(|i| STRIP_MODIFIERS.get(i)).copied().unwrap_or("Modifier");
    let [old, new] = set_name(r, &list, at, offset_of!(StripModifierData, name), value, default)?;
    let name = chars(&r.main()?.dna::<Strip>(strip)?.name);
    let name = String::from_utf8_lossy(name.get(2..).unwrap_or_default()).into_owned();
    let prefix = format!("sequence_editor.strips_all{}.modifiers", infix(&name));
    animdata_fix_paths(r, scene, &Rename::new(&prefix, &old, &new))
}

/// `rna_StripModifier_is_active_set`: never none.
fn strip_modifier_is_active_set(r: &mut Rna, p: &PointerRna, value: bool) -> Res<()> {
    if !value {
        return Ok(());
    }
    let (scene, at) = (p.owner_id.ok_or(RnaError::NoData)?, p.dna()?);
    for smd in strip_modifiers(r, scene, at)?.1 {
        let d: &mut StripModifierData = r.main_mut()?.dna_mut(smd)?;
        d.flag &= !STRIP_MODIFIER_FLAG_ACTIVE;
        if smd.addr == at.addr {
            d.flag |= STRIP_MODIFIER_FLAG_ACTIVE;
        }
    }
    r.add_notifier(NC_SCENE | ND_SEQUENCER, Some(scene));
    Ok(())
}

/// `add_strips_from_seqbase`: a strip before those in it.
fn all_strips(r: &Rna, list: DataPtr, out: &mut Vec<DataPtr>) -> Res<()> {
    const STRIP_TYPE_META: u32 = 1;
    for strip in links(r, list)? {
        out.push(strip);
        if r.main()?.dna::<Strip>(strip)?.r#type == STRIP_TYPE_META {
            all_strips(r, strip.offset(offset_of!(Strip, seqbase)), out)?;
        }
    }
    Ok(())
}

/// The strips of the owner scene's editor as `Strip`s.
fn strips_all(r: &Rna, p: &PointerRna) -> Res<Vec<PointerRna>> {
    let scene = p.owner_id.ok_or(RnaError::NoData)?;
    let mut all = Vec::new();
    if let Some(ed) = r.main()?.follow(scene.offset(offset_of!(Scene, ed)))? {
        all_strips(r, ed.offset(offset_of!(Editing, seqbase)), &mut all)?;
    }
    let type_ = super::of_name(r, "Strip")?;
    all.into_iter().map(|s| r.pointer_create_with_parent(p, type_, rna::Data::Dna(s))).collect()
}

/// `rna_SequenceEditor_strips_all_lookup_string`: names of strips are each the only one.
fn strips_all_lookup(r: &Rna, p: &PointerRna, key: &str) -> Res<Option<PointerRna>> {
    for strip in strips_all(r, p)? {
        if chars(&r.dna::<Strip>(&strip)?.name).get(2..) == Some(key.as_bytes()) {
            return Ok(Some(strip));
        }
    }
    Ok(None)
}

static FUNCS: &[(&str, Func)] = &[
    (
        "rna_SequenceEditor_strips_all_begin",
        Func::CollectionBegin(|r, iter, p| {
            super::gathered(iter, strips_all(r, p)?);
            Ok(())
        }),
    ),
    ("rna_SequenceEditor_strips_all_next", Func::CollectionNext(super::items_next)),
    ("rna_SequenceEditor_strips_all_end", Func::CollectionEnd(|_, _| Ok(()))),
    ("rna_SequenceEditor_strips_all_get", Func::CollectionGet(super::items_get)),
    ("rna_SequenceEditor_strips_all_lookup_string", Func::CollectionLookupString(strips_all_lookup)),
    ("rna_Modifier_name_set", Func::StringSet(modifier_name_set)),
    ("rna_Modifier_is_active_set", Func::BoolSet(modifier_is_active_set)),
    ("rna_Modifier_use_pin_to_last_set", Func::BoolSet(modifier_pin_set)),
    ("rna_Constraint_name_set", Func::StringSet(constraint_name_set)),
    ("rna_StripModifier_name_set", Func::StringSet(strip_modifier_name_set)),
    ("rna_StripModifier_is_active_set", Func::BoolSet(strip_modifier_is_active_set)),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
