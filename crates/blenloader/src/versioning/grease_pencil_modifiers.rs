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
//! Every kind is ported; kinds that are none of them (or kind 0) are dropped, as the original
//! drops them.

use super::anim::{animdata, escape};
use super::anim_convertor::{AnimDataConvertor, FCurveConvertor};
use super::attributes::unique_name_with;
use super::common::modifiers;
use super::nodes::{Tree, add_group, hash_string, interface_sockets, random_id};
use super::strips::{head, modify_head};
use super::{enums as e, idprop};
use crate::bmain::{ListAt, Main};
use core::mem::offset_of;
use dna::{DnaDefault, DnaStruct, GpencilModifierData, GreasePencilModifierInfluenceData, ModifierData, Ptr};

// `GpencilModifierType` (DNA_grease_pencil_modifier_types.h).
const GP_NOISE: i32 = 1;
const GP_SUBDIV: i32 = 2;
const GP_THICK: i32 = 3;
const GP_TINT: i32 = 4;
const GP_ARRAY: i32 = 5;
const GP_COLOR: i32 = 8;
const GP_LATTICE: i32 = 9;
const GP_ARMATURE: i32 = 15;
const GP_LENGTH: i32 = 20;
const GP_SIMPLIFY: i32 = 10;
const GP_SMOOTH: i32 = 11;
const GP_HOOK: i32 = 12;
const GP_OFFSET: i32 = 13;
const GP_MIRROR: i32 = 14;
const GP_TIME: i32 = 16;
const GP_MULTIPLY: i32 = 17;
const GP_TEXTURE: i32 = 18;
const GP_LINEART: i32 = 19;
const GP_WEIGHT_PROXIMITY: i32 = 21;
const GP_DASH: i32 = 22;
const GP_WEIGHT_ANGLE: i32 = 23;
const GP_SHRINKWRAP: i32 = 24;
const GP_ENVELOPE: i32 = 25;
const GP_OUTLINE: i32 = 26;
const GP_BUILD: i32 = 6;
const GP_OPACITY: i32 = 7;

