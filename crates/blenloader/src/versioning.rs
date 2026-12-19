// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_280.cc, versioning_290.cc and
// versioning_300.cc (the steps without which the original cannot use the file, so far),
// versioning_403.cc, versioning_404.cc, versioning_405.cc and versioning_500.cc (value and
// region steps),
// versioning_501.cc, versioning_502.cc and versioning_503.cc (v5.3.1),
// `do_versions_add_region_if_not_found` (versioning_common.cc) with `BLI_insertlinkafter`, the order of the steps in `do_versions` of readfile.cc, the
// legacy socket value reading of `direct_link_node_socket_default_value` (node.cc),
// `seq::tool_settings_init`/`tool_settings_ensure` (sequencer/intern/sequencer.cc), and
// `mesh_convert_customdata_to_storage` of source/blender/blenkernel/intern/
// attribute_legacy_convert.cc with `CustomData_update_typemap` (customdata.cc) and
// `BLI_uniquename_cb` (blenlib/intern/string_utils.cc).

//! `do_versions`: changing an old file's values into what the current version expects, step by
//! step in the original's order. Each step runs for files older than its version and
//! subversion (`MAIN_VERSION_FILE_ATLEAST`).
//!
//! Ported so far: the steps of 5.1 to 5.3 that change values in place in scenes, tool settings,
//! view layers, the window manager, brushes and the editors of screens, naming meshes' UV maps
//! and moving their generic attributes from `CustomData` to `AttributeStorage` (5.1). Steps that
//! add data (new regions, strip and paint settings), convert node trees, strips and other kinds of
//! geometry are still to come (the round trip counts what they leave different).

use crate::bmain::Main;
use crate::versioning_mesh;
use blenlib::math_color::srgb_to_linearrgb_v3;
use dna::{DnaStruct, Ptr};

/// `R_SAVE_OUTPUT` (`RenderData::mode`).
const R_SAVE_OUTPUT: i32 = 1 << 28;
/// `R_USE_TEXTURE_CACHE` (`RenderData::scemode`).
const R_USE_TEXTURE_CACHE: i32 = 1 << 22;
/// `SCE_SNAP_TO_GEOM`: vertex (point | edge endpoint) | edge | face | face midpoint | edge
/// midpoint | edge perpendicular.
const SCE_SNAP_TO_GEOM: i16 = 1 | 4 | 16 | 32 | 2048 | 2 | 8;
/// `EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING`.
const EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING: i32 = 1 << 1;
/// `SN_OVERLAY_SHOW_RENDER_REGION`.
const SN_OVERLAY_SHOW_RENDER_REGION: i32 = 1 << 8;
/// `SO_SCROLL_TO_ACTIVE`.
const SO_SCROLL_TO_ACTIVE: i16 = 1 << 7;
/// `TIME_CACHE_COMPOSITOR`.
const TIME_CACHE_COMPOSITOR: u16 = 1 << 8;
/// `SO_EXPAND_ON_FOCUS`.
const SO_EXPAND_ON_FOCUS: i16 = 1 << 8;
/// `SEQ_TIMELINE_STRIP_END_THUMBNAILS`, `..._CONTINUOUS_THUMBNAILS`, `..._MIDDLE_THUMBNAILS`,
/// `..._SHOW_THUMBNAILS`.
const SEQ_TIMELINE_STRIP_END_THUMBNAILS: i32 = 1 << 2;
const SEQ_TIMELINE_CONTINUOUS_THUMBNAILS: i32 = 1 << 19;
const SEQ_TIMELINE_MIDDLE_THUMBNAILS: i32 = 1 << 20;
const SEQ_TIMELINE_SHOW_THUMBNAILS: i32 = 1 << 21;
/// `BRUSH_USE_UNIFIED_PAINT_SIZE`, `BRUSH_USE_UNIFIED_PAINT_COLOR`.
const BRUSH_USE_UNIFIED_PAINT_SIZE: i32 = 1 << 0;
const BRUSH_USE_UNIFIED_PAINT_COLOR: i32 = 1 << 3;
/// `BRUSH_PAINT_UNUSED_1` (`Brush::paint_flags`), `BRUSH_HARDNESS_PRESSURE` (`Brush::flag`).
const BRUSH_PAINT_UNUSED_1: i32 = 1 << 0;
/// `BRUSH_PAINT_UNUSED_2` (once "hardness curve inverted").
const BRUSH_PAINT_UNUSED_2: i32 = 1 << 1;
/// `BRUSH_UNUSED_7` (once "use frontface falloff"), `BRUSH_UNUSED_8` (`Brush::flag`).
const BRUSH_UNUSED_7: u32 = 1 << 25;
const BRUSH_UNUSED_8: u32 = 1 << 28;
/// `GP_BRUSH_UNUSED_1` (`BrushGpencilSettings::flag`), `GP_BRUSH_UNUSED_2` to `_7` (`flag2`).
const GP_BRUSH_UNUSED_1: i32 = 1 << 10;
const GP_BRUSH_UNUSED_2_TO_7: i32 = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 6) | (1 << 7) | (1 << 8);
/// `PAINT_FALLOFF_SHAPE_SPHERE`, `PAINT_FALLOFF_SHAPE_TUBE`.
const PAINT_FALLOFF_SHAPE_SPHERE: i8 = 0;
const PAINT_FALLOFF_SHAPE_TUBE: i8 = 1;
/// `BRUSH_AUTOMASKING_BRUSH_NORMAL`, `BRUSH_AUTOMASKING_VIEW_NORMAL`.
const BRUSH_AUTOMASKING_BRUSH_NORMAL: i32 = 1 << 8;
const BRUSH_AUTOMASKING_VIEW_NORMAL: i32 = 1 << 9;
/// `GP_MATERIAL_FILL_STYLE_GRADIENT`, `GP_MATERIAL_FLIP_FILL`.
const GP_MATERIAL_FILL_STYLE_GRADIENT: i16 = 1;
const GP_MATERIAL_FLIP_FILL: i16 = 1 << 6;
/// `CUMA_DO_CLIP`, `CUMA_EXTEND_EXTRAPOLATE` (`CurveMapping::flag`).
const CUMA_DO_CLIP: i32 = 1 << 0;
/// `eRegion_Type`, `eRegion_Alignment` and `ARegion::flag` values used by the region steps.
const RGN_TYPE_HEADER: i16 = 1;
const RGN_TYPE_UI: i16 = 4;
const RGN_TYPE_FOOTER: i16 = 11;
const RGN_TYPE_SCRUBBING: i16 = 16;
const RGN_TYPE_TOOL_HEADER: i16 = 12;
const RGN_TYPE_ASSET_SHELF: i16 = 14;
const RGN_TYPE_ASSET_SHELF_HEADER: i16 = 15;
const RGN_ALIGN_LEFT: i16 = 3;
const RGN_ALIGN_BOTTOM: i16 = 2;
const RGN_ALIGN_RIGHT: i16 = 4;
const RGN_SPLIT_PREV: i16 = 1 << 5;
const RGN_ALIGN_HIDE_WITH_PREV: i16 = 1 << 7;
const RGN_STACK_ON_PREV: i16 = 1 << 8;
const RGN_FLAG_HIDDEN: i16 = 1 << 0;
/// `GP_DRAWING` (`GreasePencilDrawingBase::type`).
const GP_DRAWING: i8 = 0;
const CUMA_EXTEND_EXTRAPOLATE: i32 = 1 << 4;
const BRUSH_HARDNESS_PRESSURE: u32 = 1 << 0;
/// `POSE_SELECTED_ROOT`, `POSE_SELECTED_TIP` (`bPoseChannel::flag`).
const POSE_SELECTED_ROOT: i16 = 1 << 7;
const POSE_SELECTED_TIP: i16 = 1 << 8;
/// `UNIFIED_PAINT_SIZE_DEPRECATED`, `UNIFIED_PAINT_ALPHA_DEPRECATED`,
/// `UNIFIED_PAINT_COLOR_DEPRECATED`.
const UNIFIED_PAINT_DEPRECATED: i32 = (1 << 0) | (1 << 1) | (1 << 6);
/// `CURVE_TYPE_POLY`.
const CURVE_TYPE_POLY: i8 = 1;
/// `GP_MATERIAL_PLACEMENT_COUNT`.
const GP_MATERIAL_PLACEMENT_COUNT: i32 = 0;
/// `eSequencerSnapMode`, `eSequencerSnapFlag`, `eSeqRippleFlag` and the other defaults of
/// `seq::tool_settings_init`.
const SEQ_SNAP_TO_STRIPS: i16 = 1 << 0;
const SEQ_SNAP_TO_CURRENT_FRAME: i16 = 1 << 1;
const SEQ_SNAP_TO_STRIP_HOLD: i16 = 1 << 2;
const SEQ_SNAP_TO_MARKERS: i16 = 1 << 3;
const SEQ_SNAP_TO_PREVIEW_BORDERS: i16 = 1 << 4;
const SEQ_SNAP_TO_PREVIEW_CENTER: i16 = 1 << 5;
const SEQ_SNAP_TO_STRIPS_PREVIEW: i16 = 1 << 6;
const SEQ_SNAP_TO_RETIMING: i16 = 1 << 7;
const SEQ_SNAP_TO_FRAME_RANGE: i16 = 1 << 9;
const SEQ_SNAP_TO_ALL_CHANNEL_STRIPS: i16 = 1 << 3;
const SEQ_RIPPLE_ALL_CHANNELS: i32 = 1 << 0;
const SEQ_RIPPLE_MARKERS: i32 = 1 << 1;
const SEQ_RIPPLE_CLEAR_RANGES: i32 = 1 << 3;
const SEQ_SCALE_TO_FIT: i32 = 0;
const SEQ_OVERLAP_SHUFFLE: i32 = 2;
const V3D_AROUND_CENTER_MEDIAN: i32 = 3;
/// `eObjectMode` values used by the brush steps.
const OB_MODE_SCULPT: i16 = 1 << 1;
const OB_MODE_VERTEX_PAINT: i16 = 1 << 2;
const OB_MODE_WEIGHT_PAINT: i16 = 1 << 3;
const OB_MODE_TEXTURE_PAINT: i16 = 1 << 4;
const OB_MODE_SCULPT_GREASE_PENCIL: i16 = 1 << 9;
const OB_MODE_WEIGHT_GREASE_PENCIL: i16 = 1 << 10;
const OB_MODE_VERTEX_GREASE_PENCIL: i16 = 1 << 11;
const OB_MODE_SCULPT_CURVES: i16 = 1 << 12;
/// `GP_BRUSH_FILL_INTERNAL_GAPS` (`BrushGpencilSettings::flag`).
const GP_BRUSH_FILL_INTERNAL_GAPS: i32 = 1 << 22;
/// `SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES` (`SequencerPreviewOverlay::flag`).
const SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES: i32 = 1 << 11;
/// `XR_VIEWFINDER_HAND_RIGHT`.
const XR_VIEWFINDER_HAND_RIGHT: i8 = 1;
/// `SO_FLAG_UNUSED_4` (once "skip alphabetical sorting"), `SO_SORT_ALPHA`, `SO_SORT_CUSTOM`.
const SO_FLAG_UNUSED_4: i16 = 1 << 4;
const SO_SORT_ALPHA: i16 = 1;
const SO_SORT_CUSTOM: i16 = 2;
/// `RV3D_CAMOB`, `RV3D_CAMZOOM_MIN`, `RV3D_CAMZOOM_MAX`, `RGN_TYPE_WINDOW`, `OB_CAMERA`,
/// `CAMERA_SENSOR_FIT_AUTO`, `CAMERA_SENSOR_FIT_HOR`, `CAMERA_SENSOR_FIT_VERT`.
const RV3D_CAMOB: i8 = 2;
const RV3D_CAMZOOM_MIN: f32 = -30.0;
const RV3D_CAMZOOM_MAX: f32 = 600.0;
const RGN_TYPE_WINDOW: i16 = 0;
const OB_CAMERA: i16 = 11;
const CAMERA_SENSOR_FIT_AUTO: i32 = 0;
const CAMERA_SENSOR_FIT_HOR: i32 = 1;
const CAMERA_SENSOR_FIT_VERT: i32 = 2;
/// `eNodeTreeType`, `NTREE_VIEWER_BORDER` and the legacy node types the node steps look for.
const NTREE_SHADER: i32 = 0;
const NTREE_COMPOSIT: i32 = 1;
const NTREE_VIEWER_BORDER: i32 = 1 << 4;
const CMP_NODE_VIEWER: i16 = 201;
const CMP_NODE_MOVIEDISTORTION: i16 = 265;
const SH_NODE_RAYCAST: i16 = 718;
const FN_NODE_INPUT_VECTOR: i16 = 1207;

/// `do_versions`: the ported steps, in the original's order: every version's steps, then the
/// steps that run after linking (`do_versions_after_linking`).
pub fn do_versions(main: &mut Main<'_>) {
    do_versions_280(main);
    do_versions_290(main);
    do_versions_300(main);
    do_versions_400(main);
    do_versions_401(main);
    do_versions_402(main);
    do_versions_403(main);
    do_versions_404(main);
    do_versions_405(main);
    do_versions_500(main);
    do_versions_501(main);
    do_versions_502(main);
    do_versions_503(main);
    do_versions_after_linking_500(main);
    do_versions_after_linking_501(main);
    do_versions_after_linking_503(main);
}

/// Runs `f` on every scene.
fn each_scene(main: &mut Main<'_>, f: impl Fn(&mut dna::Scene)) {
    for sc in main.ids(*b"SC") {
        main.modify::<dna::Scene>(sc, 0, &f);
    }
}

/// Runs `f` on every scene's tool settings.
fn each_tool_settings(main: &mut Main<'_>, f: impl Fn(&mut dna::ToolSettings)) {
    for sc in main.ids(*b"SC") {
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        if let Some(ts) = main.resolve(sc, scene.toolsettings) {
            main.modify::<dna::ToolSettings>(ts, 0, &f);
        }
    }
}

