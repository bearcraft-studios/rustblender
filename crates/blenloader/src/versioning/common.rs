// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_common.cc (`do_versions_add_region_if_not_found`) (v5.3.1), with
// `BLI_insertlinkafter`, `seq::tool_settings_init`/`tool_settings_ensure` (sequencer/intern/
// sequencer.cc), and the curve and paint defaults of blenkernel (colortools.cc, paint.cc).

//! What several versions' steps share: walks over scenes, editors, regions, brushes and materials,
//! and the values the original makes new data with.

use super::anim::is_local;
use super::enums as e;
use crate::bmain::{ListAt, Main};
use core::mem::offset_of;
use dna::{DnaStruct, Ptr};

/// `R_SAVE_OUTPUT` (`RenderData::mode`).
pub(super) const R_SAVE_OUTPUT: i32 = 1 << 28;

/// `R_USE_TEXTURE_CACHE` (`RenderData::scemode`).
pub(super) const R_USE_TEXTURE_CACHE: i32 = 1 << 22;

/// `SCE_SNAP_TO_GEOM`: vertex (point | edge endpoint) | edge | face | face midpoint | edge
/// midpoint | edge perpendicular.
pub(super) const SCE_SNAP_TO_GEOM: i16 = 1 | 4 | 16 | 32 | 2048 | 2 | 8;

/// `EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING`.
pub(super) const EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING: i32 = 1 << 1;

/// `SN_OVERLAY_SHOW_RENDER_REGION`.
pub(super) const SN_OVERLAY_SHOW_RENDER_REGION: i32 = 1 << 8;

/// `SO_SCROLL_TO_ACTIVE`.
pub(super) const SO_SCROLL_TO_ACTIVE: i16 = 1 << 7;

/// `TIME_CACHE_COMPOSITOR`.
pub(super) const TIME_CACHE_COMPOSITOR: u16 = 1 << 8;

/// `SO_EXPAND_ON_FOCUS`.
pub(super) const SO_EXPAND_ON_FOCUS: i16 = 1 << 8;

/// `SEQ_TIMELINE_STRIP_END_THUMBNAILS`, `..._CONTINUOUS_THUMBNAILS`, `..._MIDDLE_THUMBNAILS`,
/// `..._SHOW_THUMBNAILS`.
pub(super) const SEQ_TIMELINE_STRIP_END_THUMBNAILS: i32 = 1 << 2;

pub(super) const SEQ_TIMELINE_CONTINUOUS_THUMBNAILS: i32 = 1 << 19;

pub(super) const SEQ_TIMELINE_MIDDLE_THUMBNAILS: i32 = 1 << 20;

pub(super) const SEQ_TIMELINE_SHOW_THUMBNAILS: i32 = 1 << 21;

/// `BRUSH_USE_UNIFIED_PAINT_SIZE`, `BRUSH_USE_UNIFIED_PAINT_COLOR`.
pub(super) const BRUSH_USE_UNIFIED_PAINT_SIZE: i32 = 1 << 0;

pub(super) const BRUSH_USE_UNIFIED_PAINT_COLOR: i32 = 1 << 3;

/// `BRUSH_PAINT_UNUSED_1` (`Brush::paint_flags`), `BRUSH_HARDNESS_PRESSURE` (`Brush::flag`).
pub(super) const BRUSH_PAINT_UNUSED_1: i32 = 1 << 0;

/// `BRUSH_PAINT_UNUSED_2` (once "hardness curve inverted").
pub(super) const BRUSH_PAINT_UNUSED_2: i32 = 1 << 1;

/// `BRUSH_UNUSED_7` (once "use frontface falloff"), `BRUSH_UNUSED_8` (`Brush::flag`).
pub(super) const BRUSH_UNUSED_7: u32 = 1 << 25;

pub(super) const BRUSH_UNUSED_8: u32 = 1 << 28;

/// `GP_BRUSH_UNUSED_1` (`BrushGpencilSettings::flag`), `GP_BRUSH_UNUSED_2` to `_7` (`flag2`).
pub(super) const GP_BRUSH_UNUSED_1: i32 = 1 << 10;

pub(super) const GP_BRUSH_UNUSED_2_TO_7: i32 = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 6) | (1 << 7) | (1 << 8);