// `ModifierType` (DNA_modifier_types.h).
const MOD_COLOR: i32 = 63;
const MOD_TINT: i32 = 64;
const MOD_THICKNESS: i32 = 69;
const MOD_LATTICE: i32 = 70;
const MOD_LENGTH: i32 = 73;
const MOD_ARRAY: i32 = 75;
const MOD_ARMATURE: i32 = 79;
const MOD_OPACITY: i32 = 61;
const MOD_SUBDIV: i32 = 62;
const MOD_SMOOTH: i32 = 65;
const MOD_OFFSET: i32 = 66;
const MOD_NOISE: i32 = 67;
const MOD_MIRROR: i32 = 68;
const MOD_DASH: i32 = 71;
const MOD_MULTIPLY: i32 = 72;
const MOD_WEIGHT_ANGLE: i32 = 74;
const MOD_WEIGHT_PROXIMITY: i32 = 76;
const MOD_HOOK: i32 = 77;
const MOD_LINEART: i32 = 78;
const MOD_TIME: i32 = 80;
const MOD_ENVELOPE: i32 = 81;
const MOD_OUTLINE: i32 = 82;
const MOD_SHRINKWRAP: i32 = 83;
const MOD_BUILD: i32 = 84;
const MOD_SIMPLIFY: i32 = 85;
const MOD_TEXTURE: i32 = 86;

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
const MOD_GREASE_PENCIL_DASH_USE_CYCLIC: i32 = 1;
const MOD_GREASE_PENCIL_HOOK_UNIFORM_SPACE: i32 = 1;
const MOD_GREASE_PENCIL_MIRROR_AXIS_X: i32 = 1;
const MOD_GREASE_PENCIL_MIRROR_AXIS_Y: i32 = 1 << 1;
const MOD_GREASE_PENCIL_MIRROR_AXIS_Z: i32 = 1 << 2;
const MOD_GREASE_PENCIL_MULTIPLY_ENABLE_FADING: i32 = 1 << 2;
const MOD_GREASE_PENCIL_OFFSET_UNIFORM_RANDOM_SCALE: i32 = 1;
const MOD_GREASE_PENCIL_OPACITY_USE_WEIGHT_AS_FACTOR: i32 = 1;
const MOD_GREASE_PENCIL_OPACITY_USE_UNIFORM_OPACITY: i32 = 1 << 1;
const MOD_GREASE_PENCIL_OUTLINE_KEEP_SHAPE: i32 = 1;
const MOD_GREASE_PENCIL_SMOOTH_MOD_LOCATION: i32 = 1;
const MOD_GREASE_PENCIL_SMOOTH_MOD_STRENGTH: i32 = 1 << 1;
const MOD_GREASE_PENCIL_SMOOTH_MOD_THICKNESS: i32 = 1 << 2;
const MOD_GREASE_PENCIL_SMOOTH_MOD_UV: i32 = 1 << 3;
const MOD_GREASE_PENCIL_SMOOTH_KEEP_SHAPE: i32 = 1 << 4;
const MOD_GREASE_PENCIL_TIME_KEEP_LOOP: i32 = 1;
const MOD_GREASE_PENCIL_TIME_CUSTOM_RANGE: i32 = 1 << 1;
const MOD_GREASE_PENCIL_WEIGHT_ANGLE_MULTIPLY_DATA: i32 = 1 << 5;
const MOD_GREASE_PENCIL_WEIGHT_ANGLE_INVERT_OUTPUT: i32 = 1 << 6;
const MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_INVERT_OUTPUT: i32 = 1;
const MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_MULTIPLY_DATA: i32 = 1 << 1;
const MOD_GREASE_PENCIL_BUILD_RESTRICT_TIME: i16 = 1;
const MOD_GREASE_PENCIL_BUILD_USE_FADING: i16 = 1 << 14;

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
            GP_DASH => dash(main, ob, old, &legacy),
            GP_ENVELOPE => envelope(main, ob, old, &legacy),
            GP_HOOK => hook(main, ob, old, &legacy),
            GP_MIRROR => mirror(main, ob, old, &legacy),
            GP_MULTIPLY => multiply(main, ob, old, &legacy),
            GP_NOISE => noise(main, ob, old, &legacy),
            GP_OFFSET => offset(main, ob, old, &legacy),
            GP_OPACITY => opacity(main, ob, old, &legacy),
            GP_OUTLINE => outline(main, ob, old, &legacy),
            GP_SHRINKWRAP => shrinkwrap(main, ob, old, &legacy),
            GP_SMOOTH => smooth(main, ob, old, &legacy),
            GP_SUBDIV => subdiv(main, ob, old, &legacy),
            GP_TEXTURE => texture(main, ob, old, &legacy),
            GP_TIME => time(main, ob, old, &legacy),
            GP_WEIGHT_ANGLE => weight_angle(main, ob, old, &legacy),
            GP_WEIGHT_PROXIMITY => weight_proximity(main, ob, old, &legacy),
            GP_LINEART => lineart(main, ob, old, &legacy),
            GP_BUILD => build(main, ob, old, &legacy),
            GP_SIMPLIFY => simplify(main, ob, old, &legacy),
            // `eGpencilModifierType_None` and unknown kinds: the original drops them.
            _ => true,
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
) -> (usize, String) {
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
    let mut convertor = AnimDataConvertor::within(main, (ob, ob), Vec::new());
    (convertor.root_src, convertor.root_dst) = (src, dst);
    convertor.fcurves_convert(main);
    convertor.fcurves_convert_finalize(main);
    (b, name)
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

/// Whether `bit` is set in `value`.
fn has(value: i32, bit: i32) -> bool {
    value & bit != 0
}

/// `STRNCPY` between two `char` arrays.
fn copy_str(dst: &mut [u8], src: &[u8]) {
    dna::set_str(dst, &dna::str_of(src));
}

/// The new kind's value for an old enum value; a value the original's `switch` has no case for
/// leaves what it had (`keep`).
fn mapped<T: Copy>(value: i32, table: &[(i32, T)], keep: T) -> T {
    table.iter().find(|(from, _)| *from == value).map_or(keep, |&(_, to)| to)
}

/// The curve `init_influence_data(.., true)` makes, for kinds whose conversion does not pass the
/// old modifier's curve on (`legacy_object_modifier_influence` with no `custom_curve`).
fn init_influence_curve<T: DnaStruct>(main: &mut Main<'_>, ob: usize, block: usize, set: impl FnOnce(&mut T, Ptr)) {
    let curve = super::common::line_curve(main, ob, true, |_| {});
    modify_head::<T>(main, block, |m| set(m, curve));
}

/// The first `n` of an array of old segments, as far as the file has them.
fn old_segments<T: DnaStruct>(main: &Main<'_>, block: usize, segments: Ptr, n: i32) -> Vec<T> {
    let all = main.resolve(block, segments).map(|b| main.get_all::<T>(b)).unwrap_or_default();
    all.into_iter().take(usize::try_from(n).unwrap_or(0)).collect()
}

/// `legacy_object_modifier_dash`.
fn dash(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_LAYERPASS: i32 = 1 << 2;
    const INVERT_MATERIAL: i32 = 1 << 3;
    const USE_CYCLIC: i32 = 1 << 7;
    let Some(l) = old::<dna::DashGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilDashModifierData::dna_default();
    md.dash_offset = l.dash_offset;
    md.segment_active_index = l.segment_active_index;
    // The array `init_data` made is replaced by one segment per old segment.
    let segments: Vec<dna::GreasePencilDashModifierSegment> =
        old_segments::<dna::DashGpencilModifierSegment>(main, block, l.segments, l.segments_len)
            .iter()
            .map(|src| {
                let mut dst: dna::GreasePencilDashModifierSegment = bytemuck::Zeroable::zeroed();
                copy_str(&mut dst.name, &src.name);
                dst.flag = if has(src.flag, USE_CYCLIC) { MOD_GREASE_PENCIL_DASH_USE_CYCLIC } else { 0 };
                dst.dash = src.dash;
                dst.gap = src.gap;
                dst.opacity = src.opacity;
                dst.radius = src.radius;
                dst.mat_nr = src.mat_nr;
                dst
            })
            .collect();
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    let (b, _) = add_common(main, ob, &md, MOD_DASH, "Dot Dash", legacy);
    let array = if segments.is_empty() { Ptr::NULL } else { main.add_data(ob, &segments) };
    modify_head::<dna::GreasePencilDashModifierData>(main, b, |m| {
        m.segments_array = array;
        m.segments_num = segments.len() as i32;
    });
    true
}

/// `legacy_object_modifier_envelope`.
fn envelope(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_VGROUP: i32 = 1 << 2;
    const INVERT_LAYERPASS: i32 = 1 << 3;
    const INVERT_MATERIAL: i32 = 1 << 4;
    let Some(l) = old::<dna::EnvelopeGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilEnvelopeModifierData::dna_default();
    // `GP_ENVELOPE_DEFORM/SEGMENTS/FILLS` -> `MOD_GREASE_PENCIL_ENVELOPE_*`.
    md.mode = mapped(l.mode, &[(0, 0), (1, 1), (2, 2)], md.mode);
    md.mat_nr = l.mat_nr;
    md.thickness = l.thickness;
    md.strength = l.strength;
    md.skip = l.skip;
    md.spread = l.spread;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, INVERT_VGROUP),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_ENVELOPE, "Envelope", legacy);
    true
}

/// `legacy_object_modifier_hook`.
fn hook(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_VGROUP: i32 = 1 << 2;
    const UNIFORM_SPACE: i32 = 1 << 3;
    const INVERT_LAYERPASS: i32 = 1 << 4;
    const INVERT_MATERIAL: i32 = 1 << 5;
    let Some(l) = old::<dna::HookGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilHookModifierData::dna_default();
    md.flag = if has(l.flag, UNIFORM_SPACE) { MOD_GREASE_PENCIL_HOOK_UNIFORM_SPACE } else { 0 };
    // `eGPHook_Falloff_*` -> `MOD_GREASE_PENCIL_HOOK_Falloff_*`: None, Curve, Sharp, Smooth,
    // Root, Linear, Const, Sphere, InvSquare, in the same order.
    md.falloff_type = mapped(
        i32::from(l.falloff_type),
        &[(0, 0u8), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5), (6, 6), (7, 7), (8, 8)],
        md.falloff_type,
    );
    md.object = l.object;
    copy_str(&mut md.subtarget, &l.subtarget);
    md.parentinv = l.parentinv;
    md.cent = l.cent;
    md.falloff = l.falloff;
    md.force = l.force;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, INVERT_VGROUP),
        custom_curve: Some(l.curfalloff),
        use_custom_curve: true,
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_HOOK, "Hook", legacy);
    true
}