/// Runs `f` on every editor of type `T` in every area of every screen (`for (bScreen &screen
/// : bmain->screens) for (ScrArea &area : screen.areabase) for (SpaceLink &sl : area.spacedata)
/// if (sl.spacetype == ...)`: the space's struct type says its kind).
fn each_space<T: DnaStruct>(main: &mut Main<'_>, f: impl Fn(&mut T)) {
    // Screens are written with the block code `ID_SCRN` ("SN"), not their ID code "SR".
    for sr in main.ids(*b"SN") {
        let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
        for area in main.list(sr, screen.areabase.first_) {
            let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
            for space in main.list(sr, a.spacedata.first_) {
                main.modify::<T>(space, 0, &f);
            }
        }
    }
}

/// `FOREACH_NODETREE`: every node tree as (the ID whose blocks hold it, its block), the node
/// groups first, then the trees embedded in scenes, materials, textures, lights, worlds and line
/// styles.
fn node_trees(main: &Main<'_>) -> Vec<(usize, usize)> {
    fn embedded<T: DnaStruct>(main: &Main<'_>, code: [u8; 2], tree: impl Fn(&T) -> Ptr, out: &mut Vec<(usize, usize)>) {
        for id in main.ids(code) {
            if let Some(t) = main.get::<T>(id, 0).and_then(|v| main.resolve(id, tree(&v))) {
                out.push((id, t));
            }
        }
    }
    let mut out: Vec<(usize, usize)> = main.ids(*b"NT").into_iter().map(|nt| (nt, nt)).collect();
    embedded::<dna::Scene>(main, *b"SC", |v| v.nodetree, &mut out);
    embedded::<dna::Material>(main, *b"MA", |v| v.nodetree, &mut out);
    embedded::<dna::Tex>(main, *b"TE", |v| v.nodetree, &mut out);
    embedded::<dna::Light>(main, *b"LA", |v| v.nodetree, &mut out);
    embedded::<dna::World>(main, *b"WO", |v| v.nodetree, &mut out);
    embedded::<dna::FreestyleLineStyle>(main, *b"LS", |v| v.nodetree, &mut out);
    out
}

/// Runs `f` on every node (its block, in its owner's scope) of every node tree of type
/// `tree_type` (any type for `None`).
fn each_node(main: &mut Main<'_>, tree_type: Option<i32>, mut f: impl FnMut(&mut Main<'_>, usize, usize)) {
    for (owner, tree) in node_trees(main) {
        let Some(t) = main.get::<dna::bNodeTree>(tree, 0) else { continue };
        if tree_type.is_some_and(|want| t.r#type != want) {
            continue;
        }
        for node in main.list(owner, t.nodes.first_) {
            f(main, owner, node);
        }
    }
}

/// `eNodeSocketDatatype` values the legacy socket value reading converts.
const SOCK_CUSTOM: i16 = -1;
const SOCK_FLOAT: i16 = 0;
const SOCK_VECTOR: i16 = 1;
const SOCK_RGBA: i16 = 2;
const SOCK_BOOLEAN: i16 = 4;
const SOCK_INT: i16 = 6;
const SOCK_STRING: i16 = 7;
const SOCK_OBJECT: i16 = 8;
const SOCK_IMAGE: i16 = 9;
const SOCK_COLLECTION: i16 = 11;
const SOCK_TEXTURE: i16 = 12;
const SOCK_MATERIAL: i16 = 13;
const SOCK_ROTATION: i16 = 14;
const SOCK_MENU: i16 = 15;

/// What the reader does for files before 3.0 ahead of versioning
/// (`direct_link_node_socket_default_value`): sockets' default values, once written as raw
/// buffers, are read in their 4.4 layouts (the `_404` structs) into the current typed structs,
/// so the file, saved as a current one, holds them typed. Custom and unknown sockets lose
/// theirs. Files from 3.0 on are read typed and left alone.
pub fn read_legacy_data(main: &mut Main<'_>) {
    if main.versionfile >= 300 {
        return;
    }
    for (owner, tree) in node_trees(main) {
        let Some(t) = main.get::<dna::bNodeTree>(tree, 0) else { continue };
        let mut sockets = Vec::new();
        for node in main.list(owner, t.nodes.first_) {
            if let Some(n) = main.get::<dna::bNode>(node, 0) {
                sockets.extend(main.list(owner, n.inputs.first_));
                sockets.extend(main.list(owner, n.outputs.first_));
            }
        }
        sockets.extend(main.list(owner, t.inputs_legacy.first_));
        sockets.extend(main.list(owner, t.outputs_legacy.first_));
        for sock in sockets {
            legacy_socket_value(main, owner, sock);
        }
    }
}

