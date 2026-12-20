// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_405.cc (v5.3.1).

use super::anim::{all_fcurves, all_nla_strips, animated_ids, animdata, shift_socket_paths};
use super::common::*;
use super::enums as e;
use super::idprop;
use super::nodes::{Tree, all_trees, interface_sockets, trees_of};
use super::strips::each_strip;
use super::v405_nodes as nodes;
use crate::bmain::Main;
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::View2D;

/// `blo_do_versions_405`.
pub(super) fn do_versions_405(main: &mut Main<'_>) {
    if !main.version_file_atleast(405, 2) {
        // The over drop effect is gone: alpha over does the same.
        each_strip(main, |main, _, s, _| {
            main.modify::<dna::Strip>(s, 0, |s| {
                if s.r#type as i32 == e::STRIP_TYPE_OVERDROP_REMOVED {
                    s.r#type = e::STRIP_TYPE_ALPHAOVER as u32;
                }
                if s.blend_mode as i32 == e::STRIP_BLEND_OVERDROP_REMOVED {
                    s.blend_mode = e::STRIP_BLEND_ALPHAOVER as u32;
                }
            });
        });
    }
    if !main.version_file_atleast(405, 4) {
        nodes::curve_to_mesh_scale(main);
    }
    if !main.version_file_atleast(405, 5) {
        each_tool_settings(main, |ts| ts.snap_flag_seq |= e::SCE_SNAP as i16);
        each_sequencer_tool_settings(main, |t| t.snap_mode |= SEQ_SNAP_TO_FRAME_RANGE);
    }
    if !main.version_file_atleast(405, 6) {
        file_browser_lists(main);
    }
    if !main.version_file_atleast(405, 7) {
        for tree in trees_of(main, e::NTREE_GEOMETRY) {
            for node in tree.nodes(main) {
                main.modify::<dna::bNode>(node, 0, |n| {
                    if dna::str_of(&n.idname) == "GeometryNodeStoreNamedGrid" {
                        n.custom1 = match i32::from(n.custom1) {
                            e::CD_PROP_FLOAT2 | e::CD_PROP_FLOAT3 => e::VOLUME_GRID_VECTOR_FLOAT,
                            _ => e::VOLUME_GRID_FLOAT,
                        } as i16;
                    }
                });
            }
        }
    }
    if !main.version_file_atleast(405, 9) {
        for sr in main.ids(*b"SN") {
            for space in spaces::<dna::SpaceFile>(main, sr) {
                let assets = main.get::<dna::SpaceFile>(space, 0).and_then(|s| main.resolve(sr, s.asset_params));
                if let Some(b) = assets {
                    main.modify::<dna::FileAssetSelectParams>(b, 0, |p| {
                        p.import_flags |= e::FILE_ASSET_IMPORT_INSTANCE_COLLECTIONS_ON_LINK as i16;
                    });
                }
            }
        }
    }
    if !main.version_file_atleast(405, 15) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_SCALE) {
                if tree.storage_block(main, node).is_none() {
                    let mut s = dna::NodeScaleData::zeroed();
                    s.interpolation = e::CMP_NODE_INTERPOLATION_BILINEAR as _;
                    tree.set_storage(main, node, &s);
                }
            }
        }
    }
    if !main.version_file_atleast(405, 16) {
        each_scene(main, |s| {
            s.grease_pencil_settings.smaa_threshold_render = s.grease_pencil_settings.smaa_threshold;
            s.grease_pencil_settings.aa_samples = 1;
        });
    }
    if !main.version_file_atleast(405, 17) {
        each_space::<dna::SpaceImage>(main, |s| {
            if s.flag & e::SI_NO_DRAW_TEXPAINT != 0 {
                s.flag |= e::SI_NO_DRAW_UV_GUIDE;
            }
        });
        for sr in main.ids(*b"SN") {
            let uv = main.get::<dna::bScreen>(sr, 0).is_some_and(|s| dna::str_of(&s.id.name) == "SRUV Editing");
            for space in spaces::<dna::SpaceImage>(main, sr) {
                if uv {
                    main.modify::<dna::SpaceImage>(space, 0, |s| s.uv_face_opacity = 1.0);
                }
            }
        }
    }
    if !main.version_file_atleast(405, 18) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_CORNERPIN) {
                main.modify::<dna::bNode>(node, 0, |n| n.custom1 = e::CMP_NODE_INTERPOLATION_ANISOTROPIC as i16);
            }
        }
    }
    if !main.version_file_atleast(405, 19) {
        // Every tab of the properties editor shows, later ones too.
        each_space::<dna::SpaceProperties>(main, |s| s.visible_tabs = u32::MAX);
    }
    if !main.version_file_atleast(405, 20) {
        each_scene(main, |s| {
            s.r.ppm_factor = 72.0;
            s.r.ppm_base = 0.0254;
        });
    }
    if !main.version_file_atleast(405, 21) {
        nodes::options_to_inputs(main, 21);
    }
    if !main.version_file_atleast(405, 22) {
        nodes::options_to_inputs(main, 22);
    }
    if !main.version_file_atleast(405, 23) {
        nodes::options_to_inputs(main, 23);
    }
    if !main.version_file_atleast(405, 24) {
        nodes::options_to_inputs(main, 24);
    }
    if !main.version_file_atleast(405, 25) {
        nodes::options_to_inputs(main, 25);
    }
    if !main.version_file_atleast(405, 26) {
        nodes::options_to_inputs(main, 26);
    }
    if !main.version_file_atleast(405, 27) {
        nodes::options_to_inputs(main, 27);
    }
    if !main.version_file_atleast(405, 28) {
        nodes::options_to_inputs(main, 28);
    }
    if !main.version_file_atleast(405, 29) {
        nodes::options_to_inputs(main, 29);
    }
    if !main.version_file_atleast(405, 30) {
        nodes::options_to_inputs(main, 30);
    }
    if !main.version_file_atleast(405, 31) {
        nodes::options_to_inputs(main, 31);
    }
    if !main.version_file_atleast(405, 32) {
        nodes::options_to_inputs(main, 32);
    }
    if !main.version_file_atleast(405, 33) {
        nodes::options_to_inputs(main, 33);
    }
    if !main.version_file_atleast(405, 34) {
        nodes::options_to_inputs(main, 34);
    }
    if !main.version_file_atleast(405, 35) {
        nodes::options_to_inputs(main, 35);
    }
    if !main.version_file_atleast(405, 36) {
        nodes::options_to_inputs(main, 36);
    }
    if !main.version_file_atleast(405, 37) {
        nodes::options_to_inputs(main, 37);
    }
    if !main.version_file_atleast(405, 38) {
        nodes::options_to_inputs(main, 38);
    }
    if !main.version_file_atleast(405, 39) {
        nodes::options_to_inputs(main, 39);
    }
    if !main.version_file_atleast(405, 40) {
        nodes::options_to_inputs(main, 40);
    }
    if !main.version_file_atleast(405, 41) {
        nodes::options_to_inputs(main, 41);
    }
    if !main.version_file_atleast(405, 42) {
        nodes::options_to_inputs(main, 42);
    }
    if !main.version_file_atleast(405, 43) {
        nodes::options_to_inputs(main, 43);
    }
    if !main.version_file_atleast(405, 44) {
        nodes::options_to_inputs(main, 44);
    }
    if !main.version_file_atleast(405, 45) {
        nodes::options_to_inputs(main, 45);
    }
    if !main.version_file_atleast(405, 46) {
        sequencer_window_views(main, |v| {
            v.keepzoom |= e::V2D_KEEPZOOM as i16;
            v.keepofs |= (e::V2D_KEEPOFS_X | e::V2D_KEEPOFS_Y) as i16;
        });
    }
    if !main.version_file_atleast(405, 47) {
        nodes::options_to_inputs(main, 47);
    }
    if !main.version_file_atleast(405, 48) {
        nodes::options_to_inputs(main, 48);
    }
    if !main.version_file_atleast(405, 49) {
        nodes::options_to_inputs(main, 49);
    }
    if !main.version_file_atleast(405, 50) {
        nodes::options_to_inputs(main, 50);
    }
    if !main.version_file_atleast(405, 51) {
        // Shadow terminator offsets, from Cycles' settings where an object has some.
        for ob in main.ids(*b"OB") {
            let cycles = idprop::cycles(main, ob);
            let from = |name: &str, default: f32| cycles.map_or(default, |g| idprop::float_or(main, g, name, default));
            let geometry = from("shadow_terminator_geometry_offset", 0.1);
            let shading = from("shadow_terminator_offset", 0.0);
            main.modify::<dna::Object>(ob, 0, |o| {
                o.shadow_terminator_normal_offset = 0.0;
                o.shadow_terminator_geometry_offset = geometry;
                o.shadow_terminator_shading_offset = shading;
            });
        }
    }
    if !main.version_file_atleast(405, 52) {
        nodes::options_to_inputs(main, 52);
    }
    if !main.version_file_atleast(405, 53) {
        nodes::options_to_inputs(main, 53);
    }
    if !main.version_file_atleast(405, 54) {
        nodes::options_to_inputs(main, 54);
    }
    if !main.version_file_atleast(405, 55) {
        nodes::options_to_inputs(main, 55);
    }
    if !main.version_file_atleast(405, 56) {
        each_brush(main, sculpt_planar_brush);
    }
    if !main.version_file_atleast(405, 57) {
        // A connected bone starts as thick as its parent ends.
        for ar in main.ids(*b"AR") {
            for b in bones(main, ar) {
                let Some(bone) = main.get::<dna::Bone>(b, 0) else { continue };
                let parent = main.resolve(ar, bone.parent).and_then(|p| main.get::<dna::Bone>(p, 0));
                if let Some(p) = parent.filter(|_| bone.flag & e::BONE_CONNECTED != 0) {
                    main.modify::<dna::Bone>(b, 0, |b| b.rad_head = p.rad_tail);
                }
            }
        }
    }
    if !main.version_file_atleast(405, 58) {
        nodes::options_to_inputs(main, 58);
    }
    if !main.version_file_atleast(405, 59) {
        nodes::options_to_inputs(main, 59);
    }
    if !main.version_file_atleast(405, 60) {
        nodes::options_to_inputs(main, 60);
    }
    if !main.version_file_atleast(405, 61) {
        nodes::viewer_alpha(main);
    }
    if !main.version_file_atleast(405, 62) {
        nodes::bright_contrast(main);
    }
    if !main.version_file_atleast(405, 63) {
        nodes::alpha_over_premultiply(main);
    }
    if !main.version_file_atleast(405, 64) {
        nodes::options_to_inputs(main, 64);
    }
    if !main.version_file_atleast(405, 65) {
        sequencer_window_views(main, |v| v.flag |= e::V2D_ZOOM_IGNORE_KEEPOFS as i16);
    }
    if !main.version_file_atleast(405, 66) {
        each_space::<dna::SpaceSeq>(main, |s| s.draw_flag &= !(e::SEQ_DRAW_UNUSED_0 as i8));
    }
    if !main.version_file_atleast(405, 67) {
        each_scene(main, |s| nodes::escape_braces(&mut s.r.pic));
        nodes::file_output_braces(main);
    }
    if !main.version_file_atleast(405, 68) {
        each_brush(main, |b| {
            if b.tip_scale_x == 0.0 {
                b.tip_scale_x = 1.0;
            }
        });
    }
    if !main.version_file_atleast(405, 69) {
        nodes::options_to_inputs(main, 69);
    }
    if !main.version_file_atleast(405, 70) {
        nodes::scale_offset(main);
    }
    if !main.version_file_atleast(405, 71) {
        nodes::blur_gamma(main);
    }
    if !main.version_file_atleast(405, 72) {
        for ar in main.ids(*b"AR") {
            for b in bones(main, ar) {
                main.modify::<dna::Bone>(b, 0, |b| b.drawtype = e::ARM_DRAW_TYPE_ARMATURE_DEFINED as _);
            }
        }
    }
    if !main.version_file_atleast(405, 73) {
        // What kind of object a curve is for.
        for cu in main.ids(*b"CU") {
            let Some(c) = main.get::<dna::Curve>(cu, 0) else { continue };
            if matches!(i32::from(c.ob_type), e::OB_CURVES_LEGACY | e::OB_FONT | e::OB_SURF) {
                continue;
            }
            let surface = || {
                let nurbs = main.list(cu, c.nurb.first_);
                nurbs.into_iter().filter_map(|n| main.get::<dna::Nurb>(n, 0)).any(|n| n.pntsv > 1)
            };
            let ob_type = if !c.vfont.is_null() {
                e::OB_FONT
            } else if surface() {
                e::OB_SURF
            } else {
                e::OB_CURVES_LEGACY
            };
            main.modify::<dna::Curve>(cu, 0, |c| c.ob_type = ob_type as i16);
        }
    }
    if !main.version_file_atleast(405, 74) {
        nodes::translate_relative(main);
    }
    if !main.version_file_atleast(405, 75) {
        nodes::crop_options(main);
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
    if !main.version_file_atleast(405, 77) {
        nodes::options_to_inputs(main, 77);
    }
    if !main.version_file_atleast(405, 78) {
        nodes::image_coordinates(main);
    }
    if !main.version_file_atleast(405, 79) {
        for tree in all_trees(main) {
            if tree.owner != tree.block {
                super::v500_nodes::clear_interface(main, tree);
            }
            nodes::vector_dimensions(main, tree);
        }
    }
    if !main.version_file_atleast(405, 80) {
        nodes::blur_options(main);
    }
    if !main.version_file_atleast(405, 81) {
        for nt in main.ids(*b"NT") {
            let tree = Tree { owner: nt, block: nt };
            if tree.kind(main) != e::NTREE_GEOMETRY {
                continue;
            }
            for (b, _) in interface_sockets(main, tree) {
                main.modify::<dna::bNodeTreeInterfaceSocket>(b, 0, |s| {
                    // `NodeSocketInterfaceStructureType`: 0 automatic, 1 a single value.
                    s.structure_type = i8::from(s.flag & e::NODE_INTERFACE_SOCKET_SINGLE_VALUE_ONLY_LEGACY != 0);
                });
            }
        }
    }
    if !main.version_file_atleast(405, 83) {
        for ob in main.ids(*b"OB") {
            let soft = main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.soft));
            if let Some(b) = soft {
                main.modify::<dna::SoftBody>(b, 0, |s| s.fuzzyness = s.fuzzyness.max(1));
            }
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
        // `do_convert_gp_jitter_flags`: which colour jitter follows the stroke or the pressure.
        for br in brushes_with_gpencil_settings(main) {
            let settings = main.get::<dna::Brush>(br, 0).and_then(|b| main.resolve(br, b.gpencil_settings));
            let Some(gs) = settings.and_then(|b| main.get::<dna::BrushGpencilSettings>(b, 0)) else { continue };
            main.modify::<dna::Brush>(br, 0, |b| {
                for (old, new) in [
                    (e::GP_BRUSH_UNUSED_2, e::BRUSH_COLOR_JITTER_USE_HUE_AT_STROKE),
                    (e::GP_BRUSH_UNUSED_3, e::BRUSH_COLOR_JITTER_USE_SAT_AT_STROKE),
                    (e::GP_BRUSH_UNUSED_4, e::BRUSH_COLOR_JITTER_USE_VAL_AT_STROKE),
                    (e::GP_BRUSH_UNUSED_5, e::BRUSH_COLOR_JITTER_USE_HUE_RAND_PRESS),
                    (e::GP_BRUSH_UNUSED_6, e::BRUSH_COLOR_JITTER_USE_SAT_RAND_PRESS),
                    (e::GP_BRUSH_UNUSED_7, e::BRUSH_COLOR_JITTER_USE_VAL_RAND_PRESS),
                ] {
                    if gs.flag2 & old != 0 {
                        b.color_jitter_flag |= new;
                    }
                }
            });
        }
    }
    if !main.version_file_atleast(405, 85) {
        nodes::options_to_inputs(main, 85);
    }
    if !main.version_file_atleast(405, 86) {
        custom_knots(main);
    }
    if !main.version_file_atleast(405, 87) {
        nodes::subdivision_levels(main);
    }
}

