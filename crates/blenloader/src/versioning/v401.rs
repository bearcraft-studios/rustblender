// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_401.cc (v5.3.1).

use super::anim::{all_nla_strips, animated_ids, animdata};
use super::common::*;
use super::enums as e;
use super::idprop;
use super::nodes::{InOut, Tree, all_trees, interface_sockets, trees_of};
use super::strips::{each_strip, modify_head};
use super::v502::dynamic_socket_suffixes;
use crate::bmain::Main;
use InOut::{In, Out};
use bytemuck::Zeroable;
use dna::{Ptr, bNode, bNodeSocket};

/// `blo_do_versions_401`.
pub(super) fn do_versions_401(main: &mut Main<'_>) {
    if !main.version_file_atleast(401, 1) {
        // Radii of grease pencil strokes are in scene units.
        for d in grease_pencil_drawings(main) {
            let Some(g) = main.get::<dna::GreasePencilDrawing>(d, 0) else { continue };
            let layers = main.resolve(d, g.geometry.point_data.layers).map(|b| main.get_all::<dna::CustomDataLayer>(b));
            let radius = layers
                .unwrap_or_default()
                .into_iter()
                .find(|l| l.r#type == e::CD_PROP_FLOAT && dna::str_of(&l.name) == "radius");
            if let Some(b) = radius.and_then(|l| main.resolve(d, l.data)) {
                let values = main.data(b).as_chunks::<4>().0.iter();
                let values = values
                    .flat_map(|v| (f32::from_le_bytes(*v) * super::v402::LEGACY_RADIUS_CONVERSION_FACTOR).to_le_bytes())
                    .collect();
                main.set_raw(b, 0, values);
            }
        }
    }
    if !main.version_file_atleast(401, 4) {
        for tree in all_trees(main) {
            if tree.kind(main) != e::NTREE_CUSTOM {
                noise_texture(main, tree);
                musgrave_texture(main, tree);
            }
        }
    }
    if !main.version_file_atleast(401, 5) {
        let eevee = all_scenes_use(main, &["BLENDER_EEVEE", "BLENDER_EEVEE_NEXT"]);
        for ma in main.ids(*b"MA") {
            let cycles = idprop::cycles(main, ma);
            let shadows = cycles.is_none_or(|g| idprop::bool_or(main, g, "use_transparent_shadow", true));
            main.modify::<dna::Material>(ma, 0, |m| {
                let on = if eevee { i32::from(m.blend_shadow) != e::MA_BS_SOLID } else { shadows };
                if on {
                    m.blend_flag |= e::MA_BL_TRANSPARENT_SHADOW as i8;
                } else {
                    m.blend_flag &= !(e::MA_BL_TRANSPARENT_SHADOW as i8);
                }
            });
        }
        split_viewer(main);
    }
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
        // Light probes get a size, meshes forget that their topology did not overlap.
        for lp in main.ids(*b"LP") {
            main.modify::<dna::LightProbe>(lp, 0, |l| {
                if l.data_display_size == 0.0 {
                    l.data_display_size = 0.1;
                }
            });
        }
        for me in main.ids(*b"ME") {
            main.modify::<dna::Mesh>(me, 0, |m| m.flag &= !(e::ME_NO_OVERLAPPING_TOPOLOGY as u16));
        }
        each_region(main, |r| {
            if r.regiontype == RGN_TYPE_ASSET_SHELF_HEADER {
                r.alignment &= !RGN_SPLIT_PREV;
                r.alignment |= RGN_ALIGN_HIDE_WITH_PREV;
            }
        });
    }
    if !main.version_file_atleast(401, 8) {
        dynamic_sockets(main);
    }
    if !main.version_file_atleast(401, 9) {
        bone_color_alpha(main);
    }
    if !main.version_file_atleast(401, 10) {
        if !main.file_has("SceneEEVEE", "ray_tracing_options") {
            each_scene(main, |s| {
                let r = &mut s.eevee.ray_tracing_options;
                r.flag = e::RAYTRACE_EEVEE_USE_DENOISE as _;
                r.denoise_stages = (e::RAYTRACE_EEVEE_DENOISE_SPATIAL
                    | e::RAYTRACE_EEVEE_DENOISE_TEMPORAL
                    | e::RAYTRACE_EEVEE_DENOISE_BILATERAL) as _;
                r.screen_trace_quality = 0.25;
                r.screen_trace_thickness = 0.2;
                r.trace_max_roughness = 0.5;
                r.resolution_scale = 2;
            });
        }
        for tree in trees_of(main, e::NTREE_GEOMETRY) {
            rotation_sockets(main, tree);
            for node in tree.nodes(main) {
                if matches!(tree.node_type(main, node), e::GEO_NODE_SWITCH | e::GEO_NODE_SAMPLE_CURVE) {
                    dynamic_socket_suffixes(main, tree, node, In, "_", None);
                    dynamic_socket_suffixes(main, tree, node, Out, "_", None);
                }
            }
            object_info_scale(main, tree);
        }
    }
    if main.version_file_atleast(400, 20) && !main.version_file_atleast(401, 11) {
        for tree in all_trees(main) {
            for (b, s) in interface_sockets(main, tree) {
                let Some(old) = main.string(tree.owner, s.socket_type) else { continue };
                let new = base_socket_idname(&old);
                if new != old {
                    let ptr = main.add_str(tree.owner, new);
                    main.modify::<dna::bNodeTreeInterfaceSocket>(b, 0, |s| s.socket_type = ptr);
                }
            }
        }
    }
    if !main.version_file_atleast(401, 12) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_PIXELATE) {
                main.modify::<bNode>(node, 0, |n| n.custom1 = 1);
            }
        }
    }
    if !main.version_file_atleast(401, 13) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_MAP_UV) {
                main.modify::<bNode>(node, 0, |n| n.custom2 = e::CMP_NODE_INTERPOLATION_ANISOTROPIC as i16);
            }
        }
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
    if !main.version_file_atleast(401, 15) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_KEYING) {
                if tree.ensure_storage(main, node) {
                    tree.with_storage::<dna::NodeKeyingData>(main, node, |k| {
                        k.edge_kernel_radius = (k.edge_kernel_radius - 1).max(0);
                    });
                }
            }
        }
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
    if !main.version_file_atleast(401, 18) {
        each_strip(main, |main, sc, _, strip| {
            let data = main.resolve(sc, strip.data).and_then(|b| main.get::<dna::StripData>(b, 0));
            if let Some(b) = data.and_then(|d| main.resolve(sc, d.transform)) {
                main.modify::<dna::StripTransform>(b, 0, |t| {
                    if t.filter == e::SEQ_TRANSFORM_FILTER_BILINEAR {
                        t.filter = e::SEQ_TRANSFORM_FILTER_AUTO as _;
                    }
                });
            }
        });
    }
    if !main.version_file_atleast(401, 19) {
        for nt in main.ids(*b"NT") {
            let tree = Tree { owner: nt, block: nt };
            if tree.kind(main) == e::NTREE_GEOMETRY {
                let renames = [("Rotation 1", "Rotation"), ("Rotation 2", "Rotate By")];
                tree.rename_sockets(main, e::FN_NODE_ROTATE_ROTATION, &[In, Out], &renames);
            }
        }
    }
    if !main.version_file_atleast(401, 20) {
        for ob in main.ids(*b"OB") {
            for (k, md) in modifiers(main, ob).into_iter().enumerate() {
                modify_head::<dna::ModifierData>(main, md, |m| m.persistent_uid = k as i32 + 1);
            }
        }
    }
    if !main.version_file_atleast(401, 21) {
        for br in main.ids(*b"BR") {
            let settings = main.get::<dna::Brush>(br, 0).and_then(|b| main.resolve(br, b.gpencil_settings));
            let gs = settings.and_then(|b| main.get::<dna::BrushGpencilSettings>(b, 0));
            if gs.is_some_and(|g| g.sculpt_flag & e::BRUSH_DIR_IN != 0) {
                main.modify::<dna::Brush>(br, 0, |b| b.flag |= e::BRUSH_DIR_IN as u32);
            }
        }
    }
}

