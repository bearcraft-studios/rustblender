// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_402.cc (v5.3.1).

use super::anim::{all_fcurves, animdata, path_block, set_string, shift_socket_paths};
use super::common::*;
use super::enums as e;
use super::idprop;
use super::nodes::{InOut, Tree, trees_of};
use super::strips::{each_effect, each_strip, modifiers_at};
use crate::bmain::Main;
use InOut::{In, Out};
use bytemuck::Zeroable;
use dna::{Ptr, bNode, bNodeSocket};

/// `LEGACY_RADIUS_CONVERSION_FACTOR` (BKE_grease_pencil.hh).
pub(super) const LEGACY_RADIUS_CONVERSION_FACTOR: f32 = 1.0 / 2000.0;

/// `blo_do_versions_402`. Not ported yet: telling the user which worlds and materials need a look
/// (the original reports them).
pub(super) fn do_versions_402(main: &mut Main<'_>) {
    if !main.version_file_atleast(400, 0) {
        // Point and spot lights of before 4.0.
        each_light(main, |l| {
            if matches!(i32::from(l.r#type), e::LA_LOCAL | e::LA_SPOT) {
                l.mode |= e::LA_USE_SOFT_FALLOFF;
            }
        });
    }
    if !main.version_file_atleast(402, 1) {
        for gp in main.ids(*b"GP") {
            for l in super::grease_pencil::layers(main, gp) {
                main.modify::<dna::GreasePencilLayer>(l, 0, |l| l.scale = [1.0; 3]);
            }
        }
    }
    if !main.version_file_atleast(402, 2) {
        motion_blur(main);
    }
    if !main.version_file_atleast(402, 3) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            main.modify::<dna::bNodeTree>(tree.block, 0, |t| {
                // Buffer groups, OpenCL; the full frame mode (1) is the CPU one (0).
                t.flag &= !(1 << 3 | 1 << 1);
                if t.execution_mode == 1 {
                    t.execution_mode = 0;
                }
            });
        }
    }
    if !main.version_file_atleast(402, 4) && !main.file_has("SpaceImage", "stretch_opacity") {
        each_space::<dna::SpaceImage>(main, |s| s.stretch_opacity = 0.9);
    }
    if !main.version_file_atleast(402, 5) {
        each_scene(main, |s| {
            // AVI raw and AVI JPEG.
            if matches!(s.r.im_format.imtype, 15 | 16) {
                s.r.im_format.imtype = e::R_IMF_IMTYPE_FFMPEG as _;
            }
        });
    }
    if !main.version_file_atleast(402, 6) {
        for br in main.ids(*b"BR") {
            let settings = main.get::<dna::Brush>(br, 0).and_then(|b| main.resolve(br, b.curves_sculpt_settings));
            if let Some(b) = settings {
                main.modify::<dna::BrushCurvesSculptSettings>(b, 0, |s| {
                    s.flag |= e::BRUSH_CURVES_SCULPT_FLAG_INTERPOLATE_RADIUS as u32;
                    s.curve_radius = 0.01;
                });
            }
        }
    }
    if !main.version_file_atleast(402, 8) {
        each_light(main, |l| l.shadow_filter_radius = 1.0);
    }
    if !main.version_file_atleast(402, 9) {
        let degrees = |d: f32| d * (std::f64::consts::PI / 180.0) as f32;
        each_tool_settings(main, |ts| {
            (ts.snap_angle_increment_2d, ts.snap_angle_increment_3d) = (degrees(5.0), degrees(5.0));
            ts.snap_angle_increment_2d_precision = degrees(1.0);
            ts.snap_angle_increment_3d_precision = degrees(1.0);
        });
    }
    if !main.version_file_atleast(402, 10) && !main.file_has("SceneEEVEE", "gtao_resolution") {
        each_scene(main, |s| s.eevee.fast_gi_resolution = 2);
    }
    if !main.version_file_atleast(402, 12) {
        hue_correct_wrapping(main);
    }
    if !main.version_file_atleast(402, 14) {
        for ob in main.ids(*b"OB") {
            let mut paths: Vec<Ptr> = main.get::<dna::Object>(ob, 0).map(|o| o.mpath).into_iter().collect();
            paths.extend(
                pose_channels(main, ob)
                    .into_iter()
                    .filter_map(|p| main.get::<dna::bPoseChannel>(p, 0))
                    .map(|p| p.mpath),
            );
            for p in paths {
                if let Some(b) = main.resolve(ob, p) {
                    main.modify::<dna::bMotionPath>(b, 0, |m| m.color_post = [0.1, 1.0, 0.1]);
                }
            }
        }
    }
    if !main.version_file_atleast(402, 18) && !main.file_has("Lamp", "transmission_fac") {
        each_light(main, |l| l.transmission_fac = 0.0);
    }
    if !main.version_file_atleast(402, 19) {
        each_scene(main, |s| {
            s.eevee.flag |= e::SCE_EEVEE_VOLUME_CUSTOM_RANGE;
            s.eevee.clamp_surface_indirect = 10.0;
            s.eevee.clamp_volume_indirect = 1e-8;
        });
    }
    if !main.version_file_atleast(402, 20) {
        each_sequencer_tool_settings(main, |t| t.snap_mode |= SEQ_SNAP_TO_MARKERS);
    }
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
    if !main.version_file_atleast(402, 22) {
        each_editing(main, |ed| ed.show_missing_media_flag |= e::SEQ_EDIT_SHOW_MISSING_MEDIA as u32);
    }
    if !main.version_file_atleast(402, 24) && !main.file_has("Material", "thickness_mode") {
        material_thickness(main);
    }
    if !main.version_file_atleast(402, 25) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_BLUR) {
                if !tree.ensure_storage(main, node) {
                    continue;
                }
                tree.with_storage::<dna::NodeBlurData>(main, node, |b| {
                    if i32::from(b.filtertype) == e::CMP_NODE_BLUR_TYPE_FAST_GAUSS {
                        b.sizex = (f32::from(b.sizex) * 1.5) as i16;
                        b.sizey = (f32::from(b.sizey) * 1.5) as i16;
                        b.percentx *= 1.5;
                        b.percenty *= 1.5;
                    }
                });
            }
        }
    }
    if !main.version_file_atleast(402, 26) && !main.file_has("SceneEEVEE", "shadow_resolution_scale") {
        each_scene(main, |s| s.eevee.shadow_resolution_scale = 1.0);
    }
    if !main.version_file_atleast(402, 27) {
        const UNUSED: i32 = e::SEQ_CACHE_UNUSED_5
            | e::SEQ_CACHE_UNUSED_6
            | e::SEQ_CACHE_UNUSED_7
            | e::SEQ_CACHE_UNUSED_8
            | e::SEQ_CACHE_UNUSED_9;
        each_editing(main, |ed| ed.cache_flag &= !(UNUSED as u32));
        each_space::<dna::SpaceSeq>(main, |s| s.cache_overlay.flag |= e::SEQ_CACHE_SHOW_FINAL_OUT);
    }
    if !main.version_file_atleast(402, 29) {
        each_effect::<dna::TextVars>(main, e::STRIP_TYPE_TEXT, |_, t| {
            if t.shadow_angle == 0.0 {
                t.shadow_angle = 65.0 * (std::f64::consts::PI / 180.0) as f32;
                t.shadow_offset = 0.04;
                t.shadow_blur = 0.0;
            }
            if t.outline_width == 0.0 {
                t.outline_color[3] = 0.7;
                t.outline_width = 0.05;
            }
        });
    }
    if !main.version_file_atleast(402, 30) {
        each_scene_tree(main, |t, _| t.flag &= !e::NTREE_UNUSED_2);
    }
    if !main.version_file_atleast(402, 31) {
        for lp in main.ids(*b"LP") {
            main.modify::<dna::LightProbe>(lp, 0, |l| {
                let most = l.grid_resolution_x.max(l.grid_resolution_y).max(l.grid_resolution_z);
                l.grid_surfel_density = (2 * most).max(20) as _;
            });
        }
        // Worlds with a volume.
        for wo in main.ids(*b"WO") {
            let block = main.get::<dna::World>(wo, 0).and_then(|w| main.resolve(wo, w.nodetree));
            let Some(tree) = block.map(|block| Tree { owner: wo, block }) else { continue };
            let output = eevee_output_node(main, tree, e::SH_NODE_OUTPUT_WORLD);
            let volume = output.and_then(|o| tree.sockets(main, o, In).get(1).copied());
            if volume.is_some_and(|s| tree.socket_link(main, s).is_some()) {
                main.modify::<dna::World>(wo, 0, |w| w.flag |= e::WO_USE_EEVEE_FINITE_VOLUME as i16);
            }
        }
    }
    if !main.version_file_atleast(402, 33) {
        each_scene_tree(main, |t, s| {
            if t.execution_mode == 2 {
                s.r.compositor_device = e::SCE_COMPOSITOR_DEVICE_GPU as _;
            }
            s.r.compositor_precision = t.precision as _;
        });
    }
    if !main.version_file_atleast(402, 34) {
        // The resolution of shadows, from the first scene's.
        let scene = main.ids(*b"SC").first().and_then(|&sc| main.get::<dna::Scene>(sc, 0));
        let local = scene.map(|s| {
            let size = (2.0 * std::f64::consts::SQRT_2 as f32) / s.eevee.shadow_cube_size_deprecated as f32;
            (size * 1000.0).ceil() / 1000.0
        });
        each_light(main, |l| {
            let sun = i32::from(l.r#type) == e::LA_SUN;
            l.shadow_maximum_resolution = if sun { 0.001 } else { local.unwrap_or(0.001) };
            if !sun && local.is_some() {
                l.mode |= e::LA_SHAD_RES_ABSOLUTE;
            } else {
                l.mode &= !e::LA_SHAD_RES_ABSOLUTE;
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
    if !main.version_file_atleast(402, 37) {
        each_world(main, |w| {
            w.sun_threshold = 10.0;
            w.sun_angle = 0.526 * (std::f64::consts::PI / 180.0) as f32;
            w.sun_shadow_maximum_resolution = 0.001;
            w.flag &= !(e::WO_USE_SUN_SHADOW as i16);
        });
    }
    if !main.version_file_atleast(402, 38) {
        // Hardness of grease pencil strokes became softness.
        for d in grease_pencil_drawings(main) {
            let Some(g) = main.get::<dna::GreasePencilDrawing>(d, 0) else { continue };
            let Some(layers) = main.resolve(d, g.geometry.curve_data_legacy.layers) else { continue };
            let mut all = main.get_all::<dna::CustomDataLayer>(layers);
            for l in all.iter_mut().filter(|l| l.r#type == e::CD_PROP_FLOAT && dna::str_of(&l.name) == "hardness") {
                dna::set_str(&mut l.name, "softness");
                if let Some(b) = main.resolve(d, l.data) {
                    let values = main.data(b).as_chunks::<4>().0.iter();
                    let values = values.flat_map(|v| (1.0 - f32::from_le_bytes(*v)).to_le_bytes()).collect();
                    main.set_raw(b, 0, values);
                }
            }
            main.set_array(layers, &all);
        }
    }
    if !main.version_file_atleast(402, 39) && !all_scenes_use(main, &["BLENDER_EEVEE"]) {
        for la in main.ids(*b"LA") {
            let Some(g) = idprop::cycles(main, la) else { continue };
            let shadow = idprop::bool_or(main, g, "cast_shadow", true);
            main.modify::<dna::Light>(la, 0, |l| {
                l.mode = if shadow { l.mode | e::LA_SHADOW } else { l.mode & !e::LA_SHADOW };
            });
        }
    }
    if !main.version_file_atleast(402, 40) {
        for nt in main.ids(*b"NT") {
            let tree = Tree { owner: nt, block: nt };
            tree.rename_sockets(main, e::FN_NODE_COMBINE_TRANSFORM, &[In], &[("Location", "Translation")]);
            tree.rename_sockets(main, e::FN_NODE_SEPARATE_TRANSFORM, &[Out], &[("Location", "Translation")]);
        }
    }
    if !main.version_file_atleast(402, 41) {
        each_light(main, |l| l.shadow_jitter_overblur = 10.0);
    }
    if !main.version_file_atleast(402, 43) {
        each_world(main, |w| {
            w.sun_shadow_maximum_resolution = 0.001;
            w.sun_shadow_filter_radius = 1.0;
        });
    }
    if !main.version_file_atleast(402, 44) {
        each_scene(main, |s| (s.eevee.fast_gi_step_count, s.eevee.fast_gi_ray_count) = (8, 2));
    }
    if !main.version_file_atleast(402, 45) {
        each_space::<dna::View3D>(main, |v| v.flag2 |= e::V3D_SHOW_CAMERA_GUIDES);
    }
    if !main.version_file_atleast(402, 46) {
        each_scene(main, |s| s.eevee.fast_gi_thickness_near = 0.1);
    }
    if !main.version_file_atleast(402, 48) {
        for ob in main.ids(*b"OB") {
            for p in pose_channels(main, ob) {
                main.modify::<dna::bPoseChannel>(p, 0, |p| p.custom_shape_wire_width = 1.0);
            }
        }
    }
    if !main.version_file_atleast(402, 49) {
        each_space::<dna::View3D>(main, |v| v.flag2 |= e::V3D_SHOW_CAMERA_PASSEPARTOUT);
    }
    if !main.version_file_atleast(402, 50) {
        // Capture Attribute nodes capture a list of values, one so far.
        for nt in main.ids(*b"NT") {
            let tree = Tree { owner: nt, block: nt };
            if tree.kind(main) != e::NTREE_GEOMETRY {
                continue;
            }
            for node in tree.nodes_of(main, e::GEO_NODE_CAPTURE_ATTRIBUTE) {
                if !tree.ensure_storage(main, node) {
                    continue;
                }
                let Some(mut s) = tree.storage::<dna::NodeGeometryAttributeCapture>(main, node) else { continue };
                if s.next_identifier > 0 {
                    continue;
                }
                let mut item = dna::NodeGeometryAttributeCaptureItem::zeroed();
                item.data_type = s.data_type_legacy as _;
                item.identifier = s.next_identifier;
                item.name = main.add_str(nt, "Value");
                s.next_identifier += 1;
                s.capture_items = main.add_data(nt, &[item]);
                s.capture_items_num = 1;
                tree.with_storage::<dna::NodeGeometryAttributeCapture>(main, node, |d| *d = s);
            }
        }
    }
    if !main.version_file_atleast(402, 53) {
        each_space::<dna::SpaceNode>(main, |s| s.overlay.flag |= e::SN_OVERLAY_SHOW_REROUTE_AUTO_LABELS);
    }
    if !main.version_file_atleast(402, 55) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_CURVE_RGB) {
                if tree.ensure_storage(main, node) {
                    tree.with_storage::<dna::CurveMapping>(main, node, |c| {
                        if i32::from(c.tone) == e::CURVE_TONE_FILMLIKE {
                            c.cur = 3;
                        }
                    });
                }
            }
        }
    }
    if !main.version_file_atleast(402, 60) || (main.versionfile == 403 && !main.version_file_atleast(403, 3)) {
        for ob in main.ids(*b"OB") {
            for c in constraints(main, ob) {
                let Some(con) = main.get::<dna::bConstraint>(c, 0) else { continue };
                if i32::from(con.r#type) == e::CONSTRAINT_TYPE_ROTLIMIT
                    && let Some(b) = main.resolve(ob, con.data)
                {
                    main.modify::<dna::bRotLimitConstraint>(b, 0, |l| l.flag |= e::LIMIT_ROT_LEGACY_BEHAVIOR as i16);
                }
            }
        }
    }
    if !main.version_file_atleast(402, 61) {
        each_scene(main, |s| s.eevee.gi_cubemap_resolution = s.eevee.gi_cubemap_resolution.max(128));
    }
    if !main.version_file_atleast(402, 64) && all_scenes_use(main, &["BLENDER_EEVEE"]) {
        for ma in main.ids(*b"MA") {
            main.modify::<dna::Material>(ma, 0, |m| {
                if i32::from(m.blend_shadow) == e::MA_BS_SOLID {
                    m.blend_flag &= !(e::MA_BL_TRANSPARENT_SHADOW as i8);
                } else {
                    m.blend_flag |= e::MA_BL_TRANSPARENT_SHADOW as i8;
                }
                let blended = i32::from(m.blend_method) == e::MA_BM_BLEND;
                m.surface_render_method =
                    if blended { e::MA_SURFACE_METHOD_FORWARD } else { e::MA_SURFACE_METHOD_DEFERRED } as _;
            });
        }
    }
    if !main.version_file_atleast(402, 65) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_DENOISE) {
                if tree.storage_block(main, node).is_none() {
                    let mut s = dna::NodeDenoise::zeroed();
                    s.hdr = 1;
                    s.prefilter = e::CMP_NODE_DENOISE_PREFILTER_ACCURATE as _;
                    tree.set_storage(main, node, &s);
                }
            }
        }
    }
}

