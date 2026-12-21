// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/grease_pencil_convert_legacy.cc (v5.3.1):
// `legacy_object_modifiers`, `legacy_object_modifier_common`, `legacy_object_modifier_influence`
// and the conversions of the kinds below; with what `BKE_modifier_new` and
// `BKE_modifiers_persistent_uid_init` (source/blender/blenkernel/intern/modifier.cc) do.

//! The modifiers of grease pencil objects of before 4.3 (`Object.greasepencil_modifiers`)
//! becoming modifiers of the new kind, in the same order, their animation following them.
//!
//! Ported kinds: armature, array, color, lattice, length, thickness and tint. Any other kind
//! stays in the old list, told by [`Main::miss`].

use super::anim::{all_fcurves, all_nla_strips, animdata, escape, path_block, set_string};
use super::attributes::unique_name_with;
use super::common::modifiers;
use super::nodes::{hash_string, random_id};
use super::strips::{head, modify_head};
use crate::bmain::{ListAt, Main};
use core::mem::offset_of;
use dna::{DnaDefault, DnaStruct, GpencilModifierData, GreasePencilModifierInfluenceData, ModifierData, Ptr};

// `GpencilModifierType` (DNA_grease_pencil_modifier_types.h).
const GP_THICK: i32 = 3;
const GP_TINT: i32 = 4;
const GP_ARRAY: i32 = 5;
const GP_COLOR: i32 = 8;
const GP_LATTICE: i32 = 9;
const GP_ARMATURE: i32 = 15;
const GP_LENGTH: i32 = 20;

// `ModifierType` (DNA_modifier_types.h).
const MOD_COLOR: i32 = 63;
const MOD_TINT: i32 = 64;
const MOD_THICKNESS: i32 = 69;
const MOD_LATTICE: i32 = 70;
const MOD_LENGTH: i32 = 73;
const MOD_ARRAY: i32 = 75;
const MOD_ARMATURE: i32 = 79;

const MODIFIER_FLAG_OVERRIDE_LIBRARY_LOCAL: i16 = 1;
const MODIFIER_FLAG_ACTIVE: i16 = 1 << 2;

// `GreasePencilModifierInfluenceFlag`.
const INVERT_LAYER_FILTER: i32 = 1;
const USE_LAYER_PASS_FILTER: i32 = 1 << 1;
const INVERT_LAYER_PASS_FILTER: i32 = 1 << 2;
const INVERT_MATERIAL_FILTER: i32 = 1 << 3;
const USE_MATERIAL_PASS_FILTER: i32 = 1 << 4;
const INVERT_MATERIAL_PASS_FILTER: i32 = 1 << 5;
const INVERT_VERTEX_GROUP: i32 = 1 << 6;
const USE_CUSTOM_CURVE: i32 = 1 << 7;

// The old kinds' flags (DNA_grease_pencil_modifier_types.h, DNA_modifier_enums.h).
const ARM_DEF_INVERT_VGROUP: i16 = 1 << 4;
const GP_ARRAY_INVERT_LAYER: i32 = 1 << 2;
const GP_ARRAY_INVERT_PASS: i32 = 1 << 3;
const GP_ARRAY_INVERT_LAYERPASS: i32 = 1 << 5;
const GP_ARRAY_INVERT_MATERIAL: i32 = 1 << 6;
const GP_ARRAY_USE_OFFSET: i32 = 1 << 7;
const GP_ARRAY_USE_RELATIVE: i32 = 1 << 8;
const GP_ARRAY_USE_OB_OFFSET: i32 = 1 << 9;
const GP_ARRAY_UNIFORM_RANDOM_SCALE: i32 = 1 << 10;
const GP_COLOR_INVERT_LAYER: i32 = 1 << 1;
const GP_COLOR_INVERT_PASS: i32 = 1 << 2;
const GP_COLOR_INVERT_LAYERPASS: i32 = 1 << 3;
const GP_COLOR_INVERT_MATERIAL: i32 = 1 << 4;
const GP_COLOR_CUSTOM_CURVE: i32 = 1 << 5;
const GP_LATTICE_INVERT_LAYER: i32 = 1;
const GP_LATTICE_INVERT_PASS: i32 = 1 << 1;
const GP_LATTICE_INVERT_VGROUP: i32 = 1 << 2;
const GP_LATTICE_INVERT_LAYERPASS: i32 = 1 << 3;
const GP_LATTICE_INVERT_MATERIAL: i32 = 1 << 4;
const GP_LENGTH_INVERT_LAYER: i32 = 1;
const GP_LENGTH_INVERT_PASS: i32 = 1 << 1;
const GP_LENGTH_INVERT_LAYERPASS: i32 = 1 << 2;
const GP_LENGTH_INVERT_MATERIAL: i32 = 1 << 3;
const GP_THICK_INVERT_LAYER: i32 = 1;
const GP_THICK_INVERT_PASS: i32 = 1 << 1;
const GP_THICK_INVERT_VGROUP: i32 = 1 << 2;
const GP_THICK_CUSTOM_CURVE: i32 = 1 << 3;
const GP_THICK_NORMALIZE: i32 = 1 << 4;
const GP_THICK_INVERT_LAYERPASS: i32 = 1 << 5;
const GP_THICK_INVERT_MATERIAL: i32 = 1 << 6;
const GP_THICK_WEIGHT_FACTOR: i32 = 1 << 7;
const GP_TINT_INVERT_LAYER: i32 = 1;
const GP_TINT_INVERT_PASS: i32 = 1 << 1;
const GP_TINT_INVERT_VGROUP: i32 = 1 << 2;
const GP_TINT_INVERT_LAYERPASS: i32 = 1 << 4;
const GP_TINT_INVERT_MATERIAL: i32 = 1 << 5;
const GP_TINT_CUSTOM_CURVE: i32 = 1 << 6;
const GP_TINT_WEIGHT_FACTOR: i32 = 1 << 7;

