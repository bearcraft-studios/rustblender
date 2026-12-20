// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_300.cc (v5.3.1). The steps on node trees
// are in `v300_nodes`, those on custom properties and curves in `v300_data`.

use super::anim::{IdAt, all_nla_tracks, animated_ids, animdata, set_string};
use super::common::*;
use super::enums as e;
use super::strips::{each_modifier_of, each_strip};
use super::{attributes, idprop, v300_data, v300_nodes};
use crate::bmain::{ListAt, Main};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{DnaStruct, Ptr};

/// `SCE_SNAP_SEQ`: snapping in the sequencer, before it had a flag of its own.
const SCE_SNAP_SEQ: i16 = 1 << 7;

/// The regions of one type in every editor of type `T`.
pub(super) fn regions_in<T: DnaStruct>(main: &mut Main<'_>, region_type: i32, f: impl Fn(&mut dna::ARegion)) {
    each_space_regions::<T>(main, |main, sr, list| {
        for r in region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default() {
            main.modify::<dna::ARegion>(r, 0, |r| {
                if i32::from(r.regiontype) == region_type {
                    f(r);
                }
            });
        }
    });
}

/// Adds a region to every editor of type `T` without one of that type, after the last of
/// `after`, and changes it.
fn add_regions<T: DnaStruct>(main: &mut Main<'_>, region_type: i32, after: i32, f: impl Fn(&mut dna::ARegion)) {
    each_space_regions::<T>(main, |main, sr, list| {
        if let Some(r) = add_region_if_not_found(main, sr, list, region_type as i16, after as i16) {
            main.modify::<dna::ARegion>(r, 0, &f);
        }
    });
}

/// Every modifier of type `T` of the old grease pencil objects.
fn each_gp_modifier<T: DnaStruct>(main: &mut Main<'_>, f: impl Fn(&mut T)) {
    for ob in main.ids(*b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
        for md in main.list(ob, o.greasepencil_modifiers.first_) {
            main.modify::<T>(md, 0, &f);
        }
    }
}

/// The asset browsers' settings (`SpaceFile::asset_params`).
fn each_asset_params(main: &mut Main<'_>, assets_only: bool, f: impl Fn(&mut dna::FileAssetSelectParams)) {
    for sr in main.ids(*b"SN") {
        for s in spaces::<dna::SpaceFile>(main, sr) {
            let Some(file) = main.get::<dna::SpaceFile>(s, 0) else { continue };
            if assets_only && i32::from(file.browse_mode) != e::FILE_BROWSE_MODE_ASSETS {
                continue;
            }
            if let Some(b) = main.resolve(sr, file.asset_params) {
                main.modify::<dna::FileAssetSelectParams>(b, 0, &f);
            }
        }
    }
}

/// Brushes with settings for sculpting curves.
fn each_curves_sculpt_settings(main: &mut Main<'_>, f: impl Fn(&mut dna::BrushCurvesSculptSettings)) {
    for br in main.ids(*b"BR") {
        let Some(b) = main.get::<dna::Brush>(br, 0) else { continue };
        if let Some(s) = main.resolve(br, b.curves_sculpt_settings) {
            main.modify::<dna::BrushCurvesSculptSettings>(s, 0, &f);
        }
    }
}

/// `BKE_asset_library_reference_init_default`.
fn default_library(r: &mut dna::AssetLibraryReference) {
    r.r#type = e::ASSET_LIBRARY_LOCAL as _;
    r.custom_library_index = -1;
}

/// `blo_do_versions_300`.
pub(super) fn do_versions_300(main: &mut Main<'_>) {
    do_versions_300_0(main);
    do_versions_301_303(main);
    do_versions_304_306(main);
}