/// The value step 4.1.17 finds for a scene: the first of its paint modes' input samples that is
/// not 1 (texture paint, sculpt, sculpt curves, the grease pencil modes, vertex, weight paint).
pub(super) fn unified_input_samples(main: &Main<'_>, sc: usize) -> i32 {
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

/// `do_versions_after_linking_401`.
pub(super) fn do_versions_after_linking_401(main: &mut Main<'_>) {
    if !main.version_file_atleast(401, 23) {
        tweak_mode(main);
    }
}

/// `version_nla_tweakmode_incomplete` (4.1.23): NLA tweak mode without the strip it is for ends.
fn tweak_mode(main: &mut Main<'_>) {
    let mut left = false;
    for id in animated_ids(main).into_iter().filter(|(owner, block)| owner == block) {
        let Some(b) = animdata(main, id) else { continue };
        let Some(adt) = main.get::<dna::AnimData>(b, 0).filter(|a| a.flag & e::ADT_NLA_EDIT_ON != 0) else { continue };
        if !adt.act_track.is_null() && !adt.actstrip.is_null() {
            left = true;
            continue;
        }
        // `BKE_nla_tweakmode_exit`: the action put aside comes back.
        for s in all_nla_strips(main, id) {
            main.modify::<dna::NlaStrip>(s, 0, |s| s.flag &= !(e::NLASTRIP_FLAG_TWEAKUSER as u32));
        }
        for t in super::anim::all_nla_tracks(main, id) {
            main.modify::<dna::NlaTrack>(t, 0, |t| t.flag &= !e::NLATRACK_DISABLED);
        }
        main.modify::<dna::AnimData>(b, 0, |a| {
            a.flag &= !(e::ADT_NLA_EDIT_ON | e::ADT_NLA_EDIT_NOMAP);
            (a.action, a.slot_handle) = (a.tmpact, a.tmp_slot_handle);
            a.last_slot_identifier = a.tmp_last_slot_identifier;
            (a.tmpact, a.tmp_slot_handle) = (Ptr::NULL, 0);
            (a.act_track, a.actstrip) = (Ptr::NULL, Ptr::NULL);
        });
    }
    if !left {
        each_scene(main, |s| s.flag &= !(e::SCE_NLA_EDIT_ON as i16));
    }
}

/// A collapsed Math node near `n`, `up` above it: its first two inputs and its output.
struct MathNode {
    node: usize,
    a: usize,
    b: usize,
    out: usize,
}

fn math_near(main: &mut Main<'_>, tree: Tree, n: &bNode, operation: i32, up: f32) -> Option<MathNode> {
    let node = tree.add_node(main, "ShaderNodeMath");
    main.modify::<bNode>(node, 0, |m| {
        m.custom1 = operation as i16;
        m.flag |= e::NODE_COLLAPSED;
    });
    tree.place_legacy(main, node, n, 0.0, up);
    let inputs = tree.sockets(main, node, In);
    Some(MathNode { node, a: *inputs.first()?, b: *inputs.get(1)?, out: tree.output(main, node, "Value")? })
}

/// A collapsed Clamp node to 0..1 near `n`: its value input and its output.
fn clamp_near(main: &mut Main<'_>, tree: Tree, n: &bNode, up: f32) -> Option<MathNode> {
    let node = tree.add_node(main, "ShaderNodeClamp");
    main.modify::<bNode>(node, 0, |m| {
        m.custom1 = e::NODE_CLAMP_MINMAX as i16;
        m.flag |= e::NODE_COLLAPSED;
    });
    tree.place_legacy(main, node, n, 0.0, up);
    let (a, min, max) =
        (tree.input(main, node, "Value")?, tree.input(main, node, "Min")?, tree.input(main, node, "Max")?);
    tree.set_float(main, min, 0.0);
    tree.set_float(main, max, 1.0);
    Some(MathNode { node, a, b: min, out: tree.output(main, node, "Result")? })
}

/// `versioning_update_noise_texture_node` (4.1.4): roughness was clamped.
fn noise_texture(main: &mut Main<'_>, tree: Tree) {
    for node in tree.nodes_of(main, e::SH_NODE_TEX_NOISE) {
        if !tree.ensure_storage(main, node) {
            continue;
        }
        tree.with_storage::<dna::NodeTexNoise>(main, node, |s| s.r#type = e::SHD_NOISE_FBM as _);
        let (Some(n), Some(roughness)) = (tree.node(main, node), tree.input(main, node, "Roughness")) else { continue };
        if let Some(link) = tree.link_into(main, roughness) {
            let (Some(from), Some(clamp)) = (tree.link_from(main, link), clamp_near(main, tree, &n, -300.0)) else {
                continue;
            };
            tree.remove_link(main, link);
            tree.add_link(main, from, (clamp.node, clamp.a));
            tree.add_link(main, (clamp.node, clamp.out), (node, roughness));
        } else {
            let v = tree.float(main, roughness).clamp(0.0, 1.0);
            tree.set_float(main, roughness, v);
        }
    }
    tree.update_is_used(main);
}

/// `versioning_replace_musgrave_texture_node` (4.1.4): Musgrave textures are kinds of noise
/// textures, with detail counted from 0 and roughness in place of dimension.
fn musgrave_texture(main: &mut Main<'_>, tree: Tree) {
    tree.rename_sockets(main, e::SH_NODE_TEX_MUSGRAVE_DEPRECATED, &[In], &[("Dimension", "Roughness")]);
    for node in tree.nodes_of(main, e::SH_NODE_TEX_MUSGRAVE_DEPRECATED) {
        if tree.ensure_storage(main, node) && musgrave_node(main, tree, node).is_none() {
            main.miss("4.1.4 a Musgrave texture node without its sockets");
        }
    }
    tree.update_is_used(main);
}

fn musgrave_node(main: &mut Main<'_>, tree: Tree, node: usize) -> Option<()> {
    let old = tree.storage::<dna::NodeTexMusgrave>(main, node)?;
    tree.set_node_type(main, node, e::SH_NODE_TEX_NOISE, "ShaderNodeTexNoise");
    let mut data = dna::NodeTexNoise::zeroed();
    data.base = old.base;
    data.dimensions = old.dimensions as _;
    data.r#type = old.musgrave_type as _;
    tree.free_storage(main, node);
    tree.set_storage(main, node, &data);

    let n = tree.node(main, node)?;
    let kind = old.musgrave_type;
    // These two have no octave of their own to add.
    let whole = matches!(kind, e::SHD_NOISE_RIDGED_MULTIFRACTAL | e::SHD_NOISE_HETERO_TERRAIN);
    let (fac, detail) = (tree.output(main, node, "Fac")?, tree.input(main, node, "Detail")?);
    let (roughness, lacunarity) = (tree.input(main, node, "Roughness")?, tree.input(main, node, "Lacunarity")?);
    main.modify::<bNodeSocket>(fac, 0, |s| dna::set_str(&mut s.label, ""));
    let mut down = 0.0;

    let detail_link = tree.link_into(main, detail);
    let links = [roughness, lacunarity].map(|s| tree.link_into(main, s));
    let sources = links.map(|l| l.and_then(|l| tree.link_from(main, l)));
    if let Some(link) = detail_link {
        down -= 80.0;
        let from = tree.link_from(main, link)?;
        let min = math_near(main, tree, &n, e::NODE_MATH_MINIMUM, -320.0)?;
        let sub = math_near(main, tree, &n, e::NODE_MATH_SUBTRACT, -360.0)?;
        tree.set_float(main, min.b, 14.0);
        tree.set_float(main, sub.b, 1.0);
        tree.remove_link(main, link);
        tree.add_link(main, from, (sub.node, sub.a));
        tree.add_link(main, (sub.node, sub.out), (min.node, min.a));
        tree.add_link(main, (min.node, min.out), (node, detail));
        if whole {
            down -= 40.0;
            let greater = math_near(main, tree, &n, e::NODE_MATH_GREATER_THAN, -400.0)?;
            tree.set_float(main, greater.b, 1.0);
            tree.add_link(main, from, (greater.node, greater.a));
            tree.add_link(main, (greater.node, greater.out), (sub.node, sub.b));
        } else {
            let clamp = clamp_near(main, tree, &n, 40.0)?;
            let mul = math_near(main, tree, &n, e::NODE_MATH_MULTIPLY, 80.0)?;
            if kind == e::SHD_NOISE_MULTIFRACTAL {
                let rest = math_near(main, tree, &n, e::NODE_MATH_SUBTRACT, 120.0)?;
                main.modify::<bNode>(rest.node, 0, |m| m.custom2 = e::SHD_MATH_CLAMP as i16);
                let add = math_near(main, tree, &n, e::NODE_MATH_ADD, 160.0)?;
                tree.set_float(main, rest.a, 1.0);
                tree.relink_outputs(main, fac, (add.node, add.out), None);
                tree.add_link(main, (mul.node, mul.out), (add.node, add.a));
                tree.add_link(main, from, (rest.node, rest.b));
                tree.add_link(main, (rest.node, rest.out), (add.node, add.b));
            } else {
                tree.relink_outputs(main, fac, (mul.node, mul.out), None);
            }
            tree.add_link(main, (node, fac), (mul.node, mul.a));
            tree.add_link(main, from, (clamp.node, clamp.a));
            tree.add_link(main, (clamp.node, clamp.out), (mul.node, mul.b));
        }
    } else {
        let value = tree.float(main, detail);
        if value >= 1.0 {
            tree.set_float(main, detail, (value - 1.0).min(14.0));
        } else if !whole {
            let mul = math_near(main, tree, &n, e::NODE_MATH_MULTIPLY, 40.0)?;
            tree.set_float(main, mul.b, value);
            if kind == e::SHD_NOISE_MULTIFRACTAL {
                let add = math_near(main, tree, &n, e::NODE_MATH_ADD, 80.0)?;
                tree.set_float(main, add.b, 1.0 - value);
                tree.relink_outputs(main, fac, (add.node, add.out), None);
                tree.add_link(main, (mul.node, mul.out), (add.node, add.a));
            } else {
                tree.relink_outputs(main, fac, (mul.node, mul.out), None);
            }
            tree.add_link(main, (node, fac), (mul.node, mul.a));
            tree.set_float(main, detail, 0.0);
        }
    }

    // Roughness is lacunarity to the power of minus the dimension, both at least 1e-5.
    let dimension = tree.float(main, roughness).max(1e-5);
    let gap = tree.float(main, lacunarity).max(1e-5);
    tree.set_float(main, roughness, dimension);
    tree.set_float(main, lacunarity, gap);
    let limited = |main: &mut Main<'_>, link: Option<usize>, from: Option<(usize, usize)>, up: f32| {
        let max = math_near(main, tree, &n, e::NODE_MATH_MAXIMUM, up)?;
        tree.set_float(main, max.b, -1e-5);
        if let Some(l) = link {
            tree.remove_link(main, l);
        }
        tree.add_link(main, from?, (max.node, max.a));
        Some(max)
    };
    match sources {
        [Some(from), lacunarity_from] => {
            let max = math_near(main, tree, &n, e::NODE_MATH_MAXIMUM, -400.0 + down)?;
            let mul = math_near(main, tree, &n, e::NODE_MATH_MULTIPLY, -360.0 + down)?;
            let pow = math_near(main, tree, &n, e::NODE_MATH_POWER, -320.0 + down)?;
            tree.set_float(main, max.b, -1e-5);
            tree.set_float(main, mul.b, -1.0);
            tree.set_float(main, pow.a, gap);
            if let Some(l) = links[0] {
                tree.remove_link(main, l);
            }
            tree.add_link(main, from, (max.node, max.a));
            tree.add_link(main, (max.node, max.out), (mul.node, mul.a));
            tree.add_link(main, (mul.node, mul.out), (pow.node, pow.b));
            tree.add_link(main, (pow.node, pow.out), (node, roughness));
            if lacunarity_from.is_some() {
                let max = limited(main, links[1], lacunarity_from, -440.0 + down)?;
                tree.add_link(main, (max.node, max.out), (pow.node, pow.a));
                tree.add_link(main, (max.node, max.out), (node, lacunarity));
            }
        }
        [None, Some(from)] => {
            let max = limited(main, links[1], Some(from), -360.0 + down)?;
            let pow = math_near(main, tree, &n, e::NODE_MATH_POWER, -320.0 + down)?;
            tree.set_float(main, pow.a, gap);
            tree.set_float(main, pow.b, -dimension);
            tree.add_link(main, (max.node, max.out), (pow.node, pow.a));
            tree.add_link(main, (max.node, max.out), (node, lacunarity));
            tree.add_link(main, (pow.node, pow.out), (node, roughness));
        }
        [None, None] => tree.set_float(main, roughness, gap.powf(-dimension)),
    }
    Some(())
}

/// `versioning_replace_splitviewer` (4.1.5): the Split Viewer is a Split node and a Viewer.
fn split_viewer(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_SPLITVIEWER__DEPRECATED) {
            tree.set_node_type(main, node, e::CMP_NODE_SPLIT, "CompositorNodeSplit");
            tree.free_storage(main, node);
            let Some(n) = tree.node(main, node) else { continue };
            let viewer = tree.add_node(main, "CompositorNodeViewer");
            let width = tree.node(main, viewer).map_or(0.0, |v| v.width);
            main.modify::<bNode>(viewer, 0, |v| {
                v.locx_legacy = n.locx_legacy + n.width + width / 4.0;
                v.locy_legacy = n.locy_legacy;
                v.flag &= !e::NODE_PREVIEW;
            });
            let out = tree.add_static_socket(main, node, Out, "NodeSocketImage", "Image");
            if let Some(image) = tree.input(main, viewer, "Image") {
                tree.add_link(main, (node, out), (viewer, image));
            }
        }
    }
}

