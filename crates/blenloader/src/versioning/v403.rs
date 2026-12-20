// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_403.cc (v5.3.1).

use super::anim::shift_socket_paths;
use super::attributes::unique_name_with;
use super::common::*;
use super::enums as e;
use super::nodes::{InOut, Tree, all_trees, trees_of};
use crate::bmain::Main;
use InOut::{In, Out};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{Ptr, bNode, bNodeSocket};

/// `blo_do_versions_403`.
pub(super) fn do_versions_403(main: &mut Main<'_>) {
    if !main.version_file_atleast(403, 2) {
        each_space::<dna::SpaceNode>(main, |s| s.flag &= !(e::SNODE_FLAG_UNUSED_5 as i16));
    }
    if !main.version_file_atleast(403, 3) {
        // Grease pencil brushes use the common strength; their simplify threshold is in pixels.
        for br in brushes_with_gpencil_settings(main) {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            let Some(gs) = main.resolve(br, brush.gpencil_settings) else { continue };
            let Some(settings) = main.get::<dna::BrushGpencilSettings>(gs, 0) else { continue };
            main.modify::<dna::Brush>(br, 0, |b| b.alpha = settings.draw_strength);
            main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                g.simplify_px = g.simplify_f / super::v402::LEGACY_RADIUS_CONVERSION_FACTOR * 0.1;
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
    if !main.version_file_atleast(403, 8) {
        brush_assets(main);
    }
    if !main.version_file_atleast(403, 9) {
        // Attributes of hair curves that had no valid default.
        for cv in main.ids(*b"CV") {
            let Some(c) = main.get::<dna::Curves>(cv, 0) else { continue };
            let layers = main.resolve(cv, c.geometry.curve_data_legacy.layers);
            for l in layers.map(|b| main.get_all::<dna::CustomDataLayer>(b)).unwrap_or_default() {
                let Some(b) = main.resolve(cv, l.data) else { continue };
                match (l.r#type, &*dna::str_of(&l.name)) {
                    (e::CD_PROP_INT32, "resolution") => {
                        let data = main.data(b).as_chunks::<4>().0.iter();
                        let data = data.flat_map(|v| i32::from_le_bytes(*v).max(1).to_le_bytes()).collect();
                        main.set_raw(b, 0, data);
                    }
                    (e::CD_PROP_INT8, "nurbs_order") => {
                        let data = main.data(b).iter().map(|&v| (v as i8).max(1) as u8).collect();
                        main.set_raw(b, 0, data);
                    }
                    _ => {}
                }
            }
        }
    }
    if !main.version_file_atleast(403, 10) {
        for tree in all_trees(main) {
            if tree.kind(main) == e::NTREE_CUSTOM {
                continue;
            }
            for node in tree.nodes_of(main, e::CMP_NODE_COLORBALANCE) {
                if tree.ensure_storage(main, node) {
                    tree.with_storage::<dna::NodeColorBalance>(main, node, |b| {
                        (b.input_temperature, b.output_temperature) = (6500.0, 6500.0);
                        (b.input_tint, b.output_tint) = (10.0, 10.0);
                    });
                }
            }
        }
    }
    if !main.version_file_atleast(403, 11) {
        for cv in main.ids(*b"CV") {
            main.modify::<dna::Curves>(cv, 0, |c| {
                c.geometry.attributes_active_index = c.attributes_active_index_legacy;
            });
        }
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
    if !main.version_file_atleast(403, 14) {
        file_output_formats(main);
    }
    if !main.version_file_atleast(403, 15) {
        // Exporters of collections get names, from the file format they are for.
        for gr in main.ids(*b"GR") {
            let Some(c) = main.get::<dna::Collection>(gr, 0) else { continue };
            let mut names: Vec<String> = Vec::new();
            for x in main.list(gr, c.exporters.first_) {
                main.modify::<dna::CollectionExport>(x, 0, |x| {
                    let label = exporter_label(&dna::str_of(&x.fh_idname));
                    let name = unique_name_with('.', label, |n| names.iter().any(|t| t == n));
                    dna::set_str(&mut x.name, &name);
                    names.push(name);
                });
            }
        }
    }
    if !main.version_file_atleast(403, 16) {
        // `SCE_EEVEE_FAST_GI_ENABLED`.
        each_scene(main, |s| s.eevee.flag |= 1 << 28);
    }
    if !main.version_file_atleast(403, 17) {
        for tree in all_trees(main) {
            main.modify::<dna::bNodeTree>(tree.block, 0, |t| {
                if t.default_group_node_width == 0 {
                    t.default_group_node_width = 140;
                }
            });
        }
    }
    if !main.version_file_atleast(403, 20) {
        // The toolbar of the visible sequencers shows.
        each_area_with::<dna::SpaceSeq>(main, |r| {
            if i32::from(r.regiontype) == e::RGN_TYPE_TOOLS {
                r.flag &= !RGN_FLAG_HIDDEN;
                return true;
            }
            false
        });
    }
    if !main.version_file_atleast(403, 21) {
        each_area_with::<dna::SpaceClip>(main, |r| {
            if r.regiontype == RGN_TYPE_WINDOW {
                r.v2d.flag &= !(e::V2D_VIEWSYNC_SCREEN_TIME as i16);
                return true;
            }
            false
        });
    }
    if !main.version_file_atleast(403, 22) {
        for ob in main.ids(*b"OB") {
            if main.get::<dna::Object>(ob, 0).is_none_or(|o| i32::from(o.r#type) != e::OB_MESH) {
                continue;
            }
            for md in modifiers(main, ob) {
                main.modify::<dna::BevelModifierData>(md, 0, |m| {
                    for (name, default) in [
                        (&mut m.vertex_weight_name, "bevel_weight_vert"),
                        (&mut m.edge_weight_name, "bevel_weight_edge"),
                    ] {
                        if dna::str_of(name).is_empty() {
                            dna::set_str(name, default);
                        }
                    }
                });
            }
        }
    }
    if !main.version_file_atleast(403, 23) {
        each_object_modifier::<dna::NodesModifierData>(main, |m| {
            if i32::from(m.bake_target) == e::NODES_MODIFIER_BAKE_TARGET_INHERIT {
                m.bake_target = e::NODES_MODIFIER_BAKE_TARGET_DISK as i8;
            }
        });
    }
    if !main.version_file_atleast(403, 24) {
        // Reroute nodes keep their type of socket.
        for tree in all_trees(main) {
            for node in tree.nodes_of(main, e::NODE_REROUTE) {
                if tree.storage_block(main, node).is_some() {
                    continue;
                }
                let mut data = dna::NodeReroute::zeroed();
                for (io, identifier) in [(In, "Input"), (Out, "Output")] {
                    let first = tree.sockets(main, node, io).first().copied();
                    if let Some(s) = first {
                        main.modify::<bNodeSocket>(s, 0, |s| {
                            dna::set_str(&mut s.identifier, identifier);
                            if io == In {
                                dna::set_str(&mut data.type_idname, &dna::str_of(&s.idname));
                            }
                        });
                    }
                }
                tree.set_storage(main, node, &data);
            }
        }
    }
    if !main.version_file_atleast(403, 26) {
        simulation_skip(main);
    }
    if !main.version_file_atleast(403, 28) {
        each_space::<dna::View3D>(main, |v| {
            v.overlay.gpencil_grid_color = [0.5; 3];
            v.overlay.gpencil_grid_scale = [1.0; 2];
            v.overlay.gpencil_grid_offset = [0.0; 2];
            v.overlay.gpencil_grid_subdivisions = 4;
        });
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes(main) {
                main.modify::<bNode>(node, 0, |n| {
                    if matches!(i32::from(n.type_legacy), e::CMP_NODE_VIEWER | e::CMP_NODE_COMPOSITE_DEPRECATED) {
                        n.flag &= !e::NODE_PREVIEW;
                    }
                });
            }
        }
    }
    if !main.version_file_atleast(403, 29) {
        each_object_modifier::<dna::NodesModifierData>(main, |m| {
            m.modifier.layout_panel_open_flag |= 1 << e::NODES_MODIFIER_PANEL_WARNINGS;
        });
    }
    if !main.version_file_atleast(403, 31) {
        each_tool(main, |t| {
            if i32::from(t.space_type) == e::SPACE_SEQ {
                dna::set_str(&mut t.idname, "builtin.select_box");
            }
        });
    }
}

/// `do_versions_after_linking_403`.
pub(super) fn do_versions_after_linking_403(main: &mut Main<'_>) {
    if !main.version_file_atleast(403, 6) {
        let principled = |n: &bNode| i32::from(n.type_legacy) == e::SH_NODE_BSDF_PRINCIPLED;
        shift_socket_paths(main, e::NTREE_SHADER, principled, 7, 1, 30);
    }
}

/// `update_paint_modes_for_brush_assets` (4.3.8): every paint mode starts with a brush of the
/// "Essentials" asset library, and the brush tools become one.
fn brush_assets(main: &mut Main<'_>) {
    for sc in main.ids(*b"SC") {
        let ts_block = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.toolsettings));
        let Some((ts_block, ts)) = ts_block.and_then(|b| main.get::<dna::ToolSettings>(b, 0).map(|t| (b, t))) else {
            continue;
        };
        let reference = |main: &mut Main<'_>, file: &str, name: &str| {
            let mut a = dna::AssetWeakReference::zeroed();
            a.asset_library_type = e::ASSET_LIBRARY_ESSENTIALS as i16;
            let path = format!("brushes/essentials_brushes-{file}.blend/Brush/{name}");
            a.relative_asset_identifier = main.add_str(sc, &path);
            main.add_data(sc, &[a])
        };
        for (mode, file, name) in [
            (ts.sculpt, "mesh_sculpt", "Draw"),
            (ts.curves_sculpt, "curve_sculpt", "Comb"),
            (ts.wpaint, "mesh_weight", "Add Weight"),
            (ts.vpaint, "mesh_vertex", "Paint Hard"),
            (ts.gp_paint, "gp_draw", "Pencil"),
            (ts.gp_vertexpaint, "gp_vertex", "Paint"),
            (ts.gp_sculptpaint, "gp_sculpt", "Smooth"),
            (ts.gp_weightpaint, "gp_weight", "Paint"),
        ] {
            let Some(b) = main.resolve(sc, mode) else { continue };
            let ptr = reference(main, file, name);
            // Every mode's struct starts with its `Paint`.
            main.set_pointer(b, offset_of!(dna::Paint, brush_asset_reference), ptr);
            main.set_pointer(b, offset_of!(dna::Paint, brush), Ptr::NULL);
        }
        let ptr = reference(main, "mesh_texture", "Paint Hard");
        main.modify::<dna::ToolSettings>(ts_block, 0, |t| {
            t.imapaint.paint.brush_asset_reference = ptr;
            t.imapaint.paint.brush = Ptr::NULL;
        });
    }
    each_tool(main, |t| {
        let image = i32::from(t.space_type) == e::SPACE_IMAGE && t.mode == e::SI_MODE_PAINT;
        let paint = matches!(
            t.mode,
            e::CTX_MODE_SCULPT
                | e::CTX_MODE_PAINT_VERTEX
                | e::CTX_MODE_PAINT_WEIGHT
                | e::CTX_MODE_PAINT_TEXTURE
                | e::CTX_MODE_PAINT_GPENCIL_LEGACY
                | e::CTX_MODE_PAINT_GREASE_PENCIL
                | e::CTX_MODE_SCULPT_GPENCIL_LEGACY
                | e::CTX_MODE_SCULPT_GREASE_PENCIL
                | e::CTX_MODE_WEIGHT_GPENCIL_LEGACY
                | e::CTX_MODE_WEIGHT_GREASE_PENCIL
                | e::CTX_MODE_VERTEX_GREASE_PENCIL
                | e::CTX_MODE_VERTEX_GPENCIL_LEGACY
                | e::CTX_MODE_SCULPT_CURVES
        );
        if image || (i32::from(t.space_type) == e::SPACE_VIEW3D && paint) {
            dna::set_str(&mut t.idname, "builtin.brush");
        }
    });
}