/// `PAINT_FALLOFF_SHAPE_SPHERE`, `PAINT_FALLOFF_SHAPE_TUBE`.
pub(super) const PAINT_FALLOFF_SHAPE_SPHERE: i8 = 0;

pub(super) const PAINT_FALLOFF_SHAPE_TUBE: i8 = 1;

/// `BRUSH_AUTOMASKING_BRUSH_NORMAL`, `BRUSH_AUTOMASKING_VIEW_NORMAL`.
pub(super) const BRUSH_AUTOMASKING_BRUSH_NORMAL: i32 = 1 << 8;

pub(super) const BRUSH_AUTOMASKING_VIEW_NORMAL: i32 = 1 << 9;

/// `GP_MATERIAL_FILL_STYLE_GRADIENT`, `GP_MATERIAL_FLIP_FILL`.
pub(super) const GP_MATERIAL_FILL_STYLE_GRADIENT: i16 = 1;

pub(super) const GP_MATERIAL_FLIP_FILL: i16 = 1 << 6;

/// `CUMA_DO_CLIP`, `CUMA_EXTEND_EXTRAPOLATE` (`CurveMapping::flag`).
pub(super) const CUMA_DO_CLIP: i32 = 1 << 0;

/// `eRegion_Type`, `eRegion_Alignment` and `ARegion::flag` values used by the region steps.
pub(super) const RGN_TYPE_HEADER: i16 = 1;

pub(super) const RGN_TYPE_UI: i16 = 4;

pub(super) const RGN_TYPE_FOOTER: i16 = 11;

pub(super) const RGN_TYPE_SCRUBBING: i16 = 16;

pub(super) const RGN_TYPE_TOOL_HEADER: i16 = 12;

pub(super) const RGN_TYPE_ASSET_SHELF: i16 = 14;

pub(super) const RGN_TYPE_ASSET_SHELF_HEADER: i16 = 15;

pub(super) const RGN_ALIGN_LEFT: i16 = 3;

pub(super) const RGN_ALIGN_BOTTOM: i16 = 2;

pub(super) const RGN_ALIGN_RIGHT: i16 = 4;

pub(super) const RGN_SPLIT_PREV: i16 = 1 << 5;

pub(super) const RGN_ALIGN_HIDE_WITH_PREV: i16 = 1 << 7;

pub(super) const RGN_STACK_ON_PREV: i16 = 1 << 8;

pub(super) const RGN_FLAG_HIDDEN: i16 = 1 << 0;

/// `GP_DRAWING` (`GreasePencilDrawingBase::type`).
pub(super) const GP_DRAWING: i8 = 0;

pub(super) const CUMA_EXTEND_EXTRAPOLATE: i32 = 1 << 4;

pub(super) const BRUSH_HARDNESS_PRESSURE: u32 = 1 << 0;

/// `POSE_SELECTED_ROOT`, `POSE_SELECTED_TIP` (`bPoseChannel::flag`).
pub(super) const POSE_SELECTED_ROOT: i16 = 1 << 7;

pub(super) const POSE_SELECTED_TIP: i16 = 1 << 8;

/// `UNIFIED_PAINT_SIZE_DEPRECATED`, `UNIFIED_PAINT_ALPHA_DEPRECATED`,
/// `UNIFIED_PAINT_COLOR_DEPRECATED`.
pub(super) const UNIFIED_PAINT_DEPRECATED: i32 = (1 << 0) | (1 << 1) | (1 << 6);

/// `CURVE_TYPE_POLY`.
pub(super) const CURVE_TYPE_POLY: i8 = 1;

/// `GP_MATERIAL_PLACEMENT_COUNT`.
pub(super) const GP_MATERIAL_PLACEMENT_COUNT: i32 = 0;

/// `eSequencerSnapMode`, `eSequencerSnapFlag`, `eSeqRippleFlag` and the other defaults of
/// `seq::tool_settings_init`.
pub(super) const SEQ_SNAP_TO_STRIPS: i16 = 1 << 0;

pub(super) const SEQ_SNAP_TO_CURRENT_FRAME: i16 = 1 << 1;