/// `versioning_nodes_dynamic_sockets` (4.1.8).
fn dynamic_sockets(main: &mut Main<'_>) {
    for nt in main.ids(*b"NT") {
        let tree = Tree { owner: nt, block: nt };
        if tree.kind(main) != e::NTREE_GEOMETRY {
            continue;
        }
        for node in tree.nodes(main) {
            match tree.node_type(main, node) {
                e::GEO_NODE_ACCUMULATE_FIELD => {
                    // "Group Index" has a space of its own.
                    dynamic_socket_suffixes(main, tree, node, In, " ", Some(1));
                    dynamic_socket_suffixes(main, tree, node, Out, " ", Some(3));
                }
                e::GEO_NODE_CAPTURE_ATTRIBUTE
                | e::GEO_NODE_ATTRIBUTE_STATISTIC
                | e::GEO_NODE_BLUR_ATTRIBUTE
                | e::GEO_NODE_EVALUATE_AT_INDEX
                | e::GEO_NODE_EVALUATE_ON_DOMAIN
                | e::GEO_NODE_INPUT_NAMED_ATTRIBUTE
                | e::GEO_NODE_RAYCAST
                | e::GEO_NODE_SAMPLE_INDEX
                | e::GEO_NODE_SAMPLE_NEAREST_SURFACE
                | e::GEO_NODE_SAMPLE_UV_SURFACE
                | e::GEO_NODE_STORE_NAMED_ATTRIBUTE
                | e::GEO_NODE_VIEWER => {
                    dynamic_socket_suffixes(main, tree, node, In, "_", None);
                    dynamic_socket_suffixes(main, tree, node, Out, "_", None);
                }
                _ => {}
            }
        }
    }
}