/// `legacy_object_modifier_mirror`.
fn mirror(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const AXIS_X: i32 = 1 << 3;
    const AXIS_Y: i32 = 1 << 4;
    const AXIS_Z: i32 = 1 << 5;
    const INVERT_LAYERPASS: i32 = 1 << 6;
    const INVERT_MATERIAL: i32 = 1 << 7;
    let Some(l) = old::<dna::MirrorGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilMirrorModifierData::dna_default();
    md.object = l.object;
    md.flag = 0;
    for (from, to) in [
        (AXIS_X, MOD_GREASE_PENCIL_MIRROR_AXIS_X),
        (AXIS_Y, MOD_GREASE_PENCIL_MIRROR_AXIS_Y),
        (AXIS_Z, MOD_GREASE_PENCIL_MIRROR_AXIS_Z),
    ] {
        if has(l.flag, from) {
            md.flag |= to;
        }
    }
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_MIRROR, "Mirror", legacy);
    true
}

/// `legacy_object_modifier_multiply`.
fn multiply(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    // The original's `flag` holds the mirror modifier's flags (a quirk it notes), its own go in
    // `flags`.
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_LAYERPASS: i32 = 1 << 6;
    const INVERT_MATERIAL: i32 = 1 << 7;
    const ENABLE_FADING: i32 = 1 << 2;
    let Some(l) = old::<dna::MultiplyGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilMultiModifierData::dna_default();
    md.flag = if has(l.flags, ENABLE_FADING) { MOD_GREASE_PENCIL_MULTIPLY_ENABLE_FADING } else { 0 };
    md.duplications = l.duplications;
    md.distance = l.distance;
    md.offset = l.offset;
    md.fading_center = l.fading_center;
    md.fading_thickness = l.fading_thickness;
    md.fading_opacity = l.fading_opacity;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    let (b, _) = add_common(main, ob, &md, MOD_MULTIPLY, "Multiple Strokes", legacy);
    // No curve is passed on: the one `init_data` made stays.
    init_influence_curve::<dna::GreasePencilMultiModifierData>(main, ob, b, |m, c| m.influence.custom_curve = c);
    true
}

/// `legacy_object_modifier_noise`.
fn noise(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const CUSTOM_CURVE: i32 = 1 << 5;
    const INVERT_LAYER: i32 = 1 << 6;
    const INVERT_PASS: i32 = 1 << 7;
    const INVERT_VGROUP: i32 = 1 << 8;
    const INVERT_LAYERPASS: i32 = 1 << 10;
    const INVERT_MATERIAL: i32 = 1 << 11;
    let Some(l) = old::<dna::NoiseGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilNoiseModifierData::dna_default();
    md.flag = l.flag;
    md.factor = l.factor;
    md.factor_strength = l.factor_strength;
    md.factor_thickness = l.factor_thickness;
    md.factor_uvs = l.factor_uvs;
    md.noise_scale = l.noise_scale;
    md.noise_offset = l.noise_offset;
    md.noise_mode = l.noise_mode;
    md.step = l.step;
    md.seed = l.seed;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, INVERT_VGROUP),
        custom_curve: Some(l.curve_intensity),
        use_custom_curve: has(l.flag, CUSTOM_CURVE),
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_NOISE, "Noise", legacy);
    true
}

/// `legacy_object_modifier_offset`.
fn offset(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_VGROUP: i32 = 1 << 2;
    const INVERT_LAYERPASS: i32 = 1 << 3;
    const INVERT_MATERIAL: i32 = 1 << 4;
    const UNIFORM_RANDOM_SCALE: i32 = 1 << 5;
    let Some(l) = old::<dna::OffsetGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilOffsetModifierData::dna_default();
    md.flag = if has(l.flag, UNIFORM_RANDOM_SCALE) { MOD_GREASE_PENCIL_OFFSET_UNIFORM_RANDOM_SCALE } else { 0 };
    // `GP_OFFSET_RANDOM/LAYER/MATERIAL/STROKE` -> `MOD_GREASE_PENCIL_OFFSET_*`.
    md.offset_mode = mapped(l.mode, &[(0, 0), (1, 1), (2, 2), (3, 3)], md.offset_mode);
    md.loc = l.loc;
    md.rot = l.rot;
    md.scale = l.scale;
    md.stroke_loc = l.rnd_offset;
    md.stroke_rot = l.rnd_rot;
    md.stroke_scale = l.rnd_scale;
    md.seed = l.seed;
    md.stroke_step = l.stroke_step;
    md.stroke_start_offset = l.stroke_start_offset;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, INVERT_VGROUP),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_OFFSET, "Offset", legacy);
    true
}

/// `legacy_object_modifier_opacity`, with its two `AnimDataConvertor`s for the properties it
/// renamed (`factor` to `color_factor`, `hardness` to `hardness_factor`).
fn opacity(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_VGROUP: i32 = 1 << 2;
    const INVERT_LAYERPASS: i32 = 1 << 4;
    const INVERT_MATERIAL: i32 = 1 << 5;
    const CUSTOM_CURVE: i32 = 1 << 6;
    const NORMALIZE: i32 = 1 << 7;
    const WEIGHT_FACTOR: i32 = 1 << 8;
    let Some(l) = old::<dna::OpacityGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilOpacityModifierData::dna_default();
    md.flag = 0;
    if has(l.flag, NORMALIZE) {
        md.flag |= MOD_GREASE_PENCIL_OPACITY_USE_UNIFORM_OPACITY;
    }
    if has(l.flag, WEIGHT_FACTOR) {
        md.flag |= MOD_GREASE_PENCIL_OPACITY_USE_WEIGHT_AS_FACTOR;
    }
    // `GP_MODIFY_COLOR_BOTH/STROKE/FILL/HARDNESS` -> `MOD_GREASE_PENCIL_COLOR_*`.
    md.color_mode = mapped(i32::from(l.modify_color), &[(0, 2u8), (1, 0), (2, 1), (3, 3)], md.color_mode);
    md.color_factor = l.factor;
    md.hardness_factor = l.hardness;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, INVERT_VGROUP),
        custom_curve: Some(l.curve_intensity),
        use_custom_curve: has(l.flag, CUSTOM_CURVE),
    }
    .apply(&mut md.influence);
    let (_, name) = add_common(main, ob, &md, MOD_OPACITY, "Opacity", legacy);
    let root = format!("modifiers[\"{}\"]", escape(&name));
    // Two convertors, one per renamed property.
    for pair in
        [FCurveConvertor::new(".factor", ".color_factor"), FCurveConvertor::new(".hardness", ".hardness_factor")]
    {
        let mut convertor = AnimDataConvertor::within(main, (ob, ob), vec![pair]);
        (convertor.root_src, convertor.root_dst) = (root.clone(), root.clone());
        convertor.fcurves_convert(main);
        convertor.fcurves_convert_finalize(main);
    }
    true
}