// The new kinds' flags and modes (DNA_modifier_types.h).
const MOD_GREASE_PENCIL_ARRAY_USE_OFFSET: i32 = 1 << 7;
const MOD_GREASE_PENCIL_ARRAY_USE_RELATIVE: i32 = 1 << 8;
const MOD_GREASE_PENCIL_ARRAY_USE_OB_OFFSET: i32 = 1 << 9;
const MOD_GREASE_PENCIL_ARRAY_UNIFORM_RANDOM_SCALE: i32 = 1 << 10;
const MOD_GREASE_PENCIL_THICK_NORMALIZE: i32 = 1;
const MOD_GREASE_PENCIL_THICK_WEIGHT_FACTOR: i32 = 1 << 1;
const MOD_GREASE_PENCIL_TINT_USE_WEIGHT_AS_FACTOR: i16 = 1;

/// `LEGACY_RADIUS_CONVERSION_FACTOR`: one old "pixel" of thickness as a radius.
const LEGACY_RADIUS_CONVERSION_FACTOR: f32 = 1.0 / 2000.0;

/// `legacy_object_modifiers`: each old modifier of the object in turn becomes a new one at the
/// end of `Object.modifiers`, and leaves the old list.
pub(super) fn convert(main: &mut Main<'_>, ob: usize) {
    let old_list = ListAt { block: ob, offset: offset_of!(dna::Object, greasepencil_modifiers) };
    for old in main.list_at(old_list) {
        let Some(legacy) = head::<GpencilModifierData>(main, old) else { continue };
        let converted = match legacy.r#type {
            GP_ARMATURE => armature(main, ob, old, &legacy),
            GP_ARRAY => array(main, ob, old, &legacy),
            GP_COLOR => color(main, ob, old, &legacy),
            GP_LATTICE => lattice(main, ob, old, &legacy),
            GP_LENGTH => length(main, ob, old, &legacy),
            GP_THICK => thickness(main, ob, old, &legacy),
            GP_TINT => tint(main, ob, old, &legacy),
            // `eGpencilModifierType_None` and unknown kinds: the original drops them.
            t if t <= 0 || t >= 27 => true,
            _ => {
                main.miss("4.3.3 modifiers of grease pencil objects of before 4.3 (some kinds)");
                false
            }
        };
        if converted {
            // What the old one owned (curves, color ramps) the new one has now.
            main.remlink(old_list, old);
            main.remove(old);
        }
    }
}

/// `legacy_object_modifier_influence`'s arguments: which strokes a modifier changes.
#[derive(Default)]
struct Influence<'a> {
    layer: &'a [u8],
    layer_pass: i32,
    invert_layer: bool,
    invert_layer_pass: bool,
    material: Ptr,
    material_pass: i32,
    invert_material: bool,
    invert_material_pass: bool,
    vertex_group: &'a [u8],
    invert_vertex_group: bool,
    /// The old modifier's curve, which the new one takes (null too), for kinds that have one.
    custom_curve: Option<Ptr>,
    use_custom_curve: bool,
}

