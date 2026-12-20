// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_404.cc (v5.3.1).

use super::anim::{all_fcurves, animated_ids, animdata, escape, path_block, set_string, shift_socket_paths};
use super::common::*;
use super::enums as e;
use super::idprop;
use super::nodes::{End, InOut, Tree, trees_of};
use super::strips::{each_effect, each_strip};
use super::v405_nodes::{adjust_keys, curves_of, links_reversed, rename_animation_of};
use crate::bmain::Main;
use InOut::{In, Out};
use bytemuck::Zeroable;
use dna::{DnaStruct, Ptr, bNode, bNodeSocket};

/// `blo_do_versions_404`.
pub(super) fn do_versions_404(main: &mut Main<'_>) {
    if !main.version_file_atleast(404, 1) {
        each_effect::<dna::TextVars>(main, e::STRIP_TYPE_TEXT, |_, t| {
            t.anchor_x = t.align as _;
            t.anchor_y = t.align_y_legacy as _;
            t.align = e::SEQ_TEXT_ALIGN_X_LEFT as _;
        });
    }
    if !main.version_file_atleast(404, 4) {
        for sr in main.ids(*b"SN") {
            for space in spaces::<dna::SpaceFile>(main, sr) {
                let assets = main.get::<dna::SpaceFile>(space, 0).and_then(|s| main.resolve(sr, s.asset_params));
                if let Some(b) = assets {
                    main.modify::<dna::FileAssetSelectParams>(b, 0, |p| {
                        p.base_params.sort = e::FILE_SORT_ASSET_CATALOG as _;
                    });
                }
            }
        }
    }
    if !main.version_file_atleast(404, 6) {
        for tree in trees_of(main, e::NTREE_GEOMETRY) {
            for node in tree.nodes_of(main, e::GEO_NODE_SUBDIVISION_SURFACE) {
                let s = match tree.input(main, node, "Limit Surface") {
                    Some(s) => s,
                    None => tree.add_static_socket(main, node, In, "NodeSocketBool", "Limit Surface"),
                };
                tree.set_bool(main, s, false);
            }
        }
    }
    if !main.version_file_atleast(404, 8) {
        triangulate_minimum(main);
    }
    if !main.version_file_atleast(404, 10) {
        // Noise modifiers get lacunarity and roughness, and keep their old noise: those of layered
        // actions, as actions of before 4.4 have no layers yet here (so in the original as well).
        let mut curves: Vec<(usize, usize)> = Vec::new();
        for ac in main.ids(*b"AC") {
            if main.get::<dna::bAction>(ac, 0).is_some_and(|a| a.layer_array_num > 0) {
                curves.extend(all_fcurves(main, ac).into_iter().map(|f| (ac, f)));
            }
        }
        for id in animated_ids(main).into_iter().filter(|(owner, block)| owner == block) {
            let adt = animdata(main, id).and_then(|b| main.get::<dna::AnimData>(b, 0));
            let drivers = adt.map(|a| main.list(id.0, a.drivers.first_)).unwrap_or_default();
            curves.extend(drivers.into_iter().map(|f| (id.0, f)));
        }
        for (owner, curve) in curves {
            let Some(f) = main.get::<dna::FCurve>(curve, 0) else { continue };
            for m in main.list(owner, f.modifiers.first_) {
                if let Some(b) = main.get::<dna::FModifier>(m, 0).and_then(|m| main.resolve(owner, m.data)) {
                    main.modify::<dna::FMod_Noise>(b, 0, |n| {
                        (n.lacunarity, n.roughness, n.legacy_noise) = (2.0, 0.5, 1);
                    });
                }
            }
        }
    }
    if !main.version_file_atleast(404, 11) {
        each_tool(main, |t| {
            if i32::from(t.space_type) == e::SPACE_IMAGE && t.mode == e::SI_MODE_PAINT {
                dna::set_str(&mut t.idname, "builtin.brush");
            }
        });
    }
    if !main.version_file_atleast(404, 12) {
        node_locations_to_global(main);
    }
    if !main.version_file_atleast(404, 13) {
        // Names of attributes in the settings of Geometry Nodes modifiers are fixed strings that an
        // override may change.
        for ob in main.ids(*b"OB") {
            for md in modifiers(main, ob) {
                let Some(nmd) = main.get::<dna::NodesModifierData>(md, 0) else { continue };
                let Some(group) = main.resolve(ob, nmd.settings_legacy.properties) else { continue };
                for p in idprop::items(main, group) {
                    main.modify::<dna::IDProperty>(p, 0, |p| {
                        let name = dna::str_of(&p.name).into_owned();
                        let attribute = name.ends_with("_attribute_name") || name.ends_with("_use_attribute");
                        if i32::from(p.r#type) == e::IDP_STRING && attribute {
                            p.flag |= (e::IDP_FLAG_OVERRIDABLE_LIBRARY | e::IDP_FLAG_STATIC_TYPE) as i16;
                        }
                    });
                }
            }
        }
    }
    if !main.version_file_atleast(404, 14) {
        // Outputs of Group Input nodes name no data.
        for nt in main.ids(*b"NT") {
            let tree = Tree { owner: nt, block: nt };
            for node in tree.nodes_of(main, e::NODE_GROUP_INPUT) {
                for s in tree.sockets(main, node, Out) {
                    let Some(sock) = main.get::<bNodeSocket>(s, 0) else { continue };
                    if matches!(
                        i32::from(sock.r#type),
                        e::SOCK_OBJECT | e::SOCK_IMAGE | e::SOCK_COLLECTION | e::SOCK_TEXTURE | e::SOCK_MATERIAL
                    ) && let Some(b) = main.resolve(nt, sock.default_value)
                    {
                        main.set_pointer(b, 0, Ptr::NULL);
                    }
                }
            }
        }
    }
    if !main.version_file_atleast(404, 15) {
        each_strip(main, |main, _, s, _| {
            main.modify::<dna::Strip>(s, 0, |s| s.flag &= !(1 << 6));
        });
    }
    if !main.version_file_atleast(404, 16) {
        for tree in trees_of(main, e::NTREE_SHADER) {
            for node in tree.nodes_of(main, e::SH_NODE_MIX_SHADER) {
                for s in tree.sockets(main, node, In) {
                    main.modify::<bNodeSocket>(s, 0, |s| {
                        if dna::str_of(&s.identifier) == "Shader.001" {
                            dna::set_str(&mut s.identifier, "Shader_001");
                        }
                    });
                }
            }
        }
    }
    if !main.version_file_atleast(404, 17) {
        // The original looks whether the file's struct has these members; those it lacks are 0,
        // which is no value they had.
        each_scene(main, |s| {
            if s.r.compositor_denoise_preview_quality == 0 {
                s.r.compositor_denoise_preview_quality = e::SCE_COMPOSITOR_DENOISE_BALANCED as _;
            }
            if s.r.compositor_denoise_final_quality == 0 {
                s.r.compositor_denoise_final_quality = e::SCE_COMPOSITOR_DENOISE_HIGH as _;
            }
        });
    }
    if !main.version_file_atleast(404, 22) {
        for sc in main.ids(*b"SC") {
            if let Some(g) = idprop::cycles(main, sc)
                && idprop::int_or(main, g, "sample_offset", 0) > 0
            {
                idprop::set_int(main, g, "use_sample_subset", 1);
                idprop::set_int(main, g, "sample_subset_length", 1 << 24);
            }
        }
    }
    if !main.version_file_atleast(404, 23) {
        for cv in main.ids(*b"CV") {
            main.modify::<dna::Curves>(cv, 0, |c| {
                if c.surface_collision_distance == 0.0 {
                    c.surface_collision_distance = 0.005;
                }
            });
        }
    }
    if !main.version_file_atleast(404, 24) {
        for tree in trees_of(main, e::NTREE_GEOMETRY) {
            for node in tree.nodes(main) {
                main.modify::<bNode>(node, 0, |n| {
                    if dna::str_of(&n.idname) == "GeometryNodeInputNormal" {
                        n.custom1 = 1;
                    }
                });
            }
        }
    }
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
    if !main.version_file_atleast(404, 27) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_VIEWER) {
                main.modify::<bNode>(node, 0, |n| n.custom1 = e::NODE_VIEWER_SHORTCUT_NONE as i16);
            }
        }
    }
    if !main.version_file_atleast(404, 28) {
        each_sequencer_tool_settings(main, |t| t.snap_mode |= SEQ_SNAP_TO_RETIMING);
    }
    if !main.version_file_atleast(404, 29) {
        each_tool_settings(main, |ts| ts.imapaint.clone_alpha = 0.5);
    }
    if !main.version_file_atleast(404, 30) {
        scroll_bars::<dna::SpaceAction>(main);
        scroll_bars::<dna::SpaceInfo>(main);
        scroll_bars::<dna::SpaceConsole>(main);
    }
}