fn do_versions_300_0(main: &mut Main<'_>) {
    if !main.version_file_atleast(300, 1) {
        if !main.file_has("MirrorModifierData", "bisect_threshold") {
            each_object_modifier::<dna::MirrorModifierData>(main, |m| m.bisect_threshold = 0.001);
        }
        if !main.file_has("BrushGpencilSettings", "dilate_pixels") {
            each_gpencil_settings(main, |s| s.dilate_pixels = 1);
        }
    }
    if !main.version_file_atleast(300, 2) {
        v300_nodes::switch_input_prefix(main);
        if !main.file_has("bPoseChannel", "custom_scale_xyz") {
            each_pose_channel(main, |p| p.custom_scale_xyz = [p.custom_scale; 3]);
        }
    }
    if !main.version_file_atleast(300, 4) {
        add_regions::<dna::SpaceSpreadsheet>(main, e::RGN_TYPE_UI, e::RGN_TYPE_FOOTER, |r| {
            r.alignment = e::RGN_ALIGN_RIGHT as i16;
            r.flag |= e::RGN_FLAG_HIDDEN as i16;
        });
        each_space::<dna::SpaceSpreadsheet>(main, |s| s.filter_flag |= e::SPREADSHEET_FILTER_ENABLE as u8);
        v300_nodes::rename(main, e::GEO_NODE_BOUNDING_BOX, "Mesh", "Bounding Box");
        if !main.file_has("FileAssetSelectParams", "import_method") {
            each_asset_params(main, false, |p| p.import_method = e::FILE_ASSET_IMPORT_APPEND as _);
        }
        if !main.file_has("Bone", "bbone_flag") {
            bbone_scales(main);
        }
    }
    if !main.version_file_atleast(300, 5) {
        add_regions::<dna::SpaceSpreadsheet>(main, e::RGN_TYPE_CHANNELS, e::RGN_TYPE_FOOTER, |r| {
            r.alignment = e::RGN_ALIGN_LEFT as i16;
            r.v2d.scroll = (e::V2D_SCROLL_RIGHT | e::V2D_SCROLL_BOTTOM) as i16;
        });
    }
    if !main.version_file_atleast(300, 6) {
        each_space::<dna::SpaceOutliner>(main, |s| s.filter |= e::SO_FILTER_NO_VIEW_LAYERS);
    }
    if !main.version_file_atleast(300, 7) {
        each_tool_settings(main, |t| {
            t.snap_flag |= SCE_SNAP_SEQ;
            // The bits of snapping modes were in another order.
            let (mode, node, uv) = (t.snap_mode, t.snap_node_mode, t.snap_uv_mode);
            t.snap_mode &= !((1 << 4) | (1 << 5) | (1 << 6));
            t.snap_node_mode &= !((1 << 5) | (1 << 6));
            t.snap_uv_mode &= !(1 << 4);
            for (old, new) in [(4, 6), (5, 4), (6, 5)] {
                if mode & (1 << old) != 0 {
                    t.snap_mode |= 1 << new;
                }
            }
            for (old, new) in [(5, 0), (6, 1)] {
                if node & (1 << old) != 0 {
                    t.snap_node_mode |= 1 << new;
                }
            }
            if uv & (1 << 4) != 0 {
                t.snap_uv_mode |= 1 << 6;
            }
        });
        each_sequencer_tool_settings(main, |s| {
            s.snap_mode = (e::SEQ_SNAP_TO_STRIPS | e::SEQ_SNAP_TO_CURRENT_FRAME | e::SEQ_SNAP_TO_STRIP_HOLD) as i16;
            s.snap_distance = 15;
        });
    }
    if !main.version_file_atleast(300, 8) {
        for sc in main.ids(*b"SC") {
            let collection = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.master_collection));
            if let Some(b) = collection {
                main.modify::<dna::Collection>(b, 0, |c| dna::set_str(&mut c.id.name, "GRScene Collection"));
            }
        }
    }
    if !main.version_file_atleast(300, 9) {
        for ac in main.ids(*b"AC") {
            group_curves(main, ac);
        }
        v300_nodes::set_idnames(main, &[(e::GEO_NODE_SUBDIVIDE_MESH, "GeometryNodeMeshSubdivide")]);
    }
    if !main.version_file_atleast(300, 10) {
        each_tool_settings(main, |t| {
            if t.snap_uv_mode & (1 << 4) != 0 {
                t.snap_uv_mode |= 1 << 6;
                t.snap_uv_mode &= !(1 << 4);
            }
        });
        for ma in main.ids(*b"MA") {
            main.modify::<dna::Material>(ma, 0, |m| {
                if m.lineart.flags & e::LRT_MATERIAL_CUSTOM_OCCLUSION_EFFECTIVENESS == 0 {
                    m.lineart.mat_occlusion = 1;
                }
            });
        }
    }
    if !main.version_file_atleast(300, 13) {
        if !main.file_has("SurfaceDeformModifierData", "mesh_verts_num") {
            surface_deform_vertices(main);
            each_gp_modifier::<dna::LineartGpencilModifierData>(main, |m| {
                m.flags |= e::MOD_LINEART_USE_CACHE;
                m.chain_smooth_tolerance = 0.2;
            });
        }
        if !main.file_has("WorkSpace", "asset_library") {
            each_workspace(main, |w| default_library(&mut w.asset_library_ref));
        }
        if !main.file_has("FileAssetSelectParams", "asset_library_ref") {
            each_asset_params(main, true, |p| default_library(&mut p.asset_library_ref));
        }
        each_tool_settings(main, |t| {
            t.gpencil_v2d_align = (e::GP_PROJECT_VIEWSPACE | e::GP_PROJECT_CURSOR) as i8;
        });
    }
    if !main.version_file_atleast(300, 14) {
        each_tool_settings(main, |t| t.snap_flag &= !SCE_SNAP_SEQ);
    }
    if !main.version_file_atleast(300, 15) {
        each_space::<dna::SpaceSeq>(main, |s| s.flag |= e::SEQ_TIMELINE_SHOW_GRID);
    }
    if !main.version_file_atleast(300, 16) {
        unique_names(main, *b"VF");
    }
    if !main.version_file_atleast(300, 17) {
        if !main.file_has("View3DOverlay", "normals_constant_screen_size") {
            each_space::<dna::View3D>(main, |v| v.overlay.normals_constant_screen_size = 7.0);
        }
        each_constraint::<dna::bSplineIKConstraint>(main, |c| {
            if c.points.is_null() {
                c.numpoints = 0;
            }
        });
        cycles_visibility(main);
    }
    if !main.version_file_atleast(300, 18) {
        if !main.file_has("WorkSpace", "asset_library_ref") {
            each_workspace(main, |w| default_library(&mut w.asset_library_ref));
        }
        if !main.file_has("FileAssetSelectParams", "asset_library_ref") {
            each_asset_params(main, true, |p| default_library(&mut p.asset_library_ref));
        }
        for tx in main.ids(*b"TX") {
            main.modify::<dna::Text>(tx, 0, |t| {
                if !dna::str_of(&t.id.name).to_ascii_lowercase().ends_with(".py") {
                    t.flags &= !e::TXT_ISSCRIPT;
                }
            });
        }
    }
    if !main.version_file_atleast(300, 19) {
        each_space::<dna::View3D>(main, |v| v.overlay.flag &= !e::V3D_OVERLAY_FADE_INACTIVE);
        each_sequencer_tool_settings(main, |s| s.overlap_mode = e::SEQ_OVERLAP_SHUFFLE as _);
    }
    if !main.version_file_atleast(300, 20) {
        v300_nodes::cube_sizes(main);
    }
    if !main.version_file_atleast(300, 22) && !main.file_has("LineartGpencilModifierData", "use_crease_on_smooth") {
        each_gp_modifier::<dna::LineartGpencilModifierData>(main, |m| {
            m.calculation_flags |= e::MOD_LINEART_USE_CREASE_ON_SMOOTH_SURFACES;
        });
    }
    if !main.version_file_atleast(300, 23) {
        // `FILE_SELECT_MAX_RECURSIONS`.
        each_asset_params(main, false, |p| p.base_params.recursion_level = 641);
        each_space::<dna::SpaceSeq>(main, |s| {
            s.preview_overlay.flag = s.flag
                & (e::SEQ_PREVIEW_SHOW_SAFE_MARGINS
                    | e::SEQ_PREVIEW_SHOW_GPENCIL
                    | e::SEQ_PREVIEW_SHOW_SAFE_CENTER
                    | e::SEQ_PREVIEW_SHOW_METADATA);
            s.timeline_overlay.flag = (s.flag
                & (e::SEQ_TIMELINE_SHOW_FCURVES
                    | e::SEQ_TIMELINE_SHOW_STRIP_NAME
                    | e::SEQ_TIMELINE_SHOW_STRIP_SOURCE
                    | e::SEQ_TIMELINE_SHOW_STRIP_DURATION
                    | e::SEQ_TIMELINE_SHOW_GRID))
                | (i32::from(s.draw_flag) & e::SEQ_TIMELINE_SHOW_STRIP_OFFSETS);
        });
    }
    if !main.version_file_atleast(300, 24) {
        each_sequencer_tool_settings(main, |s| s.pivot_point = e::V3D_AROUND_CENTER_MEDIAN);
        each_strip_transform(main, |t| t.origin = [0.5; 2]);
        each_space::<dna::SpaceSeq>(main, |s| s.preview_overlay.flag |= e::SEQ_PREVIEW_SHOW_OUTLINE_SELECTED);
        regions_in::<dna::SpaceSeq>(main, e::RGN_TYPE_WINDOW, |r| r.v2d.min[1] = 4.0);
    }
    if !main.version_file_atleast(300, 25) {
        v300_nodes::subsurface_methods(main);
        // `R_EXR_TILE_FILE`, `R_FULL_SAMPLE`.
        each_scene(main, |s| s.r.scemode &= !((1 << 10) | (1 << 15)));
        for sc in main.ids(*b"SC") {
            // NLM was removed, OpenImageDenoise is in its place.
            if let Some(g) = idprop::cycles(main, sc)
                && idprop::int_or(main, g, "denoiser", 1) == 1
            {
                idprop::set_int(main, g, "denoiser", 4);
            }
        }
    }
    if !main.version_file_atleast(300, 26) {
        v300_nodes::attribute_input_settings(main);
        for sr in main.ids(*b"SN") {
            for s in spaces::<dna::SpaceFile>(main, sr) {
                let params = main.get::<dna::SpaceFile>(s, 0).and_then(|f| main.resolve(sr, f.params));
                if let Some(b) = params {
                    let unused = e::FILE_PARAMS_FLAG_UNUSED_1
                        | e::FILE_PARAMS_FLAG_UNUSED_2
                        | e::FILE_PARAMS_FLAG_UNUSED_3
                        | e::FILE_PATH_TOKENS_ALLOW;
                    main.modify::<dna::FileSelectParams>(b, 0, |p| p.flag &= !(unused as i16));
                }
            }
        }
        each_asset_params(main, false, |p| p.import_method = e::FILE_ASSET_IMPORT_APPEND_REUSE as _);
    }
    if !main.version_file_atleast(300, 29) {
        // `seq::MAX_CHANNELS`.
        regions_in::<dna::SpaceSeq>(main, e::RGN_TYPE_WINDOW, |r| r.v2d.max[1] = 128.0);
    }
    if !main.version_file_atleast(300, 31) {
        tool_header_after_header(main);
        each_strip(main, |main, _, s, _| {
            main.modify::<dna::Strip>(s, 0, |s| s.color_tag = e::STRIP_COLOR_NONE as _);
        });
        each_space::<dna::SpaceSeq>(main, |s| s.timeline_overlay.flag |= e::SEQ_TIMELINE_SHOW_STRIP_COLOR_TAG);
        each_modifier_of::<dna::ColorBalanceModifierData>(main, |m| {
            let cb = &mut m.color_balance;
            cb.method = e::SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN as _;
            (cb.slope, cb.offset, cb.power) = ([1.0; 3], [1.0; 3], [1.0; 3]);
        });
    }
    if !main.version_file_atleast(300, 33) {
        each_space::<dna::SpaceSeq>(main, |s| {
            if s.mainb == 0 {
                s.mainb = e::SEQ_DRAW_IMG_IMBUF as _;
            }
        });
        each_space::<dna::SpaceText>(main, |s| s.flags &= !(e::ST_FLAG_UNUSED_4 as i16));
    }
    if !main.version_file_atleast(300, 36) {
        v300_nodes::set_idnames(
            main,
            &[
                (e::FN_NODE_COMPARE, "FunctionNodeCompareFloats"),
                (e::GEO_NODE_CAPTURE_ATTRIBUTE, "GeometryNodeCaptureAttribute"),
                (e::GEO_NODE_MESH_BOOLEAN, "GeometryNodeMeshBoolean"),
                (e::GEO_NODE_FILL_CURVE, "GeometryNodeFillCurve"),
                (e::GEO_NODE_FILLET_CURVE, "GeometryNodeFilletCurve"),
                (e::GEO_NODE_REVERSE_CURVE, "GeometryNodeReverseCurve"),
                (e::GEO_NODE_SAMPLE_CURVE, "GeometryNodeSampleCurve"),
                (e::GEO_NODE_RESAMPLE_CURVE, "GeometryNodeResampleCurve"),
                (e::GEO_NODE_SUBDIVIDE_CURVE, "GeometryNodeSubdivideCurve"),
                (e::GEO_NODE_TRIM_CURVE, "GeometryNodeTrimCurve"),
                (e::GEO_NODE_REPLACE_MATERIAL, "GeometryNodeReplaceMaterial"),
                (e::GEO_NODE_SUBDIVIDE_MESH, "GeometryNodeSubdivideMesh"),
                (e::GEO_NODE_SET_MATERIAL, "GeometryNodeSetMaterial"),
                (e::GEO_NODE_SPLIT_EDGES, "GeometryNodeSplitEdges"),
            ],
        );
        v300_data::bone_rolls(main);
    }
    if !main.version_file_atleast(300, 37) && !main.file_has_struct("SpaceNodeOverlay") {
        each_space::<dna::SpaceNode>(main, |s| {
            s.overlay.flag |= e::SN_OVERLAY_SHOW_OVERLAYS | e::SN_OVERLAY_SHOW_WIRE_COLORS;
        });
    }
    if !main.version_file_atleast(300, 38) {
        each_asset_params(main, false, |p| p.base_params.filter_id = e::FILTER_ID_ALL);
    }
    if !main.version_file_atleast(300, 39) {
        for wm in main.ids(*b"WM") {
            main.modify::<dna::wmWindowManager>(wm, 0, |w| {
                let s = &mut w.xr.session_settings;
                s.base_scale = 1.0;
                s.draw_flags |= (e::V3D_OFSDRAW_SHOW_SELECTION
                    | e::V3D_OFSDRAW_XR_SHOW_CONTROLLERS
                    | e::V3D_OFSDRAW_XR_SHOW_CUSTOM_OVERLAYS) as i8;
            });
        }
    }
    if !main.version_file_atleast(300, 40) {
        v300_nodes::geometry_socket_names(main);
    }
    if !main.version_file_atleast(300, 42) {
        regions_in::<dna::SpaceSeq>(main, e::RGN_TYPE_WINDOW, |r| r.v2d.min[1] = 1.0);
        regions_in::<dna::SpaceNode>(main, e::RGN_TYPE_WINDOW, |r| r.v2d.minzoom = r.v2d.minzoom.min(0.05));
    }
    if !main.version_file_atleast(300, 42) || (main.versionfile == 301 && !main.version_file_atleast(301, 3)) {
        v300_data::override_insertions(main);
    }
    if !main.version_file_atleast(300, 43) {
        v300_nodes::socket_id_delimiters(main);
    }
}