/// One socket of [`read_legacy_data`].
fn legacy_socket_value(main: &mut Main<'_>, owner: usize, sock: usize) {
    let Some(s) = main.get::<dna::bNodeSocket>(sock, 0) else { return };
    let Some(block) = main.resolve(owner, s.default_value) else { return };
    // The buffer as the `_404` struct reads it (short buffers read as zeros past their end).
    let mut raw = main.data(block).to_vec();
    raw.resize(raw.len().max(1032), 0);
    let word = |o: usize| raw.get(o..o + 4).and_then(|b| <[u8; 4]>::try_from(b).ok()).unwrap_or([0; 4]);
    let int = |o: usize| i32::from_le_bytes(word(o));
    let float = |o: usize| f32::from_le_bytes(word(o));
    let ptr = |o: usize| Ptr(raw.get(o..o + 8).and_then(|b| b.try_into().ok()).map_or(0, u64::from_le_bytes));
    let typed: Option<(usize, Vec<u8>)> = match s.r#type {
        SOCK_FLOAT => {
            let v = dna::bNodeSocketValueFloat { subtype: int(0), value: float(4), min: float(8), max: float(12) };
            Some((<dna::bNodeSocketValueFloat as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_VECTOR => {
            let mut v: dna::bNodeSocketValueVector = bytemuck::Zeroable::zeroed();
            v.subtype = int(0);
            v.value = [float(4), float(8), float(12), 0.0];
            v.min = float(16);
            v.max = float(20);
            Some((<dna::bNodeSocketValueVector as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_RGBA => {
            let v = dna::bNodeSocketValueRGBA { value: [float(0), float(4), float(8), float(12)] };
            Some((<dna::bNodeSocketValueRGBA as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_BOOLEAN => {
            let v = dna::bNodeSocketValueBoolean { value: raw.first().map_or(0, |&b| b as i8) };
            Some((<dna::bNodeSocketValueBoolean as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_INT => {
            let v = dna::bNodeSocketValueInt { subtype: int(0), value: int(4), min: int(8), max: int(12) };
            Some((<dna::bNodeSocketValueInt as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_STRING => {
            let mut v: dna::bNodeSocketValueString = bytemuck::Zeroable::zeroed();
            v.subtype = int(0);
            // `STRNCPY`: up to the first zero, always terminated.
            let text = raw.get(8..8 + 1023).unwrap_or(&[]);
            let n = text.iter().position(|&c| c == 0).unwrap_or(text.len());
            if let (Some(dst), Some(src)) = (v.value.get_mut(..n), text.get(..n)) {
                dst.copy_from_slice(src);
            }
            Some((<dna::bNodeSocketValueString as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_OBJECT => Some((<dna::bNodeSocketValueObject as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec())),
        SOCK_IMAGE => Some((<dna::bNodeSocketValueImage as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec())),
        SOCK_COLLECTION => {
            Some((<dna::bNodeSocketValueCollection as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec()))
        }
        SOCK_TEXTURE => {
            Some((<dna::bNodeSocketValueTexture as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec()))
        }
        SOCK_MATERIAL => {
            Some((<dna::bNodeSocketValueMaterial as DnaStruct>::SDNA_INDEX, ptr(0).0.to_le_bytes().to_vec()))
        }
        SOCK_ROTATION => {
            let v = dna::bNodeSocketValueRotation { value_euler: [float(0), float(4), float(8)] };
            Some((<dna::bNodeSocketValueRotation as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        SOCK_MENU => {
            let v = dna::bNodeSocketValueMenu { value: int(0), runtime_flag: 0, enum_items: Ptr::NULL };
            Some((<dna::bNodeSocketValueMenu as DnaStruct>::SDNA_INDEX, bytemuck::bytes_of(&v).to_vec()))
        }
        // Custom sockets keep values in custom properties.
        SOCK_CUSTOM => None,
        // Kinds that had no value then, and unknown kinds.
        _ => None,
    };
    match typed {
        Some((sdna, bytes)) => main.set_raw(block, sdna, bytes),
        None => {
            main.modify::<dna::bNodeSocket>(sock, 0, |s| s.default_value = Ptr::NULL);
        }
    }
}

/// Where an editor's regions are listed: its area's list for the area's first (active) editor,
/// its own list for the others.
#[derive(Clone, Copy)]
enum RegionList {
    Area(usize),
    Space(usize),
}

/// Runs `f` with the region list of every editor of type `T` in every area of every screen
/// (`(&sl == area.spacedata.first_) ? &area.regionbase : &sl.regionbase`).
fn each_space_regions<T: DnaStruct>(main: &mut Main<'_>, mut f: impl FnMut(&mut Main<'_>, usize, RegionList)) {
    for sr in main.ids(*b"SN") {
        let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
        for area in main.list(sr, screen.areabase.first_) {
            let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
            for (n, space) in main.list(sr, a.spacedata.first_).into_iter().enumerate() {
                if main.get::<T>(space, 0).is_some() {
                    f(main, sr, if n == 0 { RegionList::Area(area) } else { RegionList::Space(space) });
                }
            }
        }
    }
}

/// The `ListBase` of a region list.
fn region_list(main: &Main<'_>, list: RegionList) -> Option<dna::ListBase> {
    match list {
        RegionList::Area(a) => main.get::<dna::ScrArea>(a, 0).map(|a| a.regionbase),
        RegionList::Space(s) => space_link_of(main, s).map(|s| s.regionbase),
    }
}

/// The `SpaceLink` head of any editor block (every editor struct starts with it).
fn space_link_of(main: &Main<'_>, block: usize) -> Option<dna::SpaceLink> {
    main.data(block).get(..size_of::<dna::SpaceLink>()).map(bytemuck::pod_read_unaligned)
}

/// Sets the `ListBase` of a region list.
fn set_region_list(main: &mut Main<'_>, list: RegionList, lb: dna::ListBase) {
    match list {
        RegionList::Area(a) => {
            main.modify::<dna::ScrArea>(a, 0, |a| a.regionbase = lb);
        }
        RegionList::Space(s) => {
            // `regionbase` follows `next` and `prev` in every editor struct.
            main.set_bytes(s, core::mem::offset_of!(dna::SpaceLink, regionbase), bytemuck::bytes_of(&lb));
        }
    }
}

/// `do_versions_add_region_if_not_found`: a new region of `region_type` linked after the last
/// region of `after_type` (at the head when there is none), unless the list has one of that type
/// already. Returns the new region's block.
fn add_region_if_not_found(
    main: &mut Main<'_>,
    sr: usize,
    list: RegionList,
    region_type: i16,
    after_type: i16,
) -> Option<usize> {
    let mut lb = region_list(main, list)?;
    let mut after = None;
    for r in main.list(sr, lb.first_) {
        let region = main.get::<dna::ARegion>(r, 0)?;
        if region.regiontype == region_type {
            return None;
        }
        if region.regiontype == after_type {
            after = Some((r, region));
        }
    }
    let mut new: dna::ARegion = bytemuck::Zeroable::zeroed();
    new.regiontype = region_type;
    let ptr = main.add_data(sr, &[new]);
    let new_block = main.resolve(sr, ptr)?;
    // `BLI_insertlinkafter`.
    if lb.first_.is_null() {
        lb.first_ = ptr;
        lb.last_ = ptr;
    } else if let Some((after_block, after_region)) = after {
        let after_ptr = Ptr(main.blocks.get(after_block)?.old);
        if lb.last_ == after_ptr {
            lb.last_ = ptr;
        }
        main.modify::<dna::ARegion>(new_block, 0, |r| {
            r.next = after_region.next;
            r.prev = after_ptr;
        });
        main.modify::<dna::ARegion>(after_block, 0, |r| r.next = ptr);
        if let Some(next) = main.resolve(sr, after_region.next) {
            main.modify::<dna::ARegion>(next, 0, |r| r.prev = ptr);
        }
    } else {
        main.modify::<dna::ARegion>(new_block, 0, |r| r.next = lb.first_);
        if let Some(first) = main.resolve(sr, lb.first_) {
            main.modify::<dna::ARegion>(first, 0, |r| r.prev = ptr);
        }
        lb.first_ = ptr;
    }
    set_region_list(main, list, lb);
    Some(new_block)
}

/// `blo_do_versions_280`: the steps ported so far.
fn do_versions_280(main: &mut Main<'_>) {
    if !main.version_file_atleast(283, 3) {
        // Every image gets its primary tile (the original reads images through their tiles).
        // It tests whether the file's `Image` had `tiles`; one that had them has no empty list.
        for im in main.ids(*b"IM") {
            let Some(image) = main.get::<dna::Image>(im, 0) else { continue };
            if !image.tiles.first_.is_null() {
                continue;
            }
            let mut tile: dna::ImageTile = bytemuck::Zeroable::zeroed();
            tile.tile_number = 1001;
            let ptr = main.add_data(im, &[tile]);
            main.modify::<dna::Image>(im, 0, |i| {
                i.tiles.first_ = ptr;
                i.tiles.last_ = ptr;
            });
        }
        // Image editors show a grid of one tile.
        each_space::<dna::SpaceImage>(main, |s| {
            if s.tile_grid_shape == [0, 0] {
                s.tile_grid_shape = [1, 1];
            }
        });
    }
}

/// `blo_do_versions_300`: the steps ported so far.
fn do_versions_300(main: &mut Main<'_>) {
    if !main.version_file_atleast(304, 1) {
        // Generated images' settings move to their tiles (those without a size of their own yet).
        for im in main.ids(*b"IM") {
            let Some(image) = main.get::<dna::Image>(im, 0) else { continue };
            for tile in main.list(im, image.tiles.first_) {
                main.modify::<dna::ImageTile>(tile, 0, |t| {
                    if t.gen_x == 0 && t.gen_y == 0 {
                        t.gen_x = image.gen_x;
                        t.gen_y = image.gen_y;
                        t.gen_type = image.gen_type;
                        t.gen_flag = image.gen_flag;
                        t.gen_depth = image.gen_depth;
                        t.gen_color = image.gen_color;
                    }
                });
            }
        }
    }
}

/// `blo_do_versions_290`: the steps ported so far.
fn do_versions_290(main: &mut Main<'_>) {
    if !main.version_file_atleast(291, 8) {
        // Workspace layouts find their window by its id instead of the address of its hook; a
        // relation left without one is dropped on reading, and its window with no layout.
        let mut hooks = Vec::new();
        for wm in main.ids(*b"WM") {
            let Some(w) = main.get::<dna::wmWindowManager>(wm, 0) else { continue };
            for win in main.list(wm, w.windows.first_) {
                if let Some(win) = main.get::<dna::wmWindow>(win, 0).filter(|w| !w.workspace_hook.is_null()) {
                    hooks.push((win.workspace_hook, win.winid));
                }
            }
        }
        for ws in main.ids(*b"WS") {
            let Some(w) = main.get::<dna::WorkSpace>(ws, 0) else { continue };
            for rel in main.list(ws, w.hook_layout_relations.first_) {
                main.modify::<dna::WorkSpaceDataRelation>(rel, 0, |r| {
                    if r.parentid == 0
                        && !r.parent.is_null()
                        && let Some(&(_, winid)) = hooks.iter().find(|(hook, _)| *hook == r.parent)
                    {
                        r.parentid = winid;
                    }
                });
            }
        }
    }
}

/// `blo_do_versions_400`: the steps ported so far (meshes; not yet automatic smoothing, which
/// becomes a modifier in 4.1, and face maps).
fn do_versions_400(main: &mut Main<'_>) {
    type Step = fn(&mut Main<'_>, usize);
    let steps: [(i32, Step); 3] = [
        (1, versioning_mesh::legacy_to_struct_of_arrays),
        (2, versioning_mesh::bevel_weight_to_generic),
        (7, versioning_mesh::crease_to_generic),
    ];
    for (subversion, step) in steps {
        if !main.version_file_atleast(400, subversion) {
            for me in main.ids(*b"ME") {
                step(main, me);
            }
        }
    }
    if !main.version_file_atleast(400, 14) {
        // `RAYTRACE_EEVEE_METHOD_SCREEN`.
        each_scene(main, |s| s.eevee.ray_tracing_method = 1);
        // 3D views get an asset shelf with its header (files that had shelves have the regions).
        each_space_regions::<dna::View3D>(main, |main, sr, list| {
            add_asset_shelf(main, sr, list, 0, RGN_ALIGN_BOTTOM | RGN_SPLIT_PREV);
        });
    }
    if !main.version_file_atleast(400, 28) {
        // Shelves start hidden. Not ported yet: resetting the asset library of a shelf in use.
        each_region(main, |r| {
            if r.regiontype == RGN_TYPE_ASSET_SHELF {
                r.flag |= RGN_FLAG_HIDDEN;
            }
        });
    }
}

/// Adds an asset shelf region after the tool header and its header after it, where missing.
/// Returns the shelf's block when it was added.
fn add_asset_shelf(
    main: &mut Main<'_>,
    sr: usize,
    list: RegionList,
    shelf_flag: i16,
    header_alignment: i16,
) -> Option<usize> {
    let shelf = add_region_if_not_found(main, sr, list, RGN_TYPE_ASSET_SHELF, RGN_TYPE_TOOL_HEADER);
    if let Some(r) = shelf {
        main.modify::<dna::ARegion>(r, 0, |r| {
            r.alignment = RGN_ALIGN_BOTTOM;
            r.flag |= shelf_flag;
        });
    }
    if let Some(r) = add_region_if_not_found(main, sr, list, RGN_TYPE_ASSET_SHELF_HEADER, RGN_TYPE_ASSET_SHELF) {
        main.modify::<dna::ARegion>(r, 0, |r| r.alignment = header_alignment);
    }
    shelf
}

/// Runs `f` on every region of every editor, as the region loops of the original's steps.
fn each_region(main: &mut Main<'_>, f: impl Fn(&mut dna::ARegion)) {
    for sr in main.ids(*b"SN") {
        let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
        for area in main.list(sr, screen.areabase.first_) {
            let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
            for (n, space) in main.list(sr, a.spacedata.first_).into_iter().enumerate() {
                let list = if n == 0 { RegionList::Area(area) } else { RegionList::Space(space) };
                let Some(lb) = region_list(main, list) else { continue };
                for region in main.list(sr, lb.first_) {
                    main.modify::<dna::ARegion>(region, 0, &f);
                }
            }
        }
    }
}

/// `blo_do_versions_401`: the steps ported so far.
fn do_versions_401(main: &mut Main<'_>) {
    if !main.version_file_atleast(401, 7) {
        // The original tests whether the file's structs had these members; those it lacked are 0.
        each_scene(main, |s| {
            if s.eevee.volumetric_ray_depth == 0 {
                s.eevee.volumetric_ray_depth = 16;
            }
            if s.eevee.fast_gi_bias == 0.0 {
                s.eevee.fast_gi_bias = 0.05;
            }
        });
        for ma in main.ids(*b"MA") {
            const MA_BM_BLEND: i8 = 5;
            main.modify::<dna::Material>(ma, 0, |m| {
                if m.surface_render_method == 0 {
                    // `MA_SURFACE_METHOD_FORWARD` or `MA_SURFACE_METHOD_DEFERRED`.
                    m.surface_render_method = i8::from(m.blend_method == MA_BM_BLEND);
                }
            });
        }
        each_region(main, |r| {
            if r.regiontype == RGN_TYPE_ASSET_SHELF_HEADER {
                r.alignment &= !RGN_SPLIT_PREV;
                r.alignment |= RGN_ALIGN_HIDE_WITH_PREV;
            }
        });
    }
    if !main.version_file_atleast(401, 14) {
        let defaults = mesh_automasking_defaults();
        each_brush(main, |b| {
            b.automasking_start_normal_limit = defaults.start_normal_limit;
            b.automasking_start_normal_falloff = defaults.start_normal_falloff;
            b.automasking_view_normal_limit = defaults.view_normal_limit;
            b.automasking_view_normal_falloff = defaults.view_normal_falloff;
        });
    }
    if !main.version_file_atleast(401, 16) {
        each_scene_sculpt(main, |sd| sd.automasking_boundary_edges_propagation_steps = 1);
    }
    if !main.version_file_atleast(401, 17) {
        // The input samples of the paint modes become one unified value: the first that is not 1.
        for sc in main.ids(*b"SC") {
            let samples = unified_input_samples(main, sc);
            let ts = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.toolsettings));
            if let Some(ts) = ts {
                main.modify::<dna::ToolSettings>(ts, 0, |t| t.unified_paint_settings.input_samples = samples);
            }
        }
        each_brush(main, |b| b.input_samples = 1);
    }
}

/// The value step 4.1.17 finds for a scene: the first of its paint modes' input samples that is
/// not 1 (texture paint, sculpt, sculpt curves, the grease pencil modes, vertex, weight paint).
fn unified_input_samples(main: &Main<'_>, sc: usize) -> i32 {
    let ts = main
        .get::<dna::Scene>(sc, 0)
        .and_then(|s| main.resolve(sc, s.toolsettings))
        .and_then(|b| main.get::<dna::ToolSettings>(b, 0));
    let Some(ts) = ts else { return 1 };
    let samples = |mode: Ptr| -> i32 {
        let head = main.resolve(sc, mode).and_then(|b| main.data(b).get(..size_of::<dna::Paint>()));
        head.map_or(1, |b| bytemuck::pod_read_unaligned::<dna::Paint>(b).num_input_samples_deprecated)
    };
    let modes = [
        ts.sculpt,
        ts.curves_sculpt,
        ts.gp_paint,
        ts.gp_vertexpaint,
        ts.gp_sculptpaint,
        ts.gp_weightpaint,
        ts.vpaint,
        ts.wpaint,
    ];
    std::iter::once(ts.imapaint.paint.num_input_samples_deprecated)
        .chain(modes.into_iter().map(samples))
        .find(|&n| n != 1)
        .unwrap_or(1)
}

/// Runs `f` on every scene's sculpt settings.
fn each_scene_sculpt(main: &mut Main<'_>, f: impl Fn(&mut dna::Sculpt)) {
    for sc in main.ids(*b"SC") {
        let sculpt = main
            .get::<dna::Scene>(sc, 0)
            .and_then(|s| main.resolve(sc, s.toolsettings))
            .and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            .and_then(|ts| main.resolve(sc, ts.sculpt));
        if let Some(b) = sculpt {
            main.modify::<dna::Sculpt>(b, 0, &f);
        }
    }
}

/// `LEGACY_RADIUS_CONVERSION_FACTOR` (BKE_grease_pencil.hh).
const LEGACY_RADIUS_CONVERSION_FACTOR: f32 = 1.0 / 2000.0;

/// `blo_do_versions_402`: the steps ported so far.
fn do_versions_402(main: &mut Main<'_>) {
    if !main.version_file_atleast(402, 21) {
        // Image editors get an asset shelf with its settings.
        each_space_regions::<dna::SpaceImage>(main, |main, sr, list| {
            let header = RGN_ALIGN_BOTTOM | RGN_ALIGN_HIDE_WITH_PREV;
            if let Some(r) = add_asset_shelf(main, sr, list, RGN_FLAG_HIDDEN, header) {
                let data = main.add_data(sr, &[<dna::RegionAssetShelf as bytemuck::Zeroable>::zeroed()]);
                main.modify::<dna::ARegion>(r, 0, |r| r.regiondata = data);
            }
        });
    }
    if !main.version_file_atleast(402, 36) {
        // Grease pencil brushes are sized in scene units (`BRUSH_LOCK_SIZE`).
        for br in brushes_with_gpencil_settings(main) {
            main.modify::<dna::Brush>(br, 0, |b| {
                b.flag |= 1 << 20;
                b.unprojected_size = b.size as f32 * LEGACY_RADIUS_CONVERSION_FACTOR;
            });
        }
    }
}

/// `blo_do_versions_403`: the steps ported so far.
fn do_versions_403(main: &mut Main<'_>) {
    if !main.version_file_atleast(403, 3) {
        // Grease pencil brushes use the common strength; their simplify threshold is in pixels.
        for br in brushes_with_gpencil_settings(main) {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            let Some(gs) = main.resolve(br, brush.gpencil_settings) else { continue };
            let Some(settings) = main.get::<dna::BrushGpencilSettings>(gs, 0) else { continue };
            main.modify::<dna::Brush>(br, 0, |b| b.alpha = settings.draw_strength);
            main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                g.simplify_px = g.simplify_f / LEGACY_RADIUS_CONVERSION_FACTOR * 0.1;
            });
        }
    }
    if !main.version_file_atleast(403, 4) {
        each_scene(main, |s| {
            s.view_settings.temperature = 6500.0;
            s.view_settings.tint = 10.0;
        });
    }
    if !main.version_file_atleast(403, 7) {
        let preview = SEQ_SNAP_TO_PREVIEW_BORDERS | SEQ_SNAP_TO_PREVIEW_CENTER | SEQ_SNAP_TO_STRIPS_PREVIEW;
        each_sequencer_tool_settings(main, |t| t.snap_mode |= preview);
    }
    if !main.version_file_atleast(403, 13) {
        // `DEG2RADF(180.0f)`.
        let half_turn = 180.0 * (std::f64::consts::PI / 180.0) as f32;
        for ca in main.ids(*b"CA") {
            main.modify::<dna::Camera>(ca, 0, |c| {
                c.central_cylindrical_range_u_min = -half_turn;
                c.central_cylindrical_range_u_max = half_turn;
                c.central_cylindrical_range_v_min = -1.0;
                c.central_cylindrical_range_v_max = 1.0;
                c.central_cylindrical_radius = 1.0;
            });
        }
    }
    if !main.version_file_atleast(403, 16) {
        // `SCE_EEVEE_FAST_GI_ENABLED`.
        each_scene(main, |s| s.eevee.flag |= 1 << 28);
    }
}

/// `blo_do_versions_404`: the steps ported so far.
fn do_versions_404(main: &mut Main<'_>) {
    if !main.version_file_atleast(404, 26) {
        each_brush(main, |b| {
            if b.mask_stencil_dimension == [0.0, 0.0] {
                b.mask_stencil_dimension = [256.0, 256.0];
            }
            if b.mask_stencil_pos == [0.0, 0.0] {
                b.mask_stencil_pos = [256.0, 256.0];
            }
        });
    }
    if !main.version_file_atleast(404, 28) {
        each_sequencer_tool_settings(main, |t| t.snap_mode |= SEQ_SNAP_TO_RETIMING);
    }
    if !main.version_file_atleast(404, 29) {
        each_tool_settings(main, |ts| ts.imapaint.clone_alpha = 0.5);
    }
}

/// `blo_do_versions_405`: the steps ported so far.
fn do_versions_405(main: &mut Main<'_>) {
    if !main.version_file_atleast(405, 16) {
        each_scene(main, |s| {
            s.grease_pencil_settings.smaa_threshold_render = s.grease_pencil_settings.smaa_threshold;
            s.grease_pencil_settings.aa_samples = 1;
        });
    }
    if !main.version_file_atleast(405, 19) {
        // Every tab of the properties editor shows, later ones too.
        each_space::<dna::SpaceProperties>(main, |s| s.visible_tabs = u32::MAX);
    }
    if !main.version_file_atleast(405, 51) {
        // Shadow terminator offsets. Not ported yet: taking them from Cycles' custom properties
        // where an object has some.
        for ob in main.ids(*b"OB") {
            main.modify::<dna::Object>(ob, 0, |o| {
                o.shadow_terminator_normal_offset = 0.0;
                o.shadow_terminator_geometry_offset = 0.1;
                o.shadow_terminator_shading_offset = 0.0;
            });
        }
    }
    if !main.version_file_atleast(405, 56) {
        each_brush(main, sculpt_planar_brush);
    }
    if !main.version_file_atleast(405, 68) {
        each_brush(main, |b| {
            if b.tip_scale_x == 0.0 {
                b.tip_scale_x = 1.0;
            }
        });
    }
    if !main.version_file_atleast(405, 76) {
        for la in main.ids(*b"LA") {
            main.modify::<dna::Light>(la, 0, |l| {
                if l.temperature == 0.0 {
                    l.temperature = 6500.0;
                }
            });
        }
    }
    if !main.version_file_atleast(405, 84) {
        // The unified paint settings get their jitter curves.
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts_block) = main.resolve(sc, scene.toolsettings) else { continue };
            let Some(ts) = main.get::<dna::ToolSettings>(ts_block, 0) else { continue };
            let mut ups = ts.unified_paint_settings;
            for curve in [&mut ups.curve_rand_hue, &mut ups.curve_rand_saturation, &mut ups.curve_rand_value] {
                if main.resolve(sc, *curve).is_none() {
                    *curve = line_curve(main, sc, true, |_| {});
                }
            }
            main.modify::<dna::ToolSettings>(ts_block, 0, |ts| ts.unified_paint_settings = ups);
        }
    }
}

/// `version_convert_sculpt_planar_brushes`: flatten, fill and scrape brushes become the plane
/// brush with settings of the same effect.
fn sculpt_planar_brush(b: &mut dna::Brush) {
    const FLATTEN: i8 = 7;
    const FILL: i8 = 9;
    const SCRAPE: i8 = 10;
    const PLANE: i8 = 33;
    const BRUSH_INVERT_TO_SCRAPE_FILL: u32 = 1 << 1;
    const BRUSH_ORIGINAL_PLANE: u32 = 1 << 6;
    const BRUSH_ORIGINAL_NORMAL: u32 = 1 << 15;
    const BRUSH_PLANE_TRIM: u32 = 1 << 26;
    // `BRUSH_PLANE_SWAP_HEIGHT_AND_DEPTH` or `BRUSH_PLANE_INVERT_DISPLACEMENT`.
    let inversion = i32::from(b.flag & BRUSH_INVERT_TO_SCRAPE_FILL != 0);
    match b.sculpt_brush_type {
        FLATTEN => {
            b.plane_height = 1.0;
            b.plane_depth = 1.0;
            b.area_radius_factor = 1.0;
            b.plane_inversion_mode = 0;
        }
        FILL => {
            b.plane_height = 0.0;
            b.plane_depth = 1.0;
            b.plane_inversion_mode = inversion;
        }
        SCRAPE => {
            b.plane_height = 1.0;
            b.plane_depth = 0.0;
            b.plane_inversion_mode = inversion;
            b.plane_offset *= -1.0;
        }
        _ => return,
    }
    if b.flag & BRUSH_PLANE_TRIM != 0 {
        b.plane_height *= b.plane_trim;
        b.plane_depth *= b.plane_trim;
    }
    b.stabilize_normal = if b.flag & BRUSH_ORIGINAL_NORMAL != 0 { 1.0 } else { 0.0 };
    b.stabilize_plane = if b.flag & BRUSH_ORIGINAL_PLANE != 0 { 1.0 } else { 0.0 };
    b.flag &= !(BRUSH_ORIGINAL_NORMAL | BRUSH_ORIGINAL_PLANE);
    b.sculpt_brush_type = PLANE;
}

/// `convert_brush_flags_to_type`: the stroke method, once one of these flags, as a value.
fn brush_flags_to_stroke_method(b: &mut dna::Brush) {
    // In the original's order of testing, with `eBrushStrokeType`'s values (none set: dots, 0).
    let methods = [(1 << 0, 1), (1 << 8, 2), (1 << 10, 3), (1 << 23, 4), (1 << 29, 5), (1 << 31, 6)];
    b.stroke_method = 0;
    for (flag, method) in methods {
        if b.flag & flag != 0 {
            b.flag &= !flag;
            b.stroke_method = method;
            return;
        }
    }
}

/// `do_versions_after_linking_500`: the steps ported so far.
fn do_versions_after_linking_500(main: &mut Main<'_>) {
    if !main.version_file_atleast(500, 9) {
        each_scene(main, |s| {
            if dna::str_of(&s.r.engine) == "BLENDER_EEVEE_NEXT" {
                dna::set_str(&mut s.r.engine, "BLENDER_EEVEE");
            }
        });
    }
    if !main.version_file_atleast(500, 101) {
        // Location, rotation and scale.
        each_tool_settings(main, |ts| ts.fix_to_cam_flag = 1 | 2 | 4);
    }
}

/// `do_versions_after_linking_501`: the steps ported so far.
fn do_versions_after_linking_501(main: &mut Main<'_>) {
    if !main.version_file_atleast(501, 24) {
        // Whether a grease pencil material shows strokes and fills becomes a choice of the brush,
        // and a transparent colour. Not ported yet: the same for drawings
        // (`material_stroke_fill_toggles_to_attributes`).
        const GP_MATERIAL_STROKE_SHOW: i16 = 1 << 8;
        const GP_MATERIAL_FILL_SHOW: i16 = 1 << 9;
        const GP_BRUSH_USE_STROKE: i32 = 1 << 12;
        const GP_BRUSH_USE_FILL: i32 = 1 << 13;
        for br in brushes_with_gpencil_settings(main) {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            let Some(gs) = main.resolve(br, brush.gpencil_settings) else { continue };
            let Some(settings) = main.get::<dna::BrushGpencilSettings>(gs, 0) else { continue };
            let style = main.resolve(br, settings.material).and_then(|ma| {
                let material = main.get::<dna::Material>(ma, 0)?;
                main.get::<dna::MaterialGPencilStyle>(main.resolve(ma, material.gp_style)?, 0)
            });
            // Without a material: strokes only.
            let shown = style.map_or(GP_MATERIAL_STROKE_SHOW, |s| s.flag);
            main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                for (show, use_it) in
                    [(GP_MATERIAL_STROKE_SHOW, GP_BRUSH_USE_STROKE), (GP_MATERIAL_FILL_SHOW, GP_BRUSH_USE_FILL)]
                {
                    if shown & show != 0 {
                        g.flag2 |= use_it;
                    } else {
                        g.flag2 &= !use_it;
                    }
                }
            });
        }
        each_gp_style(main, |g| {
            if g.flag & GP_MATERIAL_STROKE_SHOW == 0 {
                g.stroke_rgba[3] = 0.0;
            }
            if g.flag & GP_MATERIAL_FILL_SHOW == 0 {
                g.fill_rgba[3] = 0.0;
            }
        });
    }
}

/// `for_each_mode_paint_settings`: runs `f` with the block of every scene and the `Paint` of
/// each of its paint modes (which every mode's struct starts with; texture paint keeps its own
/// inside the tool settings).
fn each_mode_paint(main: &mut Main<'_>, mut f: impl FnMut(&mut Main<'_>, usize, &mut dna::Paint)) {
    for sc in main.ids(*b"SC") {
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        let Some(ts_block) = main.resolve(sc, scene.toolsettings) else { continue };
        let Some(ts) = main.get::<dna::ToolSettings>(ts_block, 0) else { continue };
        let modes = [
            ts.vpaint,
            ts.wpaint,
            ts.sculpt,
            ts.gp_paint,
            ts.gp_vertexpaint,
            ts.gp_sculptpaint,
            ts.gp_weightpaint,
            ts.curves_sculpt,
        ];
        for mode in modes {
            let Some(block) = main.resolve(sc, mode) else { continue };
            let head = main.data(block).get(..size_of::<dna::Paint>()).map(bytemuck::pod_read_unaligned);
            let Some(mut paint) = head else { continue };
            f(main, sc, &mut paint);
            main.set_bytes(block, 0, bytemuck::bytes_of(&paint));
        }
        let mut paint = ts.imapaint.paint;
        f(main, sc, &mut paint);
        main.modify::<dna::ToolSettings>(ts_block, 0, |ts| ts.imapaint.paint = paint);
    }
}

/// `blo_do_versions_500`: the steps ported so far.
fn do_versions_500(main: &mut Main<'_>) {
    if !main.version_file_atleast(500, 1) {
        for me in main.ids(*b"ME") {
            versioning_mesh::mask_and_normals_to_generic(main, me);
        }
        // `update_brush_sizes`: sizes were radii, now diameters.
        each_brush(main, |b| {
            b.size = b.size.wrapping_mul(2);
            b.unprojected_size *= 2.0;
        });
        let double = |ups: &mut dna::UnifiedPaintSettings| {
            ups.size = ups.size.wrapping_mul(2);
            ups.unprojected_size *= 2.0;
        };
        each_tool_settings(main, |ts| double(&mut ts.unified_paint_settings));
        each_mode_paint(main, |_, _, p| double(&mut p.unified_paint_settings));
    }
    if !main.version_file_atleast(500, 10) {
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            for vl in main.list(sc, scene.view_layers.first_) {
                main.modify::<dna::ViewLayer>(vl, 0, |v| {
                    v.eevee.ambient_occlusion_distance = scene.eevee.gtao_distance;
                });
            }
        }
    }
    if !main.version_file_atleast(500, 20) {
        // Animation editors get a footer (hidden in the graph and NLA editors). The original puts
        // it at the top for users whose headers are at the bottom; files do not say.
        fn footer<T: DnaStruct>(main: &mut Main<'_>, hidden: bool) {
            each_space_regions::<T>(main, |main, sr, list| {
                if let Some(r) = add_region_if_not_found(main, sr, list, RGN_TYPE_FOOTER, RGN_TYPE_HEADER) {
                    main.modify::<dna::ARegion>(r, 0, |r| {
                        r.alignment = RGN_ALIGN_BOTTOM;
                        if hidden {
                            r.flag |= RGN_FLAG_HIDDEN;
                        }
                    });
                }
            });
        }
        footer::<dna::SpaceAction>(main, false);
        footer::<dna::SpaceGraph>(main, true);
        footer::<dna::SpaceNla>(main, true);
        footer::<dna::SpaceSeq>(main, false);
    }
    if !main.version_file_atleast(500, 26) {
        // `copy_unified_paint_settings`: each paint mode gets its own copy of the scene's.
        each_mode_paint(main, |main, sc, p| {
            let Some(scene_ups) = main
                .get::<dna::Scene>(sc, 0)
                .and_then(|s| main.resolve(sc, s.toolsettings))
                .and_then(|b| main.get::<dna::ToolSettings>(b, 0))
                .map(|ts| ts.unified_paint_settings)
            else {
                return;
            };
            let input_samples = p.unified_paint_settings.input_samples;
            p.unified_paint_settings = scene_ups;
            p.unified_paint_settings.input_samples = input_samples;
            p.unified_paint_settings.curve_rand_hue = copy_curve_mapping(main, sc, scene_ups.curve_rand_hue);
            p.unified_paint_settings.curve_rand_saturation =
                copy_curve_mapping(main, sc, scene_ups.curve_rand_saturation);
            p.unified_paint_settings.curve_rand_value = copy_curve_mapping(main, sc, scene_ups.curve_rand_value);
        });
    }
    if !main.version_file_atleast(500, 32) {
        for me in main.ids(*b"ME") {
            main.modify::<dna::Mesh>(me, 0, |m| m.radial_symmetry = [1, 1, 1]);
        }
    }
    if !main.version_file_atleast(500, 62) {
        const R_BAKE_SPACE_OBJECT: i8 = 2;
        each_scene(main, |s| s.r.bake.displacement_space = R_BAKE_SPACE_OBJECT);
    }
    if !main.version_file_atleast(500, 65) {
        // Brush and palette colours are kept linear.
        let linear = |ups: &mut dna::UnifiedPaintSettings| {
            ups.color = srgb_to_linearrgb_v3(ups.rgb);
            ups.secondary_color = srgb_to_linearrgb_v3(ups.secondary_rgb);
        };
        each_brush(main, |b| {
            b.color = srgb_to_linearrgb_v3(b.rgb);
            b.secondary_color = srgb_to_linearrgb_v3(b.secondary_rgb);
        });
        each_tool_settings(main, |ts| linear(&mut ts.unified_paint_settings));
        each_mode_paint(main, |_, _, p| linear(&mut p.unified_paint_settings));
        for pal in main.ids(*b"PL") {
            let Some(palette) = main.get::<dna::Palette>(pal, 0) else { continue };
            for color in main.list(pal, palette.colors.first_) {
                main.modify::<dna::PaletteColor>(color, 0, |c| c.color = srgb_to_linearrgb_v3(c.rgb));
            }
        }
    }
    if !main.version_file_atleast(500, 71) {
        each_tool_settings(main, |ts| ts.uvsculpt.size = ts.uvsculpt.size.wrapping_mul(2));
    }
    if !main.version_file_atleast(500, 84) {
        // The preferences editor gets a sidebar.
        each_space_regions::<dna::SpaceUserPref>(main, |main, sr, list| {
            if let Some(r) = add_region_if_not_found(main, sr, list, RGN_TYPE_UI, RGN_TYPE_HEADER) {
                main.modify::<dna::ARegion>(r, 0, |r| {
                    r.alignment = RGN_ALIGN_LEFT;
                    r.flag &= !RGN_FLAG_HIDDEN;
                });
            }
        });
    }
    if !main.version_file_atleast(500, 95) {
        for ca in main.ids(*b"CA") {
            main.modify::<dna::Camera>(ca, 0, |c| c.composition_guide_color = [0.5, 0.5, 0.5, 1.0]);
        }
    }
    if !main.version_file_atleast(500, 98) {
        // UV sculpt settings some files never had.
        const BRUSH_CURVE_SMOOTH: i8 = 1;
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts_block) = main.resolve(sc, scene.toolsettings) else { continue };
            let Some(ts) = main.get::<dna::ToolSettings>(ts_block, 0) else { continue };
            let mut uv = ts.uvsculpt;
            let no_curve = main.resolve(sc, uv.curve_distance_falloff).is_none();
            if uv.size != 0 && !no_curve {
                continue;
            }
            uv.size = 100;
            uv.strength = 1.0;
            uv.curve_distance_falloff_preset = BRUSH_CURVE_SMOOTH;
            if no_curve {
                uv.curve_distance_falloff = line_curve(main, sc, true, |_| {});
            }
            main.modify::<dna::ToolSettings>(ts_block, 0, |ts| ts.uvsculpt = uv);
        }
    }
    if !main.version_file_atleast(500, 99) {
        for wm in main.ids(*b"WM") {
            main.modify::<dna::wmWindowManager>(wm, 0, |w| w.xr.session_settings.fly_speed = 3.0);
        }
    }
    if !main.version_file_atleast(500, 102) {
        each_scene(main, |s| {
            s.r.time_jump_delta = 1.0;
            s.r.time_jump_unit = 1;
        });
    }
    if !main.version_file_atleast(500, 107) {
        // `MA_BL_LIGHTPROBE_VOLUME_DOUBLE_SIDED` was read the wrong way round.
        for ma in main.ids(*b"MA") {
            main.modify::<dna::Material>(ma, 0, |m| m.blend_flag ^= 1 << 4);
        }
    }
    if !main.version_file_atleast(500, 108) {
        const IMA_SHOW_SEQUENCER_SCENE: i16 = 1 << 1;
        each_space::<dna::SpaceImage>(main, |s| s.iuser.flag &= !IMA_SHOW_SEQUENCER_SCENE);
    }
    if !main.version_file_atleast(501, 2) {
        // Node editors get an asset shelf and its header.
        each_space_regions::<dna::SpaceNode>(main, |main, sr, list| {
            if let Some(r) = add_region_if_not_found(main, sr, list, RGN_TYPE_ASSET_SHELF, RGN_TYPE_HEADER) {
                main.modify::<dna::ARegion>(r, 0, |r| r.alignment = RGN_ALIGN_BOTTOM);
            }
            let (shelf, header) = (RGN_TYPE_ASSET_SHELF, RGN_TYPE_ASSET_SHELF_HEADER);
            if let Some(r) = add_region_if_not_found(main, sr, list, header, shelf) {
                main.modify::<dna::ARegion>(r, 0, |r| r.alignment = RGN_ALIGN_BOTTOM | RGN_ALIGN_HIDE_WITH_PREV);
            }
        });
    }
}

/// `blo_do_versions_501`.
fn do_versions_501(main: &mut Main<'_>) {
    if !main.version_file_atleast(501, 7) {
        version_mesh_uv_map_strings(main);
    }
    if !main.version_file_atleast(501, 8) {
        // Flags that were unused before: cleared to be safe.
        for ob in main.ids(*b"OB") {
            let Some(object) = main.get::<dna::Object>(ob, 0) else { continue };
            let Some(pose) = main.resolve(ob, object.pose).and_then(|b| main.get::<dna::bPose>(b, 0)) else {
                continue;
            };
            for pchan in main.list(ob, pose.chanbase.first_) {
                main.modify::<dna::bPoseChannel>(pchan, 0, |p| p.flag &= !(POSE_SELECTED_ROOT | POSE_SELECTED_TIP));
            }
        }
    }
    if !main.version_file_atleast(501, 9) {
        each_scene(main, |s| s.r.ffcodecdata.custom_constant_rate_factor = 23);
    }
    if !main.version_file_atleast(501, 10) {
        for wm in main.ids(*b"WM") {
            main.modify::<dna::wmWindowManager>(wm, 0, |w| w.xr.session_settings.view_scale = 1.0);
        }
    }
    if !main.version_file_atleast(501, 14) {
        each_space::<dna::SpaceImage>(main, |s| s.uv_edge_opacity = s.uv_opacity);
    }
    if !main.version_file_atleast(501, 16) {
        each_tool_settings(main, |ts| {
            ts.anim_mirror_object = dna::Ptr::NULL;
            ts.anim_relative_object = dna::Ptr::NULL;
            if let Some(c) = ts.anim_mirror_bone.first_mut() {
                *c = 0;
            }
        });
    }
    if !main.version_file_atleast(501, 17) {
        each_node(main, Some(NTREE_COMPOSIT), |main, _, node| {
            main.modify::<dna::bNode>(node, 0, |n| {
                if n.type_legacy == CMP_NODE_MOVIEDISTORTION {
                    n.storage = Ptr::NULL;
                }
            });
        });
    }
    if !main.version_file_atleast(501, 19) {
        for me in main.ids(*b"ME") {
            mesh_convert_customdata_to_storage(main, me);
        }
    }
    if !main.version_file_atleast(501, 20) {
        // Snap to frame range was bit 8, now bit 9 (bit 8 is snap to increment).
        const SEQ_SNAP_TO_FRAME_RANGE_OLD: i16 = 1 << 8;
        each_sequencer_tool_settings(main, |t| {
            if t.snap_mode & SEQ_SNAP_TO_FRAME_RANGE_OLD != 0 {
                t.snap_mode &= !SEQ_SNAP_TO_FRAME_RANGE_OLD;
                t.snap_mode |= SEQ_SNAP_TO_FRAME_RANGE;
            }
        });
    }
    if !main.version_file_atleast(501, 23) {
        each_brush(main, brush_flags_to_stroke_method);
    }
    if !main.version_file_atleast(501, 24) {
        // The "Viewer Region" option left the interface.
        for (_, tree) in node_trees(main) {
            main.modify::<dna::bNodeTree>(tree, 0, |t| {
                if t.r#type == NTREE_COMPOSIT {
                    t.flag &= !NTREE_VIEWER_BORDER;
                }
            });
        }
    }
    if !main.version_file_atleast(501, 25) {
        each_scene(main, |s| {
            s.eevee.direct_light_intensity = 1.0;
            s.eevee.indirect_light_intensity = 1.0;
        });
    }
    if !main.version_file_atleast(501, 27) {
        // Vertex | edge | face | edge midpoint | edge perpendicular, as the old default.
        const SNAP_GEOM_OLD: i16 = 63;
        each_tool_settings(main, |ts| {
            if ts.snap_mode_tools == SNAP_GEOM_OLD {
                ts.snap_mode_tools = SCE_SNAP_TO_GEOM;
            }
        });
    }
}

/// `blo_do_versions_502`.
fn do_versions_502(main: &mut Main<'_>) {
    if !main.version_file_atleast(502, 1) {
        each_scene(main, |s| s.r.mode |= R_SAVE_OUTPUT);
    }
    if !main.version_file_atleast(502, 4) {
        for br in brushes_with_gpencil_settings(main) {
            main.modify::<dna::Brush>(br, 0, |b| b.blend = 0);
        }
    }
    if !main.version_file_atleast(502, 5) {
        each_node(main, None, |main, owner, node| {
            let Some(n) = main.get::<dna::bNode>(node, 0) else { return };
            if n.type_legacy != FN_NODE_INPUT_VECTOR {
                return;
            }
            if let Some(storage) = main.resolve(owner, n.storage) {
                main.modify::<dna::NodeInputVector>(storage, 0, |d| {
                    d.vector[3] = 0.0;
                    d.dimensions = 3;
                });
            }
        });
    }
    if !main.version_file_atleast(502, 6) {
        each_sequencer_tool_settings(main, |t| t.snap_flag |= SEQ_SNAP_TO_ALL_CHANNEL_STRIPS);
    }
    if !main.version_file_atleast(502, 7) {
        each_scene(main, |s| s.r.anisotropic_filter = 2);
    }
    if !main.version_file_atleast(502, 10) {
        each_scene(main, |s| {
            if s.r.ffcodecdata.codec == 28 {
                s.r.ffcodecdata.codec = 27;
            }
        });
    }
    if !main.version_file_atleast(502, 11) {
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts) = main.resolve(sc, scene.toolsettings).and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            else {
                continue;
            };
            if let Some(gp) = main.resolve(sc, ts.gp_paint) {
                main.modify::<dna::GpPaint>(gp, 0, |g| {
                    g.paint.unified_paint_settings.flag &= !UNIFIED_PAINT_DEPRECATED
                });
            }
        }
    }
    if !main.version_file_atleast(502, 12) {
        each_space::<dna::SpaceNode>(main, |s| {
            s.overlay.flag |= SN_OVERLAY_SHOW_RENDER_REGION;
            s.overlay.passepartout_alpha = 0.5;
        });
    }
    if !main.version_file_atleast(502, 15) {
        each_scene(main, |s| s.r.scemode |= R_USE_TEXTURE_CACHE);
    }
    if !main.version_file_atleast(502, 16) {
        for br in brushes_with_gpencil_settings(main) {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if let Some(gs) = main.resolve(br, brush.gpencil_settings) {
                main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                    g.curve_type = CURVE_TYPE_POLY;
                    g.conversion_threshold = 0.001;
                });
            }
        }
    }
    if !main.version_file_atleast(502, 17) {
        each_gp_style(main, |g| {
            g.placement_mode = GP_MATERIAL_PLACEMENT_COUNT;
            g.placement_count = 1;
            g.placement_density = 10.0;
            g.placement_radius_spacing = 100.0;
        });
    }
    if !main.version_file_atleast(502, 18) {
        // The sculpt mode's automasking settings move into their own struct on its paint
        // settings, the cavity curves copied (`BKE_curvemapping_copy`).
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts) = main.resolve(sc, scene.toolsettings).and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            else {
                continue;
            };
            let Some(sculpt_block) = main.resolve(sc, ts.sculpt) else { continue };
            let Some(sculpt) = main.get::<dna::Sculpt>(sculpt_block, 0) else { continue };
            let mut settings: dna::MeshAutomaskingSettings = bytemuck::Zeroable::zeroed();
            settings.flags = sculpt.automasking_flags;
            settings.boundary_edges_propagation_steps = sculpt.automasking_boundary_edges_propagation_steps;
            settings.cavity_blur_steps = sculpt.automasking_cavity_blur_steps;
            settings.cavity_factor = sculpt.automasking_cavity_factor;
            settings.start_normal_limit = sculpt.automasking_start_normal_limit;
            settings.start_normal_falloff = sculpt.automasking_start_normal_falloff;
            settings.view_normal_limit = sculpt.automasking_view_normal_limit;
            settings.view_normal_falloff = sculpt.automasking_view_normal_falloff;
            settings.cavity_curve = copy_curve_mapping(main, sc, sculpt.automasking_cavity_curve);
            settings.cavity_curve_op = copy_curve_mapping(main, sc, sculpt.automasking_cavity_curve_op);
            let ptr = main.add_data(sc, &[settings]);
            main.modify::<dna::Sculpt>(sculpt_block, 0, |sd| sd.paint.mesh_automasking_settings = ptr);
        }
    }
    if !main.version_file_atleast(502, 20) {
        // The same for sculpt brushes, without the second cavity curve.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if brush.ob_mode != OB_MODE_SCULPT {
                continue;
            }
            let mut settings: dna::MeshAutomaskingSettings = bytemuck::Zeroable::zeroed();
            settings.flags = brush.automasking_flags;
            settings.boundary_edges_propagation_steps = brush.automasking_boundary_edges_propagation_steps;
            settings.cavity_blur_steps = brush.automasking_cavity_blur_steps;
            settings.cavity_factor = brush.automasking_cavity_factor;
            settings.start_normal_falloff = brush.automasking_start_normal_falloff;
            settings.start_normal_limit = brush.automasking_start_normal_limit;
            settings.view_normal_falloff = brush.automasking_view_normal_falloff;
            settings.view_normal_limit = brush.automasking_view_normal_limit;
            settings.cavity_curve = copy_curve_mapping(main, br, brush.automasking_cavity_curve);
            settings.cavity_curve_op = Ptr::NULL;
            let ptr = main.add_data(br, &[settings]);
            main.modify::<dna::Brush>(br, 0, |b| b.mesh_automasking_settings = ptr);
        }
    }
    if !main.version_file_atleast(502, 21) {
        each_gp_style(main, |g| {
            g.random_size_factor = 0.0;
            g.random_strength_factor = 0.0;
            g.random_rotation_factor = 0.0;
            g.random_hue_factor = 0.0;
            g.random_saturation_factor = 0.0;
            g.random_value_factor = 0.0;
            g.random_noise_scale = 1.0;
        });
    }
    if !main.version_file_atleast(502, 23) {
        // The Viewer node's ID is no longer set to the Viewer image.
        each_node(main, Some(NTREE_COMPOSIT), |main, _, node| {
            main.modify::<dna::bNode>(node, 0, |n| {
                if n.type_legacy == CMP_NODE_VIEWER {
                    n.id = Ptr::NULL;
                }
            });
        });
    }
    if !main.version_file_atleast(502, 24) {
        each_node(main, Some(NTREE_SHADER), |main, owner, node| {
            let Some(n) = main.get::<dna::bNode>(node, 0) else { return };
            if n.type_legacy == SH_NODE_RAYCAST && main.resolve(owner, n.storage).is_none() {
                let ptr = main.add_data(owner, &[<dna::NodeShaderRaycast as bytemuck::Zeroable>::zeroed()]);
                main.modify::<dna::bNode>(node, 0, |n| n.storage = ptr);
            }
        });
    }
    if !main.version_file_atleast(502, 25) {
        each_space::<dna::SpaceOutliner>(main, |s| s.flag |= SO_SCROLL_TO_ACTIVE);
    }
    if !main.version_file_atleast(502, 29) {
        // Sequencers get a scrubbing region under their footer.
        each_space_regions::<dna::SpaceSeq>(main, |main, sr, holder| {
            if let Some(r) = add_region_if_not_found(main, sr, holder, RGN_TYPE_SCRUBBING, RGN_TYPE_FOOTER) {
                main.modify::<dna::ARegion>(r, 0, |r| {
                    r.alignment = RGN_ALIGN_BOTTOM | RGN_STACK_ON_PREV | RGN_ALIGN_HIDE_WITH_PREV;
                });
            }
        });
    }
    if !main.version_file_atleast(502, 31) {
        // The UV seam attribute is no longer hidden.
        for me in main.ids(*b"ME") {
            let Some(mesh) = main.get::<dna::Mesh>(me, 0) else { continue };
            rename_attribute(main, me, &mesh.attribute_storage, ".uv_seam", "uv_seam");
        }
    }
    if !main.version_file_atleast(502, 35) {
        for ob in main.ids(*b"OB") {
            main.modify::<dna::Object>(ob, 0, |o| o.parent_bone_head_tail_factor = 1.0);
        }
    }
    if !main.version_file_atleast(502, 38) {
        for br in brushes_with_gpencil_settings(main) {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if let Some(gs) = main.resolve(br, brush.gpencil_settings) {
                main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                    g.fill_gap_factor = 0.4;
                    g.flag |= GP_BRUSH_FILL_INTERNAL_GAPS;
                });
            }
        }
    }
    if !main.version_file_atleast(502, 39) {
        each_space::<dna::SpaceSeq>(main, |s| {
            s.preview_overlay.flag |= SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES;
            s.preview_overlay.composition_guide_color = [0.5, 0.5, 0.5, 1.0];
        });
    }
    if !main.version_file_atleast(502, 40) {
        for wm in main.ids(*b"WM") {
            main.modify::<dna::wmWindowManager>(wm, 0, |w| {
                let x = &mut w.xr.session_settings;
                x.viewfinder_enabled = 0;
                x.viewfinder_crosshair_enabled = 1;
                x.viewfinder_hand = XR_VIEWFINDER_HAND_RIGHT;
                x.viewfinder_scale = 1.0;
                x.viewfinder_passepartout_overscan = 0.5;
                x.viewfinder_passepartout_opacity = 0.5;
            });
        }
    }
}