/// The label of the file handler an exporter is for (the bundled ones, from the original's
/// editors/io and scripts).
fn exporter_label(idname: &str) -> &'static str {
    match idname {
        "IO_FH_alembic" => "Alembic",
        "IO_FH_usd" => "Universal Scene Description",
        "IO_FH_obj" => "Wavefront OBJ",
        "IO_FH_ply" => "Stanford PLY",
        "IO_FH_stl" => "STL",
        "IO_FH_fbx" => "FBX",
        "IO_FH_gltf2" => "glTF 2.0",
        _ => "Undefined",
    }
}

/// Runs `f` on the regions of every area showing an editor of type `T`, until it says it found the
/// one it wants (`BKE_area_find_region_type`).
pub(super) fn each_area_with<T: dna::DnaStruct>(main: &mut Main<'_>, f: impl Fn(&mut dna::ARegion) -> bool) {
    for sr in main.ids(*b"SN") {
        let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
        for area in main.list(sr, screen.areabase.first_) {
            let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
            // The original looks at the area's regions for every editor of the kind in it.
            if !main.list(sr, a.spacedata.first_).into_iter().any(|s| main.get::<T>(s, 0).is_some()) {
                continue;
            }
            for r in main.list(sr, a.regionbase.first_) {
                let mut found = false;
                main.modify::<dna::ARegion>(r, 0, |r| found = f(r));
                if found {
                    break;
                }
            }
        }
    }
}

