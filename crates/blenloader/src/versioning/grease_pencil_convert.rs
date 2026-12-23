// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/grease_pencil_convert_legacy.cc (v5.3.1):
// `legacy_main` and what it calls for the data itself; with `GreasePencil::add_layer`,
// `GreasePencil::insert_frame` and `Drawing::set_texture_matrices` of
// source/blender/blenkernel/intern/grease_pencil.cc.

//! Grease pencil of before 4.3 (`bGPdata`) becoming the new kind (`GreasePencil`).
//!
//! The animation of the layers follows them: `.location` becomes `.translation`, and the tint and
//! thickness of layers and the thickness factor (which become modifiers of the object) take their
//! F-curves along to the object's action (`anim_convertor`).

use super::anim::{add_pointer_array, all_nla_strips, animdata, escape};
use super::anim_convertor::{AnimDataConvertor, FCurveConvertor};
use super::attributes::{add_attribute, set_single, unique_name_with, update_typemap};
use super::common::{local_ids, node_trees, spaces};
use super::enums as e;
use super::main_namemap::{unique_id_name, unique_name_among};
use crate::bmain::{ListAt, Main};
use blenlib::math_geom::add_newell_cross;
use blenlib::math_rotation::eulo_to_mat3;
use blenlib::math_vector::{cross_v3, dot_v3, sub_v3};
use blenlib::math_vector_types::{length, length_squared, normalize, normalize_and_get_length};
use blenlib::{Float3, Float3x3};
use core::mem::offset_of;
use core::ops::{Add, Mul};
use dna::{
    CurvesGeometry, DnaDefault, GreasePencil, GreasePencilDrawing, GreasePencilFrame, GreasePencilLayer,
    GreasePencilLayerMask, GreasePencilLayerTreeGroup, MDeformVert, MDeformWeight, Ptr, bDeformGroup, bGPDcurve,
    bGPDcurve_point, bGPDframe, bGPDlayer, bGPDlayer_Mask, bGPDspoint, bGPDstroke, bGPdata,
};
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::BTreeMap;

// DNA_gpencil_legacy_types.h.
const GP_SPOINT_SELECT: i32 = 1;
const GP_CURVE_POINT_SELECT: i32 = 1;
const GP_CURVE_NEEDS_STROKE_UPDATE: i16 = 1;
const GP_STROKE_CYCLIC: i16 = 1 << 7;
const GP_FRAME_SELECT: i16 = 1 << 1;
const GP_LAYER_HIDE: i16 = 1;
const GP_LAYER_LOCKED: i16 = 1 << 1;
const GP_LAYER_ACTIVE: i16 = 1 << 2;
const GP_LAYER_SELECT: i16 = 1 << 5;
const GP_LAYER_FRAMELOCK: i16 = 1 << 6;
const GP_LAYER_USE_LIGHTS: i16 = 1 << 11;
const GP_LAYER_USE_MASK: i16 = 1 << 13;
const GP_LAYER_DISABLE_MASKS_IN_VIEWLAYER: i16 = i16::MIN;
const GP_LAYER_ONIONSKIN: i16 = 1;
const GP_DATA_EXPAND: i32 = 1 << 2;
const GP_DATA_AUTOLOCK_LAYERS: i32 = 1 << 20;
const GP_ONION_GHOST_PREVCOL: i32 = 1;
const GP_ONION_GHOST_NEXTCOL: i32 = 1 << 1;
const GP_ONION_FADE: i32 = 1 << 3;
const GP_ONION_LOOP: i32 = 1 << 4;
const GP_DRAWMODE_3D: i16 = 1;

// DNA_grease_pencil_types.h.
const GP_FRAME_SELECTED: u32 = 1;
const GP_FRAME_IMPLICIT_HOLD: u32 = 1 << 1;
const GP_LAYER_TREE_GROUP: i8 = 1;
const GP_LAYER_TREE_NODE_HIDE: u32 = 1;
const GP_LAYER_TREE_NODE_LOCKED: u32 = 1 << 1;
const GP_LAYER_TREE_NODE_SELECT: u32 = 1 << 2;
const GP_LAYER_TREE_NODE_MUTE: u32 = 1 << 3;
const GP_LAYER_TREE_NODE_USE_LIGHTS: u32 = 1 << 4;
const GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING: u32 = 1 << 5;
const GP_LAYER_TREE_NODE_HIDE_MASKS: u32 = 1 << 7;
const GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER: u32 = 1 << 8;
const LAYERGROUP_COLOR_NONE: i8 = -1;
const GREASE_PENCIL_ANIM_CHANNEL_EXPANDED: u32 = 1;
const GREASE_PENCIL_AUTOLOCK_LAYERS: u32 = 1 << 1;
const GREASE_PENCIL_STROKE_ORDER_3D: u32 = 1 << 2;
const GP_ONION_SKINNING_USE_CUSTOM_COLORS: u8 = 1;
const GP_ONION_SKINNING_USE_FADE: u8 = 1 << 1;
const GP_ONION_SKINNING_SHOW_LOOP: u8 = 1 << 2;
const GREASE_PENCIL_ONION_SKINNING_FILTER_ALL: u8 = 31;

/// `LEGACY_RADIUS_CONVERSION_FACTOR`: a stroke's thickness in pixels to a radius in units.
const LEGACY_RADIUS_CONVERSION_FACTOR: f32 = 1.0 / 2000.0;
/// `CD_MDEFORMVERT`.
const CD_MDEFORMVERT: i32 = 2;

// `AttrDomain` and `AttrType`.
const POINT: i8 = 0;
const CURVE: i8 = 4;
const LAYER: i8 = 6;
const BOOL: i16 = 0;
const INT8: i16 = 1;
const INT32: i16 = 3;
const FLOAT: i16 = 5;
const FLOAT2: i16 = 6;
const FLOAT3: i16 = 7;
const COLOR_FLOAT: i16 = 10;

/// Where a drawing's attributes are.
const DRAWING_STORAGE: usize =
    offset_of!(GreasePencilDrawing, geometry) + offset_of!(CurvesGeometry, attribute_storage);

/// `SET_FLAG_FROM_TEST`.
macro_rules! set_flag {
    ($value:expr, $test:expr, $flag:expr) => {
        if $test {
            $value |= $flag;
        } else {
            $value &= !$flag;
        }
    };
}