impl Influence<'_> {
    /// `legacy_object_modifier_influence`.
    fn apply(&self, influence: &mut GreasePencilModifierInfluenceData) {
        let mut flag = 0;
        dna::set_str(&mut influence.layer_name, &dna::str_of(self.layer));
        if self.invert_layer {
            flag |= INVERT_LAYER_FILTER;
        }
        influence.layer_pass = self.layer_pass;
        if self.layer_pass > 0 {
            flag |= USE_LAYER_PASS_FILTER;
        }
        if self.invert_layer_pass {
            flag |= INVERT_LAYER_PASS_FILTER;
        }
        influence.material = self.material;
        if self.invert_material {
            flag |= INVERT_MATERIAL_FILTER;
        }
        influence.material_pass = self.material_pass;
        if self.material_pass > 0 {
            flag |= USE_MATERIAL_PASS_FILTER;
        }
        if self.invert_material_pass {
            flag |= INVERT_MATERIAL_PASS_FILTER;
        }
        dna::set_str(&mut influence.vertex_group_name, &dna::str_of(self.vertex_group));
        if self.invert_vertex_group {
            flag |= INVERT_VERTEX_GROUP;
        }
        if let Some(curve) = self.custom_curve {
            influence.custom_curve = curve;
        }
        if self.use_custom_curve {
            flag |= USE_CUSTOM_CURVE;
        }
        influence.flag = flag;
    }
}

/// `legacy_object_modifier_common`: the new modifier (`md`, its kind's defaults with the
/// converted settings) at the end of the object's list, with an id made from its kind's name, the
/// old one's name made unique, its modes, flags and open panels; the object's animation of the
/// old one's settings moved to the new one's.
fn add_common<T: DnaStruct>(
    main: &mut Main<'_>,
    ob: usize,
    md: &T,
    kind: i32,
    kind_name: &str,
    legacy: &GpencilModifierData,
) {
    let others: Vec<ModifierData> = modifiers(main, ob).into_iter().filter_map(|m| head(main, m)).collect();
    let b = main.add_struct(ob, md);
    main.addtail(ListAt { block: ob, offset: offset_of!(dna::Object, modifiers) }, b);
    // `BKE_modifiers_persistent_uid_init` runs while the name is still the kind's.
    let uid = random_id(hash_string(kind_name) as u32, |id| others.iter().any(|o| o.persistent_uid == id));
    let legacy_name = dna::str_of(&legacy.name).into_owned();
    let wanted = if legacy_name.is_empty() { kind_name } else { legacy_name.as_str() };
    let name = unique_name_with('.', wanted, |n| others.iter().any(|o| dna::str_of(&o.name) == n));
    modify_head::<ModifierData>(main, b, |m| {
        m.r#type = kind;
        m.persistent_uid = uid;
        dna::set_str(&mut m.name, &name);
        m.mode = legacy.mode as u32;
        m.flag = MODIFIER_FLAG_OVERRIDE_LIBRARY_LOCAL
            | (legacy.flag & (MODIFIER_FLAG_OVERRIDE_LIBRARY_LOCAL | MODIFIER_FLAG_ACTIVE));
        m.ui_expand_flag = legacy.ui_expand_flag;
    });
    let src = format!("grease_pencil_modifiers[\"{}\"]", escape(&legacy_name));
    let dst = format!("modifiers[\"{}\"]", escape(&name));
    rename_root_paths(main, ob, &src, &dst);
}

/// `AnimDataConvertor` within one ID without converters (`fcurves_convert` and
/// `fcurves_convert_finalize`): every F-curve of the ID's action, temporary action and NLA
/// strips' actions, and every driver, whose path starts with `src` starts with `dst` instead.
fn rename_root_paths(main: &mut Main<'_>, id: usize, src: &str, dst: &str) {
    let Some(adt) = animdata(main, (id, id)).and_then(|b| main.get::<dna::AnimData>(b, 0)) else { return };
    let mut actions: Vec<usize> = [adt.action, adt.tmpact].into_iter().filter_map(|a| main.resolve(id, a)).collect();
    for s in all_nla_strips(main, (id, id)) {
        if let Some(a) = main.get::<dna::NlaStrip>(s, 0).and_then(|strip| main.resolve(id, strip.act)) {
            actions.push(a);
        }
    }
    let mut paths: Vec<usize> = Vec::new();
    for a in actions {
        paths.extend(all_fcurves(main, a).into_iter().filter_map(|f| path_block(main, a, f)));
    }
    paths.extend(main.list(id, adt.drivers.first_).into_iter().filter_map(|f| path_block(main, id, f)));
    paths.sort_unstable();
    paths.dedup();
    for p in paths {
        let path = dna::str_of(main.data(p)).into_owned();
        if let Some(rest) = path.strip_prefix(src) {
            set_string(main, p, &format!("{dst}{rest}"));
        }
    }
}