/// `blo_do_versions_503`.
fn do_versions_503(main: &mut Main<'_>) {
    if !main.version_file_atleast(503, 4) {
        each_space::<dna::SpaceAction>(main, |s| s.cache_display |= TIME_CACHE_COMPOSITOR);
    }
    if !main.version_file_atleast(503, 6) {
        // Weight and vertex paint brushes and modes get automasking settings.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if brush.ob_mode & (OB_MODE_WEIGHT_PAINT | OB_MODE_VERTEX_PAINT) == 0
                || main.resolve(br, brush.mesh_automasking_settings).is_some()
            {
                continue;
            }
            let mut settings = mesh_automasking_defaults();
            settings.cavity_curve = sculpt_default_cavity_curve(main, br);
            let ptr = main.add_data(br, &[settings]);
            main.modify::<dna::Brush>(br, 0, |b| b.mesh_automasking_settings = ptr);
        }
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts) = main.resolve(sc, scene.toolsettings).and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            else {
                continue;
            };
            for paint in [ts.vpaint, ts.wpaint] {
                let Some(vp) = main.resolve(sc, paint) else { continue };
                let Some(v) = main.get::<dna::VPaint>(vp, 0) else { continue };
                if main.resolve(sc, v.paint.mesh_automasking_settings).is_some() {
                    continue;
                }
                let mut settings = mesh_automasking_defaults();
                settings.cavity_curve = sculpt_default_cavity_curve(main, sc);
                settings.cavity_curve_op = sculpt_default_cavity_curve(main, sc);
                let ptr = main.add_data(sc, &[settings]);
                main.modify::<dna::VPaint>(vp, 0, |v| v.paint.mesh_automasking_settings = ptr);
            }
        }
    }
    if !main.version_file_atleast(503, 7) {
        view_layers_denoising(main);
    }
    if !main.version_file_atleast(503, 9) {
        // Brushes get their hardness, auto-smooth and spacing curves.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            let hardness = match main.resolve(br, brush.curve_hardness) {
                Some(_) => brush.curve_hardness,
                None => line_curve(main, br, brush.paint_flags & BRUSH_PAINT_UNUSED_2 == 0, |_| {}),
            };
            let auto_smooth = match main.resolve(br, brush.curve_auto_smooth) {
                Some(_) => brush.curve_auto_smooth,
                None => line_curve(main, br, false, |_| {}),
            };
            let spacing = match main.resolve(br, brush.curve_spacing) {
                Some(_) => brush.curve_spacing,
                None => line_curve(main, br, true, |_| {}),
            };
            main.modify::<dna::Brush>(br, 0, |b| {
                b.curve_hardness = hardness;
                b.curve_auto_smooth = auto_smooth;
                b.curve_spacing = spacing;
            });
        }
    }
    if !main.version_file_atleast(503, 11) {
        // Zeroed sculpt settings take the struct's defaults (`const Sculpt defaults = {}`).
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts) = main.resolve(sc, scene.toolsettings).and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            else {
                continue;
            };
            let Some(sculpt) = main.resolve(sc, ts.sculpt) else { continue };
            main.modify::<dna::Sculpt>(sculpt, 0, |sd| {
                if sd.detail_percent == 0.0 {
                    sd.detail_percent = 25.0;
                }
                if sd.constant_detail == 0.0 {
                    sd.constant_detail = 3.0;
                }
                if sd.detail_size == 0.0 {
                    sd.detail_size = 12.0;
                }
                for t in &mut sd.paint.tile_offset {
                    if *t == 0.0 {
                        *t = 1.0;
                    }
                }
            });
        }
    }
    if !main.version_file_atleast(503, 12) {
        // The weight and vertex paint front-face falloff becomes normal automasking.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if brush.ob_mode & (OB_MODE_WEIGHT_PAINT | OB_MODE_VERTEX_PAINT) == 0
                || brush.flag & BRUSH_UNUSED_7 == 0
                || brush.falloff_angle_legacy == 0.0
            {
                continue;
            }
            let Some(settings) = main.resolve(br, brush.mesh_automasking_settings) else { continue };
            main.modify::<dna::MeshAutomaskingSettings>(settings, 0, |m| match brush.falloff_shape {
                PAINT_FALLOFF_SHAPE_SPHERE => {
                    m.flags |= BRUSH_AUTOMASKING_BRUSH_NORMAL;
                    m.start_normal_falloff = 0.5;
                    m.start_normal_limit = brush.falloff_angle_legacy;
                }
                PAINT_FALLOFF_SHAPE_TUBE => {
                    m.flags |= BRUSH_AUTOMASKING_VIEW_NORMAL;
                    m.view_normal_falloff = 0.5;
                    m.view_normal_limit = brush.falloff_angle_legacy;
                }
                _ => {}
            });
        }
    }
    if !main.version_file_atleast(503, 13) {
        // An active attribute index must name an attribute that procedures may use.
        for me in main.ids(*b"ME") {
            let Some(m) = main.get::<dna::Mesh>(me, 0) else { continue };
            let index = valid_active_index(main, me, &m.attribute_storage, m.attributes_active_index);
            main.modify::<dna::Mesh>(me, 0, |m| m.attributes_active_index = index);
        }
        for cv in main.ids(*b"CV") {
            let Some(c) = main.get::<dna::Curves>(cv, 0) else { continue };
            let g = c.geometry;
            let index = valid_active_index(main, cv, &g.attribute_storage, g.attributes_active_index);
            main.modify::<dna::Curves>(cv, 0, |c| c.geometry.attributes_active_index = index);
        }
        for gp in main.ids(*b"GP") {
            let Some(g) = main.get::<dna::GreasePencil>(gp, 0) else { continue };
            let index = valid_active_index(main, gp, &g.attribute_storage, g.attributes_active_index);
            main.modify::<dna::GreasePencil>(gp, 0, |g| g.attributes_active_index = index);
            for drawing in pointer_array(main, gp, g.drawing_array, g.drawing_array_num) {
                let Some(d) = main.get::<dna::GreasePencilDrawing>(drawing, 0) else { continue };
                if d.base.r#type != GP_DRAWING {
                    continue;
                }
                let geo = d.geometry;
                let index = valid_active_index(main, gp, &geo.attribute_storage, geo.attributes_active_index);
                main.modify::<dna::GreasePencilDrawing>(drawing, 0, |d| d.geometry.attributes_active_index = index);
            }
        }
        for pt in main.ids(*b"PT") {
            let Some(p) = main.get::<dna::PointCloud>(pt, 0) else { continue };
            let index = valid_active_index(main, pt, &p.attribute_storage, p.attributes_active_index);
            main.modify::<dna::PointCloud>(pt, 0, |p| p.attributes_active_index = index);
        }
    }
    if !main.version_file_atleast(503, 14) {
        each_space::<dna::SpaceOutliner>(main, |s| s.flag |= SO_EXPAND_ON_FOCUS);
    }
    if !main.version_file_atleast(503, 16) {
        each_brush(main, |b| {
            if matches!(
                b.ob_mode,
                OB_MODE_SCULPT
                    | OB_MODE_VERTEX_PAINT
                    | OB_MODE_TEXTURE_PAINT
                    | OB_MODE_SCULPT_GREASE_PENCIL
                    | OB_MODE_VERTEX_GREASE_PENCIL
            ) {
                b.unified_paint_flags |= BRUSH_USE_UNIFIED_PAINT_SIZE | BRUSH_USE_UNIFIED_PAINT_COLOR;
            }
            if matches!(b.ob_mode, OB_MODE_SCULPT_CURVES | OB_MODE_WEIGHT_PAINT | OB_MODE_WEIGHT_GREASE_PENCIL) {
                b.unified_paint_flags |= BRUSH_USE_UNIFIED_PAINT_SIZE;
            }
        });
    }
    if !main.version_file_atleast(503, 19) {
        each_space::<dna::SpaceSeq>(main, |s| {
            let f = &mut s.timeline_overlay.flag;
            let show = *f
                & (SEQ_TIMELINE_MIDDLE_THUMBNAILS
                    | SEQ_TIMELINE_STRIP_END_THUMBNAILS
                    | SEQ_TIMELINE_CONTINUOUS_THUMBNAILS)
                != 0;
            // `SET_FLAG_FROM_TEST`.
            if show {
                *f |= SEQ_TIMELINE_SHOW_THUMBNAILS;
            } else {
                *f &= !SEQ_TIMELINE_SHOW_THUMBNAILS;
            }
        });
    }
    if !main.version_file_atleast(503, 22) {
        each_brush(main, |b| {
            if b.paint_flags & BRUSH_PAINT_UNUSED_1 != 0 {
                b.paint_flags &= !BRUSH_PAINT_UNUSED_1;
                b.flag |= BRUSH_HARDNESS_PRESSURE;
            }
        });
    }
    if !main.version_file_atleast(503, 23) {
        // `clear_deprecated_brush_flags`.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if let Some(gs) = main.resolve(br, brush.gpencil_settings) {
                main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                    g.flag &= !GP_BRUSH_UNUSED_1;
                    g.flag2 &= !GP_BRUSH_UNUSED_2_TO_7;
                });
            }
            main.modify::<dna::Brush>(br, 0, |b| {
                b.paint_flags &= !BRUSH_PAINT_UNUSED_2;
                b.flag &= !(BRUSH_UNUSED_7 | BRUSH_UNUSED_8);
            });
        }
    }
    if !main.version_file_atleast(503, 24) {
        each_space::<dna::SpaceOutliner>(main, |s| s.flag &= !SO_EXPAND_ON_FOCUS);
    }
    if !main.version_file_atleast(503, 25) {
        // Gradient fills get a colour band from the fill and mix colours.
        for ma in main.ids(*b"MA") {
            let Some(material) = main.get::<dna::Material>(ma, 0) else { continue };
            let Some(gs) = main.resolve(ma, material.gp_style) else { continue };
            let Some(style) = main.get::<dna::MaterialGPencilStyle>(gs, 0) else { continue };
            if style.fill_style != GP_MATERIAL_FILL_STYLE_GRADIENT {
                continue;
            }
            let mut band = colorband_init(true);
            let (first, second) = if style.flag & GP_MATERIAL_FLIP_FILL != 0 {
                (style.mix_rgba, style.fill_rgba)
            } else {
                (style.fill_rgba, style.mix_rgba)
            };
            for (d, c) in band.data.iter_mut().zip([first, second]) {
                [d.r, d.g, d.b, d.a] = c;
            }
            let ptr = main.add_data(ma, &[band]);
            main.modify::<dna::MaterialGPencilStyle>(gs, 0, |g| {
                g.gradient = ptr;
                g.flag &= !GP_MATERIAL_FLIP_FILL;
            });
        }
    }
    if !main.version_file_atleast(503, 26) {
        each_sequencer_tool_settings(main, |t| {
            t.ripple_flag = SEQ_RIPPLE_ALL_CHANNELS | SEQ_RIPPLE_MARKERS | SEQ_RIPPLE_CLEAR_RANGES;
        });
    }
    if !main.version_file_atleast(503, 28) {
        // Some old files have node editors without a sidebar.
        each_space_regions::<dna::SpaceNode>(main, |main, sr, holder| {
            if let Some(r) = add_region_if_not_found(main, sr, holder, RGN_TYPE_UI, RGN_TYPE_HEADER) {
                main.modify::<dna::ARegion>(r, 0, |r| {
                    r.alignment = RGN_ALIGN_RIGHT;
                    r.flag |= RGN_FLAG_HIDDEN;
                });
            }
        });
    }
}

