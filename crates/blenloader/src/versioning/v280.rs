// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_280.cc (v5.3.1), with what it uses of
// source/blender/blenkernel/intern (paint.cc, curveprofile.cc).

//! The steps for files of 2.80 and later: 2.80 was released as 2.80.75, and what comes before it in
//! the original, for 2.79 and the development of 2.80, is not ported.

use super::anim::{all_fcurves, animated_ids, animdata, path_block, set_string};
use super::common::*;
use super::enums as e;
use super::nodes::trees_of;
use super::strips::{each_modifier_of, head, modify_head};
use super::{v280_nodes, v300};
use crate::bmain::Main;
use blenlib::math_color::srgb_to_linearrgb_v3;
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{DnaDefault, DnaStruct, Ptr};

/// Brushes for sculpting.
fn each_sculpt_brush(main: &mut Main<'_>, f: impl Fn(&mut dna::Brush)) {
    each_brush(main, |b| {
        if i32::from(b.ob_mode) & e::OB_MODE_SCULPT != 0 {
            f(b);
        }
    });
}

/// The struct a modifier points at (`ClothModifierData::sim_parms`).
fn each_cloth(main: &mut Main<'_>, f: impl Fn(&mut dna::ClothSimSettings)) {
    for ob in main.ids(*b"OB") {
        for md in modifiers(main, ob) {
            let settings = main.get::<dna::ClothModifierData>(md, 0).and_then(|m| main.resolve(ob, m.sim_parms));
            if let Some(b) = settings {
                main.modify::<dna::ClothSimSettings>(b, 0, &f);
            }
        }
    }
}

/// The type of a region.
fn region_type(main: &Main<'_>, r: usize) -> i32 {
    main.get::<dna::ARegion>(r, 0).map_or(-1, |r| i32::from(r.regiontype))
}

/// Puts a region of a list after its header.
fn move_after_header(main: &mut Main<'_>, sr: usize, list: RegionList, region: usize) {
    let at = v300::region_list_at(list);
    main.remlink(at, region);
    let header =
        main.list(sr, main.list_base(at).first_).into_iter().find(|&r| region_type(main, r) == e::RGN_TYPE_HEADER);
    main.insert_after(at, header, region);
}

/// `do_versions_rename_id`: not when the new name is taken.
fn rename_id(main: &mut Main<'_>, code: [u8; 2], old: &str, new: &str) {
    let named = |main: &Main<'_>, name: &str| {
        main.ids(code)
            .into_iter()
            .find(|&b| head::<dna::ID>(main, b).is_some_and(|i| dna::str_of(&i.name).get(2..) == Some(name)))
    };
    if named(main, new).is_none()
        && let Some(b) = named(main, old)
    {
        let full = format!("{}{new}", String::from_utf8_lossy(&code));
        modify_head::<dna::ID>(main, b, |i| dna::set_str(&mut i.name, &full));
    }
}

/// The tool headers of 3D views, image editors and sequencers, hidden where missing: for files of
/// every version, as in the original.
fn tool_headers(main: &mut Main<'_>) {
    let (hidden, by_user) = (e::RGN_FLAG_HIDDEN as i16, e::RGN_FLAG_HIDDEN_BY_USER as i16);
    v300::each_editor(main, |main, sr, space, list| {
        let kind = space_link_of(main, space).map_or(-1, |s| i32::from(s.spacetype));
        if !matches!(kind, e::SPACE_VIEW3D | e::SPACE_IMAGE | e::SPACE_SEQ) {
            return;
        }
        let regions = region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default();
        let find = |main: &Main<'_>, kind: i32| regions.iter().position(|&r| region_type(main, r) == kind);
        let tool = find(main, e::RGN_TYPE_TOOL_HEADER).and_then(|k| regions.get(k)).copied();
        let tool = tool.unwrap_or_else(|| {
            let mut r = dna::ARegion::zeroed();
            (r.regiontype, r.alignment) = (e::RGN_TYPE_TOOL_HEADER as i16, e::RGN_ALIGN_TOP as i16);
            r.flag = hidden | by_user;
            let b = main.add_struct(sr, &r);
            // Before the header.
            let before = find(main, e::RGN_TYPE_HEADER).and_then(|k| k.checked_sub(1)).and_then(|k| regions.get(k));
            main.insert_after(v300::region_list_at(list), before.copied(), b);
            b
        });
        main.modify::<dna::ARegion>(tool, 0, |r| {
            r.flag = if r.flag & by_user != 0 { r.flag | hidden } else { r.flag & !hidden };
        });
    });
}

/// `blo_do_versions_280` from 2.81 on.
pub(super) fn do_versions_280(main: &mut Main<'_>) {
    tool_headers(main);
    if !main.version_file_atleast(280, 75) {
        main.miss("the steps of before 2.80's release (files of 2.79 and older, and of 2.80's development)");
        // Without the workspaces those steps make, the original reads windows that show none and
        // crashes (`BKE_workspace_active_screen_get` while it updates node trees).
        if main.ids(*b"WS").is_empty() && !main.ids(*b"WM").is_empty() {
            main.miss_dangerous("2.80 workspaces for the windows of files of 2.79 and older");
        }
    }
    if !main.version_file_atleast(283, 1) && !main.file_has("View3DOverlay", "gpencil_fade_layer") {
        each_space::<dna::View3D>(main, |v| v.overlay.gpencil_fade_layer = 0.5);
    }
    do_versions_281(main);
    do_versions_282_283(main);
    if !main.version_file_atleast(300, 39) {
        if !main.file_has("PartDeflect", "f_wind_factor") {
            wind_factors(main);
        }
        for wm in main.ids(*b"WM") {
            main.modify::<dna::wmWindowManager>(wm, 0, |w| {
                w.xr.session_settings.shading.flag |= e::V3D_SHADING_WORLD_ORIENTATION as i16;
            });
        }
    }
}