/// The old modifier as its own kind.
fn old<T: DnaStruct>(main: &Main<'_>, block: usize) -> Option<T> {
    main.get::<T>(block, 0)
}

fn armature(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::ArmatureGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilArmatureModifierData::dna_default();
    md.object = l.object;
    md.deformflag = l.deformflag;
    Influence {
        vertex_group: &l.vgname,
        invert_vertex_group: l.deformflag & ARM_DEF_INVERT_VGROUP != 0,
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_ARMATURE, "Armature", legacy);
    true
}

fn array(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::ArrayGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilArrayModifierData::dna_default();
    md.object = l.object;
    md.count = l.count;
    md.flag = 0;
    for (from, to) in [
        (GP_ARRAY_UNIFORM_RANDOM_SCALE, MOD_GREASE_PENCIL_ARRAY_UNIFORM_RANDOM_SCALE),
        (GP_ARRAY_USE_OB_OFFSET, MOD_GREASE_PENCIL_ARRAY_USE_OB_OFFSET),
        (GP_ARRAY_USE_OFFSET, MOD_GREASE_PENCIL_ARRAY_USE_OFFSET),
        (GP_ARRAY_USE_RELATIVE, MOD_GREASE_PENCIL_ARRAY_USE_RELATIVE),
    ] {
        if l.flag & from != 0 {
            md.flag |= to;
        }
    }
    md.offset = l.offset;
    md.shift = l.shift;
    md.rnd_offset = l.rnd_offset;
    md.rnd_rot = l.rnd_rot;
    md.rnd_scale = l.rnd_scale;
    md.seed = l.seed;
    md.mat_rpl = l.mat_rpl;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: l.flag & GP_ARRAY_INVERT_LAYER != 0,
        invert_layer_pass: l.flag & GP_ARRAY_INVERT_LAYERPASS != 0,
        material: l.material,
        material_pass: l.pass_index,
        invert_material: l.flag & GP_ARRAY_INVERT_MATERIAL != 0,
        invert_material_pass: l.flag & GP_ARRAY_INVERT_PASS != 0,
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_ARRAY, "Array", legacy);
    true
}

fn color(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::ColorGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilColorModifierData::dna_default();
    // `GP_MODIFY_COLOR_BOTH/STROKE/FILL/HARDNESS` -> `MOD_GREASE_PENCIL_COLOR_*`; another value
    // keeps the default.
    md.color_mode = match l.modify_color {
        0 => 2,
        1 => 0,
        2 => 1,
        3 => 3,
        _ => md.color_mode,
    };
    md.hsv = l.hsv;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: l.flag & GP_COLOR_INVERT_LAYER != 0,
        invert_layer_pass: l.flag & GP_COLOR_INVERT_LAYERPASS != 0,
        material: l.material,
        material_pass: l.pass_index,
        invert_material: l.flag & GP_COLOR_INVERT_MATERIAL != 0,
        invert_material_pass: l.flag & GP_COLOR_INVERT_PASS != 0,
        custom_curve: Some(l.curve_intensity),
        use_custom_curve: l.flag & GP_COLOR_CUSTOM_CURVE != 0,
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_COLOR, "Color", legacy);
    true
}

fn lattice(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::LatticeGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilLatticeModifierData::dna_default();
    md.object = l.object;
    md.strength = l.strength;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: l.flag & GP_LATTICE_INVERT_LAYER != 0,
        invert_layer_pass: l.flag & GP_LATTICE_INVERT_LAYERPASS != 0,
        material: l.material,
        material_pass: l.pass_index,
        invert_material: l.flag & GP_LATTICE_INVERT_MATERIAL != 0,
        invert_material_pass: l.flag & GP_LATTICE_INVERT_PASS != 0,
        vertex_group: &l.vgname,
        invert_vertex_group: l.flag & GP_LATTICE_INVERT_VGROUP != 0,
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_LATTICE, "Lattice", legacy);
    true
}