/// `do_versions_after_linking_404`.
pub(super) fn do_versions_after_linking_404(main: &mut Main<'_>) {
    if !main.version_file_atleast(404, 2) {
        super::anim::convert_legacy_actions(main);
        super::anim::convert_legacy_action_assignments(main);
    }
    if !main.version_file_atleast(404, 7) {
        each_tool_settings(main, |ts| {
            // Snapping to a node's x or y.
            if ts.snap_node_mode as i32 & 3 != 0 {
                ts.snap_node_mode = e::SCE_SNAP_TO_GRID as _;
            }
        });
    }
    if !main.version_file_atleast(404, 18) {
        for (tree, scene) in glare_trees(main) {
            for node in tree.nodes_of(main, e::CMP_NODE_GLARE) {
                glare_options_to_inputs(main, tree, node, scene);
            }
        }
    }
    if !main.version_file_atleast(404, 19) {
        shift_socket_paths(main, e::NTREE_COMPOSIT, is_glare, 3, 2, 11);
    }
    if !main.version_file_atleast(404, 20) {
        shift_socket_paths(main, e::NTREE_COMPOSIT, is_glare, 2, 2, 13);
    }
    if !main.version_file_atleast(404, 21) {
        for (tree, scene) in glare_trees(main) {
            for node in tree.nodes_of(main, e::CMP_NODE_GLARE) {
                glare_bloom_strength(main, tree, node, scene);
            }
        }
    }
    if !main.version_file_atleast(404, 25) {
        // The paths of strips in the animation of scenes.
        for sc in main.ids(*b"SC") {
            let Some(adt) = animdata(main, (sc, sc)).and_then(|b| main.get::<dna::AnimData>(b, 0)) else { continue };
            let mut paths: Vec<usize> =
                main.list(sc, adt.drivers.first_).into_iter().filter_map(|f| path_block(main, sc, f)).collect();
            if let Some(a) = main.resolve(sc, adt.action) {
                paths.extend(all_fcurves(main, a).into_iter().filter_map(|f| path_block(main, a, f)));
            }
            for b in paths {
                let path = dna::str_of(main.data(b)).into_owned();
                if let Some(rest) = path.strip_prefix("sequence_editor.sequences") {
                    set_string(main, b, &format!("sequence_editor.strips{rest}"));
                }
            }
        }
    }
    if !main.version_file_atleast(404, 27) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            color_to_float_links(main, tree);
        }
        for tree in trees_of(main, e::NTREE_SHADER) {
            for node in tree.nodes_of(main, e::SH_NODE_BUMP) {
                if let Some(s) = tree.input(main, node, "Filter Width") {
                    tree.set_float(main, s, 1.0);
                }
            }
        }
    }
}