fn each_light(main: &mut Main<'_>, f: impl Fn(&mut dna::Light)) {
    for la in main.ids(*b"LA") {
        main.modify::<dna::Light>(la, 0, &f);
    }
}

fn each_world(main: &mut Main<'_>, f: impl Fn(&mut dna::World)) {
    for wo in main.ids(*b"WO") {
        main.modify::<dna::World>(wo, 0, &f);
    }
}

fn each_editing(main: &mut Main<'_>, f: impl Fn(&mut dna::Editing)) {
    for sc in main.ids(*b"SC") {
        if let Some(b) = super::strips::editing(main, sc) {
            main.modify::<dna::Editing>(b, 0, &f);
        }
    }
}

/// Runs `f` on the compositing tree of every scene that has one, with the scene.
fn each_scene_tree(main: &mut Main<'_>, f: impl Fn(&mut dna::bNodeTree, &mut dna::Scene)) {
    for sc in main.ids(*b"SC") {
        let Some(mut scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        if let Some(b) = main.resolve(sc, scene.nodetree) {
            main.modify::<dna::bNodeTree>(b, 0, |t| f(t, &mut scene));
            main.modify::<dna::Scene>(sc, 0, |s| *s = scene);
        }
    }
}

/// 4.2.2: motion blur is a setting of the scene, no longer of each engine.
fn motion_blur(main: &mut Main<'_>) {
    for sc in main.ids(*b"SC") {
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        if dna::str_of(&scene.r.engine) == "CYCLES" {
            if let Some(g) = idprop::cycles(main, sc) {
                let position = match idprop::int_or(main, g, "motion_blur_position", 1) {
                    ..=0 => e::SCE_MB_START,
                    1 => e::SCE_MB_CENTER,
                    _ => e::SCE_MB_END,
                };
                main.modify::<dna::Scene>(sc, 0, |s| s.r.motion_blur_position = position as _);
            }
        } else {
            main.modify::<dna::Scene>(sc, 0, |s| {
                if s.eevee.flag & e::SCE_EEVEE_MOTION_BLUR_ENABLED_DEPRECATED != 0 {
                    s.r.mode |= e::R_MBLUR;
                } else {
                    s.r.mode &= !e::R_MBLUR;
                }
                s.r.motion_blur_position = s.eevee.motion_blur_position_deprecated as _;
                s.r.motion_blur_shutter = s.eevee.motion_blur_shutter_deprecated;
            });
        }
    }
}

/// 4.2.12 (`hue_correct_set_wrapping`): hue curves go round.
fn hue_correct_wrapping(main: &mut Main<'_>) {
    fn wrap(c: &mut dna::CurveMapping) {
        c.flag |= CUMA_DO_CLIP | e::CUMA_USE_WRAPPING;
        c.clipr = dna::rctf { xmin: 0.0, xmax: 1.0, ymin: 0.0, ymax: 1.0 };
        c.curr = c.clipr;
    }
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_HUECORRECT) {
            if tree.ensure_storage(main, node) {
                tree.with_storage::<dna::CurveMapping>(main, node, wrap);
            }
        }
    }
    each_strip(main, |main, _, s, _| {
        for md in main.list_at(modifiers_at(s)) {
            main.modify::<dna::HueCorrectModifierData>(md, 0, |m| wrap(&mut m.curve_mapping));
        }
    });
}