fn do_versions_301_303(main: &mut Main<'_>) {
    if !main.version_file_atleast(301, 4) {
        v300_nodes::compare_storage(main);
        each_space::<dna::SpaceNode>(main, |s| s.overlay.flag |= e::SN_OVERLAY_SHOW_PATH);
    }
    if !main.version_file_atleast(301, 6) {
        v300_nodes::map_range_storage(main);
        regions_in::<dna::SpaceSpreadsheet>(main, e::RGN_TYPE_CHANNELS, |r| {
            r.regiontype = e::RGN_TYPE_TOOLS as i16;
        });
        v300_data::cyclic_knots(main);
        if !main.file_has("View3DOverlay", "bone_wire_alpha") {
            each_space::<dna::View3D>(main, |v| v.overlay.bone_wire_alpha = 1.0);
        }
        use super::nodes::InOut::{In, Out};
        for (kind, io, old, new) in [
            (e::GEO_NODE_STRING_TO_CURVES, Out, "Curves", "Curve Instances"),
            (e::GEO_NODE_INPUT_MESH_EDGE_ANGLE, Out, "Angle", "Unsigned Angle"),
            (e::GEO_NODE_INPUT_MESH_ISLAND, Out, "Index", "Island Index"),
            (e::GEO_NODE_TRANSFER_ATTRIBUTE_DEPRECATED, In, "Target", "Source"),
        ] {
            v300_nodes::rename_in(main, kind, &[io], old, new);
        }
    }
    if !main.version_file_atleast(301, 7) || (main.versionfile == 302 && !main.version_file_atleast(302, 4)) {
        each_object_modifier::<dna::WeightVGProximityModifierData>(main, |m| {
            if m.proximity_flags & e::MOD_WVG_PROXIMITY_INVERT_VGROUP_MASK != 0 {
                m.proximity_flags |= e::MOD_WVG_PROXIMITY_WEIGHTS_NORMALIZE;
            }
        });
    }
    if !main.version_file_atleast(302, 2) {
        each_strip_transform(main, |t| t.filter = e::SEQ_TRANSFORM_FILTER_BILINEAR as _);
    }
    if !main.version_file_atleast(302, 6) {
        each_tool_settings(main, |t| {
            t.snap_flag_seq = t.snap_flag & !(e::SCE_SNAP as i16 | SCE_SNAP_SEQ);
            if t.snap_flag & SCE_SNAP_SEQ != 0 {
                t.snap_flag_seq |= e::SCE_SNAP as i16;
                t.snap_flag &= !SCE_SNAP_SEQ;
            }
            t.snap_flag_node = t.snap_flag;
            t.snap_uv_flag |= t.snap_flag & e::SCE_SNAP as i16;
        });
        v300_data::bezier_knots(main);
        each_gp_modifier::<dna::SmoothGpencilModifierData>(main, |m| {
            if m.step == 1 && m.factor <= 0.5 {
                m.factor *= 2.0;
            } else {
                let step = m.step as f32;
                m.step = 1 + (m.factor * (5.1 * step.sqrt() - 3.0).min(step + 2.0).max(0.0)) as i32;
                m.factor = 1.0;
            }
        });
        smear_brushes(main);
        super::mesh::active_color_names(main);
    }
    if !main.version_file_atleast(302, 7) {
        v300_data::system_overrides(main);
        for br in main.ids(*b"BR") {
            let Some(b) = main.get::<dna::Brush>(br, 0) else { continue };
            if i32::from(b.ob_mode) == e::OB_MODE_SCULPT_CURVES && b.curves_sculpt_settings.is_null() {
                let mut s = dna::BrushCurvesSculptSettings::zeroed();
                s.add_amount = 1;
                let ptr = main.add_data(br, &[s]);
                main.modify::<dna::Brush>(br, 0, |b| b.curves_sculpt_settings = ptr);
            }
        }
        each_space::<dna::SpaceOutliner>(main, |s| s.filter &= !e::SO_FILTER_CLEARED_1);
    }
    if !main.version_file_atleast(302, 9) {
        sequencer_channels(main);
    }
    if !main.version_file_atleast(302, 10) {
        each_asset_params(main, true, |p| p.base_params.filter_id |= e::FILTER_ID_GR as u64);
        smear_brushes(main);
        super::mesh::active_color_names(main);
        each_object_modifier::<dna::DataTransferModifierData>(main, |m| {
            for (src, dst) in m.layers_select_src.iter_mut().zip(&mut m.layers_select_dst) {
                if *src == 0 {
                    *src = e::DT_LAYERS_ALL_SRC;
                }
                if *dst == 0 {
                    *dst = e::DT_LAYERS_NAME_DST;
                }
            }
        });
    }
    if !main.version_file_atleast(302, 12) {
        each_space::<dna::SpaceImage>(main, |s| s.overlay.flag |= e::SI_OVERLAY_SHOW_GRID_BACKGROUND);
        v300_nodes::merge_by_distance(main);
    }
    if !main.version_file_atleast(302, 13) {
        each_space::<dna::SpaceNode>(main, |s| s.overlay.flag |= e::SN_OVERLAY_SHOW_NAMED_ATTRIBUTES);
        each_curves_sculpt_settings(main, |s| {
            if s.curve_length == 0.0 {
                s.curve_length = 0.3;
            }
        });
    }
    if !main.file_has("Sculpt", "automasking_cavity_factor") {
        each_scene_sculpt(main, |s| s.automasking_cavity_factor = 0.5);
    }
    if !main.version_file_atleast(302, 14) {
        each_scene(main, |s| s.r.bake.max_ray_distance = s.r.bake.max_ray_distance.max(0.0).sqrt());
    }
    if !main.version_file_atleast(303, 1) {
        each_curves_sculpt_settings(main, |s| {
            if s.points_per_curve == 0 {
                s.points_per_curve = 8;
            }
        });
        if !main.file_has("ImagePackedFile", "tile_number") {
            for im in main.ids(*b"IM") {
                let Some(image) = main.get::<dna::Image>(im, 0) else { continue };
                for (view, p) in main.list(im, image.packedfiles.first_).into_iter().enumerate() {
                    main.modify::<dna::ImagePackedFile>(p, 0, |p| (p.view, p.tile_number) = (view as i32, 1001));
                }
            }
        }
        each_strip(main, |main, _, s, _| {
            main.modify::<dna::Strip>(s, 0, |s| {
                s.startofs -= s.startstill_legacy;
                s.endofs -= s.endstill_legacy;
                (s.startstill_legacy, s.endstill_legacy) = (0.0, 0.0);
            });
        });
        v300_nodes::spline_types(main);
        each_gp_modifier::<dna::LineartGpencilModifierData>(main, |m| {
            (m.shadow_camera_near, m.shadow_camera_far, m.shadow_camera_size) = (0.1, 200.0, 200.0);
        });
    }
    if !main.version_file_atleast(303, 2) {
        each_space::<dna::SpaceClip>(main, |s| s.mask_info.blend_factor = 1.0);
    }
    if !main.version_file_atleast(303, 3) {
        each_space::<dna::SpaceClip>(main, |s| s.mask_info.draw_flag |= e::MASK_DRAWFLAG_SPLINE as i8);
        each_space::<dna::SpaceImage>(main, |s| s.mask_info.draw_flag |= e::MASK_DRAWFLAG_SPLINE as i8);
        each_tool_settings(main, |t| {
            if t.snap_face_nearest_steps == 0 {
                t.snap_face_nearest_steps = 1;
                t.snap_flag |= (e::SCE_SNAP_TO_INCLUDE_EDITED | e::SCE_SNAP_TO_INCLUDE_NONEDITED) as i16;
            }
        });
    }
    if !main.version_file_atleast(303, 4) {
        v300_data::image_format_curves(main);
    }
    if !main.version_file_atleast(303, 5) {
        // Channel regions that 3.0.5 added to the wrong editors.
        each_editor(main, |main, sr, space, list| {
            let kind = space_link_of(main, space).map_or(-1, |s| i32::from(s.spacetype));
            if matches!(kind, e::SPACE_ACTION | e::SPACE_CLIP | e::SPACE_GRAPH | e::SPACE_NLA | e::SPACE_SEQ) {
                return;
            }
            let regions = region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default();
            let channels = regions.into_iter().find(|&r| {
                main.get::<dna::ARegion>(r, 0).is_some_and(|r| i32::from(r.regiontype) == e::RGN_TYPE_CHANNELS)
            });
            if let Some(r) = channels {
                main.remlink(region_list_at(list), r);
                main.remove(r);
            }
        });
    }
    if !main.version_file_atleast(303, 6) {
        each_curves_sculpt_settings(main, |s| s.density_add_attempts = 100);
        for ob in main.ids(*b"OB") {
            main.modify::<dna::Object>(ob, 0, |o| {
                if i32::from(o.r#type) == e::OB_CURVES {
                    o.dtx &= !(e::OB_DRAWBOUNDOX as i16);
                }
            });
        }
    }
}