fn is_glare(n: &bNode) -> bool {
    i32::from(n.type_legacy) == e::CMP_NODE_GLARE
}

/// The right scroll bar of these editors, shown only when needed (4.4.30).
fn scroll_bars<T: DnaStruct>(main: &mut Main<'_>) {
    each_space_regions::<T>(main, |main, sr, list| {
        let Some(lb) = region_list(main, list) else { return };
        for r in main.list(sr, lb.first_) {
            main.modify::<dna::ARegion>(r, 0, |r| {
                if r.regiontype == RGN_TYPE_WINDOW {
                    r.v2d.scroll |= (e::V2D_SCROLL_RIGHT | e::V2D_SCROLL_VERTICAL_HIDE) as i16;
                }
            });
        }
    });
}

/// `version_node_locations_to_global` (4.4.12): positions are no longer relative to frames.
fn node_locations_to_global(main: &mut Main<'_>) {
    for tree in super::nodes::all_trees(main) {
        let nodes = tree.nodes(main);
        let mut places = Vec::with_capacity(nodes.len());
        for &node in &nodes {
            let Some(n) = tree.node(main, node) else { continue };
            let mut at = [n.locx_legacy, n.locy_legacy];
            let mut parent = n.parent;
            // Frames in frames, however deep (a loop would be a damaged file).
            for _ in 0..nodes.len() {
                let Some(p) = main.resolve(tree.owner, parent).and_then(|b| tree.node(main, b)) else { break };
                at[0] += p.locx_legacy;
                at[1] += p.locy_legacy;
                parent = p.parent;
            }
            places.push((node, [at[0] + n.offsetx_legacy, at[1] + n.offsety_legacy]));
        }
        for (node, at) in places {
            main.modify::<bNode>(node, 0, |n| {
                n.location = at;
                (n.offsetx_legacy, n.offsety_legacy) = (0.0, 0.0);
            });
        }
    }
}