fn do_versions_281(main: &mut Main<'_>) {
    if !main.version_file_atleast(281, 1) {
        each_object_modifier::<dna::DataTransferModifierData>(main, |m| {
            if m.defgrp_name[0] != 0 {
                m.mix_factor = 1.0;
            }
        });
    }
    if !main.version_file_atleast(281, 3) {
        v300::regions_in::<dna::SpaceText>(main, e::RGN_TYPE_UI, |r| r.alignment = e::RGN_ALIGN_RIGHT as i16);
        each_space::<dna::SpaceOutliner>(main, |s| {
            s.sync_select_dirty |= e::WM_OUTLINER_SYNC_SELECT_FROM_ALL as u8;
            s.flag |= e::SO_SYNC_SELECT as i16;
        });
        for me in main.ids(*b"ME") {
            main.modify::<dna::Mesh>(me, 0, |m| {
                if m.remesh_voxel_size == 0.0 {
                    m.remesh_voxel_size = 0.1;
                }
            });
        }
        v280_nodes::vector_math_numbers(main);
    }
    if !main.version_file_atleast(281, 4) {
        for (owner, block) in node_trees(main) {
            if owner != block {
                main.modify::<dna::bNodeTree>(block, 0, |t| t.id.flag |= e::ID_FLAG_EMBEDDED_DATA as i16);
            }
        }
    }
    if !main.version_file_atleast(281, 5) {
        each_sculpt_brush(main, |b| {
            if b.normal_radius_factor == 0.0 {
                b.normal_radius_factor = 0.5;
            }
        });
        for sc in main.ids(*b"SC") {
            let collection = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.master_collection));
            if let Some(b) = collection {
                main.modify::<dna::Collection>(b, 0, |c| c.id.flag |= e::ID_FLAG_EMBEDDED_DATA as i16);
            }
        }
    }
    if !main.version_file_atleast(281, 6) {
        each_space::<dna::View3D>(main, |v| {
            v.shading.flag |= (e::V3D_SHADING_SCENE_LIGHTS_RENDER | e::V3D_SHADING_SCENE_WORLD_RENDER) as i16;
        });
    }
    if !main.version_file_atleast(281, 9) {
        file_browser_regions(main);
        if !main.file_has("Bone", "inherit_scale_mode") {
            for ar in main.ids(*b"AR") {
                for b in bones(main, ar) {
                    main.modify::<dna::Bone>(b, 0, |b| {
                        if b.flag & e::BONE_NO_SCALE != 0 {
                            b.inherit_scale_mode = e::BONE_INHERIT_SCALE_NONE_LEGACY as _;
                            b.flag &= !e::BONE_NO_SCALE;
                        }
                    });
                }
            }
        }
        if !main.file_has("bRotateLikeConstraint", "mix_mode") {
            each_constraint::<dna::bRotateLikeConstraint>(main, |c| {
                let offset = c.flag & e::ROTLIKE_OFFSET != 0;
                c.mix_mode = if offset { e::ROTLIKE_MIX_OFFSET } else { e::ROTLIKE_MIX_REPLACE } as _;
                c.flag &= !e::ROTLIKE_OFFSET;
            });
        }
        if !main.file_has("View3DShading", "studiolight_intensity") {
            each_space::<dna::View3D>(main, |v| v.shading.studiolight_intensity = 1.0);
        }
        each_sculpt_brush(main, |b| {
            if b.elastic_deform_volume_preservation == 0.0 {
                b.elastic_deform_volume_preservation = 0.5;
            }
        });
    }
    if !main.version_file_atleast(281, 10) {
        v280_nodes::musgrave_color(main);
    }
    if !main.version_file_atleast(281, 11) {
        v280_nodes::voronoi_features(main);
    }
    if !main.version_file_atleast(281, 15) {
        each_tool_settings(main, |t| {
            if t.snap_node_mode == 1 << 1 {
                t.snap_node_mode = e::SCE_SNAP_TO_GRID as _;
            }
        });
        if !main.file_has("LayerCollection", "local_collections_bits") {
            for sc in main.ids(*b"SC") {
                for b in main.scope(sc) {
                    main.modify::<dna::LayerCollection>(b, 0, |l| l.local_collections_bits = u16::MAX);
                }
            }
        }
        view_properties(main);
        file_browser_tools(main);
        each_sculpt_brush(main, |b| {
            if b.area_radius_factor == 0.0 {
                b.area_radius_factor = 0.5;
            }
        });
    }
}