/// `do_versions_after_linking_503`.
fn do_versions_after_linking_503(main: &mut Main<'_>) {
    if !main.version_file_atleast(503, 19) {
        camera_view_zoom(main);
    }
    if !main.version_file_atleast(503, 23) {
        // Collections keep their children's and objects' order in sort indices; objects only
        // when an outliner skipped alphabetical sorting (the flag that sort methods replace).
        let mut outliners = Vec::new();
        for sr in main.ids(*b"SN") {
            let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
            for area in main.list(sr, screen.areabase.first_) {
                let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
                for space in main.list(sr, a.spacedata.first_) {
                    if let Some(so) = main.get::<dna::SpaceOutliner>(space, 0) {
                        outliners.push((space, so.flag));
                    }
                }
            }
        }
        let skip_alpha = outliners.iter().any(|&(_, flag)| flag & SO_FLAG_UNUSED_4 != 0);
        for gr in main.ids(*b"GR") {
            version_collection_sort_index(main, gr, gr, skip_alpha);
        }
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            if let Some(master) = main.resolve(sc, scene.master_collection) {
                version_collection_sort_index(main, sc, master, skip_alpha);
            }
        }
        for (space, _) in outliners {
            main.modify::<dna::SpaceOutliner>(space, 0, |so| {
                so.sort_method =
                    if skip_alpha && so.flag & SO_FLAG_UNUSED_4 == 0 { SO_SORT_ALPHA } else { SO_SORT_CUSTOM };
                so.flag &= !SO_FLAG_UNUSED_4;
            });
        }
    }
}