/// `remove_triangulate_node_min_size_input` (4.4.8): the minimum number of corners becomes a
/// selection by nodes.
fn triangulate_minimum(main: &mut Main<'_>) {
    for nt in main.ids(*b"NT") {
        let tree = Tree { owner: nt, block: nt };
        if tree.kind(main) != e::NTREE_GEOMETRY {
            continue;
        }
        for node in tree.nodes_of(main, e::GEO_NODE_TRIANGULATE) {
            let (Some(n), Some(selection), Some(minimum)) = (
                tree.node(main, node),
                tree.input(main, node, "Selection"),
                tree.input(main, node, "Minimum Vertices"),
            ) else {
                continue;
            };
            let old = tree.value::<dna::bNodeSocketValueInt>(main, minimum).map_or(0, |v| v.value);
            let (selection_link, minimum_link) = (tree.link_into(main, selection), tree.link_into(main, minimum));
            if minimum_link.is_none() && old <= 4 {
                continue;
            }
            let corners = tree.add_empty(main, "GeometryNodeCornersOfFace");
            tree.add_static_socket(main, corners, In, "NodeSocketInt", "Face Index");
            tree.add_static_socket(main, corners, In, "NodeSocketFloat", "Weights");
            tree.add_static_socket(main, corners, In, "NodeSocketInt", "Sort Index");
            tree.add_static_socket(main, corners, Out, "NodeSocketInt", "Corner Index");
            let total = tree.add_static_socket(main, corners, Out, "NodeSocketInt", "Total");
            tree.place_legacy(main, corners, &n, -200.0, -50.0);
            for s in [In, Out].into_iter().flat_map(|io| tree.sockets(main, corners, io)).collect::<Vec<_>>() {
                if s != total {
                    main.modify::<bNodeSocket>(s, 0, |s| s.flag |= e::SOCK_HIDDEN as i16);
                }
            }
            let compare = tree.add_empty(main, "FunctionNodeCompare");
            let mut s = dna::NodeFunctionCompare::zeroed();
            s.operation = e::NODE_COMPARE_GREATER_EQUAL as _;
            s.data_type = e::SOCK_INT as _;
            tree.set_storage(main, compare, &s);
            let a = tree.add_static_named_socket(main, compare, In, "NodeSocketInt", "A_INT", "A");
            let b = tree.add_static_named_socket(main, compare, In, "NodeSocketInt", "B_INT", "B");
            let result = tree.add_static_socket(main, compare, Out, "NodeSocketBool", "Result");
            tree.place_legacy(main, compare, &n, -100.0, -50.0);
            main.modify::<bNode>(compare, 0, |n| n.flag &= !e::NODE_OPTIONS);
            tree.add_link(main, (corners, total), (compare, a));
            let retarget = |main: &mut Main<'_>, link: usize, to: End| {
                let (node, sock) = (main.address(to.0), main.address(to.1));
                main.modify::<dna::bNodeLink>(link, 0, |l| (l.tonode, l.tosock) = (node, sock));
            };
            match minimum_link {
                Some(link) => retarget(main, link, (compare, b)),
                None => tree.set_int(main, b, old),
            }
            if let Some(link) = selection_link {
                let and = tree.add_empty(main, "FunctionNodeBooleanMath");
                let first = tree.add_static_socket(main, and, In, "NodeSocketBool", "Boolean");
                let second = tree.add_static_named_socket(main, and, In, "NodeSocketBool", "Boolean_001", "Boolean");
                let out = tree.add_static_socket(main, and, Out, "NodeSocketBool", "Boolean");
                tree.place_legacy(main, and, &n, -75.0, -50.0);
                main.modify::<bNode>(and, 0, |n| {
                    n.flag &= !e::NODE_OPTIONS;
                    n.custom1 = e::NODE_BOOLEAN_MATH_AND as i16;
                });
                retarget(main, link, (and, first));
                tree.add_link(main, (compare, result), (and, second));
                tree.add_link(main, (and, out), (node, selection));
            } else {
                tree.add_link(main, (compare, result), (node, selection));
            }
            tree.free_socket(main, node, In, minimum);
        }
    }
}