fn do_versions_282_283(main: &mut Main<'_>) {
    if !main.version_file_atleast(282, 2) {
        extend_curves(main);
        for sr in main.ids(*b"SN") {
            let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
            for a in main.list(sr, screen.areabase.first_) {
                main.modify::<dna::ScrArea>(a, 0, |a| a.flag &= !(e::AREA_FLAG_UNUSED_6 as i16));
            }
        }
        for sc in main.ids(*b"SC") {
            let Some(ts) = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.toolsettings)) else {
                continue;
            };
            if main.get::<dna::ToolSettings>(ts, 0).is_some_and(|t| t.custom_bevel_profile_preset.is_null()) {
                let profile = line_profile(main, sc);
                main.modify::<dna::ToolSettings>(ts, 0, |t| t.custom_bevel_profile_preset = profile);
            }
        }
        for ob in main.ids(*b"OB") {
            for md in modifiers(main, ob) {
                if main.get::<dna::BevelModifierData>(md, 0).is_some_and(|m| m.custom_profile.is_null()) {
                    let profile = line_profile(main, ob);
                    main.modify::<dna::BevelModifierData>(md, 0, |m| m.custom_profile = profile);
                }
            }
        }
        let (dash, pose) = (!main.file_has("Brush", "dash_ratio"), !main.file_has("Brush", "pose_smooth_iterations"));
        each_brush(main, |b| {
            if dash {
                (b.dash_ratio, b.dash_samples) = (1.0, 20);
            }
            if pose {
                b.pose_smooth_iterations = 4;
            }
        });
        each_cloth(main, |c| c.pressure_factor = 1.0);
    }
    if !main.version_file_atleast(282, 3) {
        each_tool_settings(main, |t| {
            t.unified_paint_settings.flag &= !(e::UNIFIED_PAINT_FLAG_UNUSED_0 | e::UNIFIED_PAINT_FLAG_UNUSED_1);
        });
        if !main.file_has("View3DShading", "render_pass") {
            each_scene(main, |s| s.display.shading.render_pass = e::SCE_PASS_COMBINED);
            each_space::<dna::View3D>(main, |v| v.shading.render_pass = e::SCE_PASS_COMBINED);
        }
        each_space::<dna::SpaceSeq>(main, |s| s.flag |= e::SEQ_SHOW_MARKERS);
        each_space::<dna::SpaceAction>(main, |s| s.flag |= e::SACTION_SHOW_MARKERS as i16);
        each_space::<dna::SpaceGraph>(main, |s| s.flag |= e::SIPO_SHOW_MARKERS);
        each_space::<dna::SpaceNla>(main, |s| s.flag |= e::SNLA_SHOW_MARKERS as i16);
    }
    if !main.version_file_atleast(283, 3) {
        each_scene(main, |s| {
            let look = dna::str_of(&s.view_settings.look).into_owned();
            if let Some(l) = look.strip_prefix("Filmic - ").or_else(|| look.strip_prefix("Standard - ")) {
                dna::set_str(&mut s.view_settings.look, l);
            }
        });
        each_space_regions::<dna::SpaceSeq>(main, |main, sr, list| {
            let [tools, header] = [e::RGN_TYPE_TOOLS, e::RGN_TYPE_HEADER].map(|t| t as i16);
            if let Some(r) = add_region_if_not_found(main, sr, list, tools, header) {
                main.modify::<dna::ARegion>(r, 0, |r| {
                    (r.alignment, r.flag) = (e::RGN_ALIGN_LEFT as i16, e::RGN_FLAG_HIDDEN as i16);
                });
            }
        });
        each_cloth(main, |c| {
            (c.internal_tension, c.max_internal_tension) = (15.0, 15.0);
            (c.internal_compression, c.max_internal_compression) = (15.0, 15.0);
            c.internal_spring_max_diversion = std::f32::consts::FRAC_PI_4;
        });
        // It tests whether the file's `Image` had `tiles`; one that had them has no empty list.
        for im in main.ids(*b"IM") {
            if main.get::<dna::Image>(im, 0).is_none_or(|i| !i.tiles.first_.is_null()) {
                continue;
            }
            let mut tile = dna::ImageTile::zeroed();
            tile.tile_number = 1001;
            let ptr = main.add_data(im, &[tile]);
            main.modify::<dna::Image>(im, 0, |i| {
                i.tiles = dna::ListBase { first_: ptr, last_: ptr };
            });
        }
        each_space::<dna::SpaceImage>(main, |s| {
            if s.tile_grid_shape == [0, 0] {
                s.tile_grid_shape = [1, 1];
            }
        });
        let roundness = !main.file_has("Brush", "tip_roundness");
        each_brush(main, |b| {
            (b.add_col[3], b.sub_col[3]) = (0.9, 0.9);
            if b.pose_ik_segments == 0 {
                b.pose_ik_segments = 1;
            }
            let kind = i32::from(b.sculpt_brush_type);
            if kind == e::SCULPT_BRUSH_TYPE_POSE {
                b.flag2 |= e::BRUSH_POSE_IK_ANCHORED;
            }
            let sculpts = i32::from(b.ob_mode) & e::OB_MODE_SCULPT != 0;
            if roundness && sculpts && kind == e::SCULPT_BRUSH_TYPE_CLAY_STRIPS {
                b.tip_roundness = 0.18;
            }
        });
    }
    if !main.version_file_atleast(283, 5) {
        cache_constraints(main, e::CONSTRAINT_SPACE_LOCAL);
        if !main.file_has("UVWarpModifierData", "scale") {
            each_object_modifier::<dna::UVWarpModifierData>(main, |m| m.scale = [1.0; 2]);
        }
        if !main.file_has("View3DShading", "studiolight_blur") {
            each_space::<dna::View3D>(main, |v| v.shading.studiolight_blur = 0.5);
        }
    }
    if !main.version_file_atleast(283, 7) {
        if !main.file_has("View3DOverlay", "gpencil_vertex_paint_opacity") {
            each_space::<dna::View3D>(main, |v| v.overlay.gpencil_vertex_paint_opacity = 1.0);
        }
        if !main.file_has("ArrayGpencilModifierData", "seed") {
            grease_pencil_colors(main);
        }
    }
    if !main.version_file_atleast(283, 8) {
        if !main.file_has("View3DOverlay", "sculpt_mode_face_sets_opacity") {
            each_space::<dna::View3D>(main, |v| v.overlay.sculpt_mode_face_sets_opacity = 1.0);
        }
        cache_constraints(main, e::CONSTRAINT_SPACE_WORLD);
        if !main.file_has("Brush", "automasking_boundary_edges_propagation_steps") {
            each_brush(main, |b| b.automasking_boundary_edges_propagation_steps = 1);
        }
        if !main.file_has("CorrectiveSmoothModifierData", "scale") {
            each_object_modifier::<dna::CorrectiveSmoothModifierData>(main, |m| m.scale = 1.0);
        }
        super::mesh::default_face_set(main);
    }
    if !main.version_file_atleast(283, 11) {
        if !main.file_has("OceanModifierData", "fetch_jonswap") {
            each_object_modifier::<dna::OceanModifierData>(main, |m| m.fetch_jonswap = 120.0);
        }
        if !main.file_has_struct("XrSessionSettings") {
            for wm in main.ids(*b"WM") {
                main.modify::<dna::wmWindowManager>(wm, 0, |w| {
                    let s = &mut w.xr.session_settings;
                    let view = dna::View3D::dna_default();
                    s.shading = view.shading;
                    s.draw_flags = (e::V3D_OFSDRAW_SHOW_GRIDFLOOR | e::V3D_OFSDRAW_SHOW_ANNOTATION) as u8;
                    (s.clip_start, s.clip_end) = (view.clip_start, view.clip_end);
                    s.flag = e::XR_SESSION_USE_POSITION_TRACKING;
                });
            }
        }
        if !main.file_has("SurfaceDeformModifierData", "strength") {
            each_object_modifier::<dna::SurfaceDeformModifierData>(main, |m| m.strength = 1.0);
        }
    }
    if !main.version_file_atleast(283, 12) {
        each_space::<dna::SpaceSeq>(main, |s| s.flag |= e::SEQ_TIMELINE_SHOW_FCURVES);
        if !main.file_has("RemeshModifierData", "voxel_size") {
            each_object_modifier::<dna::RemeshModifierData>(main, |m| (m.voxel_size, m.adaptivity) = (0.1, 0.0));
        }
    }
    if !main.version_file_atleast(283, 14) {
        if !main.file_has("SolidifyModifierData", "merge_tolerance") {
            each_object_modifier::<dna::SolidifyModifierData>(main, |m| m.merge_tolerance = 0.0003);
        }
        for ob in main.ids(*b"OB") {
            let constraint = main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.rigidbody_constraint));
            if let Some(b) = constraint {
                main.modify::<dna::RigidBodyCon>(b, 0, |c| {
                    c.r#type = match c.r#type {
                        2 => e::RBC_TYPE_SLIDER as i16,
                        4 => e::RBC_TYPE_6DOF_SPRING as i16,
                        7 => e::RBC_TYPE_MOTOR as i16,
                        other => other,
                    };
                });
            }
        }
    }
    if !main.version_file_atleast(283, 15) {
        for ob in main.ids(*b"OB") {
            for md in modifiers(main, ob) {
                let domain = main.get::<dna::FluidModifierData>(md, 0).and_then(|m| main.resolve(ob, m.domain));
                if let Some(b) = domain {
                    main.modify::<dna::FluidDomainSettings>(b, 0, |d| d.gravity = d.gravity.map(|g| g * 9.81));
                }
            }
        }
    }
    if !main.version_file_atleast(283, 16) {
        each_scene(main, |s| s.grease_pencil_settings.smaa_threshold = 1.0);
    }
    if !main.version_file_atleast(283, 17) {
        each_brush(main, |b| {
            if i32::from(b.sculpt_brush_type) == e::SCULPT_BRUSH_TYPE_CLOTH && b.cloth_mass == 0.0 {
                b.cloth_mass = 1.0;
            }
            if !b.gpencil_settings.is_null() {
                b.rgb = [0.498, 1.0, 0.498];
            }
        });
    }
}