/// `BKE_camera_sensor_fit`.
fn camera_sensor_fit(sensor_fit: i32, sizex: f32, sizey: f32) -> i32 {
    if sensor_fit == CAMERA_SENSOR_FIT_AUTO {
        if sizex >= sizey { CAMERA_SENSOR_FIT_HOR } else { CAMERA_SENSOR_FIT_VERT }
    } else {
        sensor_fit
    }
}

/// `version_503_camera_view_viewfac` with `BKE_camera_frame_size`.
fn camera_view_viewfac(sensor_fit: i32, winx: f32, winy: f32, frame_aspect: f32) -> f32 {
    let frame_x = winx.min(winy / frame_aspect);
    if camera_sensor_fit(sensor_fit, 1.0, frame_aspect) == CAMERA_SENSOR_FIT_HOR {
        frame_x
    } else {
        frame_x * frame_aspect
    }
}

/// `BKE_screen_view3d_zoom_to_fac`.
fn view3d_zoom_to_fac(camzoom: f32) -> f32 {
    (std::f32::consts::SQRT_2 + camzoom / 50.0).powf(2.0) / 4.0
}

/// `BKE_screen_view3d_zoom_from_fac`.
fn view3d_zoom_from_fac(zoomfac: f32) -> f32 {
    ((4.0 * zoomfac).sqrt() - std::f32::consts::SQRT_2) * 50.0
}