/// 4.2.24: the refraction depth of EEVEE materials becomes a thickness.
fn material_thickness(main: &mut Main<'_>) {
    for ma in main.ids(*b"MA") {
        let Some(m) = main.get::<dna::Material>(ma, 0) else { continue };
        let flag = i32::from(m.blend_flag);
        if flag & e::MA_BL_TRANSLUCENCY != 0 {
            main.modify::<dna::Material>(ma, 0, |m| m.blend_flag |= e::MA_BL_THICKNESS_FROM_SHADOW as i8);
        }
        let tree = main.resolve(ma, m.nodetree).filter(|_| flag & e::MA_BL_SS_REFRACTION != 0 && m.use_nodes != 0);
        let Some(tree) = tree.map(|block| Tree { owner: ma, block }) else { continue };
        main.modify::<dna::Material>(ma, 0, |m| m.thickness_mode = e::MA_THICKNESS_SLAB as _);
        for node in tree.nodes_of(main, e::SH_NODE_OUTPUT_MATERIAL) {
            let (Some(n), Some(thickness)) = (tree.node(main, node), tree.input(main, node, "Thickness")) else {
                continue;
            };
            if tree.socket_link(main, thickness).is_some() {
                continue;
            }
            let value = tree.add_node(main, "ShaderNodeValue");
            tree.place_legacy(main, value, &n, 0.0, -160.0);
            if let Some(out) = tree.output(main, value, "Value") {
                tree.set_float(main, out, m.refract_depth);
                tree.add_link(main, (value, out), (node, thickness));
            }
        }
        tree.update_is_used(main);
    }
}