/// 3.0.39: `f_wind_factor` of force fields.
fn wind_factors(main: &mut Main<'_>) {
    let mut fields = Vec::new();
    for ob in main.ids(*b"OB") {
        fields.extend(main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.pd)));
    }
    for pa in main.ids(*b"PA") {
        if let Some(p) = main.get::<dna::ParticleSettings>(pa, 0) {
            fields.extend([p.pd, p.pd2].into_iter().filter_map(|f| main.resolve(pa, f)));
        }
    }
    for b in fields {
        main.modify::<dna::PartDeflect>(b, 0, |p| p.f_wind_factor = 1.0);
    }
}

/// 2.83.5 and 2.83.8: the space that Transform Cache constraints of objects work in.
fn cache_constraints(main: &mut Main<'_>, space: i32) {
    for ob in main.ids(*b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
        for c in main.list(ob, o.constraints.first_) {
            main.modify::<dna::bConstraint>(c, 0, |c| {
                if i32::from(c.r#type) == e::CONSTRAINT_TYPE_TRANSFORM_CACHE {
                    c.ownspace = space as u8;
                }
            });
        }
    }
}

/// 2.81.9: the sidebar of file browsers is after the header, the operator's settings at the bottom
/// are gone.
fn file_browser_regions(main: &mut Main<'_>) {
    v300::each_editor(main, |main, sr, space, list| {
        let Some(file) = main.get::<dna::SpaceFile>(space, 0) else { return };
        let regions = region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default();
        let find = |main: &Main<'_>, kind: i32| regions.iter().copied().find(|&r| region_type(main, r) == kind);
        let (ui, tools) = (find(main, e::RGN_TYPE_UI), find(main, e::RGN_TYPE_TOOL_PROPS));
        if let Some(r) = ui {
            move_after_header(main, sr, list, r);
            main.modify::<dna::ARegion>(r, 0, |r| r.flag |= e::RGN_FLAG_DYNAMIC_SIZE as i16);
        }
        if let Some(r) = tools {
            let bottom = (e::RGN_ALIGN_BOTTOM | e::RGN_SPLIT_PREV) as i16;
            if main.get::<dna::ARegion>(r, 0).is_some_and(|r| r.alignment == bottom) {
                main.remlink(v300::region_list_at(list), r);
                main.remove(r);
            }
        }
        if let Some(b) = main.resolve(sr, file.params) {
            main.modify::<dna::FileSelectParams>(b, 0, |p| {
                p.details_flags |= (e::FILE_DETAILS_SIZE | e::FILE_DETAILS_DATETIME) as u8;
            });
        }
    });
}