/// `legacy_object_modifier_outline`.
fn outline(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_LAYERPASS: i32 = 1 << 2;
    const INVERT_MATERIAL: i32 = 1 << 3;
    const KEEP_SHAPE: i32 = 1 << 4;
    let Some(l) = old::<dna::OutlineGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilOutlineModifierData::dna_default();
    md.flag = if has(l.flag, KEEP_SHAPE) { MOD_GREASE_PENCIL_OUTLINE_KEEP_SHAPE } else { 0 };
    md.object = l.object;
    md.outline_material = l.outline_material;
    md.sample_length = l.sample_length;
    md.subdiv = l.subdiv;
    md.thickness = l.thickness;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_OUTLINE, "Outline", legacy);
    true
}

/// `legacy_object_modifier_shrinkwrap`.
fn shrinkwrap(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_LAYERPASS: i32 = 1 << 3;
    const INVERT_MATERIAL: i32 = 1 << 4;
    const INVERT_VGROUP: i32 = 1 << 6;
    let Some(l) = old::<dna::ShrinkwrapGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilShrinkwrapModifierData::dna_default();
    // Shrinkwrap's enums and flags have no types of their own: copied as they are.
    md.shrink_type = l.shrink_type;
    md.shrink_opts = l.shrink_opts;
    md.shrink_mode = l.shrink_mode;
    md.proj_axis = l.proj_axis;
    md.target = l.target;
    md.aux_target = l.aux_target;
    md.keep_dist = l.keep_dist;
    md.proj_limit = l.proj_limit;
    md.subsurf_levels = l.subsurf_levels;
    md.smooth_factor = l.smooth_factor;
    md.smooth_step = l.smooth_step;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, INVERT_VGROUP),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_SHRINKWRAP, "Shrinkwrap", legacy);
    true
}

/// `legacy_object_modifier_smooth`.
fn smooth(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const MOD_LOCATION: i32 = 1;
    const MOD_STRENGTH: i32 = 1 << 1;
    const MOD_THICKNESS: i32 = 1 << 2;
    const INVERT_LAYER: i32 = 1 << 3;
    const INVERT_PASS: i32 = 1 << 4;
    const INVERT_VGROUP: i32 = 1 << 5;
    const MOD_UV: i32 = 1 << 6;
    const INVERT_LAYERPASS: i32 = 1 << 7;
    // The original's own value: the same bit as `INVERT_PASS`.
    const INVERT_MATERIAL: i32 = 1 << 4;
    const CUSTOM_CURVE: i32 = 1 << 8;
    const KEEP_SHAPE: i32 = 1 << 9;
    let Some(l) = old::<dna::SmoothGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilSmoothModifierData::dna_default();
    md.flag = 0;
    for (from, to) in [
        (MOD_LOCATION, MOD_GREASE_PENCIL_SMOOTH_MOD_LOCATION),
        (MOD_STRENGTH, MOD_GREASE_PENCIL_SMOOTH_MOD_STRENGTH),
        (MOD_THICKNESS, MOD_GREASE_PENCIL_SMOOTH_MOD_THICKNESS),
        (MOD_UV, MOD_GREASE_PENCIL_SMOOTH_MOD_UV),
        (KEEP_SHAPE, MOD_GREASE_PENCIL_SMOOTH_KEEP_SHAPE),
    ] {
        if has(l.flag, from) {
            md.flag |= to;
        }
    }
    md.factor = l.factor;
    md.step = l.step;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, INVERT_VGROUP),
        custom_curve: Some(l.curve_intensity),
        use_custom_curve: has(l.flag, CUSTOM_CURVE),
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_SMOOTH, "Smooth", legacy);
    true
}

/// `legacy_object_modifier_subdiv`.
fn subdiv(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1 << 1;
    const INVERT_PASS: i32 = 1 << 2;
    const INVERT_LAYERPASS: i32 = 1 << 3;
    const INVERT_MATERIAL: i32 = 1 << 4;
    let Some(l) = old::<dna::SubdivGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilSubdivModifierData::dna_default();
    // `GP_SUBDIV_CATMULL/SIMPLE` -> `MOD_GREASE_PENCIL_SUBDIV_*`.
    md.r#type = mapped(i32::from(l.r#type), &[(0, 0), (1, 1)], md.r#type);
    md.level = l.level;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_SUBDIV, "Subdivide", legacy);
    true
}

/// `legacy_object_modifier_texture`.
fn texture(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_VGROUP: i32 = 1 << 2;
    const INVERT_LAYERPASS: i32 = 1 << 3;
    const INVERT_MATERIAL: i32 = 1 << 4;
    let Some(l) = old::<dna::TextureGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilTextureModifierData::dna_default();
    // `STROKE/FILL/STROKE_AND_FILL` -> `MOD_GREASE_PENCIL_TEXTURE_*`.
    md.mode = mapped(i32::from(l.mode), &[(0, 0i16), (1, 1), (2, 2)], md.mode);
    // `GP_TEX_FIT_STROKE/CONSTANT_LENGTH` -> `MOD_GREASE_PENCIL_TEXTURE_FIT_STROKE/CONSTANT_LENGTH`.
    md.fit_method = mapped(i32::from(l.fit_method), &[(0, 0i16), (1, 1)], md.fit_method);
    md.uv_offset = l.uv_offset;
    md.uv_scale = l.uv_scale;
    md.fill_rotation = l.fill_rotation;
    md.fill_offset = l.fill_offset;
    md.fill_scale = l.fill_scale;
    md.layer_pass = l.layer_pass;
    md.alignment_rotation = l.alignment_rotation;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, INVERT_VGROUP),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_TEXTURE, "TextureMapping", legacy);
    true
}