fn do_versions_304_306(main: &mut Main<'_>) {
    if !main.version_file_atleast(304, 1) {
        if !main.file_has("ImageTile", "gen_x") {
            for im in main.ids(*b"IM") {
                let Some(image) = main.get::<dna::Image>(im, 0) else { continue };
                for tile in main.list(im, image.tiles.first_) {
                    main.modify::<dna::ImageTile>(tile, 0, |t| {
                        (t.gen_x, t.gen_y) = (image.gen_x, image.gen_y);
                        (t.gen_type, t.gen_flag, t.gen_depth) = (image.gen_type, image.gen_flag, image.gen_depth);
                        t.gen_color = image.gen_color;
                    });
                }
            }
        }
        v300_nodes::mix_rgb(main);
        super::mesh::positive_face_sets(main);
        each_space::<dna::SpaceImage>(main, |s| s.custom_grid_subdiv = [10, 10]);
    }
    if !main.version_file_atleast(304, 2) {
        each_brush(main, |b| b.automasking_cavity_factor = 0.5);
    }
    if !main.version_file_atleast(304, 3) {
        each_space::<dna::View3D>(main, |v| {
            v.flag2 |= e::V3D_SHOW_VIEWER;
            v.overlay.flag |= e::V3D_OVERLAY_VIEWER_ATTRIBUTE;
            v.overlay.viewer_attribute_opacity = 1.0;
        });
        each_space::<dna::SpaceImage>(main, |s| {
            if s.flag & e::SI_FLAG_UNUSED_18 != 0 {
                s.grid_shape_source = e::SI_GRID_SHAPE_FIXED as _;
                s.flag &= !e::SI_FLAG_UNUSED_18;
            }
        });
        v300_nodes::set_idnames(main, &[(e::GEO_NODE_OFFSET_POINT_IN_CURVE, "GeometryNodeOffsetPointInCurve")]);
    }
    if !main.version_file_atleast(304, 4) {
        each_brush(main, |b| b.automasking_cavity_factor = 1.0);
    }
    if !main.version_file_atleast(304, 5) {
        let sync = e::V2D_VIEWSYNC_AREA_VERTICAL as i16;
        regions_in::<dna::SpaceSeq>(main, e::RGN_TYPE_TOOLS, |r| r.v2d.flag &= !sync);
        regions_in::<dna::SpaceSeq>(main, e::RGN_TYPE_CHANNELS, |r| r.v2d.flag |= sync);
    }
    if !main.version_file_atleast(304, 6) {
        v300_nodes::sample_all_curves(main);
    }
    if !main.version_file_atleast(305, 2) {
        for mc in main.ids(*b"MC") {
            main.modify::<dna::MovieClip>(mc, 0, |c| {
                let center = c.lastsize.map(|v| v as f32 / 2.0);
                let cam = &mut c.tracking.camera;
                cam.principal_point = [
                    (cam.principal_legacy[0] - center[0]) / center[0],
                    (cam.principal_legacy[1] - center[1]) / center[1],
                ];
            });
        }
    }
    if !main.version_file_atleast(305, 4) {
        v300_nodes::rename(main, e::GEO_NODE_COLLECTION_INFO, "Geometry", "Instances");
        if !main.file_has("Image", "seam_margin") {
            for im in main.ids(*b"IM") {
                main.modify::<dna::Image>(im, 0, |i| i.seam_margin = 8);
            }
        }
        v300_nodes::primitive_uv_maps(main);
    }
    if !main.version_file_atleast(305, 6) {
        each_space::<dna::View3D>(main, |v| {
            v.overlay.flag |= e::V3D_OVERLAY_SCULPT_SHOW_MASK | e::V3D_OVERLAY_SCULPT_SHOW_FACE_SETS;
        });
    }
    if !main.version_file_atleast(305, 7) {
        for la in main.ids(*b"LA") {
            main.modify::<dna::Light>(la, 0, |l| l.radius = l.area_size);
        }
        if !main.file_has("BuildGpencilModifierData", "speed_fac")
            || !main.file_has("BuildGpencilModifierData", "speed_maxgap")
        {
            each_gp_modifier::<dna::BuildGpencilModifierData>(main, |m| (m.speed_fac, m.speed_maxgap) = (1.2, 0.5));
        }
    }
    if !main.version_file_atleast(305, 8) {
        curve_selection(main);
        inverted_multi_armatures(main);
    }
    if !main.version_file_atleast(305, 9) {
        for tree in super::nodes::trees_of(main, e::NTREE_GEOMETRY) {
            for node in tree.nodes_of(main, e::GEO_NODE_DISTRIBUTE_POINTS_ON_FACES) {
                main.modify::<dna::bNode>(node, 0, |n| n.custom2 = 1);
            }
        }
    }
    if !main.version_file_atleast(305, 10) {
        each_asset_params(main, false, |p| {
            if i32::from(p.import_method) == e::FILE_ASSET_IMPORT_APPEND_REUSE {
                p.import_method = e::FILE_ASSET_IMPORT_FOLLOW_PREFS as _;
            }
        });
        if !main.file_has("SceneEEVEE", "shadow_pool_size") {
            each_scene(main, |s| {
                s.eevee.flag |= e::SCE_EEVEE_SHADOW_ENABLED;
                s.eevee.shadow_pool_size = 512;
            });
        }
        each_space::<dna::View3D>(main, |v| {
            v.overlay.flag |= e::V3D_OVERLAY_SCULPT_CURVES_CAGE;
            v.overlay.sculpt_curves_cage_opacity = 0.5;
        });
        for br in main.ids(*b"BR") {
            let Some(b) = main.get::<dna::Brush>(br, 0) else { continue };
            let Some(s) = main.resolve(br, b.curves_sculpt_settings) else { continue };
            let settings = main.get::<dna::BrushCurvesSculptSettings>(s, 0);
            if i32::from(b.ob_mode) == e::OB_MODE_SCULPT_CURVES
                && settings.is_some_and(|s| s.curve_parameter_falloff.is_null())
            {
                let curve = line_curve(main, br, true, |_| {});
                main.modify::<dna::BrushCurvesSculptSettings>(s, 0, |s| s.curve_parameter_falloff = curve);
            }
        }
    }
    if !main.version_file_atleast(306, 3) {
        if !main.file_has("View3DOverlay", "retopology_offset") {
            each_space::<dna::View3D>(main, |v| v.overlay.retopology_offset = 0.2);
        }
        each_strip(main, |main, _, s, strip| {
            if strip.len == 1 && (strip.r#type as i32 == e::STRIP_TYPE_IMAGE || effect_inputs(strip.r#type as i32) == 0)
            {
                main.modify::<dna::Strip>(s, 0, |s| s.flag |= e::SEQ_SINGLE_FRAME_CONTENT as u32);
            }
        });
        v300_nodes::extrude_smooth(main);
    }
    if !main.version_file_atleast(306, 5) {
        missing_regions(main);
        curves_tools(main);
    }
    if !main.version_file_atleast(306, 7) {
        for ac in main.ids(*b"AC") {
            for f in super::anim::all_fcurves(main, ac) {
                let Some(curve) = main.get::<dna::FCurve>(f, 0) else { continue };
                name_modifiers(main, ac, curve.modifiers.first_);
            }
        }
    }
    if !main.version_file_atleast(306, 8) {
        for ob in main.ids(*b"OB") {
            main.modify::<dna::Object>(ob, 0, |o| o.flag |= e::OB_FLAG_USE_SIMULATION_CACHE as i16);
        }
    }
    if !main.version_file_atleast(306, 9) {
        each_strip(main, |main, _, s, strip| {
            if strip.r#type as i32 != e::STRIP_TYPE_SOUND || strip.speed_factor != 0.0 {
                return;
            }
            // These strips broke while loading; they play at their own speed again.
            main.modify::<dna::Strip>(s, 0, |s| {
                s.speed_factor = 1.0;
                s.retiming_keys = Ptr::NULL;
                s.retiming_keys_num = 0;
                s.startofs = s.startofs.max(0.0);
            });
        });
        each_space::<dna::SpaceAction>(main, |s| s.cache_display |= e::TIME_CACHE_SIMULATION_NODES as u16);
        for ob in main.ids(*b"OB") {
            let pose = main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.pose));
            let Some(pose) = pose.and_then(|b| main.get::<dna::bPose>(b, 0)) else { continue };
            if pose.iksolver == e::IKSOLVER_ITASC
                && let Some(b) = main.resolve(ob, pose.ikparam)
            {
                main.modify::<dna::bItasc>(b, 0, |i| i.flag |= e::ITASC_TRANSLATE_ROOT_BONES as i16);
            }
        }
    }
    if !main.version_file_atleast(306, 10) {
        each_tool_settings(main, |t| {
            t.snap_mode_tools = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 4) | (1 << 5);
            t.plane_axis = 2;
        });
    }
    if !main.version_file_atleast(306, 11) {
        v300_data::override_nla_frames(main);
        regions_in::<dna::SpaceClip>(main, e::RGN_TYPE_WINDOW, |r| r.flag &= !(e::RGN_FLAG_HIDDEN as i16));
        regions_in::<dna::SpaceClip>(main, e::RGN_TYPE_TOOLS, |r| {
            r.alignment = e::RGN_ALIGN_LEFT as i16;
            if i32::from(r.flag) & e::RGN_FLAG_HIDDEN_BY_USER == 0 {
                r.flag &= !(e::RGN_FLAG_HIDDEN as i16);
            }
        });
        for tree in super::nodes::trees_of(main, e::NTREE_COMPOSIT) {
            use super::nodes::InOut::{In, Out};
            tree.rename_sockets(main, e::CMP_NODE_LENSDIST, &[In, Out], &[("Distort", "Distortion")]);
        }
    }
    // For files of every version, as in the original.
    each_tool_settings(main, |t| {
        t.uvcalc_iterations = 10;
        t.uvcalc_weight_factor = 1.0;
        dna::set_str(&mut t.uvcalc_weight_group, "uv_importance");
    });
}