/// `BKE_image_format_update_color_space_for_type` for a format without one: the default spaces of
/// the original's colour management.
fn default_color_space(f: &mut dna::ImageFormatData) {
    let name = &mut f.linear_colorspace_settings.name;
    if dna::str_of(name).is_empty() {
        let linear = matches!(
            i32::from(f.imtype),
            e::R_IMF_IMTYPE_RADHDR | e::R_IMF_IMTYPE_OPENEXR | e::R_IMF_IMTYPE_MULTILAYER
        );
        dna::set_str(name, if linear { "Linear Rec.709" } else { "sRGB" });
    }
}

/// 4.3.14: File Output nodes say for the whole node whether the view's colours are applied.
fn file_output_formats(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_OUTPUT_FILE) {
            if !tree.ensure_storage(main, node) {
                continue;
            }
            tree.with_storage::<dna::NodeCompositorFileOutput>(main, node, |s| default_color_space(&mut s.format));
            let inputs: Vec<usize> = tree
                .sockets(main, node, In)
                .into_iter()
                .filter_map(|s| main.get::<bNodeSocket>(s, 0).and_then(|s| main.resolve(tree.owner, s.storage)))
                .collect();
            for &b in &inputs {
                main.modify::<dna::NodeImageMultiFileSocket>(b, 0, |s| default_color_space(&mut s.format));
            }
            let Some(data) = tree.storage::<dna::NodeCompositorFileOutput>(main, node) else { continue };
            if matches!(i32::from(data.format.imtype), e::R_IMF_IMTYPE_OPENEXR | e::R_IMF_IMTYPE_MULTILAYER) {
                continue;
            }
            let render: Vec<i8> = inputs
                .iter()
                .filter_map(|&b| main.get::<dna::NodeImageMultiFileSocket>(b, 0))
                .map(|s| s.save_as_render)
                .collect();
            let Some(&first) = render.first() else { continue };
            if render.iter().all(|&r| (r != 0) == (first != 0)) {
                tree.with_storage::<dna::NodeCompositorFileOutput>(main, node, |s| s.save_as_render = first);
                continue;
            }
            for b in inputs {
                main.modify::<dna::NodeImageMultiFileSocket>(b, 0, |s| {
                    if s.use_node_format != 0 {
                        s.use_node_format = 0;
                        s.format = data.format;
                    }
                });
            }
        }
    }
}