/// 2.81.15: file browsers have one tool region, after the header.
fn file_browser_tools(main: &mut Main<'_>) {
    each_space_regions::<dna::SpaceFile>(main, |main, sr, list| {
        let at = v300::region_list_at(list);
        let regions = region_list(main, list).map(|lb| main.list(sr, lb.first_)).unwrap_or_default();
        let tools = regions.iter().position(|&r| region_type(main, r) == e::RGN_TYPE_TOOLS);
        match tools.and_then(|k| regions.get(k)) {
            Some(&r) => {
                let next = tools.and_then(|k| regions.get(k + 1)).copied();
                if let Some(n) = next.filter(|&n| region_type(main, n) == e::RGN_TYPE_TOOLS) {
                    main.remlink(at, n);
                    main.remove(n);
                }
                move_after_header(main, sr, list, r);
            }
            None => {
                let [tools, header] = [e::RGN_TYPE_TOOLS, e::RGN_TYPE_HEADER].map(|t| t as i16);
                if let Some(r) = add_region_if_not_found(main, sr, list, tools, header) {
                    main.modify::<dna::ARegion>(r, 0, |r| r.alignment = e::RGN_ALIGN_LEFT as i16);
                }
            }
        }
    });
}

/// 2.81.15: 3D views shared the properties of their render engine: the first keeps them.
fn view_properties(main: &mut Main<'_>) {
    for sr in main.ids(*b"SN") {
        let mut seen = Vec::new();
        for s in spaces::<dna::View3D>(main, sr) {
            main.modify::<dna::View3D>(s, 0, |v| {
                let p = v.shading.prop;
                if !p.is_null() && seen.contains(&p) {
                    v.shading.prop = Ptr::NULL;
                }
                seen.push(p);
            });
        }
    }
}

/// `do_version_curvemapping_walker` with `do_version_curvemapping_flag_extend_extrapolate` (2.82.2):
/// whether curves go on past their ends is an option of all four at once.
fn extend_curves(main: &mut Main<'_>) {
    const CUMA_EXTEND_EXTRAPOLATE_OLD: i16 = 1;
    let extend = |m: &mut dna::CurveMapping| {
        if m.cm.iter().any(|c| c.flag & CUMA_EXTEND_EXTRAPOLATE_OLD != 0) {
            m.flag |= e::CUMA_EXTEND_EXTRAPOLATE;
        }
    };
    each_scene(main, |s| extend(&mut s.r.mblur_shutter_curve));
    each_modifier_of::<dna::CurvesModifierData>(main, |m| extend(&mut m.curve_mapping));
    each_modifier_of::<dna::HueCorrectModifierData>(main, |m| extend(&mut m.curve_mapping));
    for id in main.all_ids() {
        for b in main.scope(id) {
            main.modify::<dna::CurveMapping>(b, 0, extend);
        }
    }
}