/// `legacy_object_modifier_time`.
fn time(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const KEEP_LOOP: i32 = 1 << 1;
    const INVERT_LAYERPASS: i32 = 1 << 2;
    const CUSTOM_RANGE: i32 = 1 << 3;
    let Some(l) = old::<dna::TimeGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilTimeModifierData::dna_default();
    md.flag = 0;
    if has(l.flag, CUSTOM_RANGE) {
        md.flag |= MOD_GREASE_PENCIL_TIME_CUSTOM_RANGE;
    }
    if has(l.flag, KEEP_LOOP) {
        md.flag |= MOD_GREASE_PENCIL_TIME_KEEP_LOOP;
    }
    // `GP_TIME_MODE_NORMAL/REVERSE/FIX/PINGPONG/CHAIN` -> `MOD_GREASE_PENCIL_TIME_MODE_*`.
    md.mode = mapped(l.mode, &[(0, 0), (1, 1), (2, 2), (3, 3), (4, 4)], md.mode);
    md.offset = l.offset;
    md.frame_scale = l.frame_scale;
    md.sfra = l.sfra;
    md.efra = l.efra;
    md.segment_active_index = l.segment_active_index;
    // The array `init_data` made is replaced by one segment per old segment.
    let segments: Vec<dna::GreasePencilTimeModifierSegment> =
        old_segments::<dna::TimeGpencilModifierSegment>(main, block, l.segments, l.segments_len)
            .iter()
            .map(|src| {
                let mut dst: dna::GreasePencilTimeModifierSegment = bytemuck::Zeroable::zeroed();
                copy_str(&mut dst.name, &src.name);
                // `GP_TIME_SEG_MODE_NORMAL/REVERSE/PINGPONG` -> `MOD_GREASE_PENCIL_TIME_SEG_MODE_*`.
                dst.segment_mode = mapped(src.seg_mode, &[(0, 0), (1, 1), (2, 2)], 0);
                dst.segment_start = src.seg_start;
                dst.segment_end = src.seg_end;
                dst.segment_repeat = src.seg_repeat;
                dst
            })
            .collect();
    // The old modifier has a material pointer, which it never uses.
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    let (b, _) = add_common(main, ob, &md, MOD_TIME, "TimeOffset", legacy);
    let array = if segments.is_empty() { Ptr::NULL } else { main.add_data(ob, &segments) };
    modify_head::<dna::GreasePencilTimeModifierData>(main, b, |m| {
        m.segments_array = array;
        m.segments_num = segments.len() as i32;
    });
    true
}

// The old weight modifiers' flags (`eWeightGpencil_Flag`).
const GP_WEIGHT_INVERT_LAYER: i32 = 1;
const GP_WEIGHT_INVERT_PASS: i32 = 1 << 1;
const GP_WEIGHT_INVERT_VGROUP: i32 = 1 << 2;
const GP_WEIGHT_INVERT_LAYERPASS: i32 = 1 << 3;
const GP_WEIGHT_INVERT_MATERIAL: i32 = 1 << 4;
const GP_WEIGHT_MULTIPLY_DATA: i32 = 1 << 5;
const GP_WEIGHT_INVERT_OUTPUT: i32 = 1 << 6;

/// `legacy_object_modifier_weight_angle`.
fn weight_angle(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::WeightAngleGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilWeightAngleModifierData::dna_default();
    md.flag = 0;
    if has(l.flag, GP_WEIGHT_MULTIPLY_DATA) {
        md.flag |= MOD_GREASE_PENCIL_WEIGHT_ANGLE_MULTIPLY_DATA;
    }
    if has(l.flag, GP_WEIGHT_INVERT_OUTPUT) {
        md.flag |= MOD_GREASE_PENCIL_WEIGHT_ANGLE_INVERT_OUTPUT;
    }
    // `GP_SPACE_LOCAL/WORLD` -> `MOD_GREASE_PENCIL_WEIGHT_ANGLE_SPACE_*`.
    md.space = mapped(i32::from(l.space), &[(0, 0i16), (1, 1)], md.space);
    md.axis = l.axis;
    copy_str(&mut md.target_vgname, &l.target_vgname);
    md.min_weight = l.min_weight;
    md.angle = l.angle;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, GP_WEIGHT_INVERT_LAYER),
        invert_layer_pass: has(l.flag, GP_WEIGHT_INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, GP_WEIGHT_INVERT_MATERIAL),
        invert_material_pass: has(l.flag, GP_WEIGHT_INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, GP_WEIGHT_INVERT_VGROUP),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_WEIGHT_ANGLE, "Weight Angle", legacy);
    true
}

/// `legacy_object_modifier_weight_proximity`.
fn weight_proximity(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::WeightProxGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilWeightProximityModifierData::dna_default();
    md.flag = 0;
    if has(l.flag, GP_WEIGHT_MULTIPLY_DATA) {
        md.flag |= MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_MULTIPLY_DATA;
    }
    if has(l.flag, GP_WEIGHT_INVERT_OUTPUT) {
        md.flag |= MOD_GREASE_PENCIL_WEIGHT_PROXIMITY_INVERT_OUTPUT;
    }
    copy_str(&mut md.target_vgname, &l.target_vgname);
    md.min_weight = l.min_weight;
    md.dist_start = l.dist_start;
    md.dist_end = l.dist_end;
    md.object = l.object;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, GP_WEIGHT_INVERT_LAYER),
        invert_layer_pass: has(l.flag, GP_WEIGHT_INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, GP_WEIGHT_INVERT_MATERIAL),
        invert_material_pass: has(l.flag, GP_WEIGHT_INVERT_PASS),
        vertex_group: &l.vgname,
        invert_vertex_group: has(l.flag, GP_WEIGHT_INVERT_VGROUP),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_WEIGHT_PROXIMITY, "Weight Proximity", legacy);
    true
}

/// `legacy_object_modifier_lineart`, with `greasepencil::convert::lineart_wrap_v3` (same file):
/// the old modifier's settings, its thickness (in pixels) as a radius.
fn lineart(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    let Some(l) = old::<dna::LineartGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilLineartModifierData::dna_default();
    md.edge_types = l.edge_types;
    md.source_type = l.source_type;
    md.use_multiple_levels = l.use_multiple_levels;
    md.level_start = l.level_start;
    md.level_end = l.level_end;
    md.source_camera = l.source_camera;
    md.light_contour_object = l.light_contour_object;
    md.source_object = l.source_object;
    md.source_collection = l.source_collection;
    md.target_material = l.target_material;
    copy_str(&mut md.target_layer, &l.target_layer);
    copy_str(&mut md.source_vertex_group, &l.source_vertex_group);
    copy_str(&mut md.vgname, &l.vgname);
    md.overscan = l.overscan;
    md.shadow_camera_fov = l.shadow_camera_fov;
    md.shadow_camera_size = l.shadow_camera_size;
    md.shadow_camera_near = l.shadow_camera_near;
    md.shadow_camera_far = l.shadow_camera_far;
    md.opacity = l.opacity;
    md.radius = f32::from(l.thickness) * LEGACY_RADIUS_CONVERSION_FACTOR;
    md.mask_switches = l.mask_switches;
    md.material_mask_bits = l.material_mask_bits;
    md.intersection_mask = l.intersection_mask;
    md.shadow_selection = l.shadow_selection;
    md.silhouette_selection = l.silhouette_selection;
    md.crease_threshold = l.crease_threshold;
    md.angle_splitting_threshold = l.angle_splitting_threshold;
    md.chain_smooth_tolerance = l.chain_smooth_tolerance;
    md.chaining_image_threshold = l.chaining_image_threshold;
    md.calculation_flags = l.calculation_flags;
    md.flags = l.flags;
    md.stroke_depth_offset = l.stroke_depth_offset;
    md.level_start_override = l.level_start_override;
    md.level_end_override = l.level_end_override;
    md.edge_types_override = l.edge_types_override;
    md.shadow_selection_override = l.shadow_selection_override;
    md.shadow_use_silhouette_override = l.shadow_use_silhouette_override;
    md.cache = l.cache;
    md.la_data_ptr = l.la_data_ptr;
    add_common(main, ob, &md, MOD_LINEART, "Lineart", legacy);
    true
}