/// How many strips an effect takes (`effect_get_num_inputs`), 0 for other strips.
fn effect_inputs(strip_type: i32) -> i32 {
    match strip_type {
        e::STRIP_TYPE_CROSS
        | e::STRIP_TYPE_ADD
        | e::STRIP_TYPE_SUB
        | e::STRIP_TYPE_ALPHAOVER
        | e::STRIP_TYPE_ALPHAUNDER
        | e::STRIP_TYPE_GAMCROSS
        | e::STRIP_TYPE_MUL
        | e::STRIP_TYPE_WIPE
        | e::STRIP_TYPE_COLORMIX
        | e::STRIP_TYPE_COMPOSITOR => 2,
        e::STRIP_TYPE_GLOW | e::STRIP_TYPE_SPEED | e::STRIP_TYPE_GAUSSIAN_BLUR => 1,
        _ => 0,
    }
}

fn each_workspace(main: &mut Main<'_>, f: impl Fn(&mut dna::WorkSpace)) {
    for ws in main.ids(*b"WS") {
        main.modify::<dna::WorkSpace>(ws, 0, &f);
    }
}

fn each_pose_channel(main: &mut Main<'_>, f: impl Fn(&mut dna::bPoseChannel)) {
    for ob in main.ids(*b"OB") {
        for p in pose_channels(main, ob) {
            main.modify::<dna::bPoseChannel>(p, 0, &f);
        }
    }
}

fn each_strip_transform(main: &mut Main<'_>, f: impl Fn(&mut dna::StripTransform)) {
    each_strip(main, |main, sc, _, strip| {
        let data = main.resolve(sc, strip.data).and_then(|b| main.get::<dna::StripData>(b, 0));
        if let Some(b) = data.and_then(|d| main.resolve(sc, d.transform)) {
            main.modify::<dna::StripTransform>(b, 0, &f);
        }
    });
}

/// Runs `f` on every editor: its screen, its block and where its regions are.
pub(super) fn each_editor(main: &mut Main<'_>, mut f: impl FnMut(&mut Main<'_>, usize, usize, RegionList)) {
    for sr in main.ids(*b"SN") {
        let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
        for area in main.list(sr, screen.areabase.first_) {
            let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
            for (n, space) in main.list(sr, a.spacedata.first_).into_iter().enumerate() {
                f(main, sr, space, if n == 0 { RegionList::Area(area) } else { RegionList::Space(space) });
            }
        }
    }
}

/// The list a [`RegionList`] names.
pub(super) fn region_list_at(list: RegionList) -> ListAt {
    match list {
        RegionList::Area(block) => ListAt { block, offset: offset_of!(dna::ScrArea, regionbase) },
        RegionList::Space(block) => ListAt { block, offset: offset_of!(dna::SpaceLink, regionbase) },
    }
}

/// `do_version_bones_bbone_len_scale` and `do_version_bbone_len_scale_fcurve_fix` (3.0.4): scales
/// of bendy bones have three axes.
fn bbone_scales(main: &mut Main<'_>) {
    for ar in main.ids(*b"AR") {
        for b in bones(main, ar) {
            main.modify::<dna::Bone>(b, 0, |b| {
                if b.flag & e::BONE_ADD_PARENT_END_ROLL != 0 {
                    b.bbone_flag |= e::BBONE_ADD_PARENT_END_ROLL;
                }
                b.scale_in = [b.scale_in_x, 1.0, b.scale_in_z];
                b.scale_out = [b.scale_out_x, 1.0, b.scale_out_z];
            });
        }
    }
    each_pose_channel(main, |p| {
        p.scale_in = [p.scale_in_x, 1.0, p.scale_in_z];
        p.scale_out = [p.scale_out_x, 1.0, p.scale_out_z];
    });
    let mut curves = Vec::new();
    for ac in main.ids(*b"AC") {
        curves.extend(super::anim::all_fcurves(main, ac).into_iter().map(|f| (ac, f)));
    }
    for id in animated_ids(main) {
        let adt = animdata(main, id).and_then(|b| main.get::<dna::AnimData>(b, 0));
        curves
            .extend(adt.map(|a| main.list(id.0, a.drivers.first_)).unwrap_or_default().into_iter().map(|f| (id.0, f)));
    }
    for (owner, f) in curves {
        let Some(curve) = main.get::<dna::FCurve>(f, 0) else { continue };
        for (_, path, _) in driver_targets_of(main, owner, &curve) {
            if let Some((new, index)) = bbone_path(&dna::str_of(main.data(path))) {
                let new = index.map_or(new.clone(), |i| format!("{new}[{i}]"));
                set_string(main, path, &new);
            }
        }
        if let Some(b) = main.resolve(owner, curve.rna_path_ptr)
            && let Some((new, index)) = bbone_path(&dna::str_of(main.data(b)))
        {
            set_string(main, b, &new);
            if let Some(i) = index {
                main.modify::<dna::FCurve>(f, 0, |f| f.array_index = i);
            }
        }
    }
}