/// `BKE_curveprofile_add(PROF_PRESET_LINE)`.
fn line_profile(main: &mut Main<'_>, owner: usize) -> Ptr {
    let mut p = dna::CurveProfile::zeroed();
    p.flag = e::PROF_USE_CLIP;
    p.view_rect = dna::rctf { xmin: 0.0, xmax: 1.0, ymin: 0.0, ymax: 1.0 };
    p.clip_rect = p.view_rect;
    p.path_len = 2;
    p.preset = e::PROF_PRESET_LINE;
    let profile = main.add_data(owner, &[p]);
    let point = |x: f32, y: f32| {
        let mut p = dna::CurveProfilePoint::zeroed();
        (p.x, p.y) = (x, y);
        (p.h1, p.h2) = (e::HD_AUTO as u8, e::HD_AUTO as u8);
        p.profile = profile;
        p
    };
    let path = main.add_data(owner, &[point(1.0, 0.0), point(0.0, 1.0)]);
    if let Some(b) = main.resolve(owner, profile) {
        main.modify::<dna::CurveProfile>(b, 0, |p| p.path = path);
    }
    profile
}

/// `srgb_to_linearrgb_v4`: the alpha stays.
fn linear4(c: &mut [f32; 4]) {
    let [r, g, b, a] = *c;
    let [r, g, b] = srgb_to_linearrgb_v3([r, g, b]);
    *c = [r, g, b, a];
}

fn linear3(c: &mut [f32; 3]) {
    *c = srgb_to_linearrgb_v3(*c);
}

/// 2.83.7: colours of grease pencil are linear, and its materials, effects and modifiers got the
/// settings of the new engine.
fn grease_pencil_colors(main: &mut Main<'_>) {
    for br in main.ids(*b"BR") {
        let settings = main.get::<dna::Brush>(br, 0).and_then(|b| main.resolve(br, b.gpencil_settings));
        if let Some(s) = settings.and_then(|b| main.get::<dna::BrushGpencilSettings>(b, 0)) {
            main.modify::<dna::Brush>(br, 0, |b| {
                b.gpencil_vertex_brush_type = s.brush_type as _;
                b.gpencil_sculpt_brush_type = s.brush_type as _;
                b.gpencil_weight_brush_type = s.brush_type as _;
            });
        }
    }
    each_gp_style(main, |s| {
        linear4(&mut s.stroke_rgba);
        linear4(&mut s.fill_rgba);
        let fill = i32::from(s.fill_style);
        if fill == e::GP_MATERIAL_FILL_STYLE_GRADIENT {
            (s.texture_angle, s.texture_scale, s.texture_offset) =
                (s.gradient_angle, s.gradient_scale, s.gradient_shift);
        }
        if fill == e::GP_MATERIAL_FILL_STYLE_CHECKER {
            s.fill_style = e::GP_MATERIAL_FILL_STYLE_SOLID as i16;
        }
        if fill == e::GP_MATERIAL_FILL_STYLE_TEXTURE {
            s.fill_rgba[3] *= s.texture_opacity;
        }
        if i32::from(s.flag) & e::GP_MATERIAL_STROKE_PATTERN != 0 {
            s.mix_stroke_factor = 1.0;
            s.flag &= !(e::GP_MATERIAL_STROKE_PATTERN as i16);
        } else if i32::from(s.flag) & e::GP_MATERIAL_STROKE_TEX_MIX == 0 {
            s.mix_stroke_factor = 0.0;
        }
    });
    let thickness = !main.file_has("ThickGpencilModifierData", "thickness_fac");
    for ob in main.ids(*b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0).filter(|o| i32::from(o.r#type) == e::OB_GPENCIL_LEGACY) else {
            continue;
        };
        for fx in main.list(ob, o.shader_fx.first_) {
            main.modify::<dna::ColorizeShaderFxData>(fx, 0, |x| {
                if matches!(x.mode, e::eShaderFxColorizeMode_GrayScale | e::eShaderFxColorizeMode_Sepia) {
                    x.factor = 1.0;
                }
                linear4(&mut x.low_color);
                linear4(&mut x.high_color);
            });
            main.modify::<dna::PixelShaderFxData>(fx, 0, |x| linear4(&mut x.rgba));
            main.modify::<dna::RimShaderFxData>(fx, 0, |x| {
                linear3(&mut x.rim_rgb);
                linear3(&mut x.mask_rgb);
            });
            main.modify::<dna::ShadowShaderFxData>(fx, 0, |x| linear4(&mut x.shadow_rgba));
            main.modify::<dna::GlowShaderFxData>(fx, 0, |x| {
                linear4(&mut x.glow_color);
                x.glow_color[3] = 1.0;
                linear3(&mut x.select_color);
                x.blur[1] = x.blur[0];
            });
        }
        macro_rules! ensure_curve {
            ($md:ident, $($t:ident)*) => {
                $(if main.get::<dna::$t>($md, 0).is_some_and(|m| m.curve_intensity.is_null()) {
                    let curve = line_curve(main, ob, true, |_| {});
                    main.modify::<dna::$t>($md, 0, |m| m.curve_intensity = curve);
                })*
            };
        }
        for md in main.list(ob, o.greasepencil_modifiers.first_) {
            main.modify::<dna::ArrayGpencilModifierData>(md, 0, |m| {
                m.seed = 1;
                if m.offset != [0.0; 3] || m.shift != [0.0; 3] {
                    m.flag |= e::GP_ARRAY_USE_OFFSET;
                }
                if !m.object.is_null() {
                    m.flag |= e::GP_ARRAY_USE_OB_OFFSET;
                }
            });
            main.modify::<dna::NoiseGpencilModifierData>(md, 0, |m| {
                let factor = m.factor / 25.0;
                let on = |flag: i32| if m.flag & flag != 0 { factor } else { 0.0 };
                // The flags of strength and thickness are the wrong way round in the original too.
                let [location, thickness, strength, uv] =
                    [e::GP_NOISE_MOD_LOCATION, e::GP_NOISE_MOD_STRENGTH, e::GP_NOISE_MOD_THICKNESS, e::GP_NOISE_MOD_UV]
                        .map(on);
                m.noise_scale = if m.flag & e::GP_NOISE_FULL_STROKE != 0 { 0.0 } else { 1.0 };
                (m.factor, m.factor_thickness, m.factor_strength, m.factor_uvs) = (location, thickness, strength, uv);
            });
            main.modify::<dna::TintGpencilModifierData>(md, 0, |m| linear3(&mut m.rgb));
            ensure_curve!(md, NoiseGpencilModifierData TintGpencilModifierData SmoothGpencilModifierData
                OpacityGpencilModifierData ColorGpencilModifierData);
            main.modify::<dna::ThickGpencilModifierData>(md, 0, |m| {
                if thickness {
                    m.thickness_fac = m.thickness as f32;
                }
            });
            main.modify::<dna::MultiplyGpencilModifierData>(md, 0, |m| m.fading_opacity = 1.0 - m.fading_opacity);
            main.modify::<dna::SubdivGpencilModifierData>(md, 0, |m| {
                if m.flag & 1 != 0 {
                    m.flag &= !1;
                    m.r#type = e::GP_SUBDIV_SIMPLE as _;
                }
            });
        }
    }
    for gd in main.ids(*b"GD") {
        let Some(g) = main.get::<dna::bGPdata>(gd, 0).filter(|g| g.flag & e::GP_DATA_ANNOTATIONS == 0) else {
            continue;
        };
        main.modify::<dna::bGPdata>(gd, 0, |g| {
            linear3(&mut g.gcolor_prev);
            linear3(&mut g.gcolor_next);
            g.zdepth_offset = 0.150;
        });
        for l in main.list(gd, g.layers.first_) {
            main.modify::<dna::bGPDlayer>(l, 0, |l| {
                l.flag |= e::GP_LAYER_USE_LIGHTS as i16;
                linear4(&mut l.tintcolor);
                l.vertex_paint_opacity = 1.0;
            });
            let Some(layer) = main.get::<dna::bGPDlayer>(l, 0) else { continue };
            for f in main.list(gd, layer.frames.first_) {
                let Some(frame) = main.get::<dna::bGPDframe>(f, 0) else { continue };
                for s in main.list(gd, frame.strokes.first_) {
                    main.modify::<dna::bGPDstroke>(s, 0, |s| {
                        s.fill_opacity_fac = 1.0;
                        linear4(&mut s.vert_color_fill);
                    });
                    let points = main.get::<dna::bGPDstroke>(s, 0).and_then(|s| main.resolve(gd, s.points));
                    let Some(points) = points else { continue };
                    let mut all = main.get_all::<dna::bGPDspoint>(points);
                    for p in &mut all {
                        linear4(&mut p.vert_color);
                    }
                    main.set_array(points, &all);
                }
            }
        }
    }
}