/// `legacy_main`: drawings of before 4.3 become the new kind; annotations stay as they are.
///
/// An old drawing that a fake user keeps stays in the file beside its new version, as in the
/// original; any other has no user left and is not written.
pub(super) fn convert(main: &mut Main<'_>) {
    sanitize_annotations(main);

    // The objects with their data, and the data in the order the original converts it: as the
    // objects use it, then what no object uses.
    let mut objects = Vec::new();
    let mut order: Vec<usize> = Vec::new();
    for ob in local_ids(main, *b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0).filter(|o| i32::from(o.r#type) == e::OB_GPENCIL_LEGACY) else {
            continue;
        };
        let data = main.resolve(ob, o.data);
        if let Some(gd) = data.filter(|&gd| main.get::<bGPdata>(gd, 0).is_some()) {
            objects.push((ob, gd));
            if !order.contains(&gd) {
                order.push(gd);
            }
        } else if data.is_some() {
            // The original converts such an object when it opens the file with its library.
            main.miss("4.3.3 grease pencil objects whose drawing is in another file");
        }
    }
    for gd in local_ids(main, *b"GD") {
        if main.get::<bGPdata>(gd, 0).is_some_and(|g| g.flag & e::GP_DATA_ANNOTATIONS == 0) && !order.contains(&gd) {
            order.push(gd);
        }
    }

    // New IDs get their names in that order, and stand in the file sorted by name.
    let mut taken: Vec<String> = main.ids(*b"GP").into_iter().map(|gp| id_name(main, gp)).collect();
    let mut named = Vec::new();
    for gd in order {
        let name = unique_name_among(&taken, &id_name(main, gd));
        taken.push(name.clone());
        named.push((name, gd));
    }
    named.sort_by_key(|(name, _)| name.to_ascii_lowercase());

    let mut moved: FxHashMap<u64, Ptr> = FxHashMap::default();
    let mut pencils = Vec::new();
    for (name, gd) in &named {
        let users = objects.iter().filter(|(_, used)| used == gd).count() as i32;
        if let Some(gp) = legacy_to_grease_pencil(main, *gd, name, users) {
            moved.insert(main.address(*gd).0, main.address(gp));
            pencils.push(gp);
        }
    }

    for &(ob, gd) in &objects {
        main.modify::<dna::Object>(ob, 0, |o| o.r#type = e::OB_GREASE_PENCIL as i16);
        // `legacy_object_modifiers`, while the old data is still there.
        super::grease_pencil_modifiers::convert(main, ob);
        // `legacy_object_thickness_modifier_thickness_anim`.
        super::grease_pencil_modifiers::thickness_animation(main, ob);
        // After all other modifiers; the thickness factor after all other changes to the radii.
        super::grease_pencil_modifiers::layer_adjustments(main, gd, ob);
        super::grease_pencil_modifiers::thickness_factor(main, gd, ob);
    }

    // `BKE_libblock_remap_multiple`: every use of the old IDs. Those are in structs only, and raw
    // data could hold the same number by chance. A 3D view's old `gpd` is not a use: the original
    // reads it as data of the screen, so it keeps pointing at the old ID.
    let views: FxHashSet<usize> = main.ids(*b"SN").into_iter().flat_map(|sr| spaces::<dna::View3D>(main, sr)).collect();
    for i in 0..main.blocks.len() {
        if !views.contains(&i) && main.blocks.get(i).is_some_and(|b| b.sdna_index != 0) {
            main.relocate_pointers(i, &moved);
        }
    }
    for (_, gd) in named {
        if main.get::<bGPdata>(gd, 0).is_some_and(|g| i32::from(g.id.flag) & e::ID_FLAG_FAKEUSER != 0) {
            main.modify::<bGPdata>(gd, 0, |g| g.id.us = 1);
        } else {
            main.remove(gd);
        }
    }

    super::grease_pencil::stroke_fill_toggles_to_attributes(main, Some(&pencils));
}

/// The name of an ID without its type's code.
fn id_name(main: &Main<'_>, id: usize) -> String {
    let name = main.data(id).get(offset_of!(dna::ID, name)..).map(dna::str_of).unwrap_or_default();
    name.get(2..).unwrap_or_default().to_owned()
}

/// `legacy_gpencil_sanitize_annotations`: drawings used both by objects and as annotations are
/// split in two, and every annotation is marked as one.
fn sanitize_annotations(main: &mut Main<'_>) {
    let mut drawings: FxHashSet<usize> = FxHashSet::default();
    for ob in local_ids(main, *b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
        if i32::from(o.r#type) == e::OB_GPENCIL_LEGACY
            && let Some(gd) = main.resolve(ob, o.data)
            && main.modify::<bGPdata>(gd, 0, |g| g.flag &= !e::GP_DATA_ANNOTATIONS)
        {
            drawings.insert(gd);
        }
    }
    let mut copies: FxHashMap<usize, usize> = FxHashMap::default();
    for (block, offset) in annotation_pointers(main) {
        let used = main.resolve(block, main.pointer_at(block, offset));
        let Some(gd) = used.filter(|&gd| main.get::<bGPdata>(gd, 0).is_some()) else { continue };
        if !drawings.contains(&gd) {
            main.modify::<bGPdata>(gd, 0, |g| g.flag |= e::GP_DATA_ANNOTATIONS);
            continue;
        }
        let copy = match copies.get(&gd) {
            Some(&c) => Some(c),
            None => copy_as_annotation(main, gd),
        };
        let Some(copy) = copy else { continue };
        copies.insert(gd, copy);
        main.modify::<bGPdata>(copy, 0, |g| g.id.us += 1);
        let ptr = main.address(copy);
        main.set_pointer(block, offset, ptr);
    }
}

/// The pointers (block, byte offset) to annotations: of scenes, node trees, movie clips and their
/// tracks (a plane track's are those of its object's list), and editors.
fn annotation_pointers(main: &Main<'_>) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> =
        main.ids(*b"SC").into_iter().map(|sc| (sc, offset_of!(dna::Scene, gpd))).collect();
    out.extend(node_trees(main).into_iter().map(|(_, nt)| (nt, offset_of!(dna::bNodeTree, gpd))));
    for mc in main.ids(*b"MC") {
        let Some(clip) = main.get::<dna::MovieClip>(mc, 0) else { continue };
        out.push((mc, offset_of!(dna::MovieClip, gpd)));
        for ob in main.list(mc, clip.tracking.objects.first_) {
            let Some(o) = main.get::<dna::MovieTrackingObject>(ob, 0) else { continue };
            let tracks = main.list(mc, o.tracks.first_);
            out.extend(tracks.into_iter().map(|t| (t, offset_of!(dna::MovieTrackingTrack, gpd))));
        }
    }
    // Screens are written with the block code `ID_SCRN` ("SN").
    for sr in main.ids(*b"SN") {
        out.extend(spaces::<dna::SpaceSeq>(main, sr).into_iter().map(|s| (s, offset_of!(dna::SpaceSeq, gpd))));
        out.extend(spaces::<dna::SpaceImage>(main, sr).into_iter().map(|s| (s, offset_of!(dna::SpaceImage, gpd))));
        out.extend(spaces::<dna::SpaceNode>(main, sr).into_iter().map(|s| (s, offset_of!(dna::SpaceNode, gpd))));
    }
    out
}

/// `BKE_id_copy_in_lib` of old grease pencil, marked as an annotation, with no user yet.
fn copy_as_annotation(main: &mut Main<'_>, gd: usize) -> Option<usize> {
    let mut g = main.get::<bGPdata>(gd, 0)?;
    let name = unique_id_name(main, *b"GD", &id_name(main, gd));
    dna::set_str(&mut g.id.name, &format!("GD{name}"));
    g.id.flag &= !(e::ID_FLAG_FAKEUSER as i16);
    g.id.us = 0;
    g.id.asset_data = Ptr::NULL;
    g.flag |= e::GP_DATA_ANNOTATIONS;
    let data = main.reachable(gd);
    let copy = main.add_id(*b"GD", &g);
    let mut moved: FxHashMap<u64, Ptr> = FxHashMap::default();
    let mut copies = vec![copy];
    for k in data {
        let Some(b) = main.blocks.get(k) else { continue };
        let (old, sdna, nr) = (b.old, b.sdna_index, b.nr);
        let c = if k == gd {
            copy
        } else {
            let bytes = main.data(k).to_vec();
            let c = main.add_bytes(copy, sdna, nr, bytes);
            copies.push(c);
            c
        };
        moved.insert(old, main.address(c));
    }
    for c in copies {
        main.relocate_pointers(c, &moved);
    }
    apply_layer_transforms(main, copy);
    Some(copy)
}

/// What `greasepencil_copy_data` does to a copy: the points of the frames shown move by the
/// transform of their layer, which stays.
fn apply_layer_transforms(main: &mut Main<'_>, gd: usize) {
    let layers = main.get::<bGPdata>(gd, 0).map(|g| main.list(gd, g.layers.first_)).unwrap_or_default();
    for layer in layers {
        let Some(l) = main.get::<bGPDlayer>(layer, 0) else { continue };
        let Some(active) = main.resolve(gd, l.actframe) else { continue };
        if l.location == [0.0; 3] && l.rotation == [0.0; 3] && l.scale == [1.0; 3] {
            continue;
        }
        let Float3x3([x, y, z]) = eulo_to_mat3(l.rotation, 1);
        let [sx, sy, sz] = l.scale;
        let (x, y, z) = (x.map(|v| v * sx), y.map(|v| v * sy), z.map(|v| v * sz));
        let frames = if l.onion_flag & GP_LAYER_ONIONSKIN != 0 { main.list(gd, l.frames.first_) } else { vec![active] };
        for frame in frames {
            let strokes = main.get::<bGPDframe>(frame, 0).map(|f| main.list(gd, f.strokes.first_)).unwrap_or_default();
            for stroke in strokes {
                let Some(s) = main.get::<bGPDstroke>(stroke, 0) else { continue };
                let Some(points) = main.resolve(gd, s.points) else { continue };
                for i in 0..usize::try_from(s.totpoints).unwrap_or(0) {
                    main.modify::<bGPDspoint>(points, i, |p| {
                        let ([x0, x1, x2], [y0, y1, y2], [z0, z1, z2], [l0, l1, l2]) = (x, y, z, l.location);
                        let to = |a: f32, b: f32, c: f32, d: f32| p.x * a + p.y * b + c * p.z + d;
                        (p.x, p.y, p.z) = (to(x0, y0, z0, l0), to(x1, y1, z1, l1), to(x2, y2, z2, l2));
                    });
                }
            }
        }
    }
}

/// A layer being made, with what the struct only points at.
struct Layer {
    data: GreasePencilLayer,
    name: String,
    parent_bone: String,
    view_layer: String,
    masks: Vec<bGPDlayer_Mask>,
    /// The frames by number (`Layer::frames`).
    frames: BTreeMap<i32, GreasePencilFrame>,
}

impl Layer {
    /// `GreasePencil::add_layer` for a layer of this name, and the settings of the old layer.
    fn new(old: &bGPDlayer, masks: Vec<bGPDlayer_Mask>, taken: &[Layer]) -> Layer {
        let name = dna::str_of(&old.info);
        let name = if name.is_empty() { "Layer" } else { &*name };
        let name = unique_name_with('.', name, |n| taken.iter().any(|l| l.name == n));
        let mut l = GreasePencilLayer::dna_default();
        l.opacity = old.opacity;
        l.blend_mode = old.blend_mode as i8;

        let flag = &mut l.base.flag;
        set_flag!(*flag, old.flag & GP_LAYER_HIDE != 0, GP_LAYER_TREE_NODE_HIDE);
        set_flag!(*flag, old.flag & GP_LAYER_LOCKED != 0, GP_LAYER_TREE_NODE_LOCKED);
        set_flag!(*flag, old.flag & GP_LAYER_SELECT != 0, GP_LAYER_TREE_NODE_SELECT);
        set_flag!(*flag, old.flag & GP_LAYER_FRAMELOCK != 0, GP_LAYER_TREE_NODE_MUTE);
        set_flag!(*flag, old.flag & GP_LAYER_USE_LIGHTS != 0, GP_LAYER_TREE_NODE_USE_LIGHTS);
        set_flag!(*flag, old.onion_flag & GP_LAYER_ONIONSKIN == 0, GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING);
        set_flag!(*flag, old.flag & GP_LAYER_USE_MASK == 0, GP_LAYER_TREE_NODE_HIDE_MASKS);
        let no_masks_in_view_layer = old.flag & GP_LAYER_DISABLE_MASKS_IN_VIEWLAYER != 0;
        set_flag!(*flag, no_masks_in_view_layer, GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER);

        let [r, g, b, _] = old.color;
        l.base.color = [r, g, b];
        l.parent = old.parent;
        // The inverse is only valid when there is a parent.
        l.parentinv = if old.parent.is_null() { IDENTITY_M4 } else { old.inverse };
        l.translation = old.location;
        l.rotation = old.rotation;
        l.scale = old.scale;
        Layer {
            data: l,
            name,
            parent_bone: dna::str_of(&old.parsubstr).into_owned(),
            view_layer: dna::str_of(&old.viewlayername).into_owned(),
            masks,
            frames: BTreeMap::new(),
        }
    }

    /// Writes the layer into `gp`'s scope, a child of the group at `parent`.
    fn add_to(self, main: &mut Main<'_>, gp: usize, parent: Ptr) -> usize {
        let Layer { mut data, name, parent_bone, view_layer, masks, frames } = self;
        data.base.parent = parent;
        data.base.name = main.add_str(gp, &name);
        if !parent_bone.is_empty() {
            data.parsubstr = main.add_str(gp, &parent_bone);
        }
        if !view_layer.is_empty() {
            data.viewlayername = main.add_str(gp, &view_layer);
        }
        data.frames_storage.num = frames.len() as i32;
        if !frames.is_empty() {
            data.frames_storage.keys = main.add_raw(gp, frames.keys().flat_map(|k| k.to_le_bytes()).collect());
            let values: Vec<GreasePencilFrame> = frames.into_values().collect();
            data.frames_storage.values = main.add_data(gp, &values);
        }
        let layer = main.add_struct(gp, &data);
        let masks: Vec<usize> = masks
            .iter()
            .map(|m| {
                let mut mask: GreasePencilLayerMask = bytemuck::Zeroable::zeroed();
                mask.layer_name = main.add_str(gp, &dna::str_of(&m.name));
                mask.flag = m.flag as u16;
                main.add_struct(gp, &mask)
            })
            .collect();
        main.set_list(ListAt { block: layer, offset: offset_of!(GreasePencilLayer, masks) }, &masks);
        layer
    }
}

const IDENTITY_M4: [[f32; 4]; 4] =
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

/// `legacy_gpencil_to_grease_pencil`: a new ID of this name, used by `users` objects, with
/// everything of the old one.
fn legacy_to_grease_pencil(main: &mut Main<'_>, gd: usize, name: &str, users: i32) -> Option<usize> {
    let old = main.get::<bGPdata>(gd, 0)?;
    let mut new = GreasePencil::dna_default();
    dna::set_str(&mut new.id.name, &format!("GP{name}"));
    new.id.us = users;
    if i32::from(old.id.flag) & e::ID_FLAG_FAKEUSER != 0 {
        new.id.flag |= e::ID_FLAG_FAKEUSER as i16;
        new.id.us += 1;
    }
    new.layers_data_legacy.typemap.fill(-1);

    set_flag!(new.flag, old.flag & GP_DATA_EXPAND != 0, GREASE_PENCIL_ANIM_CHANNEL_EXPANDED);
    set_flag!(new.flag, old.flag & GP_DATA_AUTOLOCK_LAYERS != 0, GREASE_PENCIL_AUTOLOCK_LAYERS);
    set_flag!(new.flag, old.draw_mode == GP_DRAWMODE_3D, GREASE_PENCIL_STROKE_ORDER_3D);
    new.vertex_group_active_index = old.vertex_group_active_index;

    let settings = &mut new.onion_skinning_settings;
    settings.opacity = old.onion_factor;
    settings.mode = old.onion_mode as i8;
    let both = GP_ONION_GHOST_PREVCOL | GP_ONION_GHOST_NEXTCOL;
    set_flag!(settings.flag, old.onion_flag & both == both, GP_ONION_SKINNING_USE_CUSTOM_COLORS);
    set_flag!(settings.flag, old.onion_flag & GP_ONION_FADE != 0, GP_ONION_SKINNING_USE_FADE);
    set_flag!(settings.flag, old.onion_flag & GP_ONION_LOOP != 0, GP_ONION_SKINNING_SHOW_LOOP);
    // The kind of keyframe shown is a bit flag now.
    settings.filter = match u32::try_from(old.onion_keytype) {
        Ok(kind) => 1u32.checked_shl(kind).unwrap_or(0) as u8,
        Err(_) => GREASE_PENCIL_ONION_SKINNING_FILTER_ALL,
    };
    settings.num_frames_before = old.gstep;
    settings.num_frames_after = old.gstep_next;
    settings.color_before = old.gcolor_prev;
    settings.color_after = old.gcolor_next;

    let gp = main.add_id(*b"GP", &new);

    if let Some(properties) = main.resolve(gd, old.id.properties) {
        // Both are copies of the custom properties.
        let custom = super::idprop::copy(main, properties, gp);
        let system = super::idprop::copy(main, properties, gp);
        new.id.properties = main.address(custom);
        new.id.system_properties = main.address(system);
    }

    // `BKE_defgroup_copy_list`.
    let groups: Vec<bDeformGroup> =
        main.list(gd, old.vertex_group_names.first_).into_iter().filter_map(|b| main.get(b, 0)).collect();

    let mut layers: Vec<Layer> = Vec::new();
    let mut passes: Vec<i32> = Vec::new();
    let mut drawings: Vec<usize> = Vec::new();
    let mut active = None;
    for gpl in main.list(gd, old.layers.first_) {
        let Some(l) = main.get::<bGPDlayer>(gpl, 0) else { continue };
        let masks = main.list(gd, l.mask_layers.first_).into_iter().filter_map(|b| main.get(b, 0)).collect();
        let mut layer = Layer::new(&l, masks, &layers);
        for gpf in main.list(gd, l.frames.first_) {
            let Some(f) = main.get::<bGPDframe>(gpf, 0) else { continue };
            // `GreasePencil::insert_frame`. The old kind could have two frames at one time, which
            // the new one can't: the first stays.
            if layer.frames.contains_key(&f.framenum) {
                continue;
            }
            let selected = if f.flag & GP_FRAME_SELECT != 0 { GP_FRAME_SELECTED } else { 0 };
            let mut frame: GreasePencilFrame = bytemuck::Zeroable::zeroed();
            frame.drawing_index = drawings.len() as i32;
            frame.flag = GP_FRAME_IMPLICIT_HOLD | selected;
            frame.r#type = f.key_type as i8;
            layer.frames.insert(f.framenum, frame);
            drawings.push(frame_to_drawing(main, gp, gd, &f, &groups));
        }
        passes.push(i32::from(l.pass_index));
        layers.push(layer);
        if l.flag & GP_LAYER_ACTIVE != 0 {
            // `GreasePencil::set_active_layer`, with `autolock_inactive_layers`.
            active = layers.len().checked_sub(1);
            if new.flag & GREASE_PENCIL_AUTOLOCK_LAYERS != 0 {
                for (i, l) in layers.iter_mut().enumerate() {
                    set_flag!(l.data.base.flag, Some(i) != active, GP_LAYER_TREE_NODE_LOCKED);
                }
            }
        }
    }
    new.drawing_array = add_pointer_array(main, gp, &drawings);
    new.drawing_array_num = drawings.len() as i32;

    // The layers, all in the root group.
    let mut root: GreasePencilLayerTreeGroup = bytemuck::Zeroable::zeroed();
    root.base.r#type = GP_LAYER_TREE_GROUP;
    root.color_tag = LAYERGROUP_COLOR_NONE;
    let root = main.add_struct(gp, &root);
    new.root_group_ptr = main.address(root);
    let layer_names: Vec<String> = layers.iter().map(|l| l.name.clone()).collect();
    let nodes: Vec<usize> = layers.into_iter().map(|l| l.add_to(main, gp, new.root_group_ptr)).collect();
    main.set_list(ListAt { block: root, offset: offset_of!(GreasePencilLayerTreeGroup, children) }, &nodes);
    if let Some(&layer) = active.and_then(|i| nodes.get(i)) {
        new.active_node = main.address(layer);
    }

    // `BKE_id_materials_copy`.
    new.material_array_num = old.totcol;
    if old.totcol > 0
        && let Some(materials) = main.resolve(gd, old.mat)
    {
        let bytes = main.data(materials).to_vec();
        new.material_array = main.add_raw(gp, bytes);
    }

    // The animation; the paths of its curves are still those of the old kind.
    if let Some(adt) = animdata(main, (gd, gd)) {
        let copy = main.copy_deep(adt, gp);
        main.modify::<dna::AnimData>(copy, 0, |a| {
            a.driver_array = Ptr::NULL;
            a.overrides = bytemuck::Zeroable::zeroed();
        });
        new.adt = main.address(copy);
        // `BKE_animdata_copy_in_lib` without `LIB_ID_COPY_ACTIONS` shares the actions, each with one
        // more user (`id_us_plus`): the action, the temporary one and those of the NLA strips
        // (`BKE_nlastrip_copy` with the same actions), the strips inside meta strips too.
        let mut actions = Vec::new();
        if let Some(a) = main.get::<dna::AnimData>(adt, 0) {
            actions.extend([a.action, a.tmpact]);
        }
        for s in all_nla_strips(main, (gd, gd)) {
            actions.extend(main.get::<dna::NlaStrip>(s, 0).map(|s| s.act));
        }
        let local = |main: &Main<'_>, b: usize| main.blocks.get(b).is_some_and(|b| b.code.starts_with(b"AC"));
        let actions: Vec<usize> =
            actions.into_iter().filter_map(|p| main.resolve(gd, p)).filter(|&b| local(main, b)).collect();
        for action in actions {
            main.modify::<dna::bAction>(action, 0, |a| {
                // `id_us_plus`: never at or below the fake user (`LIB_FAKEUSER`, 1 << 9).
                let fake = i32::from(a.id.flag & (1 << 9) != 0);
                a.id.us = (a.id.us + 1).max(fake + 1);
            });
        }
    }

    main.modify::<GreasePencil>(gp, 0, |g| *g = new);
    // Some property was renamed between the old layers and the new ones: the animation copied
    // above (still the old data's, for the actions are shared) gets the new paths, `.location`
    // becoming `.translation` (`animdata_gpdata_transfer`).
    if animdata(main, (gd, gd)).is_some() {
        let mut transfer = AnimDataConvertor::between(
            main,
            (gp, gp),
            (gd, gd),
            vec![FCurveConvertor::new(".location", ".translation")],
        );
        for name in &layer_names {
            let root = format!("layers[\"{}\"]", escape(name));
            (transfer.root_src, transfer.root_dst) = (root.clone(), root);
            transfer.fcurves_convert(main);
        }
        transfer.fcurves_convert_finalize(main);
    }
    add_vertex_groups(main, ListAt { block: gp, offset: offset_of!(GreasePencil, vertex_group_names) }, &groups);
    put(main, gp, offset_of!(GreasePencil, attribute_storage), "pass_index", LAYER, INT32, &passes);
    Some(gp)
}

/// Adds copies of these vertex groups as the list at `at`.
fn add_vertex_groups(main: &mut Main<'_>, at: ListAt, groups: &[bDeformGroup]) {
    let blocks: Vec<usize> = groups.iter().map(|g| main.add_struct(at.block, g)).collect();
    main.set_list(at, &blocks);
}

/// Adds an attribute with a value for each element.
fn put<T: bytemuck::NoUninit>(
    main: &mut Main<'_>,
    at: usize,
    storage: usize,
    name: &str,
    domain: i8,
    data_type: i16,
    values: &[T],
) {
    let data =
        if values.is_empty() { Ptr::NULL } else { main.add_raw(at, bytemuck::cast_slice::<T, u8>(values).to_vec()) };
    add_attribute(main, at, storage, name, domain, data_type, data, values.len() as i64);
}

/// The points of a curve made of a stroke.
enum Points {
    Poly(Vec<bGPDspoint>),
    Bezier(Vec<bGPDcurve_point>),
}

impl Points {
    fn len(&self) -> usize {
        match self {
            Points::Poly(p) => p.len(),
            Points::Bezier(p) => p.len(),
        }
    }

    fn curve_type(&self) -> i8 {
        match self {
            Points::Poly(_) => e::CURVE_TYPE_POLY as i8,
            Points::Bezier(_) => e::CURVE_TYPE_BEZIER as i8,
        }
    }
}

/// The first `n` structs of the array at `ptr` in `owner`'s scope.
fn array<T: dna::DnaStruct>(main: &Main<'_>, owner: usize, ptr: Ptr, n: i32) -> Vec<T> {
    let mut all = main.resolve(owner, ptr).map(|b| main.get_all::<T>(b)).unwrap_or_default();
    all.truncate(usize::try_from(n).unwrap_or(0));
    all
}

/// The strokes of a frame that become curves, with their points. A stroke has Bézier points when it
/// has a curve that its points have not outdated; one without points is left out.
///
/// The original leaves out a few strokes more when it fills the curves than when it counts them (an
/// outdated curve without points), which shifts all that follow: here each keeps its own values.
fn strokes_with_points(main: &Main<'_>, gd: usize, frame: &bGPDframe) -> Vec<(bGPDstroke, Points)> {
    let mut out = Vec::new();
    for b in main.list(gd, frame.strokes.first_) {
        let Some(gps) = main.get::<bGPDstroke>(b, 0) else { continue };
        let curve = main.resolve(gd, gps.editcurve).and_then(|c| main.get::<bGPDcurve>(c, 0));
        let points = match curve.filter(|c| c.flag & GP_CURVE_NEEDS_STROKE_UPDATE == 0) {
            Some(c) => Points::Bezier(array(main, gd, c.curve_points, c.tot_curve_points)),
            None => Points::Poly(array(main, gd, gps.points, gps.totpoints)),
        };
        if points.len() > 0 {
            out.push((gps, points));
        }
    }
    out
}

/// The weights of a stroke's points (`bGPDstroke::dvert`); empty when it has none.
fn stroke_weights(main: &Main<'_>, gd: usize, gps: &bGPDstroke) -> Vec<(MDeformVert, Vec<MDeformWeight>)> {
    let verts: Vec<MDeformVert> = array(main, gd, gps.dvert, gps.totpoints);
    verts.into_iter().map(|v| (v, array(main, gd, v.dw, v.totweight))).collect()
}

/// `legacy_gpencil_frame_to_grease_pencil_drawing`: a frame's strokes as a new drawing in `gp`'s
/// scope; returns its block.
fn frame_to_drawing(main: &mut Main<'_>, gp: usize, gd: usize, frame: &bGPDframe, groups: &[bDeformGroup]) -> usize {
    let strokes = strokes_with_points(main, gd, frame);
    let mut drawing = GreasePencilDrawing::dna_default();
    drawing.geometry.point_data.typemap.fill(-1);
    drawing.geometry.curve_data_legacy.typemap.fill(-1);
    if strokes.is_empty() {
        let d = main.add_struct(gp, &drawing);
        put::<Float3>(main, d, DRAWING_STORAGE, "position", POINT, FLOAT3, &[]);
        return d;
    }

    let mut total = 0;
    let mut offsets: Vec<i32> = vec![0];
    for (_, points) in &strokes {
        total += points.len();
        offsets.push(total as i32);
    }
    drawing.geometry.point_num = total as i32;
    drawing.geometry.curve_num = strokes.len() as i32;
    drawing.geometry.curve_offsets = main.add_raw(gp, bytemuck::cast_slice(&offsets).to_vec());
    let d = main.add_struct(gp, &drawing);
    let has_bezier = strokes.iter().any(|(_, p)| matches!(p, Points::Bezier(_)));

    // Point attributes.
    let mut positions: Vec<Float3> = Vec::with_capacity(total);
    let mut handles_left: Vec<Float3> = Vec::new();
    let mut handles_right: Vec<Float3> = Vec::new();
    let mut radii: Vec<f32> = Vec::with_capacity(total);
    let mut opacities: Vec<f32> = Vec::with_capacity(total);
    let mut delta_times: Vec<f32> = Vec::with_capacity(total);
    let mut rotations: Vec<f32> = Vec::with_capacity(total);
    let mut vertex_colors: Vec<[f32; 4]> = Vec::with_capacity(total);
    let mut selection: Vec<u8> = Vec::with_capacity(total);
    // Curve attributes.
    let (mut uv_rotations, mut uv_translations, mut uv_scales) = (Vec::new(), Vec::new(), Vec::new());
    for (gps, points) in &strokes {
        let start = positions.len();
        let thickness = f32::from(gps.thickness) * LEGACY_RADIUS_CONVERSION_FACTOR;
        match points {
            Points::Poly(points) => {
                for pt in points {
                    positions.push([pt.x, pt.y, pt.z]);
                    if has_bezier {
                        handles_left.push([0.0; 3]);
                        handles_right.push([0.0; 3]);
                    }
                    radii.push(thickness * pt.pressure);
                    opacities.push(pt.strength);
                    delta_times.push(pt.time);
                    rotations.push(pt.uv_rot);
                    vertex_colors.push(pt.vert_color);
                    selection.push(u8::from(pt.flag & GP_SPOINT_SELECT != 0));
                }
            }
            Points::Bezier(points) => {
                for pt in points {
                    let [left, at, right] = pt.bezt.vec;
                    positions.push(at);
                    handles_left.push(left);
                    handles_right.push(right);
                    radii.push(thickness * pt.pressure);
                    opacities.push(pt.strength);
                    delta_times.push(0.0);
                    rotations.push(pt.uv_rot);
                    vertex_colors.push(pt.vert_color);
                    selection.push(u8::from(pt.flag & GP_CURVE_POINT_SELECT != 0));
                }
            }
        }
        let texspace = legacy_texture_matrix(gps, &array(main, gd, gps.points, gps.totpoints));
        let curve = positions.get(start..).unwrap_or_default();
        let (rotation, translation, scale) = texture_transform(&texspace, curve);
        uv_rotations.push(rotation);
        uv_translations.push(translation);
        uv_scales.push(scale);
    }

    // In the order the original makes them.
    let at = DRAWING_STORAGE;
    put(main, d, at, "position", POINT, FLOAT3, &positions);
    let types: Vec<i8> = strokes.iter().map(|(_, p)| p.curve_type()).collect();
    put(main, d, at, "curve_type", CURVE, INT8, &types);
    if has_bezier {
        put(main, d, at, "handle_left", POINT, FLOAT3, &handles_left);
        put(main, d, at, "handle_right", POINT, FLOAT3, &handles_right);
    } else {
        // `CurvesGeometry::fill_curve_types`: one value for all.
        set_single(main, d, at, "curve_type");
    }
    put(main, d, at, "radius", POINT, FLOAT, &radii);
    put(main, d, at, "opacity", POINT, FLOAT, &opacities);
    put(main, d, at, "delta_time", POINT, FLOAT, &delta_times);
    put(main, d, at, "rotation", POINT, FLOAT, &rotations);
    put(main, d, at, "vertex_color", POINT, COLOR_FLOAT, &vertex_colors);
    put(main, d, at, ".selection", POINT, BOOL, &selection);

    let floats = |f: fn(&bGPDstroke) -> f32| strokes.iter().map(|(s, _)| f(s)).collect::<Vec<f32>>();
    let bytes = |f: fn(&bGPDstroke) -> i8| strokes.iter().map(|(s, _)| f(s)).collect::<Vec<i8>>();
    put(main, d, at, "cyclic", CURVE, BOOL, &bytes(|s| i8::from(s.flag & GP_STROKE_CYCLIC != 0)));
    // In whole milliseconds, as the original stores it.
    put(main, d, at, "init_time", CURVE, FLOAT, &floats(|s| (s.inittime * 1e3).max(0.0) as u32 as f32 / 1e3));
    put(main, d, at, "start_cap", CURVE, INT8, &bytes(|s| s.caps[0] as i8));
    put(main, d, at, "end_cap", CURVE, INT8, &bytes(|s| s.caps[1] as i8));
    put(main, d, at, "softness", CURVE, FLOAT, &floats(|s| 1.0 - s.hardness));
    let ratios = floats(|s| s.aspect_ratio[0] / s.aspect_ratio[1].max(1e-8));
    put(main, d, at, "aspect_ratio", CURVE, FLOAT, &ratios);
    let fills: Vec<[f32; 4]> = strokes.iter().map(|(s, _)| s.vert_color_fill).collect();
    put(main, d, at, "fill_color", CURVE, COLOR_FLOAT, &fills);
    let materials: Vec<i32> = strokes.iter().map(|(s, _)| s.mat_nr).collect();
    put(main, d, at, "material_index", CURVE, INT32, &materials);
    put(main, d, at, "uv_rotation", CURVE, FLOAT, &uv_rotations);
    put(main, d, at, "uv_translation", CURVE, FLOAT2, &uv_translations);
    put(main, d, at, "uv_scale", CURVE, FLOAT2, &uv_scales);

    add_weights(main, gd, d, frame, &strokes, groups);
    d
}

/// The vertex groups a drawing uses and the weights of its points, the groups' numbers changed to
/// those of the drawing's own list (`find_used_vertex_groups` and `copy_dvert`).
fn add_weights(
    main: &mut Main<'_>,
    gd: usize,
    d: usize,
    frame: &bGPDframe,
    strokes: &[(bGPDstroke, Points)],
    groups: &[bDeformGroup],
) {
    let mut used = vec![false; groups.len()];
    for b in main.list(gd, frame.strokes.first_) {
        let Some(gps) = main.get::<bGPDstroke>(b, 0) else { continue };
        for w in stroke_weights(main, gd, &gps).iter().flat_map(|(_, weights)| weights) {
            // A number of no group is ignored.
            if let Some(u) = used.get_mut(w.def_nr as usize) {
                *u = true;
            }
        }
    }
    if !used.contains(&true) {
        return;
    }
    let mut kept = 0;
    let numbers: Vec<u32> = used
        .iter()
        .map(|&u| {
            kept += u32::from(u);
            if u { kept - 1 } else { u32::MAX }
        })
        .collect();
    let of_drawing: Vec<bDeformGroup> = groups.iter().zip(&used).filter(|&(_, &u)| u).map(|(g, _)| *g).collect();
    let offset = offset_of!(GreasePencilDrawing, geometry) + offset_of!(CurvesGeometry, vertex_group_names);
    add_vertex_groups(main, ListAt { block: d, offset }, &of_drawing);

    let mut verts: Vec<MDeformVert> = Vec::new();
    for (gps, points) in strokes {
        let mut of_points = stroke_weights(main, gd, gps).into_iter();
        for _ in 0..points.len() {
            let Some((mut vert, mut weights)) = of_points.next() else {
                verts.push(bytemuck::Zeroable::zeroed());
                continue;
            };
            for w in &mut weights {
                w.def_nr = numbers.get(w.def_nr as usize).copied().unwrap_or(w.def_nr);
            }
            vert.totweight = weights.len() as i32;
            vert.dw = if weights.is_empty() { Ptr::NULL } else { main.add_data(d, &weights) };
            verts.push(vert);
        }
    }
    let mut layer: dna::CustomDataLayer = bytemuck::Zeroable::zeroed();
    layer.r#type = CD_MDEFORMVERT;
    layer.data = main.add_data(d, &verts);
    let layers = main.add_data(d, &[layer]);
    main.modify::<GreasePencilDrawing>(d, 0, |g| {
        let data = &mut g.geometry.point_data;
        data.layers = layers;
        (data.totlayer, data.maxlayer) = (1, 1);
        data.totsize = size_of::<MDeformVert>() as i32;
        update_typemap(data, &[layer]);
    });
}

/// `a * b` for matrices of columns of `R` rows, as the original multiplies them.
fn mul<T, const C: usize, const N: usize, const R: usize>(a: &[[T; R]; N], b: &[[T; N]; C]) -> [[T; R]; C]
where
    T: Copy + Default + Add<Output = T> + Mul<Output = T>,
{
    b.map(|column| {
        let mut out = [T::default(); R];
        for (k, (from, x)) in a.iter().zip(column).enumerate() {
            for (o, v) in out.iter_mut().zip(from) {
                *o = if k == 0 { x * *v } else { *o + x * *v };
            }
        }
        out
    })
}

fn transpose<T: Copy + Default, const C: usize, const R: usize>(m: &[[T; R]; C]) -> [[T; C]; R] {
    let mut out = [[T::default(); C]; R];
    for (c, column) in m.iter().enumerate() {
        for (row, v) in out.iter_mut().zip(column) {
            if let Some(o) = row.get_mut(c) {
                *o = *v;
            }
        }
    }
    out
}

/// `math::invert` of a 3×3 matrix in double precision, by cofactors as Eigen does it; zero when it
/// has no inverse.
fn invert(m: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let [[m00, m01, m02], [m10, m11, m12], [m20, m21, m22]] = *m;
    let adjoint = [
        [m11 * m22 - m12 * m21, m21 * m02 - m22 * m01, m01 * m12 - m02 * m11],
        [m12 * m20 - m10 * m22, m22 * m00 - m20 * m02, m02 * m10 - m00 * m12],
        [m10 * m21 - m11 * m20, m20 * m01 - m21 * m00, m00 * m11 - m01 * m10],
    ];
    let [[a, _, _], [b, _, _], [c, _, _]] = adjoint;
    let det = a * m00 + (b * m01 + c * m02);
    if det.abs() > 0.0 { adjoint.map(|column| column.map(|x| x * (1.0 / det))) } else { [[0.0; 3]; 3] }
}

fn safe_rcp(a: f32) -> f32 {
    if a == 0.0 { 0.0 } else { 1.0 / a }
}

const IDENTITY_4X2: [[f32; 2]; 4] = [[1.0, 0.0], [0.0, 1.0], [0.0, 0.0], [0.0, 0.0]];

/// The matrix to a plane with these axes and this origin (`transpose(float2x4(...))`).
fn plane_matrix(x: Float3, y: Float3, origin: Float3) -> [[f32; 2]; 4] {
    let (tx, ty) = (-dot_v3(origin, x), -dot_v3(origin, y));
    [[x[0], y[0]], [x[1], y[1]], [x[2], y[2]], [tx, ty]]
}

/// `expand_4x2_mat`: a third row that keeps the translation.
fn expand_4x2([a, b, c, d]: &[[f32; 2]; 4]) -> [[f32; 3]; 4] {
    [[a[0], a[1], 0.0], [b[0], b[1], 0.0], [c[0], c[1], 0.0], [d[0], d[1], 1.0]]
}

/// `get_legacy_stroke_to_texture_matrix`.
fn legacy_stroke_to_texture(gps: &bGPDstroke) -> [[f32; 2]; 3] {
    let (sin, cos) = (gps.uv_rotation.sin(), gps.uv_rotation.cos());
    let rotation = [[cos, sin], [-sin, cos]];
    let scale = safe_rcp(gps.uv_scale);
    let [tx, ty] = gps.uv_translation;

    // The bounding box from (-1, -1) to (1, 1) becomes that from (0, 0) to (1, 1).
    let mut m = mul(&[[0.5, 0.0], [0.0, 0.5]], &[[1.0, 0.0], [0.0, 1.0], [1.0, 1.0]]);
    // Translation, then rotation around the centre, then scale.
    m[2] = [m[2][0] + tx - 0.5, m[2][1] + ty - 0.5];
    m = mul(&rotation, &m);
    m[2] = [m[2][0] + 0.5, m[2][1] + 0.5];
    mul(&[[scale, 0.0], [0.0, scale]], &m)
}

/// `get_legacy_layer_to_stroke_matrix`.
fn legacy_layer_to_stroke(points: &[bGPDspoint]) -> [[f32; 2]; 4] {
    let at = |i: usize| points.get(i).map_or([0.0; 3], |p| [p.x, p.y, p.z]);
    let n = points.len();
    if n < 2 {
        return IDENTITY_4X2;
    }
    let (pt0, pt3) = (at(0), at((n as f32 * 0.75) as usize));
    let local_x = normalize(sub_v3(at(1), pt0));
    // The vector to the point at three quarters.
    let local_3 = sub_v3(if n == 2 { pt3.map(|x| x * 0.001) } else { pt3 }, pt0);
    let normal = cross_v3(local_x, local_3);
    let local_y = normalize(cross_v3(normal, local_x));
    plane_matrix(local_x, local_y, pt0)
}

/// `get_legacy_texture_matrix`: from a layer's space to the texture's, as the old kind had it.
fn legacy_texture_matrix(gps: &bGPDstroke, points: &[bGPDspoint]) -> [[f32; 2]; 4] {
    mul(&legacy_stroke_to_texture(gps), &expand_4x2(&legacy_layer_to_stroke(points)))
}

/// `update_curve_plane_normal_cache`: the normal of the plane a curve lies in.
fn curve_plane_normal(points: &[Float3]) -> Float3 {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else { return [1.0, 0.0, 0.0] };
    if points.len() < 2 {
        return [1.0, 0.0, 0.0];
    }
    let mut normal = [0.0; 3];
    let mut prev = last;
    let mut max_extent_sq = 0.0f32;
    for &point in points {
        add_newell_cross(&mut normal, prev, point);
        max_extent_sq = max_extent_sq.max(length_squared(sub_v3(point, first)));
        prev = point;
    }
    let (mut normal, len) = normalize_and_get_length(normal);
    // All points on a line: Newell's method can leave a small error that grows with the extent.
    if len < f32::EPSILON * (points.len() as f32 * max_extent_sq).max(1.0) {
        let mut segments = points.iter().zip(points.iter().skip(1)).map(|(&a, &b)| sub_v3(a, b));
        if let Some(s) = segments.find(|&s| length_squared(s) != 0.0) {
            normal = normalize([s[1], -s[0], 0.0]);
        }
    }
    normal
}

/// `get_local_to_stroke_matrix`: from a layer's space to the stroke's plane, as the new kind has it.
fn local_to_stroke(points: &[Float3], normal: Float3) -> [[f32; 2]; 4] {
    let &[point_0, point_1, _, ..] = points else { return IDENTITY_4X2 };
    let local_x = normalize(sub_v3(point_1, point_0));
    let local_y = normalize(cross_v3(normal, local_x));
    if length_squared(local_x) == 0.0 || length_squared(local_y) == 0.0 {
        return IDENTITY_4X2;
    }
    plane_matrix(local_x, local_y, point_0)
}

/// `Drawing::set_texture_matrices` for one curve: the rotation, translation and scale that give it
/// the texture matrix `texspace`.
fn texture_transform(texspace: &[[f32; 2]; 4], points: &[Float3]) -> (f32, [f32; 2], [f32; 2]) {
    let stroke = expand_4x2(&local_to_stroke(points, curve_plane_normal(points))).map(|c| c.map(f64::from));
    // To solve `texspace = texture * stroke` for `texture`: the right inverse of `stroke` (its
    // Moore-Penrose inverse, as it is not square), in double precision.
    let transposed = transpose(&stroke);
    let right_inverse = mul(&transposed, &invert(&mul(&stroke, &transposed)));
    let texture = mul(&texspace.map(|c| c.map(f64::from)), &right_inverse).map(|c| c.map(|x| x as f32));
    let [u, v, translation] = texture;

    let rotation = u[1].atan2(u[0]);
    let det = u[0] * v[1] - v[0] * u[1];
    let sign = f32::from(i8::from(0.0 < det) - i8::from(det < 0.0));
    (rotation, translation, [safe_rcp(length(u)), safe_rcp(sign * length(v))])
}