/// `hide_simulation_node_skip_socket_value` (4.3.26): a simulation always skipped gets that from a
/// node.
fn simulation_skip(main: &mut Main<'_>) {
    for nt in main.ids(*b"NT") {
        let tree = Tree { owner: nt, block: nt };
        for node in tree.nodes_of(main, e::GEO_NODE_SIMULATION_OUTPUT) {
            let (Some(n), Some(skip)) = (tree.node(main, node), tree.sockets(main, node, In).first().copied()) else {
                continue;
            };
            let is_skip = main.get::<bNodeSocket>(skip, 0).is_some_and(|s| dna::str_of(&s.identifier) == "Skip");
            let on = tree.value::<dna::bNodeSocketValueBoolean>(main, skip).is_some_and(|v| v.value != 0);
            if !is_skip || !on || tree.link_into(main, skip).is_some() {
                continue;
            }
            let input = tree.add_empty(main, "FunctionNodeInputBool");
            tree.place_legacy(main, input, &n, -25.0, 0.0);
            let mut s = dna::NodeInputBool::zeroed();
            s.boolean = 1;
            tree.set_storage(main, input, &s);
            let out = tree.add_socket(main, input, Out, "NodeSocketBool", "Boolean");
            tree.add_link(main, (input, out), (node, skip));
            tree.set_bool(main, skip, false);
        }
    }
}