/// `version_eevee_output_node_get`: the output node EEVEE uses.
pub(super) fn eevee_output_node(main: &Main<'_>, tree: Tree, node_type: i32) -> Option<usize> {
    let mut output: Option<(usize, bNode)> = None;
    for node in tree.nodes_of(main, node_type) {
        let Some(n) = tree.node(main, node) else { continue };
        let active = |n: &bNode| n.flag & e::NODE_DO_OUTPUT != 0;
        let take = match (i32::from(n.custom1), &output) {
            (e::SHD_OUTPUT_ALL | e::SHD_OUTPUT_EEVEE, None) => true,
            (e::SHD_OUTPUT_ALL, Some((_, o))) => i32::from(o.custom1) == e::SHD_OUTPUT_ALL && active(&n) && !active(o),
            (e::SHD_OUTPUT_EEVEE, Some((_, o))) => active(&n) && !active(o),
            _ => false,
        };
        if take {
            output = Some((node, n));
        }
    }
    output.map(|(node, _)| node)
}

/// `do_versions_after_linking_402`.
pub(super) fn do_versions_after_linking_402(main: &mut Main<'_>) {
    if !main.version_file_atleast(402, 15) {
        // Paths of bone collections, now in one list of all of them.
        for ar in main.ids(*b"AR") {
            let Some(adt) = animdata(main, (ar, ar)).and_then(|b| main.get::<dna::AnimData>(b, 0)) else { continue };
            let mut paths: Vec<usize> =
                main.list(ar, adt.drivers.first_).into_iter().filter_map(|f| path_block(main, ar, f)).collect();
            if let Some(a) = main.resolve(ar, adt.action) {
                paths.extend(all_fcurves(main, a).into_iter().filter_map(|f| path_block(main, a, f)));
            }
            for b in paths {
                let path = dna::str_of(main.data(b)).into_owned();
                if let Some(rest) = path.strip_prefix("collections[") {
                    set_string(main, b, &format!("collections_all[{rest}"));
                }
            }
        }
    }
    if !main.version_file_atleast(402, 23) {
        let subsurface = |n: &bNode| i32::from(n.type_legacy) == e::SH_NODE_SUBSURFACE_SCATTERING;
        shift_socket_paths(main, e::NTREE_SHADER, subsurface, 4, 1, 5);
    }
    let eevee = all_scenes_use(main, &["BLENDER_EEVEE"]);
    if !main.version_file_atleast(402, 50) && eevee {
        shadowless_objects(main);
    }
    if !main.version_file_atleast(402, 51) && eevee {
        blend_modes(main);
    }
}