/// `version_convert_sculpt_planar_brushes`: flatten, fill and scrape brushes become the plane
/// brush with settings of the same effect.
pub(super) fn sculpt_planar_brush(b: &mut dna::Brush) {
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

/// `do_versions_after_linking_405`. Not ported yet: the flags of F-curves on whole numbers and
/// choices (4.5.13), which the original sets from the type of the property each animates.
pub(super) fn do_versions_after_linking_405(main: &mut Main<'_>) {
    if !main.version_file_atleast(405, 12) {
        let glare = |n: &dna::bNode| i32::from(n.type_legacy) == e::CMP_NODE_GLARE;
        shift_socket_paths(main, e::NTREE_COMPOSIT, glare, 3, 1, 14);
        nodes::glare_clamp(main);
    }
    if main.version_file_atleast(404, 0)
        && !main.version_file_atleast(405, 13)
        && main.ids(*b"AC").iter().any(|&ac| !super::anim::all_fcurves(main, ac).is_empty())
    {
        main.miss("4.5.13 animation of choices and whole numbers without in-between values");
    }
    let noise = !main.version_file_atleast(404, 32)
        || (!main.version_file_atleast(405, 14) && main.version_file_atleast(405, 0));
    if noise {
        noise_offsets(main);
    }
    for subversion in 20..=75 {
        if !main.version_file_atleast(405, subversion) {
            nodes::options_animation(main, subversion);
        }
    }
    if !main.version_file_atleast(405, 76) {
        // `ToolSettings`' defaults.
        each_tool_settings(main, |ts| {
            ts.snap_playhead_mode = (e::SCE_SNAP_TO_KEYS | e::SCE_SNAP_TO_STRIPS) as _;
            ts.snap_step_frames = 2;
            ts.snap_step_seconds = 1;
            ts.playhead_snap_distance = 20;
        });
    }
    for subversion in 77..=80 {
        if !main.version_file_atleast(405, subversion) {
            nodes::options_animation(main, subversion);
        }
    }
}

/// `version_fix_fcurve_noise_offset` (4.4.32, 4.5.14) for every F-curve: the offset of noise
/// modifiers is in frames.
fn noise_offsets(main: &mut Main<'_>) {
    let mut curves: Vec<(usize, usize)> = Vec::new();
    for ac in main.ids(*b"AC") {
        curves.extend(all_fcurves(main, ac).into_iter().map(|f| (ac, f)));
    }
    for id in animated_ids(main) {
        let adt = animdata(main, id).and_then(|b| main.get::<dna::AnimData>(b, 0));
        let Some(adt) = adt else { continue };
        curves.extend(main.list(id.0, adt.drivers.first_).into_iter().map(|f| (id.0, f)));
        for s in all_nla_strips(main, id) {
            if let Some(strip) = main.get::<dna::NlaStrip>(s, 0) {
                curves.extend(main.list(id.0, strip.fcurves.first_).into_iter().map(|f| (id.0, f)));
            }
        }
    }
    for (owner, curve) in curves {
        let Some(f) = main.get::<dna::FCurve>(curve, 0) else { continue };
        for m in main.list(owner, f.modifiers.first_) {
            if let Some(b) = main.get::<dna::FModifier>(m, 0).and_then(|m| main.resolve(owner, m.data)) {
                main.modify::<dna::FMod_Noise>(b, 0, |n| {
                    if n.legacy_noise == 0 {
                        n.offset *= n.size;
                    }
                });
            }
        }
    }
}

/// `asset_browser_add_list_view` (4.5.6).
fn file_browser_lists(main: &mut Main<'_>) {
    let defaults = |p: &mut dna::FileSelectParams, thumbnail: i32, column: i32| {
        if p.list_thumbnail_size == 0 {
            p.list_thumbnail_size = thumbnail as _;
        }
        if p.list_column_size == 0 {
            p.list_column_size = column as _;
        }
    };
    for sr in main.ids(*b"SN") {
        for space in spaces::<dna::SpaceFile>(main, sr) {
            let Some(s) = main.get::<dna::SpaceFile>(space, 0) else { continue };
            if let Some(b) = main.resolve(sr, s.params) {
                main.modify::<dna::FileSelectParams>(b, 0, |p| defaults(p, 16, 500));
            }
            if let Some(b) = main.resolve(sr, s.asset_params) {
                main.modify::<dna::FileAssetSelectParams>(b, 0, |p| {
                    defaults(&mut p.base_params, 32, 220);
                    p.base_params.details_flags = 0;
                });
            }
        }
    }
}

/// Changes the 2D view of the main region of every sequencer.
fn sequencer_window_views(main: &mut Main<'_>, f: impl Fn(&mut View2D)) {
    each_space_regions::<dna::SpaceSeq>(main, |main, sr, list| {
        let Some(lb) = region_list(main, list) else { return };
        for r in main.list(sr, lb.first_) {
            main.modify::<dna::ARegion>(r, 0, |r| {
                if r.regiontype == RGN_TYPE_WINDOW {
                    f(&mut r.v2d);
                }
            });
        }
    });
}

/// `fix_curve_nurbs_knot_mode_custom` (4.5.86): curves that say they have knots of their own and
/// have none.
fn custom_knots(main: &mut Main<'_>) {
    let curves: Vec<(usize, usize)> = main
        .ids(*b"CV")
        .into_iter()
        .map(|cv| (cv, offset_of!(dna::Curves, geometry)))
        .chain(grease_pencil_drawings(main).into_iter().map(|d| (d, offset_of!(dna::GreasePencilDrawing, geometry))))
        .collect();
    for (at, offset) in curves {
        let Some(g) = super::attributes::member::<dna::CurvesGeometry>(main, at, offset) else { continue };
        let layers = main.resolve(at, g.curve_data_legacy.layers);
        if main.resolve(at, g.custom_knots).is_some() {
            continue;
        }
        let layers = layers.map(|b| main.get_all::<dna::CustomDataLayer>(b)).unwrap_or_default();
        let modes = layers.iter().find(|l| l.r#type == e::CD_PROP_INT8 && dna::str_of(&l.name) == "knots_mode");
        if let Some(b) = modes.and_then(|l| main.resolve(at, l.data)) {
            let modes = main
                .data(b)
                .iter()
                .map(|&m| if i32::from(m) == e::NURBS_KNOT_MODE_CUSTOM { e::NURBS_KNOT_MODE_NORMAL as u8 } else { m });
            let modes = modes.collect();
            main.set_raw(b, 0, modes);
        }
    }
}