/// `replace_bbone_len_scale_rnapath`: the new path, and the index in the array it now names.
fn bbone_path(old: &str) -> Option<(String, Option<i32>)> {
    let head = old.get(..old.len().checked_sub(1)?)?;
    if old.ends_with(".bbone_curveiny") || old.ends_with(".bbone_curveouty") {
        return Some((format!("{head}z"), None));
    }
    let scale = [".bbone_scaleinx", ".bbone_scaleiny", ".bbone_scaleoutx", ".bbone_scaleouty"];
    scale.iter().any(|s| old.ends_with(s)).then(|| (head.to_owned(), Some(if old.ends_with('y') { 2 } else { 0 })))
}

/// The targets of an F-curve's driver: the variable's block, the block of the path, the index.
fn driver_targets_of(main: &Main<'_>, owner: usize, curve: &dna::FCurve) -> Vec<(usize, usize, usize)> {
    let driver = main.resolve(owner, curve.driver).and_then(|b| main.get::<dna::ChannelDriver>(b, 0));
    let mut out = Vec::new();
    for v in driver.map(|d| main.list(owner, d.variables.first_)).unwrap_or_default() {
        let Some(var) = main.get::<dna::DriverVar>(v, 0) else { continue };
        for (k, t) in var.targets.iter().enumerate().take(usize::try_from(var.num_targets).unwrap_or(0)) {
            if let Some(p) = main.resolve(owner, t.rna_path) {
                out.push((v, p, k));
            }
        }
    }
    out
}

/// `action_groups_reconstruct` (3.0.9): the curves of each group follow each other in the action's
/// list, the ungrouped ones come last.
fn group_curves(main: &mut Main<'_>, ac: usize) {
    let at = ListAt { block: ac, offset: offset_of!(dna::bAction, curves) };
    let Some(action) = main.get::<dna::bAction>(ac, 0) else { return };
    let curves = main.list_at(at);
    if curves.is_empty() {
        return;
    }
    let group_of = |main: &Main<'_>, f: usize| main.get::<dna::FCurve>(f, 0).and_then(|f| main.resolve(ac, f.grp));
    let mut order = Vec::new();
    for g in main.list(ac, action.groups.first_) {
        let own: Vec<usize> = curves.iter().copied().filter(|&f| group_of(main, f) == Some(g)).collect();
        let (first_, last_) =
            (own.first().map_or(Ptr::NULL, |&f| main.address(f)), own.last().map_or(Ptr::NULL, |&f| main.address(f)));
        main.modify::<dna::bActionGroup>(g, 0, |g| g.channels = dna::ListBase { first_, last_ });
        order.extend(own);
    }
    order.extend(curves.iter().copied().filter(|&f| group_of(main, f).is_none()));
    main.set_list(at, &order);
}

/// 3.0.13: Surface Deform modifiers name the vertex each binding is for.
fn surface_deform_vertices(main: &mut Main<'_>) {
    for ob in main.ids(*b"OB") {
        for md in modifiers(main, ob) {
            let Some(m) = main.get::<dna::SurfaceDeformModifierData>(md, 0) else { continue };
            let Some(verts) = main.resolve(ob, m.verts).filter(|_| m.bind_verts_num != 0) else { continue };
            main.modify::<dna::SurfaceDeformModifierData>(md, 0, |m| m.mesh_verts_num = m.bind_verts_num);
            for i in 0..usize::try_from(m.bind_verts_num).unwrap_or(0) {
                main.modify::<dna::SDefVert>(verts, i, |v| v.vertex_idx = i as i32);
            }
        }
    }
}

/// `BKE_main_id_repair_duplicate_names_listbase`.
pub(super) fn unique_names(main: &mut Main<'_>, code: [u8; 2]) {
    let mut taken: Vec<String> = Vec::new();
    for id in main.ids(code) {
        let Some(head) = super::strips::head::<dna::ID>(main, id) else { continue };
        let name = dna::str_of(&head.name).get(2..).unwrap_or_default().to_owned();
        let new = attributes::unique_name(&taken, &name);
        if new != name {
            let full = format!("{}{new}", String::from_utf8_lossy(&code));
            super::strips::modify_head::<dna::ID>(main, id, |i| dna::set_str(&mut i.name, &full));
        }
        taken.push(new);
    }
}

/// 3.0.17: Cycles' ray visibility, holdouts and shadow catchers are settings of objects.
fn cycles_visibility(main: &mut Main<'_>) {
    for ob in main.ids(*b"OB") {
        let mut flag = 0;
        if let Some(g) = idprop::cycles_visibility(main, ob) {
            for (name, hide) in [
                ("camera", e::OB_HIDE_CAMERA),
                ("diffuse", e::OB_HIDE_DIFFUSE),
                ("glossy", e::OB_HIDE_GLOSSY),
                ("transmission", e::OB_HIDE_TRANSMISSION),
                ("scatter", e::OB_HIDE_VOLUME_SCATTER),
                ("shadow", e::OB_HIDE_SHADOW),
            ] {
                if !idprop::bool_or(main, g, name, true) {
                    flag |= hide;
                }
            }
        }
        if let Some(g) = idprop::cycles(main, ob) {
            for (name, set) in [("is_holdout", e::OB_HOLDOUT), ("is_shadow_catcher", e::OB_SHADOW_CATCHER)] {
                if idprop::bool_or(main, g, name, false) {
                    flag |= set;
                }
            }
        }
        main.modify::<dna::Object>(ob, 0, |o| {
            if i32::from(o.r#type) == e::OB_LAMP {
                flag |= e::OB_HIDE_CAMERA | e::OB_SHADOW_CATCHER;
            }
            o.visibility_flag &= e::OB_HIDE_VIEWPORT | e::OB_HIDE_SELECT | e::OB_HIDE_RENDER;
            o.visibility_flag |= flag;
        });
    }
}

/// 3.0.31: headers come before tool headers.
fn tool_header_after_header(main: &mut Main<'_>) {
    each_editor(main, |main, sr, _, list| {
        let mut regions = region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default();
        let last = |main: &Main<'_>, kind: i32| {
            regions
                .iter()
                .rposition(|&r| main.get::<dna::ARegion>(r, 0).is_some_and(|r| i32::from(r.regiontype) == kind))
        };
        if let (Some(tool), Some(head)) = (last(main, e::RGN_TYPE_TOOL_HEADER), last(main, e::RGN_TYPE_HEADER))
            && head > tool
        {
            regions.swap(tool, head);
            main.set_list(region_list_at(list), &regions);
        }
    });
}

/// 3.2.6 and 3.2.10: settings of the Smear brushes, once for vertex colours.
fn smear_brushes(main: &mut Main<'_>) {
    each_brush(main, |b| {
        if i32::from(b.sculpt_brush_type) == e::SCULPT_BRUSH_TYPE_SMEAR {
            (b.alpha, b.spacing) = (1.0, 5);
            b.flag &= !(e::BRUSH_ALPHA_PRESSURE as u32 | e::BRUSH_SPACE_ATTEN as u32);
            b.curve_distance_falloff_preset = e::BRUSH_CURVE_SPHERE;
        }
    });
}

/// 3.2.9: the sequencer's channels have names and a region.
fn sequencer_channels(main: &mut Main<'_>) {
    let sync = e::V2D_VIEWSYNC_AREA_VERTICAL as i16;
    each_editor(main, |main, sr, space, list| {
        let Some(view) = main.get::<dna::SpaceSeq>(space, 0).map(|s| i32::from(s.view)) else { return };
        if matches!(view, e::SEQ_VIEW_PREVIEW | e::SEQ_VIEW_SEQUENCE_PREVIEW) {
            return;
        }
        let new = add_region_if_not_found(main, sr, list, e::RGN_TYPE_CHANNELS as i16, e::RGN_TYPE_TOOLS as i16);
        if let Some(r) = new {
            main.modify::<dna::ARegion>(r, 0, |r| {
                r.alignment = e::RGN_ALIGN_LEFT as i16;
                r.v2d.flag |= sync;
            });
        }
        for r in region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default() {
            if main.get::<dna::ARegion>(r, 0).is_some_and(|r| i32::from(r.regiontype) == e::RGN_TYPE_WINDOW) {
                main.modify::<dna::ARegion>(r, 0, |r| r.v2d.flag |= sync);
                break;
            }
        }
    });
    for sc in main.ids(*b"SC") {
        if let Some(ed) = super::strips::editing(main, sc) {
            add_channels(main, sc, ListAt { block: ed, offset: offset_of!(dna::Editing, channels) });
        }
    }
    each_strip(main, |main, sc, s, strip| {
        if strip.r#type as i32 == e::STRIP_TYPE_META {
            add_channels(main, sc, ListAt { block: s, offset: offset_of!(dna::Strip, channels) });
        }
    });
}