/// `versioning_eevee_shadow_settings` (4.2.50): objects whose materials all cast no shadow.
fn shadowless_objects(main: &mut Main<'_>) {
    for ob in main.ids(*b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
        let Some(slots) = material_slots(main, ob, &o) else { continue };
        let no_shadow = |ma: &Option<usize>| {
            ma.and_then(|m| main.get::<dna::Material>(m, 0)).is_some_and(|m| i32::from(m.blend_shadow) == e::MA_BS_NONE)
        };
        let hide = !slots.is_empty() && slots.iter().all(no_shadow);
        main.modify::<dna::Object>(ob, 0, |o| {
            if hide {
                o.visibility_flag |= e::OB_HIDE_SHADOW;
            } else {
                o.visibility_flag &= !e::OB_HIDE_SHADOW;
            }
        });
    }
}

/// Where the transparency of an EEVEE material comes from (`AlphaSource`).
#[derive(Clone, Copy, PartialEq)]
enum Alpha {
    Opaque,
    Transparent,
    Semi,
    Complex,
}

/// The socket transparency comes from, if one does, and whether its value is the transparency
/// rather than the opacity.
type AlphaSource = (Alpha, Option<usize>, bool);

/// `versioning_eevee_alpha_source_get`.
fn alpha_source(main: &Main<'_>, tree: Tree, sock: usize, depth: usize) -> AlphaSource {
    const OPAQUE: AlphaSource = (Alpha::Opaque, None, false);
    const COMPLEX: AlphaSource = (Alpha::Complex, None, false);
    if depth > 100 {
        return COMPLEX;
    }
    let Some((node, _)) = tree.socket_link(main, sock).and_then(|l| tree.link_from(main, l)) else { return OPAQUE };
    let inputs = tree.sockets(main, node, In);
    let of = |k: usize| inputs.get(k).map_or(OPAQUE, |&s| alpha_source(main, tree, s, depth + 1));
    let linked = |s: usize| tree.socket_link(main, s).is_some();
    match tree.node_type(main, node) {
        e::NODE_REROUTE => of(0),
        e::NODE_GROUP => COMPLEX,
        e::SH_NODE_BSDF_TRANSPARENT => {
            let Some(s) = tree.input(main, node, "Color") else { return OPAQUE };
            let [r, g, b, _] = tree.rgba(main, s);
            if !linked(s) && [r, g, b] == [0.0; 3] {
                OPAQUE
            } else if !linked(s) && [r, g, b] == [1.0; 3] {
                (Alpha::Transparent, Some(s), true)
            } else {
                (Alpha::Semi, Some(s), true)
            }
        }
        e::SH_NODE_MIX_SHADER => {
            let Some(s) = tree.input(main, node, "Fac") else { return OPAQUE };
            let (a, b) = (of(1), of(2));
            let value = tree.float(main, s);
            if !linked(s) && value == 0.0 {
                return a;
            }
            if !linked(s) && value == 1.0 {
                return b;
            }
            match (a.0, b.0) {
                (Alpha::Complex | Alpha::Semi, _) | (_, Alpha::Complex | Alpha::Semi) => COMPLEX,
                (Alpha::Transparent, Alpha::Transparent) => (Alpha::Transparent, None, false),
                (Alpha::Opaque, Alpha::Opaque) => OPAQUE,
                (a, _) => (Alpha::Semi, Some(s), a == Alpha::Opaque),
            }
        }
        e::SH_NODE_ADD_SHADER => {
            let (a, b) = (of(0), of(1));
            match (a.0, b.0) {
                (Alpha::Complex, _) | (_, Alpha::Complex) => COMPLEX,
                (Alpha::Semi, b) if b != Alpha::Opaque => COMPLEX,
                (a, Alpha::Semi) if a != Alpha::Opaque => COMPLEX,
                (Alpha::Opaque, _) => b,
                _ => a,
            }
        }
        ty @ (e::SH_NODE_BSDF_PRINCIPLED | e::SH_NODE_EEVEE_SPECULAR) => {
            let inverted = ty == e::SH_NODE_EEVEE_SPECULAR;
            let Some(s) = tree.input(main, node, if inverted { "Transparency" } else { "Alpha" }) else {
                return OPAQUE;
            };
            let value = tree.float(main, s);
            if !linked(s) && value == 0.0 {
                (Alpha::Transparent, Some(s), inverted)
            } else if !linked(s) && value == 1.0 {
                OPAQUE
            } else {
                (Alpha::Semi, Some(s), inverted)
            }
        }
        _ => OPAQUE,
    }
}