/// `version_503_camera_view_fit`: the camera frame now fits the viewport by the render's aspect
/// ratio, so camera views keep their framing.
fn camera_view_fit(rv3d: &mut dna::RegionView3D, sensor_fit: i32, winx: i16, winy: i16, render_aspect: f32) {
    if rv3d.persp != RV3D_CAMOB && rv3d.camzoom == 0.0 && rv3d.camdx == 0.0 && rv3d.camdy == 0.0 {
        return;
    }
    let (wx, wy) = (f32::from(winx), f32::from(winy));
    let viewfac_old = camera_view_viewfac(sensor_fit, wx, wy, wy / wx);
    let viewfac_new = camera_view_viewfac(sensor_fit, wx, wy, render_aspect);
    let zoomfac_old = view3d_zoom_to_fac(rv3d.camzoom);
    rv3d.camzoom =
        view3d_zoom_from_fac(zoomfac_old * viewfac_old / viewfac_new).clamp(RV3D_CAMZOOM_MIN, RV3D_CAMZOOM_MAX);
    let zoomfac_new = view3d_zoom_to_fac(rv3d.camzoom);
    rv3d.camdx = (rv3d.camdx * zoomfac_old / zoomfac_new).clamp(-1.0, 1.0);
    rv3d.camdy = (rv3d.camdy * zoomfac_old / zoomfac_new).clamp(-1.0, 1.0);
}

/// `do_versioning_camera_view_zoom` (5.3.19): every 3D view's camera framing, by the scene of
/// the window showing the screen (else the first scene) and the camera's sensor fit.
fn camera_view_zoom(main: &mut Main<'_>) {
    let scenes = main.ids(*b"SC");
    let mut windows = Vec::new();
    for wm in main.ids(*b"WM") {
        let Some(w) = main.get::<dna::wmWindowManager>(wm, 0) else { continue };
        for win in main.list(wm, w.windows.first_) {
            if let Some(win) = main.get::<dna::wmWindow>(win, 0) {
                windows.push((win.winid, main.resolve(wm, win.scene)));
            }
        }
    }
    for sr in main.ids(*b"SN") {
        let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
        let mut scene_block = scenes.first().copied();
        for &(winid, scene) in &windows {
            if winid == i32::from(screen.winid) {
                scene_block = scene;
            }
        }
        let Some(sc) = scene_block else { continue };
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        let render_aspect = (scene.r.ysch as f32 * scene.r.yasp) / (scene.r.xsch as f32 * scene.r.xasp);
        for area in main.list(sr, screen.areabase.first_) {
            let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
            for (n, space) in main.list(sr, a.spacedata.first_).into_iter().enumerate() {
                let Some(v3d) = main.get::<dna::View3D>(space, 0) else { continue };
                let camera =
                    if v3d.camera.is_null() { main.resolve(sc, scene.camera) } else { main.resolve(sr, v3d.camera) };
                let sensor_fit = camera
                    .and_then(|ob| main.get::<dna::Object>(ob, 0).map(|o| (ob, o)))
                    .filter(|(_, o)| o.r#type == OB_CAMERA)
                    .and_then(|(ob, o)| main.resolve(ob, o.data))
                    .and_then(|ca| main.get::<dna::Camera>(ca, 0))
                    .map_or(CAMERA_SENSOR_FIT_AUTO, |c| i32::from(c.sensor_fit));
                let regions = if n == 0 { a.regionbase.first_ } else { v3d.regionbase.first_ };
                for region in main.list(sr, regions) {
                    let Some(r) = main.get::<dna::ARegion>(region, 0) else { continue };
                    if r.regiontype != RGN_TYPE_WINDOW || r.winx <= 1 || r.winy <= 1 {
                        continue;
                    }
                    let Some(rv3d_block) = main.resolve(sr, r.regiondata) else { continue };
                    let mut localvd = Ptr::NULL;
                    main.modify::<dna::RegionView3D>(rv3d_block, 0, |rv3d| {
                        camera_view_fit(rv3d, sensor_fit, r.winx, r.winy, render_aspect);
                        localvd = rv3d.localvd;
                    });
                    if let Some(local) = main.resolve(sr, localvd) {
                        main.modify::<dna::RegionView3D>(local, 0, |rv3d| {
                            camera_view_fit(rv3d, sensor_fit, r.winx, r.winy, render_aspect);
                        });
                    }
                }
            }
        }
    }
}

/// 5.3.23 for one collection (at block `collection`, in `owner`'s scope): children numbered in
/// order; objects numbered after them and, per parent, among their siblings when `skip_alpha`,
/// else -1.
fn version_collection_sort_index(main: &mut Main<'_>, owner: usize, collection: usize, skip_alpha: bool) {
    let Some(c) = main.get::<dna::Collection>(collection, 0) else { return };
    let mut index = 0;
    for child in main.list(owner, c.children.first_) {
        main.modify::<dna::CollectionChild>(child, 0, |ch| ch.sort_index = index);
        index += 1;
    }
    let mut per_parent: Vec<(usize, i32)> = Vec::new();
    for cob_block in main.list(owner, c.gobject.first_) {
        let Some(cob) = main.get::<dna::CollectionObject>(cob_block, 0) else { continue };
        let sort_index = if skip_alpha {
            index += 1;
            index - 1
        } else {
            -1
        };
        // The object's parent, when both are there (after linking, a missing one is null).
        let parent = main
            .resolve(owner, cob.ob)
            .and_then(|ob| main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.parent)));
        let parented_sort_index = match parent {
            Some(p) if skip_alpha => match per_parent.iter_mut().find(|(k, _)| *k == p) {
                Some((_, n)) => {
                    *n += 1;
                    *n - 1
                }
                None => {
                    per_parent.push((p, 1));
                    0
                }
            },
            _ => -1,
        };
        main.modify::<dna::CollectionObject>(cob_block, 0, |o| {
            o.sort_index = sort_index;
            o.parented_sort_index = parented_sort_index;
        });
    }
}

/// The brushes whose grease pencil settings are read (`brush.gpencil_settings != nullptr`).
fn brushes_with_gpencil_settings(main: &Main<'_>) -> Vec<usize> {
    main.ids(*b"BR")
        .into_iter()
        .filter(|&br| main.get::<dna::Brush>(br, 0).is_some_and(|b| main.resolve(br, b.gpencil_settings).is_some()))
        .collect()
}

/// Runs `f` on the grease pencil style of every material that has one.
fn each_gp_style(main: &mut Main<'_>, f: impl Fn(&mut dna::MaterialGPencilStyle)) {
    for ma in main.ids(*b"MA") {
        let Some(material) = main.get::<dna::Material>(ma, 0) else { continue };
        if let Some(gs) = main.resolve(ma, material.gp_style) {
            main.modify::<dna::MaterialGPencilStyle>(gs, 0, &f);
        }
    }
}

/// `BKE_curvemapping_copy`: a copy of the curve mapping at `ptr` (in `owner`'s scope) with
/// copies of its curves, added to the same scope; null for null. The lookup tables are made at
/// run time and never written, so they stay null.
fn copy_curve_mapping(main: &mut Main<'_>, owner: usize, ptr: Ptr) -> Ptr {
    let Some(block) = main.resolve(owner, ptr) else { return Ptr::NULL };
    let Some(mut mapping) = main.get::<dna::CurveMapping>(block, 0) else { return Ptr::NULL };
    for map in &mut mapping.cm {
        map.table = Ptr::NULL;
        map.premultable = Ptr::NULL;
        map.curve = match main.resolve(owner, map.curve) {
            Some(points) => {
                let copy = main.get_all::<dna::CurveMapPoint>(points);
                main.add_data(owner, &copy)
            }
            None => Ptr::NULL,
        };
    }
    main.add_data(owner, &[mapping])
}

/// The names of the attributes in an `AttributeStorage` (in `owner`'s scope), in order, with
/// the block of the attribute array.
fn attribute_names(main: &Main<'_>, owner: usize, storage: &dna::AttributeStorage) -> (Option<usize>, Vec<String>) {
    let Some(block) = main.resolve(owner, storage.dna_attributes) else { return (None, Vec::new()) };
    let attrs = main.get_all::<dna::Attribute>(block);
    let n = usize::try_from(storage.dna_attributes_num).unwrap_or(0).min(attrs.len());
    let names = attrs
        .iter()
        .take(n)
        .map(|a| main.resolve(owner, a.name).map(|b| dna::str_of(main.data(b)).into_owned()).unwrap_or_default())
        .collect();
    (Some(block), names)
}

/// `MutableAttributeAccessor::rename` without overwriting: `from` becomes `to` unless `to` is
/// taken.
fn rename_attribute(main: &mut Main<'_>, owner: usize, storage: &dna::AttributeStorage, from: &str, to: &str) {
    let (Some(block), names) = attribute_names(main, owner, storage) else { return };
    if names.iter().any(|n| n == to) {
        return;
    }
    let Some(k) = names.iter().position(|n| n == from) else { return };
    let mut bytes = to.as_bytes().to_vec();
    bytes.push(0);
    let name = main.add_raw(owner, bytes);
    let mut attrs = main.get_all::<dna::Attribute>(block);
    if let Some(a) = attrs.get_mut(k) {
        a.name = name;
    }
    main.set_array(block, &attrs);
}

/// `bke::allow_procedural_attribute_access`.
fn allow_procedural_attribute_access(name: &str) -> bool {
    const HIDDEN: [&str; 6] = [".corner", ".edge", ".select", ".sculpt", ".hide", ".uv"];
    !HIDDEN.iter().any(|p| name.starts_with(p)) && name != ".reference_index" && !name.starts_with(".pn.")
}

/// 5.3.13's `validate_active_index_fn`: `index` when it names an attribute procedures may use,
/// else -1.
fn valid_active_index(main: &Main<'_>, owner: usize, storage: &dna::AttributeStorage, index: i32) -> i32 {
    let (_, names) = attribute_names(main, owner, storage);
    let ok =
        usize::try_from(index).ok().and_then(|i| names.get(i)).is_some_and(|n| allow_procedural_attribute_access(n));
    if ok { index } else { -1 }
}

/// The blocks a pointer array (`BLO_write_pointer_array`) at `ptr` in `owner`'s scope points at.
fn pointer_array(main: &Main<'_>, owner: usize, ptr: Ptr, num: i32) -> Vec<usize> {
    let Some(block) = main.resolve(owner, ptr) else { return Vec::new() };
    main.data(block)
        .as_chunks::<8>()
        .0
        .iter()
        .take(usize::try_from(num).unwrap_or(0))
        .filter_map(|&p| main.resolve(owner, Ptr(u64::from_le_bytes(p))))
        .collect()
}

/// `BKE_colorband_add`/`BKE_colorband_init`: black to white (transparent black first unless
/// `rangetype`), the unused stops grey at the middle.
fn colorband_init(rangetype: bool) -> dna::ColorBand {
    let mut band: dna::ColorBand = bytemuck::Zeroable::zeroed();
    for (i, d) in band.data.iter_mut().enumerate() {
        (d.r, d.g, d.b, d.a, d.pos) = match i {
            0 => (0.0, 0.0, 0.0, if rangetype { 1.0 } else { 0.0 }, 0.0),
            1 => (1.0, 1.0, 1.0, 1.0, 1.0),
            _ => (0.5, 0.5, 0.5, 1.0, 0.5),
        };
    }
    band.tot = 2;
    band
}

/// A new `MeshAutomaskingSettings` (`MEM_new`: the struct's defaults).
fn mesh_automasking_defaults() -> dna::MeshAutomaskingSettings {
    let mut s: dna::MeshAutomaskingSettings = bytemuck::Zeroable::zeroed();
    s.boundary_edges_propagation_steps = 1;
    s.cavity_blur_steps = 2;
    s.cavity_factor = 0.5;
    // The header's `0.34906585f` (20 degrees) and `1.570796` (90 degrees), bit for bit.
    s.start_normal_limit = f32::from_bits(0x3EB2_B8C2);
    s.start_normal_falloff = 0.25;
    s.view_normal_limit = f32::from_bits(0x3FC9_0FD8);
    s.view_normal_falloff = 0.25;
    s
}

/// `BKE_curvemapping_add(1, 0, 0, 1, 1)` with `BKE_curvemap_reset(.., CURVE_PRESET_LINE, ..)`
/// (`BKE_paint_default_curve` rising, `BKE_paint_default_curve_inverted` falling): one straight
/// curve over the unit square, `edit` applied, added to `owner`'s scope. The lookup table and
/// the ranges it sets are made when the curve is first used (the table is never written).
fn line_curve(main: &mut Main<'_>, owner: usize, rising: bool, edit: impl FnOnce(&mut dna::CurveMapping)) -> Ptr {
    let mut m: dna::CurveMapping = bytemuck::Zeroable::zeroed();
    m.flag = CUMA_DO_CLIP | CUMA_EXTEND_EXTRAPOLATE;
    m.curr = dna::rctf { xmin: 0.0, xmax: 1.0, ymin: 0.0, ymax: 1.0 };
    m.clipr = m.curr;
    m.white = [1.0; 3];
    m.bwmul = [1.0; 3];
    m.cm[0].totpoint = 2;
    edit(&mut m);
    let (y0, y1) = if rising { (0.0, 1.0) } else { (1.0, 0.0) };
    let point = |x: f32, y: f32| dna::CurveMapPoint { x, y, flag: 0, shorty: 0 };
    // The mapping is written before its points, as `BKE_curvemapping_blend_write` does.
    let mapping = main.add_data(owner, &[m]);
    let points = main.add_data(owner, &[point(0.0, y0), point(1.0, y1)]);
    if let Some(b) = main.resolve(owner, mapping) {
        main.modify::<dna::CurveMapping>(b, 0, |m| m.cm[0].curve = points);
    }
    mapping
}