/// The compositor trees, each with the scene whose render size its Glare nodes are for: the scene
/// compositing with it (through groups), else the first.
fn glare_trees(main: &Main<'_>) -> Vec<(Tree, Option<usize>)> {
    fn walk(main: &Main<'_>, tree: Tree, scene: usize, out: &mut Vec<(Tree, Option<usize>)>) {
        if out.iter().any(|(t, _)| *t == tree) || out.len() > 100_000 {
            return;
        }
        let at = out.len();
        out.push((tree, Some(scene)));
        for node in tree.nodes_of(main, e::NODE_GROUP) {
            let group = tree.node(main, node).and_then(|n| main.resolve(tree.owner, n.id));
            if let Some(g) = group.filter(|&g| main.get::<dna::bNodeTree>(g, 0).is_some()) {
                walk(main, Tree { owner: g, block: g }, scene, out);
            }
        }
        // A tree counts as done after the groups in it.
        let entry = out.remove(at);
        out.push(entry);
    }
    let mut out = Vec::new();
    let scenes = main.ids(*b"SC");
    for &sc in &scenes {
        let tree = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.nodetree));
        if let Some(block) = tree {
            walk(main, Tree { owner: sc, block }, sc, &mut out);
        }
    }
    for nt in main.ids(*b"NT") {
        let tree = Tree { owner: nt, block: nt };
        if !out.iter().any(|(t, _)| *t == tree) {
            out.push((tree, scenes.first().copied()));
        }
    }
    out
}

/// `BKE_render_resolution` with the border cropped off, or 1920x1080 without a scene.
fn render_size(main: &Main<'_>, scene: Option<usize>) -> [i32; 2] {
    let Some(r) = scene.and_then(|sc| main.get::<dna::Scene>(sc, 0)).map(|s| s.r) else { return [1920, 1080] };
    let [x, y] = [r.xsch, r.ysch].map(|v| v * i32::from(r.size) / 100);
    if r.mode & (e::R_BORDER | e::R_CROP) == e::R_BORDER | e::R_CROP {
        let b = r.border;
        let part = |min: f32, max: f32, size: i32| ((max - min) * size as f32) as i32;
        return [part(b.xmin, b.xmax, x), part(b.ymin, b.ymax, y)];
    }
    [x, y]
}

/// `do_version_glare_node_options_to_inputs` (4.4.18).
fn glare_options_to_inputs(main: &mut Main<'_>, tree: Tree, node: usize, scene: Option<usize>) {
    let (Some(n), Some(s)) = (tree.node(main, node), tree.storage::<dna::NodeGlare>(main, node)) else { return };
    let largest = render_size(main, scene).into_iter().max().unwrap_or(1);
    let bloom = i32::from(s.r#type) == e::CMP_NODE_GLARE_BLOOM;
    let strength = |mix: f32| 1.0 - (-mix).clamp(0.0, 1.0);
    let linear = move |size: i32| {
        if bloom {
            2f32.powf((size - 9) as f32)
        } else {
            (((1i32 << size.clamp(0, 30)) + 1) as f32 / largest as f32).min(1.0)
        }
    };
    let input =
        |main: &mut Main<'_>, idname: &str, identifier: &str, name: &str| match tree.input(main, node, identifier) {
            Some(s) => s,
            None => tree.add_static_named_socket(main, node, In, idname, identifier, name),
        };
    let threshold = input(main, "NodeSocketFloat", "Highlights Threshold", "Threshold");
    let strength_in = input(main, "NodeSocketFloatFactor", "Strength", "Strength");
    let size = input(main, "NodeSocketFloatFactor", "Size", "Size");
    let streaks = input(main, "NodeSocketInt", "Streaks", "Streaks");
    let angle = input(main, "NodeSocketFloatAngle", "Streaks Angle", "Streaks Angle");
    let iterations = input(main, "NodeSocketInt", "Iterations", "Iterations");
    let fade = input(main, "NodeSocketFloatFactor", "Fade", "Fade");
    let modulation = input(main, "NodeSocketFloatFactor", "Color Modulation", "Color Modulation");
    tree.set_float(main, threshold, s.threshold);
    tree.set_float(main, strength_in, strength(s.mix));
    tree.set_float(main, size, linear(s.size.cast_unsigned().into()));
    tree.set_int(main, streaks, s.streaks.cast_unsigned().into());
    tree.set_float(main, angle, s.angle_ofs);
    tree.set_int(main, iterations, s.iter.cast_unsigned().into());
    tree.set_float(main, fade, s.fade);
    tree.set_float(main, modulation, s.colmod);

    let size_key = move |v: f32| linear(v as i32);
    rename_animation_of(
        main,
        tree,
        &n,
        &[
            ("threshold", "inputs[1].default_value", None),
            ("mix", "inputs[2].default_value", Some(&strength)),
            ("size", "inputs[3].default_value", Some(&size_key)),
            ("streaks", "inputs[4].default_value", None),
            ("angle_offset", "inputs[5].default_value", None),
            ("iterations", "inputs[6].default_value", None),
            ("fade", "inputs[7].default_value", None),
            ("color_modulation", "inputs[8].default_value", None),
        ],
    );
    // Mixed past the middle, the node gave the glare alone: an output of its own now.
    if s.mix > 0.5 {
        let output = |main: &mut Main<'_>, identifier: &str| match tree.output(main, node, identifier) {
            Some(s) => s,
            None => tree.add_static_socket(main, node, Out, "NodeSocketColor", identifier),
        };
        let image = output(main, "Image");
        let glare = output(main, "Glare");
        tree.relink_outputs(main, image, (node, glare), None);
    }
}