/// `seq::channels_ensure`.
fn add_channels(main: &mut Main<'_>, sc: usize, at: ListAt) {
    for k in 0..=128 {
        let mut c = dna::SeqTimelineChannel::zeroed();
        dna::set_str(&mut c.name, &format!("Channel {k}"));
        c.index = k;
        let b = main.add_struct(sc, &c);
        main.addtail(at, b);
    }
}

/// 3.5.8: the two attributes for the selection of curves became one, which is always on.
fn curve_selection(main: &mut Main<'_>) {
    for cv in main.ids(*b"CV") {
        // `CV_SCULPT_SELECTION_ENABLED`.
        main.modify::<dna::Curves>(cv, 0, |c| c.flag &= !(1 << 1));
        for old in [".selection_point_float", ".selection_curve_float"] {
            let Some(c) = main.get::<dna::Curves>(cv, 0) else { continue };
            attributes::rename_attribute(main, cv, &c.geometry.attribute_storage, old, ".selection");
            for layers in [c.geometry.point_data.layers, c.geometry.curve_data_legacy.layers] {
                let Some(b) = main.resolve(cv, layers) else { continue };
                for k in 0..main.get_all::<dna::CustomDataLayer>(b).len() {
                    main.modify::<dna::CustomDataLayer>(b, k, |l| {
                        if dna::str_of(&l.name) == old {
                            dna::set_str(&mut l.name, ".selection");
                        }
                    });
                }
            }
        }
    }
}

/// 3.5.8: an Armature modifier that mixes with the one before it had its vertex group inverted.
fn inverted_multi_armatures(main: &mut Main<'_>) {
    let on = (e::eModifierMode_Realtime | e::eModifierMode_Render) as u32;
    for ob in main.ids(*b"OB") {
        let mut after_armature = false;
        for md in modifiers(main, ob) {
            let Some(head) = super::strips::head::<dna::ModifierData>(main, md) else { continue };
            match head.r#type {
                e::eModifierType_Armature => {
                    main.modify::<dna::ArmatureModifierData>(md, 0, |a| {
                        if a.multi == 0 {
                            after_armature = false;
                        } else if after_armature && a.defgrp_name[0] != 0 {
                            a.deformflag ^= e::ARM_DEF_INVERT_VGROUP as i16;
                        }
                    });
                    if head.mode & on != 0 {
                        after_armature = true;
                    }
                }
                e::eModifierType_Lattice | e::eModifierType_MeshDeform => after_armature = head.mode & on != 0,
                _ => after_armature = false,
            }
        }
    }
}

/// `version_ensure_missing_regions` and what follows it (3.6.5).
fn missing_regions(main: &mut Main<'_>) {
    let hidden = e::RGN_FLAG_HIDDEN as i16;
    let [ui, exec, tool_props, tools, window, channels, preview] = [
        e::RGN_TYPE_UI,
        e::RGN_TYPE_EXECUTE,
        e::RGN_TYPE_TOOL_PROPS,
        e::RGN_TYPE_TOOLS,
        e::RGN_TYPE_WINDOW,
        e::RGN_TYPE_CHANNELS,
        e::RGN_TYPE_PREVIEW,
    ];
    let dynamic = e::RGN_FLAG_DYNAMIC_SIZE as i16;
    add_regions::<dna::SpaceFile>(main, ui, tools, |r| {
        r.alignment = e::RGN_ALIGN_TOP as i16;
        r.flag |= dynamic;
    });
    add_regions::<dna::SpaceFile>(main, exec, ui, |r| {
        (r.alignment, r.flag) = (e::RGN_ALIGN_BOTTOM as i16, dynamic);
    });
    add_regions::<dna::SpaceFile>(main, tool_props, exec, |r| {
        (r.alignment, r.flag) = (e::RGN_ALIGN_RIGHT as i16, hidden);
    });
    add_regions::<dna::SpaceClip>(main, ui, e::RGN_TYPE_HEADER, |_| {});
    add_regions::<dna::SpaceClip>(main, channels, ui, |_| {});
    add_regions::<dna::SpaceClip>(main, preview, window, |_| {});
    regions_in::<dna::SpaceClip>(main, ui, |r| {
        r.alignment = e::RGN_ALIGN_RIGHT as i16;
        r.flag &= !hidden;
    });
    regions_in::<dna::SpaceClip>(main, channels, |r| {
        r.alignment = e::RGN_ALIGN_LEFT as i16;
        r.flag &= !hidden;
        r.v2d.scroll = e::V2D_SCROLL_BOTTOM as i16;
        r.v2d.flag = e::V2D_VIEWSYNC_AREA_VERTICAL as i16;
    });
    regions_in::<dna::SpaceClip>(main, preview, |r| r.flag &= !hidden);
    add_regions::<dna::SpaceSeq>(main, channels, tools, |_| {});
    add_regions::<dna::SpaceSeq>(main, preview, channels, |_| {});
    regions_in::<dna::SpaceSeq>(main, preview, |r| {
        // `sequencer_init_preview_region`.
        let v = &mut r.v2d;
        v.keepzoom = (e::V2D_KEEPASPECT | e::V2D_KEEPZOOM | e::V2D_LIMITZOOM) as i16;
        (v.minzoom, v.maxzoom) = (0.001, 1000.0);
        v.tot = dna::rctf { xmin: -960.0, xmax: 960.0, ymin: -540.0, ymax: 540.0 };
        (v.min, v.max) = ([0.0; 2], [12000.0; 2]);
        v.cur = v.tot;
        v.align = e::V2D_ALIGN_FREE as i16;
        v.keeptot = e::V2D_KEEPTOT_FREE as i16;
        r.flag &= !hidden;
        r.alignment = e::RGN_ALIGN_NONE as i16;
    });
    regions_in::<dna::SpaceSeq>(main, window, |r| {
        r.flag &= !hidden;
        r.alignment = e::RGN_ALIGN_NONE as i16;
    });
    regions_in::<dna::SpaceSeq>(main, channels, |r| r.alignment = e::RGN_ALIGN_LEFT as i16);
}

/// 3.6.5: the tools for sculpting curves got the names of their brushes.
fn curves_tools(main: &mut Main<'_>) {
    const NAMES: [(&str, &str); 11] = [
        ("selection_paint", "Paint Selection"),
        ("add", "Add"),
        ("delete", "Delete"),
        ("density", "Density"),
        ("comb", "Comb"),
        ("snake_hook", "Snake Hook"),
        ("grow_shrink", "Grow / Shrink"),
        ("pinch", "Pinch"),
        ("puff", "Puff"),
        ("smooth", "Comb"),
        ("slide", "Slide"),
    ];
    each_tool(main, |t| {
        if i32::from(t.space_type) != e::SPACE_VIEW3D || t.mode != e::CTX_MODE_SCULPT_CURVES {
            return;
        }
        let new = dna::str_of(&t.idname)
            .strip_prefix("builtin_brush.")
            .and_then(|s| NAMES.iter().find(|(old, _)| *old == s))
            .map(|(_, new)| format!("builtin_brush.{new}"));
        if let Some(n) = new {
            dna::set_str(&mut t.idname, &n);
        }
    });
    let brushes: Vec<(usize, String)> = main
        .ids(*b"BR")
        .into_iter()
        .filter_map(|b| main.get::<dna::Brush>(b, 0).map(|x| (b, dna::str_of(&x.id.name).into_owned())))
        .collect();
    // `do_versions_rename_id`: not when the new name is taken.
    if !brushes.iter().any(|(_, n)| n == "BRWeight Draw")
        && let Some((b, _)) = brushes.iter().find(|(_, n)| n == "BRDraw Weight")
    {
        main.modify::<dna::Brush>(*b, 0, |b| dna::set_str(&mut b.id.name, "BRWeight Draw"));
    }
}

/// `BKE_fmodifier_name_set(fcm, "")` (3.6.7): F-curve modifiers are named after their type.
fn name_modifiers(main: &mut Main<'_>, owner: usize, first: Ptr) {
    let mut names: Vec<String> = Vec::new();
    for m in main.list(owner, first) {
        let Some(fcm) = main.get::<dna::FModifier>(m, 0) else { continue };
        let base = match i32::from(fcm.r#type) {
            e::FMODIFIER_TYPE_GENERATOR => "Generator",
            e::FMODIFIER_TYPE_FN_GENERATOR => "Built-In Function",
            e::FMODIFIER_TYPE_ENVELOPE => "Envelope",
            e::FMODIFIER_TYPE_CYCLES => "Cycles",
            e::FMODIFIER_TYPE_NOISE => "Noise",
            e::FMODIFIER_TYPE_LIMITS => "Limits",
            e::FMODIFIER_TYPE_STEPPED => "Stepped",
            e::FMODIFIER_TYPE_SMOOTH => "Smooth",
            _ => "Modifier",
        };
        let name = attributes::unique_name(&names, base);
        main.modify::<dna::FModifier>(m, 0, |m| dna::set_str(&mut m.name, &name));
        names.push(name);
    }
}

