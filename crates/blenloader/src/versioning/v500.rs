// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_500.cc (v5.3.1).

use super::anim::{animdata, animdata_ensure, path_block, set_string, shift_socket_paths};
use super::attributes::{self, unique_name_with};
use super::common::*;
use super::enums as e;
use super::idprop;
use super::mesh;
use super::nodes::{InOut, Tree, hash_string, random_id, trees_of};
use super::strips::{each_modifier, each_strip, editing, head, modifiers_at, modify_head, strips};
use super::v500_nodes as nodes;
use crate::bmain::{ListAt, Main};
use InOut::{In, Out};
use blenlib::math_color::srgb_to_linearrgb_v3;
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{DnaStruct, Ptr, bNode};

/// `do_versions_after_linking_500`.
pub(super) fn do_versions_after_linking_500(main: &mut Main<'_>) {
    if !main.version_file_atleast(500, 9) {
        each_scene(main, |s| {
            if dna::str_of(&s.r.engine) == "BLENDER_EEVEE_NEXT" {
                dna::set_str(&mut s.r.engine, "BLENDER_EEVEE");
            }
        });
    }
    if !main.version_file_atleast(500, 27) {
        nodes::generic_nodes_after_linking(main);
    }
    if !main.version_file_atleast(500, 37) {
        // Caches of simulations compressed with methods that are gone. Not ported yet: saying that
        // such a cache on disk can't be read any more.
        point_cache_compression(main);
    }
    if !main.version_file_atleast(500, 41) {
        composite_nodes(main);
    }
    if !main.version_file_atleast(500, 54) {
        hidden_pose_bones(main);
    }
    if !main.version_file_atleast(500, 57) {
        nodes::sun_beams(main);
    }
    if !main.version_file_atleast(500, 63) {
        sequencer_scenes(main);
    }
    if !main.version_file_atleast(500, 66) {
        for (node_type, first, offset, total) in [
            (e::CMP_NODE_GLARE, 1, 2, 22),
            (e::CMP_NODE_MASK, 0, 1, 7),
            (e::CMP_NODE_SCALE, 1, 1, 8),
            (e::CMP_NODE_KEYING, 13, 1, 16),
            (e::CMP_NODE_KUWAHARA, 2, 1, 7),
            (e::CMP_NODE_LENSDIST, 1, 1, 6),
            (e::CMP_NODE_BLUR, 2, 1, 5),
            (e::CMP_NODE_TONEMAP, 1, 1, 9),
        ] {
            let of_type = |n: &dna::bNode| i32::from(n.type_legacy) == node_type;
            shift_socket_paths(main, e::NTREE_COMPOSIT, of_type, first, offset, total);
        }
    }
    if !main.version_file_atleast(500, 97) {
        transform_strips(main);
    }
    if !main.version_file_atleast(500, 101) {
        // Location, rotation and scale.
        each_tool_settings(main, |ts| ts.fix_to_cam_flag = 1 | 2 | 4);
    }
    if !main.version_file_atleast(500, 110) {
        bone_hide_drivers(main);
    }
}