/// `legacy_object_modifier_build`.
fn build(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const RESTRICT_TIME: i32 = 1 << 2;
    const INVERT_LAYERPASS: i32 = 1 << 3;
    const USE_FADING: i32 = 1 << 4;
    let Some(l) = old::<dna::BuildGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilBuildModifierData::dna_default();
    let flag = i32::from(l.flag);
    md.flag = 0;
    if has(flag, RESTRICT_TIME) {
        md.flag |= MOD_GREASE_PENCIL_BUILD_RESTRICT_TIME;
    }
    if has(flag, USE_FADING) {
        md.flag |= MOD_GREASE_PENCIL_BUILD_USE_FADING;
    }
    // Each `switch` has a default case: sequential, start, frames, grow.
    md.mode = mapped(i32::from(l.mode), &[(1, 1i16), (2, 2)], 0);
    md.time_alignment = mapped(i32::from(l.time_alignment), &[(1, 1i16)], 0);
    md.time_mode = mapped(i32::from(l.time_mode), &[(1, 1i16), (2, 2)], 0);
    md.transition = mapped(i32::from(l.transition), &[(1, 1i16), (2, 2)], 0);
    md.start_frame = l.start_frame;
    md.end_frame = l.end_frame;
    md.start_delay = l.start_delay;
    md.length = l.length;
    md.fade_fac = l.fade_fac;
    md.fade_opacity_strength = l.fade_opacity_strength;
    md.fade_thickness_strength = l.fade_thickness_strength;
    md.percentage_fac = l.percentage_fac;
    md.speed_fac = l.speed_fac;
    md.speed_maxgap = l.speed_maxgap;
    md.object = l.object;
    copy_str(&mut md.target_vgname, &l.target_vgname);
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(flag, INVERT_LAYER),
        invert_layer_pass: has(flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: false,
        invert_material_pass: has(flag, INVERT_PASS),
        vertex_group: &l.target_vgname,
        ..Influence::default()
    }
    .apply(&mut md.influence);
    add_common(main, ob, &md, MOD_BUILD, "Build", legacy);
    true
}

/// `legacy_object_modifier_simplify`.
fn simplify(main: &mut Main<'_>, ob: usize, block: usize, legacy: &GpencilModifierData) -> bool {
    const INVERT_LAYER: i32 = 1;
    const INVERT_PASS: i32 = 1 << 1;
    const INVERT_LAYERPASS: i32 = 1 << 2;
    const INVERT_MATERIAL: i32 = 1 << 3;
    let Some(l) = old::<dna::SimplifyGpencilModifierData>(main, block) else { return false };
    let mut md = dna::GreasePencilSimplifyModifierData::dna_default();
    // `GP_SIMPLIFY_FIXED/ADAPTIVE/SAMPLE/MERGE` -> `MOD_GREASE_PENCIL_SIMPLIFY_*`.
    md.mode = mapped(i32::from(l.mode), &[(0, 0i16), (1, 1), (2, 2), (3, 3)], md.mode);
    md.step = l.step;
    md.factor = l.factor;
    md.length = l.length;
    md.sharp_threshold = l.sharp_threshold;
    md.distance = l.distance;
    Influence {
        layer: &l.layername,
        layer_pass: l.layer_pass,
        invert_layer: has(l.flag, INVERT_LAYER),
        invert_layer_pass: has(l.flag, INVERT_LAYERPASS),
        material: l.material,
        material_pass: l.pass_index,
        invert_material: has(l.flag, INVERT_MATERIAL),
        invert_material_pass: has(l.flag, INVERT_PASS),
        ..Influence::default()
    }
    .apply(&mut md.influence);
    let (b, _) = add_common(main, ob, &md, MOD_SIMPLIFY, "Simplify", legacy);
    // No curve is passed on: the one `init_data` made stays.
    init_influence_curve::<dna::GreasePencilSimplifyModifierData>(main, ob, b, |m, c| m.influence.custom_curve = c);
    true
}