/// 4.1.9: Cycles' displacement method becomes the material's, and colours of bones are opaque.
fn bone_color_alpha(main: &mut Main<'_>) {
    if !main.file_has("Material", "displacement_method") {
        for ma in main.ids(*b"MA") {
            let bump = e::MA_DISPLACEMENT_BUMP;
            let method =
                idprop::cycles(main, ma).map_or(bump, |g| idprop::int_or(main, g, "displacement_method", bump));
            main.modify::<dna::Material>(ma, 0, |m| m.displacement_method = method as _);
        }
    }
    let opaque = |c: &mut dna::BoneColor| {
        (c.custom.solid[3], c.custom.select[3], c.custom.active[3]) = (255, 255, 255);
    };
    for ar in main.ids(*b"AR") {
        for b in bones(main, ar) {
            main.modify::<dna::Bone>(b, 0, |b| opaque(&mut b.color));
        }
    }
    for ob in main.ids(*b"OB") {
        for p in pose_channels(main, ob) {
            main.modify::<dna::bPoseChannel>(p, 0, |p| opaque(&mut p.color));
        }
    }
}

/// `version_geometry_nodes_use_rotation_socket` (4.1.10): rotations have a socket type of their
/// own; where others are linked, nodes convert.
fn rotation_sockets(main: &mut Main<'_>, tree: Tree) {
    for node in tree.nodes(main) {
        let Some(n) = tree.node(main, node) else { continue };
        let idname = dna::str_of(&n.idname).into_owned();
        if ["GeometryNodeInstanceOnPoints", "GeometryNodeRotateInstances", "GeometryNodeTransform"].contains(&&*idname)
            && let Some(s) = tree.input(main, node, "Rotation")
        {
            rotation_input(main, tree, (node, &n), s);
        }
        if ["GeometryNodeDistributePointsOnFaces", "GeometryNodeObjectInfo", "GeometryNodeInputInstanceRotation"]
            .contains(&&*idname)
            && let Some(s) = tree.output(main, node, "Rotation")
        {
            rotation_output(main, tree, (node, &n), s);
        }
    }
}