/// `do_version_glare_node_bloom_strength` (4.4.21): bloom's strength is per level of its blur.
fn glare_bloom_strength(main: &mut Main<'_>, tree: Tree, node: usize, scene: Option<usize>) {
    let (Some(n), Some(s)) = (tree.node(main, node), tree.storage::<dna::NodeGlare>(main, node)) else { return };
    if i32::from(s.r#type) != e::CMP_NODE_GLARE_BLOOM {
        return;
    }
    let quality = 1 << i32::from(s.quality).clamp(0, 30);
    let smaller = render_size(main, scene).into_iter().map(|v| v / quality).min().unwrap_or(1);
    let input = |main: &mut Main<'_>, identifier: &str| match tree.input(main, node, identifier) {
        Some(s) => s,
        None => tree.add_static_socket(main, node, In, "NodeSocketFloatFactor", identifier),
    };
    let size = input(main, "Size");
    let scaled = smaller as f32 * tree.float(main, size);
    let levels = scaled.max(1.0).log2().trunc();
    let strength = input(main, "Strength");
    let value = tree.float(main, strength) * levels;
    tree.set_float(main, strength, value);
    let path = format!("nodes[\"{}\"].inputs[4].default_value", escape(&dna::str_of(&n.name)));
    for (owner, curve) in curves_of(main, tree) {
        let block = path_block(main, owner, curve);
        if block.is_some_and(|b| dna::str_of(main.data(b)) == path) {
            adjust_keys(main, owner, curve, &|v| v * levels, false);
        }
    }
}

/// `do_version_color_to_float_conversion` (4.4.27): a colour linked to a number was its average,
/// now its luminance: a dot product with a third of each keeps the average.
fn color_to_float_links(main: &mut Main<'_>, tree: Tree) {
    let mut converted: Vec<(usize, End)> = Vec::new();
    let is =
        |main: &Main<'_>, s: usize, ty: i32| main.get::<bNodeSocket>(s, 0).is_some_and(|s| i32::from(s.r#type) == ty);
    for (link, from, to) in links_reversed(main, tree) {
        if !is(main, from.1, e::SOCK_RGBA) || !is(main, to.1, e::SOCK_FLOAT) {
            continue;
        }
        let average = converted.iter().find(|(s, _)| *s == from.1).map(|(_, e)| *e);
        if let Some(average) = average {
            tree.add_link(main, average, to);
            tree.remove_link(main, link);
            continue;
        }
        let Some(n) = tree.node(main, from.0) else { continue };
        let dot = tree.add_node(main, "ShaderNodeVectorMath");
        main.modify::<bNode>(dot, 0, |d| {
            d.custom1 = e::NODE_VECTOR_MATH_DOT_PRODUCT as i16;
            d.flag |= e::NODE_COLLAPSED;
            d.location = [n.location[0] + n.width + 10.0, n.location[1]];
        });
        let (Some(a), Some(b), Some(out)) =
            (tree.input(main, dot, "Vector"), tree.input(main, dot, "Vector_001"), tree.output(main, dot, "Value"))
        else {
            continue;
        };
        tree.add_link(main, from, (dot, a));
        tree.set_vector(main, b, [1.0 / 3.0; 3]);
        tree.add_link(main, (dot, out), to);
        converted.push((from.1, (dot, out)));
        tree.remove_link(main, link);
    }
}