/// `legacy_object_thickness_modifier_thickness_anim`: the animation of the thickness modifiers'
/// "uniform thickness", which now is a radius, scaled to it (`fcurve_convert_thickness_cb`).
pub(super) fn thickness_animation(main: &mut Main<'_>, ob: usize) {
    if animdata(main, (ob, ob)).is_none() {
        return;
    }
    // The path stays; `fcurves_convert` finds the F-curves by their complete path.
    let mut convertor = AnimDataConvertor::within(
        main,
        (ob, ob),
        vec![FCurveConvertor::with_callback(".thickness", ".thickness", convert_thickness_cb)],
    );
    for md in modifiers(main, ob) {
        let Some(m) = head::<ModifierData>(main, md).filter(|m| m.r#type == MOD_THICKNESS) else { continue };
        let root = format!("modifiers[\"{}\"]", escape(&dna::str_of(&m.name)));
        (convertor.root_src, convertor.root_dst) = (root.clone(), root);
        if !convertor.source_has_animation_to_convert(main) {
            continue;
        }
        convertor.fcurves_convert(main);
    }
    convertor.fcurves_convert_finalize(main);
}

/// `fcurve_convert_thickness_cb` as the convertors call it.
fn convert_thickness_cb(main: &mut Main<'_>, owner: usize, f: usize) {
    scale_fcurve_values(main, owner, f, LEGACY_RADIUS_CONVERSION_FACTOR);
}

/// `BKE_fcurve_is_cyclic` of an F-curve in the file: whether its first modifier is a plain
/// Cycles one that repeats the curve for ever (`BKE_fcurve_get_cycle_type`).
fn fcurve_is_cyclic(main: &Main<'_>, owner: usize, c: &dna::FCurve) -> bool {
    const FMODIFIER_FLAG_DISABLED: i16 = 1;
    const FMODIFIER_FLAG_MUTED: i16 = 1 << 3;
    const FMODIFIER_FLAG_RANGERESTRICT: i16 = 1 << 4;
    const FMODIFIER_FLAG_USEINFLUENCE: i16 = 1 << 5;
    const FCM_EXTRAPOLATE_CYCLIC: i16 = 1;
    const FCM_EXTRAPOLATE_CYCLIC_OFFSET: i16 = 2;
    let Some(fcm) = main.list(owner, c.modifiers.first_).first().and_then(|&m| main.get::<dna::FModifier>(m, 0)) else {
        return false;
    };
    let Some(data) = main.resolve(owner, fcm.data).and_then(|d| main.get::<dna::FMod_Cycles>(d, 0)) else {
        return false;
    };
    if i32::from(fcm.r#type) != e::FMODIFIER_TYPE_CYCLES {
        return false;
    }
    let off =
        FMODIFIER_FLAG_DISABLED | FMODIFIER_FLAG_MUTED | FMODIFIER_FLAG_RANGERESTRICT | FMODIFIER_FLAG_USEINFLUENCE;
    if fcm.flag & off != 0 || data.after_cycles != 0 || data.before_cycles != 0 {
        return false;
    }
    let cyclic = |m: i16| m == FCM_EXTRAPOLATE_CYCLIC || m == FCM_EXTRAPOLATE_CYCLIC_OFFSET;
    cyclic(data.before_mode) && cyclic(data.after_mode)
}

/// `fcurve_convert_thickness_cb`: every key's values (handles too) and every sample times
/// `factor`, the "int values" flag off, then the handles recalculated (`BKE_fcurve_handles_recalc`,
/// which is `curvehandles::fcurve_handles::handles_recalc`).
fn scale_fcurve_values(main: &mut Main<'_>, owner: usize, f: usize, factor: f32) {
    const FCURVE_INT_VALUES: i16 = 1 << 11;
    // `BEZT_FLAG_SELECT`, the handles' selection flag `BKE_fcurve_handles_recalc` passes.
    const BEZT_FLAG_SELECT: u8 = 1;
    let Some(c) = main.get::<dna::FCurve>(f, 0) else { return };
    let cyclic = fcurve_is_cyclic(main, owner, &c);
    if let Some(b) = main.resolve(owner, c.bezt) {
        let mut keys = main.get_all::<dna::BezTriple>(b);
        let n = keys.len().min(c.totvert as usize);
        for k in keys.iter_mut().take(n) {
            for v in &mut k.vec {
                v[1] *= factor;
            }
        }
        if let Some(used) = keys.get_mut(..n) {
            curvehandles::fcurve_handles::handles_recalc(used, c.extend, c.auto_smoothing, cyclic, BEZT_FLAG_SELECT);
        }
        main.set_array(b, &keys);
    }
    if let Some(b) = main.resolve(owner, c.fpt) {
        let mut points = main.get_all::<dna::FPoint>(b);
        for p in points.iter_mut().take(c.totvert as usize) {
            p.vec[1] *= factor;
        }
        main.set_array(b, &points);
    }
    main.modify::<dna::FCurve>(f, 0, |c| c.flag &= !FCURVE_INT_VALUES);
}

/// `BKE_modifier_new`'s header for a kind enabled in edit mode, named `wanted` (cut to a name's
/// length) made unique (`BKE_modifier_unique_name`), at the end of the list, its id made from
/// that name (`BKE_modifiers_persistent_uid_init` after `BLI_addtail`): how the layer adjustments
/// and the thickness factor add their modifiers.
fn add_named<T: DnaStruct>(main: &mut Main<'_>, ob: usize, md: &T, kind: i32, wanted: &str) -> usize {
    let others: Vec<ModifierData> = modifiers(main, ob).into_iter().filter_map(|m| head(main, m)).collect();
    let mut cut = [0u8; 64];
    dna::set_str(&mut cut, wanted);
    let name = unique_name_with('.', &dna::str_of(&cut), |n| others.iter().any(|o| dna::str_of(&o.name) == n));
    let uid = random_id(hash_string(&name) as u32, |id| others.iter().any(|o| o.persistent_uid == id));
    let b = main.add_struct(ob, md);
    main.addtail(ListAt { block: ob, offset: offset_of!(dna::Object, modifiers) }, b);
    modify_head::<ModifierData>(main, b, |m| {
        m.r#type = kind;
        m.persistent_uid = uid;
        dna::set_str(&mut m.name, &name);
        m.mode = (e::eModifierMode_Realtime | e::eModifierMode_Render | e::eModifierMode_Editmode) as u32;
        m.flag = MODIFIER_FLAG_OVERRIDE_LIBRARY_LOCAL;
        m.ui_expand_flag = 1;
    });
    b
}

/// `OFFSET_RADIUS_NODETREE_NAME`.
const OFFSET_RADIUS: &str = "Offset Radius GPv3 Conversion";

/// `offset_radius_ntree_ensure` for a local object: the group of that name if the file has one,
/// else a new one (`offset_radius_node_tree_add`, made by Blender into `nodes.blend`) with no
/// users (`id_us_min`; the modifiers' uses are not counted).
fn offset_radius_tree(main: &mut Main<'_>) -> Option<usize> {
    let named = |main: &Main<'_>, nt: usize| {
        main.get::<dna::bNodeTree>(nt, 0)
            .is_some_and(|t| t.id.lib.is_null() && dna::str_of(&t.id.name).get(2..) == Some(OFFSET_RADIUS))
    };
    if let Some(nt) = main.ids(*b"NT").into_iter().find(|&nt| named(main, nt)) {
        return Some(nt);
    }
    let nt = add_group(main, OFFSET_RADIUS)?;
    main.modify::<dna::bNodeTree>(nt, 0, |t| t.id.us = 0);
    // The original sets the offset's subtype in its data only, so its type stays
    // "NodeSocketFloat"; set from Python, as in the template, it is in the type's name.
    for (b, s) in interface_sockets(main, Tree { owner: nt, block: nt }) {
        let idname = main.string(nt, s.socket_type).unwrap_or_default();
        let ptr = main.add_str(nt, super::v401::base_socket_idname(&idname));
        main.modify::<dna::bNodeTreeInterfaceSocket>(b, 0, |s| s.socket_type = ptr);
    }
    Some(nt)
}