fn sock_type(main: &Main<'_>, s: usize) -> i32 {
    main.get::<bNodeSocket>(s, 0).map_or(-1, |s| i32::from(s.r#type))
}

/// `change_input_socket_to_rotation_type`.
fn rotation_input(main: &mut Main<'_>, tree: Tree, (node, n): (usize, &bNode), s: usize) {
    if sock_type(main, s) == e::SOCK_ROTATION {
        return;
    }
    let [x, y, z, _] = tree.vector(main, s);
    tree.set_socket_type(main, s, "NodeSocketRotation");
    tree.with_value::<dna::bNodeSocketValueRotation>(main, s, |v| v.value_euler = [x, y, z]);
    for link in tree.links(main) {
        let (Some(from), Some(to)) = (tree.link_from(main, link), tree.link_to(main, link)) else { continue };
        let from_type = tree.node_type(main, from.0);
        let converts = matches!(sock_type(main, from.1), e::SOCK_ROTATION | e::SOCK_VECTOR | e::SOCK_FLOAT);
        let is_euler = tree.node(main, from.0).is_some_and(|f| dna::str_of(&f.idname) == "FunctionNodeEulerToRotation");
        if to.1 != s || (converts && from_type != e::NODE_REROUTE) || is_euler {
            continue;
        }
        let convert = tree.add_node(main, "FunctionNodeEulerToRotation");
        tree.place_legacy(main, convert, n, -40.0, 0.0);
        let (Some(euler), Some(rotation)) =
            (tree.input(main, convert, "Euler"), tree.output(main, convert, "Rotation"))
        else {
            continue;
        };
        let end = (main.address(convert), main.address(euler));
        main.modify::<dna::bNodeLink>(link, 0, |l| (l.tonode, l.tosock) = end);
        tree.add_link(main, (convert, rotation), (node, s));
    }
}

/// `change_output_socket_to_rotation_type`.
fn rotation_output(main: &mut Main<'_>, tree: Tree, (node, n): (usize, &bNode), s: usize) {
    for link in tree.links_out_of(main, s) {
        let Some(to) = tree.link_to(main, link) else { continue };
        let takes = matches!(sock_type(main, to.1), e::SOCK_ROTATION | e::SOCK_VECTOR);
        let is_euler = tree.node(main, to.0).is_some_and(|t| dna::str_of(&t.idname) == "FunctionNodeRotationToEuler");
        if (takes && tree.node_type(main, to.0) != e::NODE_REROUTE) || is_euler {
            continue;
        }
        let convert = tree.add_node(main, "FunctionNodeRotationToEuler");
        tree.place_legacy(main, convert, n, 40.0, 0.0);
        let (Some(rotation), Some(euler)) =
            (tree.input(main, convert, "Rotation"), tree.output(main, convert, "Euler"))
        else {
            continue;
        };
        let end = (main.address(convert), main.address(euler));
        main.modify::<dna::bNodeLink>(link, 0, |l| (l.fromnode, l.fromsock) = end);
        tree.add_link(main, (node, s), (convert, rotation));
    }
}

/// `fix_geometry_nodes_object_info_scale` (4.1.10): the scale was without its sign.
fn object_info_scale(main: &mut Main<'_>, tree: Tree) {
    for node in tree.nodes_of(main, e::GEO_NODE_OBJECT_INFO) {
        let (Some(n), Some(scale)) = (tree.node(main, node), tree.output(main, node, "Scale")) else { continue };
        let links = tree.links_out_of(main, scale);
        if links.is_empty() {
            continue;
        }
        let absolute = tree.add_node(main, "ShaderNodeVectorMath");
        main.modify::<bNode>(absolute, 0, |a| a.custom1 = e::NODE_VECTOR_MATH_ABSOLUTE as i16);
        tree.place_legacy(main, absolute, &n, 100.0, -50.0);
        let (Some(&a), Some(&out)) =
            (tree.sockets(main, absolute, In).first(), tree.sockets(main, absolute, Out).first())
        else {
            continue;
        };
        tree.add_link(main, (node, scale), (absolute, a));
        let end = (main.address(absolute), main.address(out));
        for link in links {
            main.modify::<dna::bNodeLink>(link, 0, |l| (l.fromnode, l.fromsock) = end);
        }
    }
}

/// `legacy_socket_idname_to_socket_type`: the socket type without its subtype.
pub(super) fn base_socket_idname(idname: &str) -> &str {
    const SUBTYPES: [(&str, &[&str]); 3] = [
        ("NodeSocketFloat", &["Unsigned", "Percentage", "Factor", "Angle", "Time", "TimeAbsolute", "Distance"]),
        ("NodeSocketInt", &["Unsigned", "Percentage", "Factor"]),
        ("NodeSocketVector", &["Translation", "Direction", "Velocity", "Acceleration", "Euler", "XYZ"]),
    ];
    for (base, subtypes) in SUBTYPES {
        if idname.strip_prefix(base).is_some_and(|s| subtypes.contains(&s)) {
            return base;
        }
    }
    idname
}