/// 4.2.51: the blend modes of EEVEE materials that are gone become nodes.
fn blend_modes(main: &mut Main<'_>) {
    for ma in main.ids(*b"MA") {
        let Some(m) = main.get::<dna::Material>(ma, 0) else { continue };
        let (method, shadow) = (i32::from(m.blend_method), i32::from(m.blend_shadow));
        let tree = main.resolve(ma, m.nodetree).filter(|_| m.use_nodes != 0).map(|block| Tree { owner: ma, block });
        if let Some(tree) = tree {
            let mixed = (shadow == e::MA_BS_CLIP && method != e::MA_BM_CLIP) || shadow == e::MA_BS_HASHED;
            let kept = matches!(method, e::MA_BM_HASHED | e::MA_BM_BLEND)
                || matches!(shadow, e::MA_BS_NONE | e::MA_BS_SOLID)
                || mixed;
            if !kept {
                let threshold = if method == e::MA_BM_CLIP { m.alpha_threshold } else { 2.0 };
                alpha_threshold(main, tree, threshold);
            }
            if shadow == e::MA_BS_NONE {
                no_shadow(main, tree);
            }
        }
        main.modify::<dna::Material>(ma, 0, |m| {
            m.blend_method = if method == e::MA_BM_BLEND { e::MA_BM_BLEND } else { e::MA_BM_HASHED } as _;
            m.blend_shadow = if shadow == e::MA_BS_SOLID { e::MA_BS_SOLID } else { e::MA_BS_HASHED } as _;
        });
    }
}