/// `do_versions_after_linking_300`. Sorting linked IDs (3.0.3) is left to reading: it is their
/// order in memory.
pub(super) fn do_versions_after_linking_300(main: &mut Main<'_>) {
    if main.version_file_atleast(300, 0) && !main.version_file_atleast(300, 1) {
        keep_unused_texts(main);
    }
    if !main.version_file_atleast(300, 11) {
        vertex_groups_to_data(main);
    }
    if !main.version_file_atleast(300, 13) {
        v300_data::speed_effects(main);
    }
    if !main.version_file_atleast(300, 25) {
        super::anim::shift_socket_paths(
            main,
            e::NTREE_SHADER,
            |n| i32::from(n.type_legacy) == e::SH_NODE_BSDF_PRINCIPLED,
            4,
            2,
            25,
        );
    }
    if !main.version_file_atleast(300, 26) {
        each_tool_settings_at(main, |main, sc, ts| {
            let Some(t) = main.get::<dna::ToolSettings>(ts, 0) else { return };
            // Render results and viewers are no images to paint on.
            let paintable = |p: Ptr| {
                let image = main.resolve(sc, p).and_then(|b| main.get::<dna::Image>(b, 0));
                image.is_none_or(|i| !matches!(i32::from(i.r#type), e::IMA_TYPE_R_RESULT | e::IMA_TYPE_COMPOSITE))
            };
            let keep = [t.imapaint.canvas, t.imapaint.stencil, t.imapaint.clone].map(paintable);
            main.modify::<dna::ToolSettings>(ts, 0, |t| {
                let i = &mut t.imapaint;
                for (p, keep) in [&mut i.canvas, &mut i.stencil, &mut i.clone].into_iter().zip(keep) {
                    if !keep {
                        *p = Ptr::NULL;
                    }
                }
            });
        });
    }
    if !main.version_file_atleast(300, 28) {
        v300_nodes::realize_instances(main);
    }
    if !main.version_file_atleast(300, 30) {
        v300_data::custom_property_settings(main);
    }
    if !main.version_file_atleast(300, 32) {
        v300_nodes::switch_links(main);
    }
    if !main.version_file_atleast(300, 33) {
        for ob in main.ids(*b"OB") {
            let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
            if let Some((data, _, index)) = vertex_group_list(main, ob, &o)
                && main.data(data).get(index..index + 4) == Some(&[0; 4])
            {
                main.set_bytes(data, index, &i32::from(o.actdef).to_le_bytes());
            }
        }
    }
    if !main.version_file_atleast(300, 35) {
        v300_nodes::realize_modifiers(main);
    }
    if !main.version_file_atleast(300, 37) {
        v300_nodes::realize_before(main, e::GEO_NODE_BOUNDING_BOX, 0);
    }
    if !main.version_file_atleast(301, 6) {
        v300_data::driver_variable_names(main);
        v300_data::tiled_image_paths(main);
    }
    if !main.version_file_atleast(302, 14) {
        each_editor(main, |main, sr, space, list| {
            let Some(seq) = main.get::<dna::SpaceSeq>(space, 0) else { return };
            main.modify::<dna::SpaceSeq>(space, 0, |s| s.flag |= e::SEQ_CLAMP_VIEW);
            if matches!(i32::from(seq.view), e::SEQ_VIEW_PREVIEW | e::SEQ_VIEW_SEQUENCE_PREVIEW) {
                return;
            }
            for r in region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default() {
                if main.get::<dna::ARegion>(r, 0).is_some_and(|r| i32::from(r.regiontype) == e::RGN_TYPE_WINDOW) {
                    main.modify::<dna::ARegion>(r, 0, |r| {
                        r.v2d.cur.ymax = 8.5;
                        r.v2d.align &= !(e::V2D_ALIGN_NO_NEG_Y as i16);
                    });
                    break;
                }
            }
        });
    }
    if !main.version_file_atleast(303, 5) {
        v300_data::strip_speeds(main);
    }
    if !main.version_file_atleast(303, 6) {
        each_editor(main, |main, sr, space, list| {
            let mode = main.get::<dna::SpaceAction>(space, 0).map(|s| i32::from(s.mode));
            if mode.is_none_or(|m| m == e::SACTCONT_TIMELINE) {
                return;
            }
            for r in region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default() {
                if main.get::<dna::ARegion>(r, 0).is_some_and(|r| i32::from(r.regiontype) == e::RGN_TYPE_UI) {
                    main.modify::<dna::ARegion>(r, 0, |r| r.flag &= !(e::RGN_FLAG_HIDDEN as i16));
                    break;
                }
            }
        });
    }
    if !main.version_file_atleast(304, 1) {
        v300_nodes::transfer_attribute(main);
    }
    if !main.version_file_atleast(306, 13) {
        for id in animated_ids(main) {
            hold_action(main, id);
        }
    }
}

/// `version_nla_action_strip_hold` (3.6.13): an action on top of NLA strips holds both ways.
fn hold_action(main: &mut Main<'_>, id: IdAt) {
    let Some(b) = animdata(main, id) else { return };
    let Some(adt) = main.get::<dna::AnimData>(b, 0) else { return };
    if adt.action.is_null() || i32::from(adt.act_extendmode) != e::NLASTRIP_EXTEND_HOLD_FORWARD {
        return;
    }
    let has_strips = all_nla_tracks(main, id)
        .into_iter()
        .any(|t| main.get::<dna::NlaTrack>(t, 0).is_some_and(|t| !t.strips.first_.is_null()));
    if has_strips {
        main.modify::<dna::AnimData>(b, 0, |a| a.act_extendmode = e::NLASTRIP_EXTEND_HOLD as i16);
    }
}

/// Runs `f` on every scene with the block of its tool settings.
fn each_tool_settings_at(main: &mut Main<'_>, f: impl Fn(&mut Main<'_>, usize, usize)) {
    for sc in main.ids(*b"SC") {
        if let Some(b) = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.toolsettings)) {
            f(main, sc, b);
        }
    }
}

/// `BKE_object_defgroup_list_mutable`: the data of an object that keeps vertex groups, and where in
/// it the list and the active index are.
fn vertex_group_list(main: &Main<'_>, ob: usize, o: &dna::Object) -> Option<(usize, usize, usize)> {
    let data = main.resolve(ob, o.data)?;
    if main.get::<dna::Mesh>(data, 0).is_some() {
        Some((data, offset_of!(dna::Mesh, vertex_group_names), offset_of!(dna::Mesh, vertex_group_active_index)))
    } else if main.get::<dna::Lattice>(data, 0).is_some() {
        Some((data, offset_of!(dna::Lattice, vertex_group_names), offset_of!(dna::Lattice, vertex_group_active_index)))
    } else if main.get::<dna::bGPdata>(data, 0).is_some() {
        Some((data, offset_of!(dna::bGPdata, vertex_group_names), offset_of!(dna::bGPdata, vertex_group_active_index)))
    } else {
        None
    }
}

/// `move_vertex_group_names_to_object_data` (3.0.11): the names of vertex groups are the mesh's,
/// not the object's; of objects that share one, those of the object with the most.
fn vertex_groups_to_data(main: &mut Main<'_>) {
    for ob in main.ids(*b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
        let Some((data, list, index)) = vertex_group_list(main, ob, &o) else { continue };
        let at = ListAt { block: data, offset: list };
        let old = main.list(ob, o.defbase.first_);
        let there = main.list_at(at);
        if old.len() >= there.len() {
            for b in there {
                main.remove(b);
            }
            let groups: Vec<dna::bDeformGroup> =
                old.iter().filter_map(|&b| main.get::<dna::bDeformGroup>(b, 0)).collect();
            let new: Vec<usize> = groups.iter().map(|g| main.add_struct(data, g)).collect();
            main.set_list(at, &new);
            main.set_bytes(data, index, &i32::from(o.actdef).to_le_bytes());
        }
        for b in old {
            main.remove(b);
        }
        main.modify::<dna::Object>(ob, 0, |o| {
            o.defbase = dna::ListBase { first_: Ptr::NULL, last_: Ptr::NULL };
        });
    }
}