/// `BKE_sculpt_default_cavity_curve`: a rising line that does not extrapolate, changed once
/// (`BKE_curvemapping_changed`).
fn sculpt_default_cavity_curve(main: &mut Main<'_>, owner: usize) -> Ptr {
    line_curve(main, owner, true, |m| {
        m.flag &= !CUMA_EXTEND_EXTRAPOLATE;
        m.changed_timestamp += 1;
    })
}

/// `seq::tool_settings_init`.
fn sequencer_tool_settings_init() -> dna::SequencerToolSettings {
    let mut t: dna::SequencerToolSettings = bytemuck::Zeroable::zeroed();
    t.fit_method = SEQ_SCALE_TO_FIT;
    t.snap_mode = SEQ_SNAP_TO_STRIPS
        | SEQ_SNAP_TO_CURRENT_FRAME
        | SEQ_SNAP_TO_STRIP_HOLD
        | SEQ_SNAP_TO_MARKERS
        | SEQ_SNAP_TO_RETIMING
        | SEQ_SNAP_TO_PREVIEW_BORDERS
        | SEQ_SNAP_TO_PREVIEW_CENTER
        | SEQ_SNAP_TO_STRIPS_PREVIEW
        | SEQ_SNAP_TO_FRAME_RANGE;
    t.snap_flag = SEQ_SNAP_TO_ALL_CHANNEL_STRIPS;
    t.snap_distance = 15;
    t.overlap_mode = SEQ_OVERLAP_SHUFFLE;
    t.ripple_flag = SEQ_RIPPLE_ALL_CHANNELS | SEQ_RIPPLE_MARKERS | SEQ_RIPPLE_CLEAR_RANGES;
    t.pivot_point = V3D_AROUND_CENTER_MEDIAN;
    t
}

/// Runs `f` on every scene's sequencer tool settings, made first where missing
/// (`seq::tool_settings_ensure`).
fn each_sequencer_tool_settings(main: &mut Main<'_>, f: impl Fn(&mut dna::SequencerToolSettings)) {
    for sc in main.ids(*b"SC") {
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        let Some(ts_block) = main.resolve(sc, scene.toolsettings) else { continue };
        let Some(ts) = main.get::<dna::ToolSettings>(ts_block, 0) else { continue };
        let seq = match main.resolve(sc, ts.sequencer_tool_settings) {
            Some(b) => Some(b),
            None => {
                let ptr = main.add_data(sc, &[sequencer_tool_settings_init()]);
                main.modify::<dna::ToolSettings>(ts_block, 0, |t| t.sequencer_tool_settings = ptr);
                main.resolve(sc, ptr)
            }
        };
        if let Some(b) = seq {
            main.modify::<dna::SequencerToolSettings>(b, 0, &f);
        }
    }
}

/// Runs `f` on every brush.
fn each_brush(main: &mut Main<'_>, f: impl Fn(&mut dna::Brush)) {
    for br in main.ids(*b"BR") {
        main.modify::<dna::Brush>(br, 0, &f);
    }
}

/// 5.3.7: the view layers' EEVEE denoising passes.
fn view_layers_denoising(main: &mut Main<'_>) {
    for sc in main.ids(*b"SC") {
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        for vl in main.list(sc, scene.view_layers.first_) {
            main.modify::<dna::ViewLayer>(vl, 0, |v| {
                v.eevee.denoising_pass_flags = EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING;
            });
        }
    }
}

/// `version_mesh_uv_map_strings` (5.1.7): a mesh's active and default UV maps named by
/// attribute, taken from the active and render `CD_PROP_FLOAT2` layers of its corners
/// (`CustomData_get_active_layer_name`, `CustomData_get_render_layer_name`).
fn version_mesh_uv_map_strings(main: &mut Main<'_>) {
    const CD_PROP_FLOAT2: i32 = 49;
    for me in main.ids(*b"ME") {
        let Some(mut mesh) = main.get::<dna::Mesh>(me, 0) else { continue };
        let cd = mesh.corner_data;
        let layers: Vec<dna::CustomDataLayer> = main
            .resolve(me, cd.layers)
            .map(|b| main.get_all(b))
            .unwrap_or_default()
            .into_iter()
            .take(usize::try_from(cd.totlayer).unwrap_or(0))
            .collect();
        // `typemap[type]`: the first layer of the type (layers are kept sorted by type).
        let Some(first) = layers.iter().position(|l| l.r#type == CD_PROP_FLOAT2) else { continue };
        let name_at = |offset: i32| {
            usize::try_from(offset).ok().and_then(|o| layers.get(first + o)).map(|l| dna::str_of(&l.name).into_owned())
        };
        let (active, render) = layers.get(first).map_or((None, None), |l| (name_at(l.active), name_at(l.active_rnd)));
        let mut changed = false;
        if mesh.active_uv_map_attribute.is_null()
            && let Some(n) = active
        {
            let mut bytes = n.into_bytes();
            bytes.push(0);
            mesh.active_uv_map_attribute = main.add_raw(me, bytes);
            changed = true;
        }
        if mesh.default_uv_map_attribute.is_null()
            && let Some(n) = render
        {
            let mut bytes = n.into_bytes();
            bytes.push(0);
            mesh.default_uv_map_attribute = main.add_raw(me, bytes);
            changed = true;
        }
        if changed {
            main.modify::<dna::Mesh>(me, 0, |m| *m = mesh);
        }
    }
}

/// `custom_data_type_to_attr_type`: the generic attribute type (`AttrType`) of a `CustomData`
/// layer type (`eCustomDataType`), for the types that are generic attributes.
pub(crate) fn attr_type_of(cd_type: i32) -> Option<i16> {
    Some(match cd_type {
        10 => 5,  // CD_PROP_FLOAT: Float
        11 => 3,  // CD_PROP_INT32: Int32
        12 => 12, // CD_PROP_STRING: String
        17 => 9,  // CD_PROP_BYTE_COLOR: ColorByte
        20 => 8,  // CD_PROP_FLOAT4X4: Float4x4
        22 => 2,  // CD_PROP_INT16_2D: Int16_2D
        24 => 13, // CD_PROP_FLOAT4: Float4
        45 => 1,  // CD_PROP_INT8: Int8
        46 => 4,  // CD_PROP_INT32_2D: Int32_2D
        47 => 10, // CD_PROP_COLOR: ColorFloat
        48 => 7,  // CD_PROP_FLOAT3: Float3
        49 => 6,  // CD_PROP_FLOAT2: Float2
        50 => 0,  // CD_PROP_BOOL: Bool
        52 => 11, // CD_PROP_QUATERNION: Quaternion
        _ => return None,
    })
}

/// `BLI_string_split_name_number`: `("name", 1)` for `"name.001"`, `("name", 0)` for `"name"`.
fn split_name_number(name: &str, delim: char) -> (&str, i32) {
    if let Some((left, digits)) = name.rsplit_once(delim)
        && !digits.is_empty()
        && digits.bytes().all(|c| c.is_ascii_digit())
        && let Ok(n) = digits.parse::<i32>()
    {
        return (left, n);
    }
    (name, 0)
}

/// `AttributeStorage::unique_name_calc` (`BLI_uniquename_cb` with `.`).
pub(crate) fn unique_name(taken: &[String], name: &str) -> String {
    let base = if name.is_empty() { "Attribute" } else { name };
    if !taken.iter().any(|t| t == base) {
        return base.to_owned();
    }
    let (left, mut number) = split_name_number(base, '.');
    loop {
        number += 1;
        let candidate = if left.is_empty() { format!(".{number:03}") } else { format!("{left}.{number:03}") };
        if !taken.contains(&candidate) {
            return candidate;
        }
    }
}

/// `CustomData_update_typemap`.
pub(crate) fn update_typemap(cd: &mut dna::CustomData, layers: &[dna::CustomDataLayer]) {
    cd.typemap.fill(-1);
    let mut last = -1;
    for (i, l) in layers.iter().enumerate() {
        if l.r#type != last {
            if let Some(slot) = cd.typemap.get_mut(usize::try_from(l.r#type).unwrap_or(usize::MAX)) {
                *slot = i as i32;
            }
            last = l.r#type;
        }
    }
}

/// `mesh_convert_customdata_to_storage` (5.1.19): every generic attribute layer of the mesh's
/// four `CustomData` moves to its `AttributeStorage` (same data, an `Attribute` with its name and
/// an `AttributeArray` pointing at it); the other layers stay.
fn mesh_convert_customdata_to_storage(main: &mut Main<'_>, me: usize) {
    struct ToAdd {
        name: String,
        domain: i8,
        kind: i16,
        data: Ptr,
        size: i64,
    }
    let Some(mut mesh) = main.get::<dna::Mesh>(me, 0) else { return };
    let storage = mesh.attribute_storage;
    let attrs_block = main.resolve(me, storage.dna_attributes);
    let mut attrs: Vec<dna::Attribute> = attrs_block
        .map(|b| main.get_all::<dna::Attribute>(b))
        .unwrap_or_default()
        .into_iter()
        .take(usize::try_from(storage.dna_attributes_num).unwrap_or(0))
        .collect();
    let mut names: Vec<String> = attrs
        .iter()
        .map(|a| main.resolve(me, a.name).map(|b| dna::str_of(main.data(b)).into_owned()).unwrap_or_default())
        .collect();

    let mut to_add = Vec::new();
    let mut changed = false;
    for domain in 0..4i8 {
        let (cd, size) = match domain {
            0 => (mesh.vert_data, mesh.verts_num),
            1 => (mesh.edge_data, mesh.edges_num),
            2 => (mesh.face_data, mesh.faces_num),
            _ => (mesh.corner_data, mesh.corners_num),
        };
        let Some(lb) = main.resolve(me, cd.layers) else { continue };
        let layers: Vec<dna::CustomDataLayer> =
            main.get_all(lb).into_iter().take(usize::try_from(cd.totlayer).unwrap_or(0)).collect();
        let mut keep = Vec::new();
        for l in layers {
            match attr_type_of(l.r#type) {
                Some(kind) => to_add.push(ToAdd {
                    name: dna::str_of(&l.name).into_owned(),
                    domain,
                    kind,
                    data: l.data,
                    size: i64::from(size),
                }),
                None => keep.push(l),
            }
        }
        if keep.len() as i32 == cd.totlayer {
            continue;
        }
        changed = true;
        let mut new_cd = cd;
        if keep.is_empty() {
            new_cd.layers = Ptr::NULL;
        } else {
            main.set_array(lb, &keep);
        }
        new_cd.totlayer = keep.len() as i32;
        new_cd.maxlayer = keep.len() as i32;
        update_typemap(&mut new_cd, &keep);
        match domain {
            0 => mesh.vert_data = new_cd,
            1 => mesh.edge_data = new_cd,
            2 => mesh.face_data = new_cd,
            _ => mesh.corner_data = new_cd,
        }
    }
    if !changed {
        return;
    }
    for a in to_add {
        if let Some(k) = names.iter().position(|n| *n == a.name) {
            attrs.remove(k);
            names.remove(k);
        }
        let name = unique_name(&names, &a.name);
        let mut bytes = name.clone().into_bytes();
        bytes.push(0);
        let name_ptr = main.add_raw(me, bytes);
        let mut array: dna::AttributeArray = bytemuck::Zeroable::zeroed();
        array.data = a.data;
        array.size = a.size;
        let array_ptr = main.add_data(me, &[array]);
        let mut attr: dna::Attribute = bytemuck::Zeroable::zeroed();
        attr.name = name_ptr;
        attr.data_type = a.kind;
        attr.domain = a.domain;
        attr.storage_type = 0;
        attr.data = array_ptr;
        attrs.push(attr);
        names.push(name);
    }
    mesh.attribute_storage.dna_attributes_num = attrs.len() as i32;
    mesh.attribute_storage.dna_attributes = match attrs_block {
        Some(b) if !attrs.is_empty() => {
            main.set_array(b, &attrs);
            storage.dna_attributes
        }
        _ if attrs.is_empty() => Ptr::NULL,
        _ => main.add_data(me, &attrs),
    };
    main.modify::<dna::Mesh>(me, 0, |m| *m = mesh);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brush(flag: u32, sculpt_brush_type: i8) -> dna::Brush {
        let mut b: dna::Brush = bytemuck::Zeroable::zeroed();
        b.flag = flag;
        b.sculpt_brush_type = sculpt_brush_type;
        b
    }

    #[test]
    fn stroke_flags_become_the_stroke_method() {
        // No flag: dots. Space (bit 10): 3, its flag cleared, others kept. The first set wins.
        for (flag, method, left) in
            [(0, 0, 0), (1 << 10 | 1 << 26, 3, 1 << 26), (1 << 31, 6, 0), (1 | 1 << 10, 1, 1 << 10)]
        {
            let mut b = brush(flag, 0);
            b.stroke_method = 5;
            brush_flags_to_stroke_method(&mut b);
            assert_eq!((b.stroke_method, b.flag), (method, left), "flags {flag:#x}");
        }
    }

    #[test]
    fn flatten_fill_and_scrape_become_plane_brushes() {
        // Scrape with inversion, plane trim and the original normal.
        let mut b = brush(1 << 1 | 1 << 26 | 1 << 15, 10);
        (b.plane_trim, b.plane_offset) = (0.5, 0.25);
        sculpt_planar_brush(&mut b);
        assert_eq!((b.sculpt_brush_type, b.plane_height, b.plane_depth), (33, 0.5, 0.0));
        assert_eq!((b.plane_inversion_mode, b.plane_offset), (1, -0.25));
        assert_eq!((b.stabilize_normal, b.stabilize_plane, b.flag), (1.0, 0.0, 1 << 1 | 1 << 26));
        // Flatten always inverts the displacement.
        let mut b = brush(1 << 1, 7);
        sculpt_planar_brush(&mut b);
        assert_eq!((b.plane_height, b.plane_depth, b.area_radius_factor, b.plane_inversion_mode), (1.0, 1.0, 1.0, 0));
        // Others are left alone.
        let mut b = brush(1 << 15, 1);
        sculpt_planar_brush(&mut b);
        assert_eq!((b.sculpt_brush_type, b.flag), (1, 1 << 15));
    }
}