/// `do_versions_after_linking_280` from 2.81 on.
pub(super) fn do_versions_after_linking_280(main: &mut Main<'_>) {
    if !main.version_file_atleast(281, 2) {
        v280_nodes::blend_modes(main);
        for sc in main.ids(*b"SC") {
            let Some(gd) = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.gpd)) else { continue };
            let Some(g) = main.get::<dna::bGPdata>(gd, 0) else { continue };
            for l in main.list(gd, g.layers.first_) {
                main.modify::<dna::bGPDlayer>(l, 0, |l| {
                    if dna::str_of(&l.info) == "RulerData3D" {
                        l.flag |= e::GP_LAYER_IS_RULER as i16;
                    }
                });
            }
        }
        for me in main.ids(*b"ME") {
            if main.get::<dna::Mesh>(me, 0).is_some_and(|m| m.totface_legacy != 0 && m.faces_num == 0) {
                main.miss("2.81.2 faces of meshes of before 2.62");
            }
        }
        v280_nodes::math_operands(main);
    }
    if !main.version_file_atleast(281, 3) {
        v280_nodes::vector_math(main);
    }
    if !main.version_file_atleast(281, 7) {
        for tree in trees_of(main, e::NTREE_SHADER) {
            for node in tree.nodes_of(main, e::SH_NODE_TEX_NOISE) {
                tree.with_storage::<dna::NodeTexNoise>(main, node, |t| t.dimensions = 3);
            }
        }
    }
    if !main.version_file_atleast(281, 8) {
        v280_nodes::mapping(main);
    }
    // 2.81.10 set the dimensions of Musgrave textures, which 4.1.4 has made noise textures by now.
    if !main.version_file_atleast(281, 11) {
        v280_nodes::voronoi(main);
    }
    if !main.version_file_atleast(282, 2) {
        for (old, new) in [
            ("Draw Soft", "Pencil Soft"),
            ("Draw Pencil", "Pencil"),
            ("Draw Pen", "Pen"),
            ("Draw Ink", "Ink Pen"),
            ("Draw Noise", "Ink Pen Rough"),
            ("Draw Marker", "Marker Bold"),
            ("Draw Block", "Marker Chisel"),
        ] {
            rename_id(main, *b"BR", old, new);
        }
        for (old, new) in [
            ("Black", "Solid Stroke"),
            ("Red", "Squares Stroke"),
            ("Grey", "Solid Fill"),
            ("Black Dots", "Dots Stroke"),
        ] {
            let grease_pencil = main.ids(*b"MA").into_iter().any(|m| {
                main.get::<dna::Material>(m, 0)
                    .is_some_and(|m| dna::str_of(&m.id.name).get(2..) == Some(old) && !m.gp_style.is_null())
            });
            if grease_pencil {
                rename_id(main, *b"MA", old, new);
            }
        }
        grease_pencil_paints(main, true);
        for sc in main.ids(*b"SC") {
            let ts = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.toolsettings));
            let paint = ts.and_then(|b| main.get::<dna::ToolSettings>(b, 0)).and_then(|t| main.resolve(sc, t.gp_paint));
            if let Some(b) = paint {
                main.modify::<dna::GpPaint>(b, 0, |p| p.paint.flags |= e::PAINT_SHOW_BRUSH);
            }
        }
    }
    if !main.version_file_atleast(282, 4) {
        v280_nodes::distortion(main);
    }
    if !main.version_file_atleast(283, 4) {
        v280_nodes::wave_directions(main);
    }
    if !main.version_file_atleast(283, 8) {
        for id in animated_ids(main) {
            if id.0 != id.1 || main.get::<dna::Object>(id.0, 0).is_none() {
                continue;
            }
            let Some(adt) = animdata(main, id).and_then(|b| main.get::<dna::AnimData>(b, 0)) else { continue };
            let mut paths = Vec::new();
            if let Some(ac) = main.resolve(id.0, adt.action) {
                paths.extend(all_fcurves(main, ac).into_iter().filter_map(|f| path_block(main, ac, f)));
            }
            let drivers = main.list(id.0, adt.drivers.first_);
            paths.extend(drivers.into_iter().filter_map(|f| path_block(main, id.0, f)));
            paths.retain(|&p| dna::str_of(main.data(p)) == "hide");
            for p in paths {
                set_string(main, p, "hide_viewport");
            }
        }
        grease_pencil_paints(main, false);
    }
    if !main.version_file_atleast(300, 39) {
        each_brush(main, |b| {
            let kind = i32::from(b.sculpt_brush_type);
            if i32::from(b.ob_mode) & e::OB_MODE_SCULPT != 0 && kind == e::SCULPT_BRUSH_TYPE_PAINT {
                (b.tip_roundness, b.flow, b.density, b.tip_scale_x) = (1.0, 1.0, 1.0, 1.0);
            }
            if kind == e::SCULPT_BRUSH_TYPE_POSE && b.disconnected_distance_max == 0.0 {
                b.flag2 |= e::BRUSH_USE_CONNECTED_ONLY;
                b.disconnected_distance_max = 0.1;
            }
        });
        for ob in main.ids(*b"OB") {
            main.modify::<dna::Object>(ob, 0, |o| {
                if i32::from(o.r#type) != e::OB_EMPTY && !o.instance_collection.is_null() {
                    o.instance_collection = Ptr::NULL;
                    o.transflag &= !(e::OB_DUPLICOLLECTION as i16);
                }
            });
        }
    }
}