pub(super) const SEQ_SNAP_TO_STRIP_HOLD: i16 = 1 << 2;

pub(super) const SEQ_SNAP_TO_MARKERS: i16 = 1 << 3;

pub(super) const SEQ_SNAP_TO_PREVIEW_BORDERS: i16 = 1 << 4;

pub(super) const SEQ_SNAP_TO_PREVIEW_CENTER: i16 = 1 << 5;

pub(super) const SEQ_SNAP_TO_STRIPS_PREVIEW: i16 = 1 << 6;

pub(super) const SEQ_SNAP_TO_RETIMING: i16 = 1 << 7;

pub(super) const SEQ_SNAP_TO_FRAME_RANGE: i16 = 1 << 9;

pub(super) const SEQ_SNAP_TO_ALL_CHANNEL_STRIPS: i16 = 1 << 3;

pub(super) const SEQ_RIPPLE_ALL_CHANNELS: i32 = 1 << 0;

pub(super) const SEQ_RIPPLE_MARKERS: i32 = 1 << 1;

pub(super) const SEQ_RIPPLE_CLEAR_RANGES: i32 = 1 << 3;

pub(super) const SEQ_SCALE_TO_FIT: i32 = 0;

pub(super) const SEQ_OVERLAP_SHUFFLE: i32 = 2;

pub(super) const V3D_AROUND_CENTER_MEDIAN: i32 = 3;

/// `eObjectMode` values used by the brush steps.
pub(super) const OB_MODE_SCULPT: i16 = 1 << 1;

pub(super) const OB_MODE_VERTEX_PAINT: i16 = 1 << 2;

pub(super) const OB_MODE_WEIGHT_PAINT: i16 = 1 << 3;

pub(super) const OB_MODE_TEXTURE_PAINT: i16 = 1 << 4;

pub(super) const OB_MODE_SCULPT_GREASE_PENCIL: i16 = 1 << 9;

pub(super) const OB_MODE_WEIGHT_GREASE_PENCIL: i16 = 1 << 10;

pub(super) const OB_MODE_VERTEX_GREASE_PENCIL: i16 = 1 << 11;

pub(super) const OB_MODE_SCULPT_CURVES: i16 = 1 << 12;

/// `GP_BRUSH_FILL_INTERNAL_GAPS` (`BrushGpencilSettings::flag`).
pub(super) const GP_BRUSH_FILL_INTERNAL_GAPS: i32 = 1 << 22;

/// `SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES` (`SequencerPreviewOverlay::flag`).
pub(super) const SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES: i32 = 1 << 11;

/// `XR_VIEWFINDER_HAND_RIGHT`.
pub(super) const XR_VIEWFINDER_HAND_RIGHT: i8 = 1;

/// `SO_FLAG_UNUSED_4` (once "skip alphabetical sorting"), `SO_SORT_ALPHA`, `SO_SORT_CUSTOM`.
pub(super) const SO_FLAG_UNUSED_4: i16 = 1 << 4;

pub(super) const SO_SORT_ALPHA: i16 = 1;

pub(super) const SO_SORT_CUSTOM: i16 = 2;

/// `RV3D_CAMOB`, `RV3D_CAMZOOM_MIN`, `RV3D_CAMZOOM_MAX`, `RGN_TYPE_WINDOW`, `OB_CAMERA`,
/// `CAMERA_SENSOR_FIT_AUTO`, `CAMERA_SENSOR_FIT_HOR`, `CAMERA_SENSOR_FIT_VERT`.
pub(super) const RV3D_CAMOB: i8 = 2;

pub(super) const RV3D_CAMZOOM_MIN: f32 = -30.0;

pub(super) const RV3D_CAMZOOM_MAX: f32 = 600.0;

pub(super) const RGN_TYPE_WINDOW: i16 = 0;

pub(super) const OB_CAMERA: i16 = 11;

pub(super) const CAMERA_SENSOR_FIT_AUTO: i32 = 0;

pub(super) const CAMERA_SENSOR_FIT_HOR: i32 = 1;

pub(super) const CAMERA_SENSOR_FIT_VERT: i32 = 2;

/// `eNodeTreeType`, `NTREE_VIEWER_BORDER` and the legacy node types the node steps look for.
pub(super) const NTREE_SHADER: i32 = 0;