fn length(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::LengthGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilLengthModifierData::dna_default();
    md.flag = l.flag;
    md.start_fac = l.start_fac;
    md.end_fac = l.end_fac;
    md.rand_start_fac = l.rand_start_fac;
    md.rand_end_fac = l.rand_end_fac;
    md.rand_offset = l.rand_offset;
    md.overshoot_fac = l.overshoot_fac;
    md.seed = l.seed;
    md.step = l.step;
    md.mode = l.mode;
    md.point_density = l.point_density;
    md.segment_influence = l.segment_influence;
    md.max_angle = l.max_angle;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: l.flag & GP_LENGTH_INVERT_LAYER != 0,
        invert_layer_pass: l.flag & GP_LENGTH_INVERT_LAYERPASS != 0,
        material: l.material,
        material_pass: l.pass_index,
        invert_material: l.flag & GP_LENGTH_INVERT_MATERIAL != 0,
        invert_material_pass: l.flag & GP_LENGTH_INVERT_PASS != 0,
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_LENGTH, "Length", legacy);
    true
}

fn thickness(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::ThickGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilThickModifierData::dna_default();
    md.flag = 0;
    if l.flag & GP_THICK_NORMALIZE != 0 {
        md.flag |= MOD_GREASE_PENCIL_THICK_NORMALIZE;
    }
    if l.flag & GP_THICK_WEIGHT_FACTOR != 0 {
        md.flag |= MOD_GREASE_PENCIL_THICK_WEIGHT_FACTOR;
    }
    md.thickness_fac = l.thickness_fac;
    md.thickness = l.thickness as f32 * LEGACY_RADIUS_CONVERSION_FACTOR;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: l.flag & GP_THICK_INVERT_LAYER != 0,
        invert_layer_pass: l.flag & GP_THICK_INVERT_LAYERPASS != 0,
        material: l.material,
        material_pass: l.pass_index,
        invert_material: l.flag & GP_THICK_INVERT_MATERIAL != 0,
        invert_material_pass: l.flag & GP_THICK_INVERT_PASS != 0,
        vertex_group: &l.vgname,
        invert_vertex_group: l.flag & GP_THICK_INVERT_VGROUP != 0,
        custom_curve: Some(l.curve_thickness),
        use_custom_curve: l.flag & GP_THICK_CUSTOM_CURVE != 0,
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_THICKNESS, "Thickness", legacy);
    true
}

fn tint(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::TintGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilTintModifierData::dna_default();
    md.flag = 0;
    if l.flag & GP_TINT_WEIGHT_FACTOR != 0 {
        md.flag |= MOD_GREASE_PENCIL_TINT_USE_WEIGHT_AS_FACTOR;
    }
    // `GPPAINT_MODE_STROKE/FILL/BOTH` -> `MOD_GREASE_PENCIL_COLOR_*`.
    md.color_mode = match l.mode {
        0 => 0,
        1 => 1,
        2 => 2,
        _ => md.color_mode,
    };
    // `GP_TINT_UNIFORM/GRADIENT` -> `MOD_GREASE_PENCIL_TINT_*`.
    md.tint_mode = match l.r#type {
        0 => 0,
        1 => 1,
        _ => md.tint_mode,
    };
    md.factor = l.factor;
    md.radius = l.radius;
    md.color = l.rgb;
    md.object = l.object;
    // The new kind's default ramp is never made: the old one's takes its place.
    md.color_ramp = l.colorband;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: l.flag & GP_TINT_INVERT_LAYER != 0,
        invert_layer_pass: l.flag & GP_TINT_INVERT_LAYERPASS != 0,
        material: l.material,
        material_pass: l.pass_index,
        invert_material: l.flag & GP_TINT_INVERT_MATERIAL != 0,
        invert_material_pass: l.flag & GP_TINT_INVERT_PASS != 0,
        vertex_group: &l.vgname,
        invert_vertex_group: l.flag & GP_TINT_INVERT_VGROUP != 0,
        custom_curve: Some(l.curve_intensity),
        use_custom_curve: l.flag & GP_TINT_CUSTOM_CURVE != 0,
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_TINT, "Tint", legacy);
    true
}