/// `BKE_paint_ensure_from_paintmode` for the modes of grease pencil: vertex, sculpt and weight, and
/// drawing.
fn grease_pencil_paints(main: &mut Main<'_>, drawing: bool) {
    fn ensure<T: DnaStruct>(main: &mut Main<'_>, sc: usize, ts: usize, at: usize) {
        if !main.pointer_at(ts, at).is_null() {
            return;
        }
        // `paint_init_data` and the defaults in DNA.
        let curves: [Ptr; 3] = core::array::from_fn(|_| line_curve(main, sc, true, |_| {}));
        let mut p = dna::Paint::zeroed();
        p.flags = e::PAINT_SHOW_BRUSH;
        p.symmetry_flags = e::PAINT_SYMMETRY_FEATHER;
        p.tile_offset = [1.0; 3];
        let u = &mut p.unified_paint_settings;
        (u.size, u.unprojected_size, u.alpha, u.weight, u.input_samples) = (100, 0.58, 0.5, 0.5, 1);
        (u.secondary_color, u.secondary_rgb) = ([1.0; 3], [1.0; 3]);
        [u.curve_rand_hue, u.curve_rand_saturation, u.curve_rand_value] = curves;
        let b = main.add_struct(sc, &T::zeroed());
        main.set_bytes(b, 0, bytemuck::bytes_of(&p));
        let ptr = main.address(b);
        main.set_pointer(ts, at, ptr);
    }
    for sc in main.ids(*b"SC") {
        let Some(ts) = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.toolsettings)) else { continue };
        if drawing {
            ensure::<dna::GpPaint>(main, sc, ts, offset_of!(dna::ToolSettings, gp_paint));
        }
        ensure::<dna::GpVertexPaint>(main, sc, ts, offset_of!(dna::ToolSettings, gp_vertexpaint));
        ensure::<dna::GpSculptPaint>(main, sc, ts, offset_of!(dna::ToolSettings, gp_sculptpaint));
        ensure::<dna::GpWeightPaint>(main, sc, ts, offset_of!(dna::ToolSettings, gp_weightpaint));
    }
}