/// `versioning_eevee_material_blend_mode_settings`: transparency above a threshold, or none (a
/// threshold of 2), worked into where it comes from.
fn alpha_threshold(main: &mut Main<'_>, tree: Tree, threshold: f32) {
    let Some(output) = eevee_output_node(main, tree, e::SH_NODE_OUTPUT_MATERIAL) else { return };
    let Some(surface) = tree.input(main, output, "Surface") else { return };
    let (_, Some(sock), transparency) = alpha_source(main, tree, surface, 0) else { return };
    let is_color = main.get::<bNodeSocket>(sock, 0).is_some_and(|s| i32::from(s.r#type) == e::SOCK_RGBA);
    let set = |main: &mut Main<'_>, v: f32| {
        if is_color { tree.set_rgba(main, sock, [v, v, v, 1.0]) } else { tree.set_float(main, sock, v) }
    };
    let link = tree.socket_link(main, sock);
    let limit = if transparency { 1.0 - threshold } else { threshold };
    if threshold == 2.0 {
        if let Some(l) = link {
            tree.remove_link(main, l);
        }
        set(main, if transparency { 0.0 } else { 1.0 });
    } else if let Some(l) = link {
        let (Some(from), Some(to)) = (tree.link_from(main, l), tree.link_to(main, l)) else { return };
        tree.remove_link(main, l);
        let (Some(a), Some(b)) = (tree.node(main, from.0), tree.node(main, to.0)) else { return };
        let math = tree.add_node(main, "ShaderNodeMath");
        let width = tree.node(main, math).map_or(0.0, |m| m.width);
        main.modify::<bNode>(math, 0, |m| {
            m.custom1 = e::NODE_MATH_GREATER_THAN as i16;
            m.flag |= e::NODE_COLLAPSED;
            m.parent = b.parent;
            m.locx_legacy = b.locx_legacy - width - 30.0;
            m.locy_legacy = b.locy_legacy.min(a.locy_legacy);
        });
        let inputs = tree.sockets(main, math, In);
        let (Some(&value), Some(&bound), Some(&out)) =
            (inputs.first(), inputs.get(1), tree.sockets(main, math, Out).first())
        else {
            return;
        };
        tree.add_link(main, from, (math, value));
        tree.add_link(main, (math, out), to);
        tree.set_float(main, bound, limit);
    } else {
        let value = if is_color {
            let [r, g, b, _] = tree.rgba(main, sock);
            // Exactly 1 for white, whatever the division gives.
            if r + g + b >= 3.0 { 1.0 } else { (r + g + b) / 3.0 }
        } else {
            tree.float(main, sock)
        };
        set(main, f32::from(u8::from(value > limit)));
    }
}

/// `versioning_eevee_material_shadow_none`: a material that casts no shadow is transparent to
/// shadow rays, in an output node of EEVEE's own.
fn no_shadow(main: &mut Main<'_>, tree: Tree) {
    let Some(old) = eevee_output_node(main, tree, e::SH_NODE_OUTPUT_MATERIAL) else { return };
    let Some(old_node) = tree.node(main, old) else { return };
    let (Some(old_surface), Some(volume)) = (tree.input(main, old, "Surface"), tree.input(main, old, "Volume")) else {
        return;
    };
    let old_link = tree.socket_link(main, old_surface);
    if old_link.is_none() && tree.socket_link(main, volume).is_some() {
        // Only a volume.
        return;
    }
    let mut output = old;
    if i32::from(old_node.custom1) == e::SHD_OUTPUT_ALL {
        main.modify::<bNode>(old, 0, |n| n.custom1 = e::SHD_OUTPUT_CYCLES as i16);
        output = tree.add_node(main, "ShaderNodeOutputMaterial");
        main.modify::<bNode>(output, 0, |n| n.custom1 = e::SHD_OUTPUT_EEVEE as i16);
        tree.place_legacy(main, output, &old_node, 0.0, -old_node.height - 120.0);
        for name in ["Volume", "Displacement", "Thickness"] {
            let from = tree.input(main, old, name).and_then(|s| tree.socket_link(main, s));
            if let (Some(from), Some(s)) = (from.and_then(|l| tree.link_from(main, l)), tree.input(main, output, name))
            {
                tree.add_link(main, from, (output, s));
            }
        }
    }
    let (Some(o), Some(surface)) = (tree.node(main, output), tree.input(main, output, "Surface")) else { return };
    let collapsed = |main: &mut Main<'_>, idname: &str, y: f32| {
        let n = tree.add_node(main, idname);
        main.modify::<bNode>(n, 0, |n| n.flag |= e::NODE_COLLAPSED);
        tree.place_legacy(main, n, &o, 0.0, y);
        n
    };
    let below = -o.height - 120.0;
    let mix = collapsed(main, "ShaderNodeMixShader", below);
    main.modify::<bNode>(mix, 0, |n| dna::set_str(&mut n.label, "Disable Shadow"));
    let inputs = tree.sockets(main, mix, In);
    let (Some(&factor), Some(&first), Some(&second), Some(&mixed)) =
        (inputs.first(), inputs.get(1), inputs.get(2), tree.sockets(main, mix, Out).first())
    else {
        return;
    };
    if let Some(from) = old_link.and_then(|l| tree.link_from(main, l)) {
        tree.add_link(main, from, (mix, first));
        if let Some(l) = tree.socket_link(main, surface) {
            tree.remove_link(main, l);
        }
    }
    tree.add_link(main, (mix, mixed), (output, surface));
    let light_path = collapsed(main, "ShaderNodeLightPath", below + 35.0);
    if let Some(is_shadow) = tree.output(main, light_path, "Is Shadow Ray") {
        tree.add_link(main, (light_path, is_shadow), (mix, factor));
        for s in tree.sockets(main, light_path, Out) {
            if s != is_shadow {
                main.modify::<bNodeSocket>(s, 0, |s| s.flag |= e::SOCK_HIDDEN as i16);
            }
        }
    }
    let transparent = collapsed(main, "ShaderNodeBsdfTransparent", below - 35.0);
    if let Some(bsdf) = tree.output(main, transparent, "BSDF") {
        tree.add_link(main, (transparent, bsdf), (mix, second));
    }
}