/// `layer_adjustments_to_modifiers`: each layer's tint becomes a Tint modifier of that layer and
/// its thickness change a "Thickness <layer>" modifier of the Offset Radius group, after all the
/// others. Their animation moves from the data's action to the object's, paths renamed, through
/// two `AnimDataConvertor`s between the IDs.
pub(super) fn layer_adjustments(main: &mut Main<'_>, gd: usize, ob: usize) {
    let Some(g) = main.get::<dna::bGPdata>(gd, 0) else { return };
    let mut tint_transfer = AnimDataConvertor::between(
        main,
        (ob, ob),
        (gd, gd),
        vec![FCurveConvertor::new(".tint_color", ".color"), FCurveConvertor::new(".tint_factor", ".factor")],
    );
    let mut thickness_transfer = AnimDataConvertor::between(
        main,
        (ob, ob),
        (gd, gd),
        vec![FCurveConvertor::with_callback(".line_change", "[\"Socket_2\"]", convert_thickness_cb)],
    );
    let scale = main.get::<dna::Object>(ob, 0).map_or([1.0; 3], |o| o.scale);
    for l in main.list(gd, g.layers.first_) {
        let Some(gpl) = main.get::<dna::bGPDlayer>(l, 0) else { continue };
        let info = dna::str_of(&gpl.info).into_owned();
        let tint_factor = gpl.tintcolor[3];
        let layer_root = format!("layers[\"{}\"]", escape(&info));
        tint_transfer.root_src = layer_root.clone();
        thickness_transfer.root_src = layer_root;
        let has_tint_animation = tint_transfer.source_has_animation_to_convert(main);
        let has_thickness_animation = thickness_transfer.source_has_animation_to_convert(main);
        // If tint or thickness are animated, their modifiers are needed.
        if tint_factor > 0.0 || has_tint_animation {
            let mut md = dna::GreasePencilTintModifierData::dna_default();
            // `init_data`: the influence curve and a ramp from white to black.
            md.influence.custom_curve = super::common::line_curve(main, ob, true, |_| {});
            let mut ramp = super::v503::colorband_init(true);
            let [first, second, ..] = &mut ramp.data;
            (first.r, first.g, first.b, first.a, first.pos) = (1.0, 1.0, 1.0, 1.0, 0.0);
            (second.r, second.g, second.b, second.a, second.pos) = (0.0, 0.0, 0.0, 1.0, 1.0);
            ramp.tot = 2;
            md.color_ramp = main.add_data(ob, &[ramp]);
            md.color = [gpl.tintcolor[0], gpl.tintcolor[1], gpl.tintcolor[2]];
            md.factor = tint_factor;
            dna::set_str(&mut md.influence.layer_name, &info);
            let block = add_named(main, ob, &md, MOD_TINT, &format!("Tint {info}"));
            if has_tint_animation {
                tint_transfer.root_dst = modifier_root(main, block);
                tint_transfer.fcurves_convert(main);
            }
        }
        if gpl.line_change != 0 || has_thickness_animation {
            // One old "pixel" as a radius, through the object's mean scale; it may be negative.
            let uniform_object_scale = (scale[0] + scale[1] + scale[2]) / 3.0;
            let px = f32::from(gpl.line_change) * LEGACY_RADIUS_CONVERSION_FACTOR;
            let radius_offset = if uniform_object_scale == 0.0 { 0.0 } else { px / uniform_object_scale };
            let Some(group) = offset_radius_tree(main) else {
                main.miss(
                    "4.3.3 thickness of grease pencil layers: not ported: the Offset Radius group (not in nodes.blend)",
                );
                continue;
            };
            let mut cut = [0u8; 64];
            dna::set_str(&mut cut, &format!("Thickness {info}"));
            let mut md = super::auto_smooth::nodes_modifier(main, ob, &dna::str_of(&cut), Some(group));
            md.modifier.layout_panel_open_flag |= 1 << e::NODES_MODIFIER_PANEL_WARNINGS;
            let props = idprop::new_group(main, ob, "Nodes Modifier Settings");
            let offset = idprop::new_float(main, ob, "Socket_2", radius_offset);
            let mut ui = dna::IDPropertyUIDataFloat::dna_default();
            let most = f64::from(f32::MAX);
            (ui.min, ui.max, ui.soft_min, ui.soft_max, ui.step, ui.precision) = (-most, most, 0.0, most, 1.0, 3);
            ui.base.rna_subtype = e::PROP_TRANSLATION;
            let ui = main.add_data(ob, &[ui]);
            main.modify::<dna::IDProperty>(offset, 0, |p| p.ui_data = ui);
            idprop::add(main, props, offset);
            let layer = idprop::new_string(main, ob, "Socket_3", &info);
            idprop::add(main, props, layer);
            md.settings_legacy.properties = main.address(props);
            let b = main.add_struct(ob, &md);
            main.addtail(ListAt { block: ob, offset: offset_of!(dna::Object, modifiers) }, b);
            if has_thickness_animation {
                thickness_transfer.root_dst = modifier_root(main, b);
                thickness_transfer.fcurves_convert(main);
            }
        }
    }
    tint_transfer.fcurves_convert_finalize(main);
    thickness_transfer.fcurves_convert_finalize(main);
}

/// `modifiers["<name>"]` of the modifier in this block, the name made safe in a path
/// (`BLI_str_escape`).
fn modifier_root(main: &Main<'_>, modifier: usize) -> String {
    let name = head::<ModifierData>(main, modifier).map(|m| dna::str_of(&m.name).into_owned()).unwrap_or_default();
    format!("modifiers[\"{}\"]", escape(&name))
}

/// `thickness_factor_to_modifier`: the data's thickness factor becomes a Thickness modifier
/// after all the others, and the animation of `pixel_factor` moves to its `thickness_factor`.
pub(super) fn thickness_factor(main: &mut Main<'_>, gd: usize, ob: usize) {
    let Some(g) = main.get::<dna::bGPdata>(gd, 0) else { return };
    let mut transfer = AnimDataConvertor::between(
        main,
        (ob, ob),
        (gd, gd),
        vec![FCurveConvertor::new("pixel_factor", ".thickness_factor")],
    );
    transfer.root_src = String::new();
    let has_animation = transfer.source_has_animation_to_convert(main);
    if g.pixfactor == 1.0 && !has_animation {
        return;
    }
    let mut md = dna::GreasePencilThickModifierData::dna_default();
    // `init_data`'s influence curve.
    md.influence.custom_curve = super::common::line_curve(main, ob, true, |_| {});
    md.thickness_fac = g.pixfactor;
    let block = add_named(main, ob, &md, MOD_THICKNESS, "Thickness");
    if has_animation {
        transfer.root_dst = modifier_root(main, block);
        transfer.fcurves_convert(main);
    }
    transfer.fcurves_convert_finalize(main);
}