/// `blo_do_versions_500`. Not ported yet: checking the import method of asset browsers (a
/// matter of the user's preferences).
pub(super) fn do_versions_500(main: &mut Main<'_>) {
    if !main.version_file_atleast(500, 1) {
        for me in main.ids(*b"ME") {
            mesh::mask_and_normals_to_generic(main, me);
            mesh::rename_uv_seam(main, me);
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
    if !main.version_file_atleast(500, 2) {
        for pt in main.ids(*b"PT") {
            attributes::customdata_to_storage(
                main,
                pt,
                &[(0, offset_of!(dna::PointCloud, pdata_legacy), offset_of!(dna::PointCloud, totpoint))],
                offset_of!(dna::PointCloud, attribute_storage),
            );
        }
    }
    if !main.version_file_atleast(500, 3) {
        nodes::closure_structure_types(main);
    }
    if !main.version_file_atleast(500, 7) {
        const UV_SELECT_ISLAND: u8 = 1 << 3;
        each_tool_settings(main, |ts| {
            if ts.uv_selectmode as u8 & UV_SELECT_ISLAND != 0 {
                ts.uv_selectmode = e::UV_SELECT_VERT as _;
                ts.uv_flag |= e::UV_FLAG_SELECT_ISLAND as i8;
            }
        });
    }
    if !main.version_file_atleast(500, 8) {
        nodes::extension_storage(main, 8);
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
    if !main.version_file_atleast(500, 13) {
        rename_sockets(main, e::CMP_NODE_VIEW_LEVELS, &[In, Out], &[("Std Dev", "Standard Deviation")]);
    }
    if !main.version_file_atleast(500, 14) {
        nodes::combine_and_separate_color(main);
    }
    if !main.version_file_atleast(500, 15) {
        rename_sockets(main, e::CMP_NODE_ROTATE, &[In, Out], &[("Degr", "Angle")]);
    }
    if !main.version_file_atleast(500, 17) {
        // `do_version_scene_remove_use_nodes`: compositing switched off with "Use Nodes".
        each_scene(main, |s| {
            let has_tree = !s.nodetree.is_null() || !s.compositing_node_group.is_null();
            if has_tree && s.use_nodes == 0 {
                s.r.scemode &= !e::R_DOCOMP;
            }
        });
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
    if !main.version_file_atleast(500, 21) {
        nodes::normal_node_dot_product(main);
    }
    if !main.version_file_atleast(500, 25) {
        // `version_seq_text_from_legacy`: the text of text strips is as long as it needs to be.
        each_strip(main, |main, sc, _, strip| {
            let Some(b) = main.resolve(sc, strip.effectdata).filter(|_| strip.r#type as i32 == e::STRIP_TYPE_TEXT)
            else {
                return;
            };
            let Some(v) = main.get::<dna::TextVars>(b, 0) else { return };
            if main.resolve(sc, v.text_ptr).is_none() {
                let text = dna::str_of(&v.text_legacy).into_owned();
                let ptr = main.add_str(sc, &text);
                main.modify::<dna::TextVars>(b, 0, |v| {
                    v.text_ptr = ptr;
                    v.text_len_bytes = text.len() as i32;
                });
            }
        });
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
    if !main.version_file_atleast(500, 27) {
        nodes::generic_nodes(main);
    }
    if !main.version_file_atleast(500, 28) {
        nodes::split_node_rotation(main);
    }
    if !main.version_file_atleast(500, 30) {
        for sr in main.ids(*b"SN") {
            for space in spaces::<dna::SpaceFile>(main, sr) {
                let Some(s) = main.get::<dna::SpaceFile>(space, 0) else { continue };
                if i32::from(s.browse_mode) != e::FILE_BROWSE_MODE_ASSETS {
                    continue;
                }
                if let Some(b) = main.resolve(sr, s.asset_params) {
                    main.modify::<dna::FileAssetSelectParams>(b, 0, |p| {
                        p.base_params.filter_id |= e::FILTER_ID_SCE as u64
                    });
                }
            }
        }
    }
    if !main.version_file_atleast(500, 32) {
        nodes::translate_wrap_to_extension(main);
    }
    if !main.version_file_atleast(500, 32) {
        for me in main.ids(*b"ME") {
            main.modify::<dna::Mesh>(me, 0, |m| m.radial_symmetry = [1, 1, 1]);
        }
    }
    if !main.version_file_atleast(500, 33) {
        for cv in main.ids(*b"CV") {
            attributes::curves_customdata_to_storage(main, cv, offset_of!(dna::Curves, geometry));
        }
        for gp in main.ids(*b"GP") {
            attributes::grease_pencil_customdata_to_storage(main, gp);
        }
    }
    if !main.version_file_atleast(500, 34) {
        nodes::extension_storage(main, 34);
    }
    if !main.version_file_atleast(500, 35) {
        nodes::extension_storage(main, 35);
    }
    if !main.version_file_atleast(500, 36) {
        rename_sockets(
            main,
            e::CMP_NODE_ZCOMBINE,
            &[In],
            &[("Image", "A"), ("Image_001", "B"), ("Z", "Depth A"), ("Z_001", "Depth B")],
        );
        rename_sockets(main, e::CMP_NODE_ZCOMBINE, &[Out], &[("Image", "Result"), ("Z", "Depth")]);
    }
    if !main.version_file_atleast(500, 38) {
        nodes::geometry_options_to_inputs(main);
    }
    if !main.version_file_atleast(500, 39) {
        // `modifier_persistent_uid_init` for every strip modifier.
        each_strip(main, |main, _, s, _| {
            let mut taken = Vec::new();
            for md in main.list_at(modifiers_at(s)) {
                let Some(head) = head::<dna::StripModifierData>(main, md) else { continue };
                let uid = random_id(hash_string(&dna::str_of(&head.name)) as u32, |id| taken.contains(&id));
                taken.push(uid);
                modify_head::<dna::StripModifierData>(main, md, |m| m.persistent_uid = uid);
            }
        });
    }
    if !main.version_file_atleast(500, 40) {
        grease_pencil_brush_jitter(main);
    }
    if !main.version_file_atleast(500, 42) {
        each_scene(main, |s| nodes::format_media_type(&mut s.r.im_format));
        nodes::file_output_media_types(main);
    }
    if !main.version_file_atleast(500, 43) {
        nodes::world_use_nodes(main);
    }
    if !main.version_file_atleast(500, 45) {
        nodes::more_geometry_options_to_inputs(main);
    }
    if !main.version_file_atleast(500, 48) {
        nodes::extension_storage(main, 48);
    }
    if !main.version_file_atleast(500, 49) {
        nodes::extension_storage(main, 49);
    }
    if !main.version_file_atleast(500, 50) {
        nodes::extension_storage(main, 50);
    }
    if !main.version_file_atleast(500, 51) {
        nodes::extension_storage(main, 51);
    }
    if !main.version_file_atleast(500, 54) {
        nodes::file_output_items(main);
    }
    if !main.version_file_atleast(500, 56) {
        nodes::normal_map_base(main);
    }
    if !main.version_file_atleast(500, 58) {
        each_object_modifier::<dna::GreasePencilLineartModifierData>(main, |m| {
            if m.radius == 0.0 {
                m.radius = f32::from(m.thickness_legacy) * super::v402::LEGACY_RADIUS_CONVERSION_FACTOR;
            }
        });
    }
    if !main.version_file_atleast(500, 61) {
        nodes::gamma_node(main);
    }
    if !main.version_file_atleast(500, 63) {
        each_scene(main, |s| {
            let multires = i32::from(s.r.bake_flag) & e::R_BAKE_MULTIRES != 0;
            if multires {
                s.r.bake.r#type = s.r.bake_mode as _;
                s.r.bake.flag |= (i32::from(s.r.bake_flag) & (e::R_BAKE_MULTIRES | e::R_BAKE_LORES_MESH)) as i16;
                s.r.bake.margin_type = s.r.bake_margin_type as _;
                s.r.bake.margin = s.r.bake_margin;
            } else {
                s.r.bake.r#type = e::R_BAKE_NORMALS as _;
            }
        });
    }
    if !main.version_file_atleast(500, 62) {
        const R_BAKE_SPACE_OBJECT: i8 = 2;
        each_scene(main, |s| s.r.bake.displacement_space = R_BAKE_SPACE_OBJECT);
    }
    if !main.version_file_atleast(500, 64) {
        nodes::split_in_and_out_sockets(main);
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
    if !main.version_file_atleast(500, 66) {
        nodes::compositor_options_to_inputs(main);
    }
    if !main.version_file_atleast(500, 67) {
        nodes::closure_and_bundle_storage(main);
    }
    if !main.version_file_atleast(500, 68) {
        sequencer_meta_stack(main);
    }
    if !main.version_file_atleast(500, 71) {
        each_tool_settings(main, |ts| ts.uvsculpt.size = ts.uvsculpt.size.wrapping_mul(2));
    }
    if !main.version_file_atleast(500, 72) {
        // Brushes get curves for how pressure changes their size, strength and jitter.
        for br in main.ids(*b"BR") {
            let Some(mut brush) = main.get::<dna::Brush>(br, 0) else { continue };
            for curve in [&mut brush.curve_size, &mut brush.curve_strength, &mut brush.curve_jitter] {
                if main.resolve(br, *curve).is_none() {
                    *curve = line_curve(main, br, true, |_| {});
                }
            }
            main.modify::<dna::Brush>(br, 0, |b| *b = brush);
        }
    }
    if !main.version_file_atleast(500, 73) {
        // Old files written on Windows end lines of text with `\r`.
        for cu in main.ids(*b"CU") {
            let text = main.get::<dna::Curve>(cu, 0).and_then(|c| main.resolve(cu, c.str));
            if let Some(b) = text {
                let bytes = main.data(b).iter().map(|&c| if c == b'\r' { b'\n' } else { c }).collect();
                main.set_raw(b, 0, bytes);
            }
        }
    }
    if !main.version_file_atleast(500, 74) {
        // The first modifier of a strip is the active one, and all are unfolded.
        each_strip(main, |main, _, s, _| {
            for (k, md) in main.list_at(modifiers_at(s)).into_iter().enumerate() {
                modify_head::<dna::StripModifierData>(main, md, |m| {
                    if k == 0 {
                        m.flag |= e::STRIP_MODIFIER_FLAG_ACTIVE as u32;
                    } else {
                        m.flag &= !(e::STRIP_MODIFIER_FLAG_ACTIVE as u32);
                    }
                    m.layout_panel_open_flag |= e::UI_PANEL_DATA_EXPAND_ROOT as u16;
                });
            }
        });
    }
    if !main.version_file_atleast(500, 75) {
        rename_sockets(main, e::CMP_NODE_RGB, &[In, Out], &[("RGBA", "Color")]);
    }
    if !main.version_file_atleast(500, 81) {
        nodes::material_use_nodes(main);
    }
    if !main.version_file_atleast(500, 82) {
        nodes::matte_options_to_inputs(main);
    }
    if !main.version_file_atleast(500, 83) {
        nodes::double_edge_mask_options(main);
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
    if main.version_file_atleast(500, 23) && !main.version_file_atleast(500, 85) {
        nodes::sky_models(main);
    }
    if !main.version_file_atleast(500, 86) {
        nodes::viewer_items(main);
    }
    if !main.version_file_atleast(500, 87) {
        rename_sockets(main, e::CMP_NODE_ALPHAOVER, &[In], &[("Image_001", "Foreground"), ("Image", "Background")]);
    }
    if !main.version_file_atleast(500, 88) {
        nodes::displace_scale(main);
    }
    if !main.version_file_atleast(500, 89) {
        nodes::bokeh_blur_size(main);
        // Clip editors of files that had no overlay settings show overlays and the cursor.
        each_space::<dna::SpaceClip>(main, |s| {
            if s.overlay.flag == 0 {
                s.overlay.flag |= e::SC_SHOW_OVERLAYS | e::SC_SHOW_CURSOR;
            }
        });
    }
    if !main.version_file_atleast(500, 92) {
        adaptive_subdivision(main);
    }
    if !main.version_file_atleast(500, 95) {
        for ca in main.ids(*b"CA") {
            main.modify::<dna::Camera>(ca, 0, |c| c.composition_guide_color = [0.5, 0.5, 0.5, 1.0]);
        }
    }
    if !main.version_file_atleast(500, 97) {
        nodes::menu_optional_labels(main);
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
    if !main.version_file_atleast(405, 103) {
        nodes::lift_gamma_gain(main);
    }
    if !main.version_file_atleast(500, 104) {
        // The same for the dope sheet's overlays.
        each_space::<dna::SpaceAction>(main, |s| {
            if s.overlays.flag == 0 {
                s.overlays.flag |= e::ADS_OVERLAY_SHOW_OVERLAYS | e::ADS_SHOW_SCENE_STRIP_FRAME_RANGE;
            }
        });
    }
    if !main.version_file_atleast(500, 105) {
        for me in main.ids(*b"ME") {
            mesh::uv_select_to_single_attribute(main, me);
        }
    }
    if !main.version_file_atleast(500, 106) {
        rename_sockets(
            main,
            e::CMP_NODE_COLORCORRECTION,
            &[In],
            &[
                ("Master Lift", "Master Offset"),
                ("Highlights Lift", "Highlights Offset"),
                ("Midtones Lift", "Midtones Offset"),
                ("Shadows Lift", "Shadows Offset"),
            ],
        );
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
    if !main.version_file_atleast(500, 109) {
        nodes::repair_links(main);
    }
    if !main.version_file_atleast(500, 112) {
        // Pointers from before 2.42, never cleared since.
        for me in main.ids(*b"ME") {
            main.modify::<dna::Mesh>(me, 0, |m| {
                (m.mpoly, m.mloop, m.mvert, m.medge) = (Ptr::NULL, Ptr::NULL, Ptr::NULL, Ptr::NULL);
                (m.dvert, m.mtface, m.tface, m.mcol, m.mface) = (Ptr::NULL, Ptr::NULL, Ptr::NULL, Ptr::NULL, Ptr::NULL);
            });
        }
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
    if !main.version_file_atleast(501, 4) {
        nodes::unmute(main);
    }
    if !main.version_file_atleast(500, 114) {
        each_modifier(main, |m| m.ui_expand_flag = m.layout_panel_open_flag & e::UI_PANEL_DATA_EXPAND_ROOT as u16);
    }
    if !main.version_file_atleast(500, 115) {
        nodes::clear_embedded_interfaces(main);
    }
    if !main.version_file_atleast(500, 117) {
        nodes::gradient_texture(main);
    }
}

/// `version_node_socket_name` in every compositor tree.
fn rename_sockets(main: &mut Main<'_>, node_type: i32, ios: &[InOut], renames: &[(&str, &str)]) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        tree.rename_sockets(main, node_type, ios, renames);
    }
}

/// `do_version_convert_gp_jitter_values` (5.0.40): grease pencil brushes use the common colour
/// jitter.
fn grease_pencil_brush_jitter(main: &mut Main<'_>) {
    for br in brushes_with_gpencil_settings(main) {
        let Some(mut brush) = main.get::<dna::Brush>(br, 0) else { continue };
        // Brushes of 4.5 may have it already.
        if brush.flag2 & e::BRUSH_JITTER_COLOR != 0 || brush.hsv_jitter != [0.0; 3] {
            continue;
        }
        let settings = main.resolve(br, brush.gpencil_settings);
        let Some(gs) = settings.and_then(|b| main.get::<dna::BrushGpencilSettings>(b, 0)) else { continue };
        let jitter = [gs.random_hue, gs.random_saturation, gs.random_value];
        if jitter != [0.0; 3] {
            brush.flag2 |= e::BRUSH_JITTER_COLOR;
        }
        brush.hsv_jitter = jitter;
        brush.curve_rand_hue = copy_curve_mapping(main, br, gs.curve_rand_hue);
        brush.curve_rand_saturation = copy_curve_mapping(main, br, gs.curve_rand_saturation);
        brush.curve_rand_value = copy_curve_mapping(main, br, gs.curve_rand_value);
        main.modify::<dna::Brush>(br, 0, |b| *b = brush);
    }
}

/// `sequencer_remove_listbase_pointers` (5.0.68) with `seq::meta_stack_set`: the open meta strips
/// are listed again from the innermost one out.
fn sequencer_meta_stack(main: &mut Main<'_>) {
    for sc in main.ids(*b"SC") {
        let Some(ed_block) = editing(main, sc) else { continue };
        let at = ListAt { block: ed_block, offset: offset_of!(dna::Editing, metastack) };
        let Some(last) = main.list_at(at).last().and_then(|&b| main.get::<dna::MetaStack>(b, 0)) else { continue };
        let open = last.parent_strip;
        main.modify::<dna::Editing>(ed_block, 0, |ed| ed.current_meta_strip = open);
    }
}

/// `do_version_adaptive_subdivision` (5.0.92): Cycles' settings of objects become settings of
/// their Subdivision Surface modifiers.
fn adaptive_subdivision(main: &mut Main<'_>) {
    let experimental = main
        .ids(*b"SC")
        .into_iter()
        .filter_map(|sc| idprop::cycles(main, sc))
        .any(|g| idprop::bool_or(main, g, "feature_set", false));
    for ob in main.ids(*b"OB") {
        let group = idprop::cycles(main, ob);
        let adaptive =
            experimental && group.is_some_and(|g| idprop::bool_or(main, g, "use_adaptive_subdivision", false));
        let dicing_rate = group.map_or(1.0, |g| idprop::float_or(main, g, "dicing_rate", 1.0));
        for md in modifiers(main, ob) {
            main.modify::<dna::SubsurfModifierData>(md, 0, |m| {
                m.adaptive_space = e::SUBSURF_ADAPTIVE_SPACE_PIXEL as _;
                m.adaptive_pixel_size = dicing_rate;
                m.adaptive_object_edge_length = 0.01;
                if adaptive {
                    m.flags |= e::eSubsurfModifierFlag_UseAdaptiveSubdivision as i16;
                }
            });
        }
    }
}

/// `do_version_remove_lzo_and_lzma_compression` (5.0.37) for the caches in the blocks of each
/// object's scope.
fn point_cache_compression(main: &mut Main<'_>) {
    for i in 0..main.blocks.len() {
        main.modify::<dna::PointCache>(i, 0, |c| {
            if matches!(
                i32::from(c.compression),
                e::PTCACHE_COMPRESS_LZO_DEPRECATED | e::PTCACHE_COMPRESS_LZMA_DEPRECATED
            ) {
                c.compression = e::PTCACHE_COMPRESS_ZSTD_FILTERED as _;
            }
        });
    }
}

/// `version_get_scene_compositor_node_tree`.
pub(super) fn scene_compositor(main: &Main<'_>, sc: usize) -> Option<Tree> {
    let scene = main.get::<dna::Scene>(sc, 0)?;
    if !main.version_file_atleast(500, 4) {
        return main.resolve(sc, scene.nodetree).map(|block| Tree { owner: sc, block });
    }
    let block = main.resolve(sc, scene.compositing_node_group)?;
    main.get::<dna::bNodeTree>(block, 0).map(|_| Tree { owner: block, block })
}

/// 5.0.41: Composite nodes become Group Outputs of a tree that has an interface with one image in
/// and one out (`do_version_composite_node_in_scene_tree`); those in groups go.
fn composite_nodes(main: &mut Main<'_>) {
    for sc in main.ids(*b"SC") {
        let Some(tree) = scene_compositor(main, sc) else { continue };
        nodes::clear_interface(main, tree);
        let input = add_interface_socket(main, tree, "Image", "NodeSocketColor", e::NODE_INTERFACE_SOCKET_INPUT);
        let output = add_interface_socket(main, tree, "Image", "NodeSocketColor", e::NODE_INTERFACE_SOCKET_OUTPUT);
        // Outputs come first (`find_valid_insert_position_for_item`).
        let array = super::anim::add_pointer_array(main, tree.owner, &[output, input]);
        main.modify::<dna::bNodeTree>(tree.block, 0, |t| {
            t.tree_interface.root_panel.items_array = array;
            t.tree_interface.root_panel.items_num = 2;
        });
        let mut active = None;
        for node in tree.nodes_of(main, e::CMP_NODE_COMPOSITE_DEPRECATED).into_iter().rev() {
            active = composite_node(main, tree, node, output);
        }
        if let Some(active) = active {
            for node in tree.nodes_of(main, e::NODE_GROUP_OUTPUT) {
                main.modify::<bNode>(node, 0, |n| n.flag &= !e::NODE_DO_OUTPUT);
            }
            main.modify::<bNode>(active, 0, |n| n.flag |= e::NODE_DO_OUTPUT);
        }
    }
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_COMPOSITE_DEPRECATED).into_iter().rev() {
            tree.remove_node(main, node);
        }
    }
}

/// `do_version_composite_node_in_scene_tree`: the Group Output node that takes a Composite node's
/// place, if it was active.
fn composite_node(main: &mut Main<'_>, tree: Tree, node: usize, interface: usize) -> Option<usize> {
    let n = tree.node(main, node)?;
    if n.flag & e::NODE_DO_OUTPUT == 0 {
        tree.remove_node(main, node);
        return None;
    }
    let image = tree.input(main, node, "Image")?;
    let output = tree.add_node(main, "NodeGroupOutput");
    tree.place(main, output, n.parent, n.location);
    // Its sockets come from the interface: the image and the empty one that takes new links.
    for s in tree.sockets(main, output, In) {
        tree.free_socket(main, output, In, s);
    }
    let identifier = main
        .get::<dna::bNodeTreeInterfaceSocket>(interface, 0)
        .and_then(|s| main.string(tree.owner, s.identifier))
        .unwrap_or_default();
    let new = tree.add_static_named_socket(main, output, In, "NodeSocketColor", &identifier, "Image");
    tree.add_static_named_socket(main, output, In, "NodeSocketVirtual", "__extend__", "");
    let colour = tree.rgba(main, image);
    tree.set_rgba(main, new, colour);
    tree.relink_input(main, image, (output, new));
    tree.remove_node(main, node);
    Some(output)
}

/// `bNodeTreeInterface::add_socket`: a new interface socket with the tree's next identifier, in no
/// panel yet.
pub(super) fn add_interface_socket(main: &mut Main<'_>, tree: Tree, name: &str, socket_type: &str, flag: i32) -> usize {
    let mut uid = 0;
    main.modify::<dna::bNodeTree>(tree.block, 0, |t| {
        uid = t.tree_interface.next_uid;
        t.tree_interface.next_uid += 1;
    });
    let mut s = dna::bNodeTreeInterfaceSocket::zeroed();
    s.item.item_type = 1;
    s.flag = flag;
    s.name_ = main.add_str(tree.owner, name);
    s.description_ = main.add_str(tree.owner, "");
    s.socket_type = main.add_str(tree.owner, socket_type);
    s.identifier = main.add_str(tree.owner, &format!("Socket_{uid}"));
    if let Some((ty, subtype)) = super::nodes::socket_type(socket_type)
        && let Some((sdna, bytes)) = super::nodes::socket_value_new(ty, subtype)
    {
        let b = main.add_bytes(tree.owner, sdna as u32, 1, bytes);
        s.socket_data = main.address(b);
    }
    main.add_struct(tree.owner, &s)
}

/// 5.0.54: whether a bone is hidden in pose mode is kept by each object.
fn hidden_pose_bones(main: &mut Main<'_>) {
    for ob in main.ids(*b"OB") {
        let Some(object) = main.get::<dna::Object>(ob, 0) else { continue };
        if i32::from(object.r#type) != e::OB_ARMATURE {
            continue;
        }
        let Some(ar) = main.resolve(ob, object.data) else { continue };
        let hidden: Vec<String> = bones(main, ar)
            .into_iter()
            .filter_map(|b| main.get::<dna::Bone>(b, 0))
            .filter(|b| b.flag & e::BONE_HIDDEN_P != 0)
            .map(|b| dna::str_of(&b.name).into_owned())
            .collect();
        for p in pose_channels(main, ob) {
            main.modify::<dna::bPoseChannel>(p, 0, |p| {
                if hidden.iter().any(|n| *n == dna::str_of(&p.name)) {
                    p.drawflag |= e::PCHAN_DRAW_HIDDEN as i8;
                } else {
                    p.drawflag &= !(e::PCHAN_DRAW_HIDDEN as i8);
                }
            });
        }
    }
}

/// 5.0.63: a workspace whose window shows a sequencer edits that window's scene.
fn sequencer_scenes(main: &mut Main<'_>) {
    for wm in main.ids(*b"WM") {
        let Some(w) = main.get::<dna::wmWindowManager>(wm, 0) else { continue };
        for win in main.list(wm, w.windows.first_) {
            let Some(win) = main.get::<dna::wmWindow>(win, 0) else { continue };
            let hook = main.resolve(wm, win.workspace_hook);
            let Some(hook) = hook.and_then(|b| main.get::<dna::WorkSpaceInstanceHook>(b, 0)) else { continue };
            let Some(ws) = main.resolve(wm, hook.active) else { continue };
            let Some(workspace) = main.get::<dna::WorkSpace>(ws, 0) else { continue };
            // The layout this window shows, and its screen.
            let layout = main
                .list(ws, workspace.hook_layout_relations.first_)
                .into_iter()
                .filter_map(|r| main.get::<dna::WorkSpaceDataRelation>(r, 0))
                .find(|r| r.parentid == win.winid)
                .and_then(|r| main.resolve(ws, r.value))
                .and_then(|b| main.get::<dna::WorkSpaceLayout>(b, 0));
            let Some(screen) = layout.and_then(|l| main.resolve(ws, l.screen)) else { continue };
            let Some(sc) = main.resolve(wm, win.scene) else { continue };
            if !spaces::<dna::SpaceSeq>(main, screen).is_empty() && editing(main, sc).is_some() {
                main.modify::<dna::WorkSpace>(ws, 0, |w| w.sequencer_scene = win.scene);
            }
        }
    }
}

/// `sequencer_substitute_transform_effects` (5.0.97): transform effects become a blur of nothing
/// whose own transform does it.
fn transform_strips(main: &mut Main<'_>) {
    const OLD: &str = "Transform Placeholder (Migrated)";
    for sc in main.ids(*b"SC") {
        let all = strips(main, sc);
        for &s in &all {
            let (Some(strip), Some(scene)) = (main.get::<dna::Strip>(s, 0), main.get::<dna::Scene>(sc, 0)) else {
                continue;
            };
            if strip.r#type as i32 != e::STRIP_TYPE_TRANSFORM_LEGACY {
                continue;
            }
            let effect = main.resolve(sc, strip.effectdata);
            let Some(tv) = effect.and_then(|b| main.get::<dna::TransformVarsLegacy>(b, 0)) else { continue };
            let data = main.resolve(sc, strip.data).and_then(|b| main.get::<dna::StripData>(b, 0));
            if let Some(transform) = data.and_then(|d| main.resolve(sc, d.transform)) {
                let percent =
                    if tv.percent == 1 { [scene.r.xsch as f32 / 100.0, scene.r.ysch as f32 / 100.0] } else { [1.0; 2] };
                main.modify::<dna::StripTransform>(transform, 0, |t| {
                    t.xofs += tv.xIni * percent[0];
                    t.yofs += tv.yIni * percent[1];
                    t.scale_x *= tv.ScalexIni;
                    t.scale_y *= tv.ScaleyIni;
                    t.rotation += tv.rotIni * (std::f64::consts::PI / 180.0) as f32;
                });
            }
            if let Some(b) = effect {
                main.remove(b);
            }
            let blur = main.add_data(sc, &[dna::GaussianBlurVars { size_x: 0.0, size_y: 0.0 }]);
            let names: Vec<String> = all
                .iter()
                .filter(|&&o| o != s)
                .filter_map(|&o| main.get::<dna::Strip>(o, 0))
                .map(|o| dna::str_of(&o.name).into_owned())
                .collect();
            // `name + 2`: a strip's name follows "SQ".
            let name = unique_name_with('.', OLD, |n| names.iter().any(|t| t.get(2..) == Some(n)));
            main.modify::<dna::Strip>(s, 0, |s| {
                s.r#type = e::STRIP_TYPE_GAUSSIAN_BLUR as u32;
                s.effectdata = blur;
                dna::set_str(&mut s.name, &format!("SQ{name}"));
            });
            // The paths of the old name are left as they are, as in the original.
            if name != OLD {
                rename_strip_paths(main, sc, OLD, &name);
            }
        }
    }
}

/// The animation of a strip that changed its name (`BKE_animdata_fix_paths` in
/// `seq::ensure_unique_name`).
fn rename_strip_paths(main: &mut Main<'_>, sc: usize, old: &str, new: &str) {
    let key = |n: &str| format!("[\"{}\"]", super::anim::escape(n));
    let rename = (String::from("sequence_editor.strips_all"), key(old), key(new));
    super::anim::fix_paths(main, (sc, sc), &[rename]);
}

/// `version_bone_hide_property_driver` (5.0.110): drivers of bones' "hide" move from the armature
/// to every object using it, to drive the pose's bones.
fn bone_hide_drivers(main: &mut Main<'_>) {
    for ar in main.ids(*b"AR") {
        let Some(adt) = animdata(main, (ar, ar)) else { continue };
        let at = ListAt { block: adt, offset: offset_of!(dna::AnimData, drivers) };
        let moving: Vec<(usize, String)> = main
            .list_at(at)
            .into_iter()
            .filter_map(|d| {
                let path = dna::str_of(main.data(path_block(main, ar, d)?)).into_owned();
                (path.starts_with("bones[") && path.ends_with("\"].hide")).then_some((d, path))
            })
            .collect();
        let address = main.address(ar);
        let users: Vec<usize> = main
            .ids(*b"OB")
            .into_iter()
            .filter(|&ob| {
                main.get::<dna::Object>(ob, 0)
                    .is_some_and(|o| i32::from(o.r#type) == e::OB_ARMATURE && o.data == address)
            })
            .collect();
        if moving.is_empty() || users.is_empty() {
            continue;
        }
        for &ob in &users {
            let target = animdata_ensure(main, (ob, ob));
            for (d, path) in &moving {
                let copy = idprop::copy(main, *d, ob);
                if let Some(b) = path_block(main, ob, copy) {
                    set_string(main, b, &format!("pose.{path}"));
                }
                main.addtail(ListAt { block: target, offset: offset_of!(dna::AnimData, drivers) }, copy);
            }
        }
        for (d, _) in moving {
            main.remlink(at, d);
            main.remove_deep(d, &[]);
        }
    }
}