pub(super) const NTREE_COMPOSIT: i32 = 1;

pub(super) const NTREE_VIEWER_BORDER: i32 = 1 << 4;

pub(super) const CMP_NODE_VIEWER: i16 = 201;

pub(super) const SH_NODE_RAYCAST: i16 = 718;

pub(super) const FN_NODE_INPUT_VECTOR: i16 = 1207;

/// Runs `f` on every scene.
pub(super) fn each_scene(main: &mut Main<'_>, f: impl Fn(&mut dna::Scene)) {
    for sc in main.ids(*b"SC") {
        main.modify::<dna::Scene>(sc, 0, &f);
    }
}

/// Runs `f` on every scene's tool settings.
pub(super) fn each_tool_settings(main: &mut Main<'_>, f: impl Fn(&mut dna::ToolSettings)) {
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
pub(super) fn each_space<T: DnaStruct>(main: &mut Main<'_>, f: impl Fn(&mut T)) {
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
pub(super) fn node_trees(main: &Main<'_>) -> Vec<(usize, usize)> {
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
pub(super) fn each_node(main: &mut Main<'_>, tree_type: Option<i32>, mut f: impl FnMut(&mut Main<'_>, usize, usize)) {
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
pub(super) const SOCK_CUSTOM: i16 = -1;

pub(super) const SOCK_FLOAT: i16 = 0;

pub(super) const SOCK_VECTOR: i16 = 1;

pub(super) const SOCK_RGBA: i16 = 2;

pub(super) const SOCK_BOOLEAN: i16 = 4;

pub(super) const SOCK_INT: i16 = 6;

pub(super) const SOCK_STRING: i16 = 7;

pub(super) const SOCK_OBJECT: i16 = 8;

pub(super) const SOCK_IMAGE: i16 = 9;

pub(super) const SOCK_COLLECTION: i16 = 11;

pub(super) const SOCK_TEXTURE: i16 = 12;

pub(super) const SOCK_MATERIAL: i16 = 13;

pub(super) const SOCK_ROTATION: i16 = 14;

pub(super) const SOCK_MENU: i16 = 15;

/// Where an editor's regions are listed: its area's list for the area's first (active) editor,
/// its own list for the others.
#[derive(Clone, Copy)]
pub(super) enum RegionList {
    Area(usize),
    Space(usize),
}

/// Runs `f` with the region list of every editor of type `T` in every area of every screen
/// (`(&sl == area.spacedata.first_) ? &area.regionbase : &sl.regionbase`).
pub(super) fn each_space_regions<T: DnaStruct>(
    main: &mut Main<'_>,
    mut f: impl FnMut(&mut Main<'_>, usize, RegionList),
) {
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
pub(super) fn region_list(main: &Main<'_>, list: RegionList) -> Option<dna::ListBase> {
    match list {
        RegionList::Area(a) => main.get::<dna::ScrArea>(a, 0).map(|a| a.regionbase),
        RegionList::Space(s) => space_link_of(main, s).map(|s| s.regionbase),
    }
}

/// The `SpaceLink` head of any editor block (every editor struct starts with it).
pub(super) fn space_link_of(main: &Main<'_>, block: usize) -> Option<dna::SpaceLink> {
    main.data(block).get(..size_of::<dna::SpaceLink>()).map(bytemuck::pod_read_unaligned)
}

/// Sets the `ListBase` of a region list.
pub(super) fn set_region_list(main: &mut Main<'_>, list: RegionList, lb: dna::ListBase) {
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
pub(super) fn add_region_if_not_found(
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

/// Adds an asset shelf region after the tool header and its header after it, where missing.
/// Returns the shelf's block when it was added.
pub(super) fn add_asset_shelf(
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
pub(super) fn each_region(main: &mut Main<'_>, f: impl Fn(&mut dna::ARegion)) {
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

/// Runs `f` on every scene's sculpt settings.
pub(super) fn each_scene_sculpt(main: &mut Main<'_>, f: impl Fn(&mut dna::Sculpt)) {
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

/// `for_each_mode_paint_settings`: runs `f` with the block of every scene and the `Paint` of
/// each of its paint modes (which every mode's struct starts with; texture paint keeps its own
/// inside the tool settings).
pub(super) fn each_mode_paint(main: &mut Main<'_>, mut f: impl FnMut(&mut Main<'_>, usize, &mut dna::Paint)) {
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

/// The brushes whose grease pencil settings are read (`brush.gpencil_settings != nullptr`).
pub(super) fn brushes_with_gpencil_settings(main: &Main<'_>) -> Vec<usize> {
    main.ids(*b"BR")
        .into_iter()
        .filter(|&br| main.get::<dna::Brush>(br, 0).is_some_and(|b| main.resolve(br, b.gpencil_settings).is_some()))
        .collect()
}

/// Texts that nothing uses get a fake user, so they are saved (3.0.1 and 2.93.20). Their users are
/// counted when a file is linked: here, by who points at them.
pub(super) fn keep_unused_texts(main: &mut Main<'_>) {
    for tx in main.ids(*b"TX") {
        let at = main.address(tx);
        let used = main
            .all_ids()
            .into_iter()
            .any(|id| id != tx && main.scope(id).into_iter().chain([id]).any(|b| main.points_at(b, at)));
        if !used {
            main.modify::<dna::Text>(tx, 0, |t| {
                if i32::from(t.id.flag) & e::ID_FLAG_FAKEUSER == 0 {
                    t.id.flag |= e::ID_FLAG_FAKEUSER as i16;
                    t.id.us = 1;
                }
            });
        }
    }
}

/// Runs `f` on the grease pencil settings of every brush that has them.
pub(super) fn each_gpencil_settings(main: &mut Main<'_>, f: impl Fn(&mut dna::BrushGpencilSettings)) {
    for br in brushes_with_gpencil_settings(main) {
        let settings = main.get::<dna::Brush>(br, 0).and_then(|b| main.resolve(br, b.gpencil_settings));
        if let Some(b) = settings {
            main.modify::<dna::BrushGpencilSettings>(b, 0, &f);
        }
    }
}

/// Runs `f` on the grease pencil style of every material that has one.
pub(super) fn each_gp_style(main: &mut Main<'_>, f: impl Fn(&mut dna::MaterialGPencilStyle)) {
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
pub(super) fn copy_curve_mapping(main: &mut Main<'_>, owner: usize, ptr: Ptr) -> Ptr {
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

/// The blocks a pointer array (`BLO_write_pointer_array`) at `ptr` in `owner`'s scope points at.
pub(super) fn pointer_array(main: &Main<'_>, owner: usize, ptr: Ptr, num: i32) -> Vec<usize> {
    let Some(block) = main.resolve(owner, ptr) else { return Vec::new() };
    main.data(block)
        .as_chunks::<8>()
        .0
        .iter()
        .take(usize::try_from(num).unwrap_or(0))
        .filter_map(|&p| main.resolve(owner, Ptr(u64::from_le_bytes(p))))
        .collect()
}

/// A new `MeshAutomaskingSettings` (`MEM_new`: the struct's defaults).
pub(super) fn mesh_automasking_defaults() -> dna::MeshAutomaskingSettings {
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
pub(super) fn line_curve(
    main: &mut Main<'_>,
    owner: usize,
    rising: bool,
    edit: impl FnOnce(&mut dna::CurveMapping),
) -> Ptr {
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
pub(super) fn sculpt_default_cavity_curve(main: &mut Main<'_>, owner: usize) -> Ptr {
    line_curve(main, owner, true, |m| {
        m.flag &= !CUMA_EXTEND_EXTRAPOLATE;
        m.changed_timestamp += 1;
    })
}

/// `seq::tool_settings_init`.
pub(super) fn sequencer_tool_settings_init() -> dna::SequencerToolSettings {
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
pub(super) fn each_sequencer_tool_settings(main: &mut Main<'_>, f: impl Fn(&mut dna::SequencerToolSettings)) {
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
pub(super) fn each_brush(main: &mut Main<'_>, f: impl Fn(&mut dna::Brush)) {
    for br in main.ids(*b"BR") {
        main.modify::<dna::Brush>(br, 0, &f);
    }
}

/// The modifiers of an object, in order (each starts with a `ModifierData`).
pub(super) fn modifiers(main: &Main<'_>, ob: usize) -> Vec<usize> {
    main.list_at(ListAt { block: ob, offset: offset_of!(dna::Object, modifiers) })
}

/// Runs `f` on every modifier of type `T` (by its struct) of every object.
pub(super) fn each_object_modifier<T: DnaStruct>(main: &mut Main<'_>, f: impl Fn(&mut T)) {
    for ob in main.ids(*b"OB") {
        for md in modifiers(main, ob) {
            main.modify::<T>(md, 0, &f);
        }
    }
}

/// The bones of an object's pose.
pub(super) fn pose_channels(main: &Main<'_>, ob: usize) -> Vec<usize> {
    let pose = main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.pose));
    let Some(pose) = pose.and_then(|b| main.get::<dna::bPose>(b, 0)) else { return Vec::new() };
    main.list(ob, pose.chanbase.first_)
}

/// The constraints of an object (its own block, not data of it) and of its bones.
pub(super) fn constraints(main: &Main<'_>, ob: usize) -> Vec<usize> {
    let Some(object) = main.get::<dna::Object>(ob, 0) else { return Vec::new() };
    let mut out = main.list(ob, object.constraints.first_);
    for p in pose_channels(main, ob) {
        if let Some(pchan) = main.get::<dna::bPoseChannel>(p, 0) {
            out.extend(main.list(ob, pchan.constraints.first_));
        }
    }
    out
}

/// Runs `f` on the settings of every constraint of the kind that has a `T`.
pub(super) fn each_constraint<T: DnaStruct>(main: &mut Main<'_>, f: impl Fn(&mut T)) {
    for ob in main.ids(*b"OB") {
        for c in constraints(main, ob) {
            let data = main.get::<dna::bConstraint>(c, 0).and_then(|c| main.resolve(ob, c.data));
            if let Some(b) = data {
                main.modify::<T>(b, 0, &f);
            }
        }
    }
}

/// The group of custom properties in the asset data of an ID, made when missing; `None` when the ID
/// is no asset.
fn asset_properties(main: &mut Main<'_>, id: usize) -> Option<usize> {
    let asset = main.resolve(id, main.pointer_at(id, offset_of!(dna::ID, asset_data)))?;
    let a = main.get::<dna::AssetMetaData>(asset, 0)?;
    if let Some(g) = main.resolve(id, a.properties) {
        return Some(g);
    }
    let g = super::idprop::new_group(main, id, "AssetMetaData.properties");
    let ptr = main.address(g);
    main.modify::<dna::AssetMetaData>(asset, 0, |a| a.properties = ptr);
    Some(g)
}

/// `BKE_asset_metadata_idprop_ensure` with a number.
pub(super) fn set_asset_int(main: &mut Main<'_>, id: usize, name: &str, value: i32) {
    if let Some(g) = asset_properties(main, id) {
        super::idprop::set_int(main, g, name, value);
    }
}

/// `BKE_asset_metadata_idprop_ensure` with a string.
pub(super) fn set_asset_string(main: &mut Main<'_>, id: usize, name: &str, value: &str) {
    if let Some(g) = asset_properties(main, id) {
        if let Some(old) = super::idprop::find(main, g, name) {
            super::idprop::free_from_group(main, g, old);
        }
        let p = super::idprop::new_string(main, id, name, value);
        super::idprop::add(main, g, p);
    }
}

/// Local IDs of a kind.
pub(super) fn local_ids(main: &Main<'_>, code: [u8; 2]) -> Vec<usize> {
    main.ids(code).into_iter().filter(|&i| is_local(main, i)).collect()
}

/// The blocks of the editors of type `T` in a screen.
pub(super) fn spaces<T: DnaStruct>(main: &Main<'_>, screen: usize) -> Vec<usize> {
    let Some(sr) = main.get::<dna::bScreen>(screen, 0) else { return Vec::new() };
    main.list(screen, sr.areabase.first_)
        .into_iter()
        .filter_map(|a| main.get::<dna::ScrArea>(a, 0))
        .flat_map(|a| main.list(screen, a.spacedata.first_))
        .filter(|&s| main.get::<T>(s, 0).is_some())
        .collect()
}

/// Every bone of an armature, each before its children.
pub(super) fn bones(main: &Main<'_>, ar: usize) -> Vec<usize> {
    fn walk(main: &Main<'_>, ar: usize, first: Ptr, out: &mut Vec<usize>) {
        for b in main.list(ar, first) {
            out.push(b);
            if let Some(bone) = main.get::<dna::Bone>(b, 0).filter(|_| out.len() < 1_000_000) {
                walk(main, ar, bone.childbase.first_, out);
            }
        }
    }
    let mut out = Vec::new();
    if let Some(arm) = main.get::<dna::bArmature>(ar, 0) {
        walk(main, ar, arm.bonebase.first_, &mut out);
    }
    out
}

/// Runs `f` on every tool the workspaces remember.
pub(super) fn each_tool(main: &mut Main<'_>, f: impl Fn(&mut dna::bToolRef)) {
    for ws in main.ids(*b"WS") {
        let Some(w) = main.get::<dna::WorkSpace>(ws, 0) else { continue };
        for t in main.list(ws, w.tools.first_) {
            main.modify::<dna::bToolRef>(t, 0, &f);
        }
    }
}

/// The drawings of every grease pencil.
pub(super) fn grease_pencil_drawings(main: &Main<'_>) -> Vec<usize> {
    main.ids(*b"GP")
        .into_iter()
        .filter_map(|gp| main.get::<dna::GreasePencil>(gp, 0).map(|g| (gp, g)))
        .flat_map(|(gp, g)| pointer_array(main, gp, g.drawing_array, g.drawing_array_num))
        .filter(|&d| main.get::<dna::GreasePencilDrawing>(d, 0).is_some())
        .collect()
}

/// `all_scenes_use`: whether there are scenes and all render with one of these engines.
pub(super) fn all_scenes_use(main: &Main<'_>, engines: &[&str]) -> bool {
    let scenes = main.ids(*b"SC");
    !scenes.is_empty()
        && scenes.into_iter().filter_map(|sc| main.get::<dna::Scene>(sc, 0)).all(|s| {
            let engine = dna::str_of(&s.r.engine);
            engines.iter().any(|e| *e == engine)
        })
}

/// The materials in an object's slots (`BKE_object_material_get`: the object's own or its data's,
/// slot by slot; `None` for an empty slot); `None` for objects that can have none.
pub(super) fn material_slots(main: &Main<'_>, ob: usize, o: &dna::Object) -> Option<Vec<Option<usize>>> {
    let data = main.resolve(ob, o.data)?;
    // The array of the data's materials and its length (`BKE_object_material_array_p`).
    let (array, count) = if let Some(m) = main.get::<dna::Mesh>(data, 0) {
        (m.mat, i32::from(m.totcol))
    } else if let Some(c) = main.get::<dna::Curve>(data, 0) {
        (c.mat, i32::from(c.totcol))
    } else if let Some(m) = main.get::<dna::MetaBall>(data, 0) {
        (m.mat, i32::from(m.totcol))
    } else if let Some(g) = main.get::<dna::bGPdata>(data, 0) {
        (g.mat, i32::from(g.totcol))
    } else if let Some(g) = main.get::<dna::GreasePencil>(data, 0) {
        (g.material_array, i32::from(g.material_array_num))
    } else if let Some(c) = main.get::<dna::Curves>(data, 0) {
        (c.mat, i32::from(c.totcol))
    } else if let Some(p) = main.get::<dna::PointCloud>(data, 0) {
        (p.mat, i32::from(p.totcol))
    } else {
        let v = main.get::<dna::Volume>(data, 0)?;
        (v.mat, i32::from(v.totcol))
    };
    let bits = main.resolve(ob, o.matbits).map(|b| main.data(b).to_vec()).unwrap_or_default();
    let at = |owner: usize, array: Ptr, k: usize| {
        main.resolve(owner, array).and_then(|b| main.resolve(owner, main.pointer_at(b, k * 8)))
    };
    let slot = |k: usize| {
        if bits.get(k).is_some_and(|&b| b != 0) { at(ob, o.mat, k) } else { at(data, array, k) }
    };
    Some((0..usize::try_from(count).unwrap_or(0)).map(slot).collect())
}
