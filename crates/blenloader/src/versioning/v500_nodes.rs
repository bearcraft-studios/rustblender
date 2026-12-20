// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_500.cc (v5.3.1): the steps that change
// node trees, with `BLI_path_split_dir_file` (blenlib/intern/path_utils.cc).

//! 5.0's changes to node trees: options that became inputs, nodes replaced by others.

use super::anim::{escape, fix_paths, tree_id};
use super::attributes::cd_type_to_socket_type;
use super::enums as e;
use super::nodes::{InOut, Tree, add_embedded_shader_tree, all_trees, interface_items, interface_sockets, trees_of};
use crate::bmain::Main;
use InOut::{In, Out};
use bytemuck::Zeroable;
use dna::{Ptr, bNode, bNodeSocket};

/// `initialize_closure_input_structure_types` (5.0.3).
pub(super) fn closure_structure_types(main: &mut Main<'_>) {
    const AUTO: i8 = 0;
    const DYNAMIC: i8 = 2;
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes_of(main, e::NODE_EVALUATE_CLOSURE) {
            let Some(s) = tree.storage::<dna::NodeEvaluateClosure>(main, node) else { continue };
            if let Some(items) = main.resolve(tree.owner, s.input_items.items) {
                for k in 0..usize::try_from(s.input_items.items_num).unwrap_or(0) {
                    main.modify::<dna::NodeEvaluateClosureInputItem>(items, k, |i| {
                        if i.structure_type == AUTO {
                            i.structure_type = DYNAMIC;
                        }
                    });
                }
            }
            if let Some(items) = main.resolve(tree.owner, s.output_items.items) {
                for k in 0..usize::try_from(s.output_items.items_num).unwrap_or(0) {
                    main.modify::<dna::NodeEvaluateClosureOutputItem>(items, k, |i| {
                        if i.structure_type == AUTO {
                            i.structure_type = DYNAMIC;
                        }
                    });
                }
            }
        }
    }
}

/// `versioning_replace_legacy_combined_and_separate_color_nodes` (5.0.14).
pub(super) fn combine_and_separate_color(main: &mut Main<'_>) {
    const RGB_IN: &[(&str, &str)] = &[("R", "Red"), ("G", "Green"), ("B", "Blue")];
    const HSV_IN: &[(&str, &str)] = &[("H", "Red"), ("S", "Green"), ("V", "Blue")];
    for tree in all_trees(main) {
        let kind = tree.kind(main);
        if kind == e::NTREE_GEOMETRY || kind == e::NTREE_SHADER {
            tree.rename_sockets(main, e::SH_NODE_COMBRGB_LEGACY, &[In], RGB_IN);
            tree.rename_sockets(main, e::SH_NODE_COMBRGB_LEGACY, &[Out], &[("Image", "Color")]);
            tree.rename_sockets(main, e::SH_NODE_SEPRGB_LEGACY, &[Out], RGB_IN);
            tree.rename_sockets(main, e::SH_NODE_SEPRGB_LEGACY, &[In], &[("Image", "Color")]);
            let (combine, separate) = if kind == e::NTREE_GEOMETRY {
                (
                    (e::FN_NODE_COMBINE_COLOR, "FunctionNodeCombineColor"),
                    (e::FN_NODE_SEPARATE_COLOR, "FunctionNodeSeparateColor"),
                )
            } else {
                tree.rename_sockets(main, e::SH_NODE_COMBHSV_LEGACY, &[In], HSV_IN);
                tree.rename_sockets(main, e::SH_NODE_SEPHSV_LEGACY, &[Out], HSV_IN);
                (
                    (e::SH_NODE_COMBINE_COLOR, "ShaderNodeCombineColor"),
                    (e::SH_NODE_SEPARATE_COLOR, "ShaderNodeSeparateColor"),
                )
            };
            let mut replace = vec![
                (e::SH_NODE_COMBRGB_LEGACY, combine, e::NODE_COMBSEP_COLOR_RGB),
                (e::SH_NODE_SEPRGB_LEGACY, separate, e::NODE_COMBSEP_COLOR_RGB),
            ];
            if kind == e::NTREE_SHADER {
                replace.push((e::SH_NODE_COMBHSV_LEGACY, combine, e::NODE_COMBSEP_COLOR_HSV));
                replace.push((e::SH_NODE_SEPHSV_LEGACY, separate, e::NODE_COMBSEP_COLOR_HSV));
            }
            for (old, (new, idname), mode) in replace {
                for node in tree.nodes_of(main, old) {
                    tree.set_node_type(main, node, new, idname);
                    let mut s = dna::NodeCombSepColor::zeroed();
                    s.mode = mode as i8;
                    tree.set_storage(main, node, &s);
                }
            }
        } else if kind == e::NTREE_COMPOSIT {
            let a = ("A", "Alpha");
            for (combine, separate, renames, mode) in [
                (
                    e::CMP_NODE_COMBRGBA_LEGACY,
                    e::CMP_NODE_SEPRGBA_LEGACY,
                    [("R", "Red"), ("G", "Green"), ("B", "Blue"), a],
                    e::CMP_NODE_COMBSEP_COLOR_RGB,
                ),
                (
                    e::CMP_NODE_COMBHSVA_LEGACY,
                    e::CMP_NODE_SEPHSVA_LEGACY,
                    [("H", "Red"), ("S", "Green"), ("V", "Blue"), a],
                    e::CMP_NODE_COMBSEP_COLOR_HSV,
                ),
                (
                    e::CMP_NODE_COMBYCCA_LEGACY,
                    e::CMP_NODE_SEPYCCA_LEGACY,
                    [("Y", "Red"), ("Cb", "Green"), ("Cr", "Blue"), a],
                    e::CMP_NODE_COMBSEP_COLOR_YCC,
                ),
                (
                    e::CMP_NODE_COMBYUVA_LEGACY,
                    e::CMP_NODE_SEPYUVA_LEGACY,
                    [("Y", "Red"), ("U", "Green"), ("V", "Blue"), a],
                    e::CMP_NODE_COMBSEP_COLOR_YUV,
                ),
            ] {
                tree.rename_sockets(main, combine, &[In], &renames);
                tree.rename_sockets(main, separate, &[Out], &renames);
                for (old, new, idname) in [
                    (combine, e::CMP_NODE_COMBINE_COLOR, "CompositorNodeCombineColor"),
                    (separate, e::CMP_NODE_SEPARATE_COLOR, "CompositorNodeSeparateColor"),
                ] {
                    for node in tree.nodes_of(main, old) {
                        let custom1 = tree.node(main, node).map_or(0, |n| n.custom1);
                        tree.set_node_type(main, node, new, idname);
                        let mut s = dna::NodeCMPCombSepColor::zeroed();
                        s.mode = mode as u8;
                        if mode == e::CMP_NODE_COMBSEP_COLOR_YCC {
                            s.ycc_mode = custom1 as u8;
                        }
                        tree.set_storage(main, node, &s);
                    }
                }
            }
        } else if kind == e::NTREE_TEXTURE {
            for (old, new, idname) in [
                (e::TEX_NODE_COMPOSE_LEGACY, e::TEX_NODE_COMBINE_COLOR, "TextureNodeCombineColor"),
                (e::TEX_NODE_DECOMPOSE_LEGACY, e::TEX_NODE_SEPARATE_COLOR, "TextureNodeSeparateColor"),
            ] {
                for node in tree.nodes_of(main, old) {
                    tree.set_node_type(main, node, new, idname);
                    main.modify::<bNode>(node, 0, |n| n.custom1 = e::NODE_COMBSEP_COLOR_RGB as i16);
                }
            }
        }
    }
}

/// `do_version_normal_node_dot_product` (5.0.21): the Normal node's Dot output becomes a dot
/// product node.
pub(super) fn normal_node_dot_product(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_NORMAL) {
            let (Some(normal_in), Some(normal_out), Some(dot_out)) =
                (tree.input(main, node, "Normal"), tree.output(main, node, "Normal"), tree.output(main, node, "Dot"))
            else {
                continue;
            };
            if tree.links_out_of(main, dot_out).is_empty() {
                continue;
            }
            let keep_node = !tree.links_out_of(main, normal_out).is_empty();
            let Some(n) = tree.node(main, node) else { continue };
            let dot = tree.add_node(main, "ShaderNodeVectorMath");
            main.modify::<bNode>(dot, 0, |d| {
                d.custom1 = e::NODE_VECTOR_MATH_DOT_PRODUCT as i16;
                d.flag |= e::NODE_COLLAPSED;
            });
            tree.place(main, dot, n.parent, n.location);
            let (Some(a), Some(b), Some(out)) =
                (tree.input(main, dot, "Vector"), tree.input(main, dot, "Vector_001"), tree.output(main, dot, "Value"))
            else {
                continue;
            };
            let [x, y, z, _] = tree.vector(main, normal_in);
            tree.set_vector(main, a, [x, y, z]);
            tree.relink_input(main, normal_in, (dot, a));
            let [x, y, z, _] = tree.vector(main, normal_out);
            let length = (x * x + y * y + z * z).sqrt();
            let d = if length > 0.0 { [-x / length, -y / length, -z / length] } else { [-0.0; 3] };
            tree.set_vector(main, b, d);
            for link in tree.links_out_of(main, dot_out) {
                if let Some(end) = tree.link_to(main, link) {
                    tree.add_link(main, (dot, out), end);
                }
                tree.remove_link(main, link);
            }
            if !keep_node {
                tree.remove_node(main, node);
            }
        }
    }
}

/// A value of a node's storage that becomes an input of type Menu: the input's identifier and how
/// to read the value.
macro_rules! from_storage {
    ($main:ident, $tree:ident, $node:ident, $ty:ident, $($identifier:literal => $member:ident),+) => {
        if $tree.ensure_storage($main, $node)
            && let Some(s) = $tree.storage::<dna::$ty>($main, $node)
        {
            $($tree.option_to_menu($main, $node, $identifier, i32::from(s.$member));)+
        }
    };
}

/// 5.0.38: options of geometry nodes become inputs.
pub(super) fn geometry_options_to_inputs(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let (custom1, custom2) = (i32::from(n.custom1), i32::from(n.custom2));
            // Nodes with the input already are left alone before their storage is looked at.
            let has = |main: &Main<'_>, identifier: &str| tree.input(main, node, identifier).is_some();
            match i32::from(n.type_legacy) {
                e::GEO_NODE_TRANSFORM_GEOMETRY => tree.option_to_menu(main, node, "Mode", custom1),
                e::GEO_NODE_POINTS_TO_VOLUME if !has(main, "Resolution Mode") => {
                    from_storage!(main, tree, node, NodeGeometryPointsToVolume, "Resolution Mode" => resolution_mode);
                }
                e::GEO_NODE_TRIANGULATE => {
                    tree.option_to_menu(main, node, "Quad Method", custom1);
                    tree.option_to_menu(main, node, "N-gon Method", custom2);
                }
                e::GEO_NODE_VOLUME_TO_MESH if !has(main, "Resolution Mode") => {
                    from_storage!(main, tree, node, NodeGeometryVolumeToMesh, "Resolution Mode" => resolution_mode);
                }
                _ if dna::str_of(&n.idname) == "FunctionNodeMatchString" => {
                    tree.option_to_menu(main, node, "Operation", custom1);
                }
                _ => {}
            }
        }
    }
}

/// 5.0.45: the same for the nodes missed by 5.0.38.
pub(super) fn more_geometry_options_to_inputs(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let (custom1, custom2) = (i32::from(n.custom1), i32::from(n.custom2));
            let has = |main: &Main<'_>, identifier: &str| tree.input(main, node, identifier).is_some();
            match i32::from(n.type_legacy) {
                e::GEO_NODE_FILL_CURVE if !has(main, "Mode") => {
                    from_storage!(main, tree, node, NodeGeometryCurveFill, "Mode" => mode);
                }
                e::GEO_NODE_FILLET_CURVE if !has(main, "Mode") => {
                    from_storage!(main, tree, node, NodeGeometryCurveFillet, "Mode" => mode);
                }
                e::GEO_NODE_RESAMPLE_CURVE if !has(main, "Mode") => {
                    from_storage!(main, tree, node, NodeGeometryCurveResample, "Mode" => mode);
                }
                e::GEO_NODE_DISTRIBUTE_POINTS_IN_VOLUME if !has(main, "Mode") => {
                    from_storage!(main, tree, node, NodeGeometryDistributePointsInVolume, "Mode" => mode);
                }
                e::GEO_NODE_MERGE_BY_DISTANCE if !has(main, "Mode") => {
                    from_storage!(main, tree, node, NodeGeometryMergeByDistance, "Mode" => mode);
                }
                e::GEO_NODE_MESH_TO_VOLUME if !has(main, "Resolution Mode") => {
                    from_storage!(main, tree, node, NodeGeometryMeshToVolume, "Resolution Mode" => resolution_mode);
                }
                e::GEO_NODE_RAYCAST if !has(main, "Interpolation") => {
                    from_storage!(main, tree, node, NodeGeometryRaycast, "Interpolation" => mapping);
                }
                e::GEO_NODE_REMOVE_ATTRIBUTE => tree.option_to_menu(main, node, "Pattern Mode", custom1),
                e::GEO_NODE_SAMPLE_GRID => tree.option_to_menu(main, node, "Interpolation", custom2),
                e::GEO_NODE_SCALE_ELEMENTS => tree.option_to_menu(main, node, "Scale Mode", custom2),
                e::GEO_NODE_SET_CURVE_NORMAL => tree.option_to_menu(main, node, "Mode", custom1),
                e::GEO_NODE_SUBDIVISION_SURFACE => {
                    from_storage!(main, tree, node, NodeGeometrySubdivisionSurface,
                        "UV Smooth" => uv_smooth, "Boundary Smooth" => boundary_smooth);
                }
                e::GEO_NODE_UV_PACK_ISLANDS => tree.option_to_menu(main, node, "Method", custom1),
                e::GEO_NODE_UV_UNWRAP if !has(main, "Method") => {
                    from_storage!(main, tree, node, NodeGeometryUVUnwrap, "Method" => method);
                }
                _ => {}
            }
        }
    }
}

/// `do_version_mix_color_use_alpha`: the option multiplied the factor by the second colour's alpha.
fn mix_color_use_alpha(main: &mut Main<'_>, tree: Tree, node: usize) {
    let Some(n) = tree.node(main, node) else { return };
    if i32::from(n.custom2) & e::SHD_MIXRGB_USE_ALPHA == 0 {
        return;
    }
    let (Some(factor), Some(b)) = (tree.input(main, node, "Factor_Float"), tree.input(main, node, "B_Color")) else {
        return;
    };
    let (factor_link, b_link) = (tree.link_into(main, factor), tree.link_into(main, b));
    let alpha = tree.rgba(main, b)[3];
    if factor_link.is_none() && b_link.is_none() {
        let v = tree.float(main, factor) * alpha;
        tree.set_float(main, factor, v);
        return;
    }
    let multiply = tree.add_node(main, "ShaderNodeMath");
    main.modify::<bNode>(multiply, 0, |m| {
        m.custom1 = e::NODE_MATH_MULTIPLY as i16;
        m.flag |= e::NODE_COLLAPSED;
    });
    let at = [n.location[0] - n.width - 20.0, n.location[1]];
    tree.place(main, multiply, n.parent, at);
    let inputs = tree.sockets(main, multiply, In);
    let (Some(&in_a), Some(&in_b), Some(out)) = (inputs.first(), inputs.get(1), tree.output(main, multiply, "Value"))
    else {
        return;
    };
    tree.add_link(main, (multiply, out), (node, factor));
    match factor_link {
        Some(link) => {
            if let Some(from) = tree.link_from(main, link) {
                tree.add_link(main, from, (multiply, in_a));
            }
            tree.remove_link(main, link);
        }
        None => {
            let v = tree.float(main, factor);
            tree.set_float(main, in_a, v);
        }
    }
    match b_link {
        Some(link) => {
            let width = tree.node(main, multiply).map_or(0.0, |m| m.width);
            let separate = tree.add_node(main, "CompositorNodeSeparateColor");
            main.modify::<bNode>(separate, 0, |s| s.flag |= e::NODE_COLLAPSED);
            tree.place(main, separate, n.parent, [at[0] - width - 20.0, at[1]]);
            if let (Some(image), Some(alpha), Some(from)) =
                (tree.input(main, separate, "Image"), tree.output(main, separate, "Alpha"), tree.link_from(main, link))
            {
                tree.add_link(main, from, (separate, image));
                tree.add_link(main, (separate, alpha), (multiply, in_b));
            }
        }
        None => tree.set_float(main, in_b, alpha),
    }
    tree.update_is_used(main);
}

/// `do_version_map_value_node`: (value + offset) * size, clamped, as math nodes in a frame.
fn map_value_node(main: &mut Main<'_>, tree: Tree, node: usize) {
    if !tree.ensure_storage(main, node) {
        return;
    }
    let (Some(map), Some(n), Some(value_in)) =
        (tree.storage::<dna::TexMapping>(main, node), tree.node(main, node), tree.input(main, node, "Value"))
    else {
        return;
    };
    let clip = |flag: i32, v: f32| (map.flag & flag != 0).then_some(v);
    let (min, max) = (clip(e::TEXMAP_CLIP_MIN, map.min[0]), clip(e::TEXMAP_CLIP_MAX, map.max[0]));
    let (offset, size) = (map.loc[0], map.size[0]);
    let link = tree.link_into(main, value_in);

    let frame = tree.add_node(main, "NodeFrame");
    main.modify::<bNode>(frame, 0, |f| {
        f.parent = n.parent;
        dna::set_str(&mut f.label, "Versioning: Map Value node was removed");
    });
    tree.with_storage::<dna::NodeFrame>(main, frame, |f| f.label_size = 10);
    let parent = main.address(frame);

    let last = if let Some(link) = link {
        let mut at = n.location;
        let mut math = |main: &mut Main<'_>, operation: i32, constant: f32, down: f32| {
            let m = tree.add_empty(main, "ShaderNodeMath");
            let a = tree.add_socket(main, m, In, "NodeSocketFloat", "Value");
            let b = tree.add_socket(main, m, In, "NodeSocketFloat", "Value_001");
            tree.add_socket(main, m, In, "NodeSocketFloat", "Value_002");
            let out = tree.add_socket(main, m, Out, "NodeSocketFloat", "Value");
            at[1] -= down;
            tree.place(main, m, parent, at);
            main.modify::<bNode>(m, 0, |m| {
                m.custom1 = operation as i16;
                m.flag |= e::NODE_COLLAPSED;
            });
            tree.set_float(main, b, constant);
            ((m, a), (m, out))
        };
        let (add_in, add_out) = math(main, e::NODE_MATH_ADD, offset, 0.0);
        if let Some(from) = tree.link_from(main, link) {
            tree.add_link(main, from, add_in);
        }
        tree.remove_link(main, link);
        let (mul_in, mut last) = math(main, e::NODE_MATH_MULTIPLY, size, 40.0);
        tree.add_link(main, add_out, mul_in);
        for (operation, bound) in [(e::NODE_MATH_MAXIMUM, min), (e::NODE_MATH_MINIMUM, max)] {
            if let Some(bound) = bound {
                let (input, output) = math(main, operation, bound, 40.0);
                tree.add_link(main, last, input);
                last = output;
            }
        }
        last
    } else {
        let mut v = (tree.float(main, value_in) + offset) * size;
        v = min.map_or(v, |m| v.max(m));
        v = max.map_or(v, |m| v.min(m));
        let value = tree.add_empty(main, "ShaderNodeValue");
        let out = tree.add_socket(main, value, Out, "NodeSocketFloat", "Value");
        tree.place(main, value, parent, n.location);
        tree.set_float(main, out, v);
        (value, out)
    };
    for out in tree.sockets(main, node, Out).into_iter().rev() {
        tree.relink_outputs(main, out, last, None);
    }
    tree.remove_node(main, node);
    tree.update_is_used(main);
}

/// `do_version_convert_to_generic_nodes` (5.0.27): compositor nodes replaced by the shader nodes
/// that do the same.
pub(super) fn generic_nodes(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            match i32::from(n.type_legacy) {
                e::CMP_NODE_VALUE_DEPRECATED => tree.set_node_type(main, node, e::SH_NODE_VALUE, "ShaderNodeValue"),
                e::CMP_NODE_MATH_DEPRECATED => tree.set_node_type(main, node, e::SH_NODE_MATH, "ShaderNodeMath"),
                e::CMP_NODE_COMBINE_XYZ_DEPRECATED => {
                    tree.set_node_type(main, node, e::SH_NODE_COMBXYZ, "ShaderNodeCombineXYZ");
                }
                e::CMP_NODE_SEPARATE_XYZ_DEPRECATED => {
                    tree.set_node_type(main, node, e::SH_NODE_SEPXYZ, "ShaderNodeSeparateXYZ");
                }
                e::CMP_NODE_CURVE_VEC_DEPRECATED => {
                    tree.set_node_type(main, node, e::SH_NODE_CURVE_VEC, "ShaderNodeVectorCurve");
                }
                e::CMP_NODE_VALTORGB_DEPRECATED => {
                    tree.set_node_type(main, node, e::SH_NODE_VALTORGB, "ShaderNodeValToRGB");
                    let image = tree.output(main, node, "Image");
                    tree.rename_socket(main, image, "Color", "Color");
                }
                e::CMP_NODE_MAP_RANGE_DEPRECATED => {
                    tree.set_node_type(main, node, e::SH_NODE_MAP_RANGE, "ShaderNodeMapRange");
                    let mut s = dna::NodeMapRange::zeroed();
                    s.clamp = n.custom1 as u8;
                    s.data_type = e::CD_PROP_FLOAT as u8;
                    s.interpolation_type = e::NODE_MAP_RANGE_LINEAR as u8;
                    tree.set_storage(main, node, &s);
                    let value = tree.output(main, node, "Value");
                    tree.rename_socket(main, value, "Result", "Result");
                }
                e::CMP_NODE_MIX_RGB_DEPRECATED => {
                    tree.set_node_type(main, node, e::SH_NODE_MIX, "ShaderNodeMix");
                    let mut s = dna::NodeShaderMix::zeroed();
                    s.data_type = e::SOCK_RGBA as i16;
                    s.factor_mode = e::NODE_MIX_MODE_UNIFORM as i8;
                    s.clamp_result = i8::from(i32::from(n.custom2) & e::SHD_MIXRGB_CLAMP != 0);
                    s.blend_type = n.custom1 as i8;
                    tree.set_storage(main, node, &s);
                    for (io, old, new, name) in [
                        (In, "Fac", "Factor_Float", "Factor"),
                        (In, "Image", "A_Color", "A"),
                        (In, "Image_001", "B_Color", "B"),
                        (Out, "Image", "Result_Color", "Result"),
                    ] {
                        let s = tree.find_socket(main, node, io, old);
                        tree.rename_socket(main, s, new, name);
                    }
                    mix_color_use_alpha(main, tree, node);
                }
                e::CMP_NODE_MAP_VALUE_DEPRECATED => map_value_node(main, tree, node),
                _ => {}
            }
        }
    }
}

/// `do_version_convert_to_generic_nodes_after_linking` (5.0.27): animation of inputs that moved.
pub(super) fn generic_nodes_after_linking(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        let mut renames = Vec::new();
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let prefix = format!("nodes[\"{}\"].inputs", escape(&dna::str_of(&n.name)));
            let moves: &[(i32, i32)] = match i32::from(n.type_legacy) {
                e::SH_NODE_CURVE_VEC => &[(0, 1)],
                e::SH_NODE_MIX => &[(1, 6), (2, 7)],
                _ => &[],
            };
            renames.extend(moves.iter().map(|(a, b)| (prefix.clone(), format!("[{a}]"), format!("[{b}]"))));
        }
        fix_paths(main, tree_id(tree), &renames);
    }
}

/// `do_version_split_node_rotation` (5.0.28).
pub(super) fn split_node_rotation(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_SPLIT) {
            let factor = tree.input(main, node, "Factor").map_or(0.0, |s| tree.float(main, s));
            let rotation = match tree.input(main, node, "Rotation") {
                Some(s) => s,
                None => tree.add_static_socket(main, node, In, "NodeSocketFloatAngle", "Rotation"),
            };
            let position = match tree.input(main, node, "Position") {
                Some(s) => s,
                None => tree.add_static_socket(main, node, In, "NodeSocketVectorFactor", "Position"),
            };
            // 0: the split is horizontal, 1: vertical.
            match tree.node(main, node).map_or(-1, |n| n.custom2) {
                0 => {
                    tree.set_float(main, rotation, -std::f32::consts::FRAC_PI_2);
                    tree.set_vector(main, position, [factor, 0.5]);
                }
                1 => {
                    tree.set_float(main, rotation, 0.0);
                    tree.set_vector(main, position, [0.5, factor]);
                }
                _ => {}
            }
        }
    }
}

/// `CMP_NODE_TRANSLATE_REPEAT_AXIS_*` as the extension modes of 5.0.32.
pub(super) fn translate_wrap_to_extension(main: &mut Main<'_>) {
    let (clip, repeat) = (e::CMP_NODE_EXTENSION_MODE_CLIP, e::CMP_NODE_EXTENSION_MODE_REPEAT);
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_TRANSLATE) {
            tree.with_storage::<dna::NodeTranslateData>(main, node, |d| {
                let (x, y) = match i32::from(d.wrap_axis) {
                    e::CMP_NODE_TRANSLATE_REPEAT_AXIS_NONE => (clip, clip),
                    e::CMP_NODE_TRANSLATE_REPEAT_AXIS_X => (repeat, clip),
                    e::CMP_NODE_TRANSLATE_REPEAT_AXIS_Y => (clip, repeat),
                    e::CMP_NODE_TRANSLATE_REPEAT_AXIS_XY => (repeat, repeat),
                    _ => return,
                };
                (d.extension_x, d.extension_y) = (x as i16, y as i16);
            });
        }
    }
}

/// 5.0.8, 34, 35, 48 to 51: compositor nodes get storage for how they read outside the image,
/// taking over the interpolation some kept in the node.
pub(super) fn extension_storage(main: &mut Main<'_>, subversion: i32) {
    let clip = e::CMP_NODE_EXTENSION_MODE_CLIP;
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let has_storage = tree.storage_block(main, node).is_some();
            match (subversion, i32::from(n.type_legacy)) {
                (8, e::CMP_NODE_DISPLACE) if !has_storage => {
                    let mut d = dna::NodeDisplaceData::zeroed();
                    d.interpolation = e::CMP_NODE_INTERPOLATION_ANISOTROPIC as i16;
                    tree.set_storage(main, node, &d);
                }
                (34, e::CMP_NODE_SCALE) => {
                    tree.with_storage::<dna::NodeScaleData>(main, node, |d| {
                        (d.extension_x, d.extension_y) = (clip as i8, clip as i8);
                    });
                }
                (35, e::CMP_NODE_TRANSFORM) if !has_storage => {
                    let mut d = dna::NodeTransformData::zeroed();
                    d.interpolation = n.custom1;
                    (d.extension_x, d.extension_y) = (clip as i8, clip as i8);
                    tree.set_storage(main, node, &d);
                }
                (48, e::CMP_NODE_ROTATE) if !has_storage => {
                    let mut d = dna::NodeRotateData::zeroed();
                    d.interpolation = n.custom1;
                    (d.extension_x, d.extension_y) = (clip as i8, clip as i8);
                    tree.set_storage(main, node, &d);
                }
                (49, e::CMP_NODE_DISPLACE) => {
                    tree.with_storage::<dna::NodeDisplaceData>(main, node, |d| {
                        (d.extension_x, d.extension_y) = (clip as i8, clip as i8);
                    });
                }
                (50, e::CMP_NODE_MAP_UV) if !has_storage => {
                    let mut d = dna::NodeMapUVData::zeroed();
                    d.interpolation = n.custom2;
                    (d.extension_x, d.extension_y) = (clip as i8, clip as i8);
                    tree.set_storage(main, node, &d);
                }
                (51, e::CMP_NODE_CORNERPIN) if !has_storage => {
                    let mut d = dna::NodeCornerPinData::zeroed();
                    d.interpolation = n.custom1;
                    (d.extension_x, d.extension_y) = (clip as i8, clip as i8);
                    tree.set_storage(main, node, &d);
                }
                _ => {}
            }
        }
    }
}

/// `update_format_media_type`.
pub(super) fn format_media_type(f: &mut dna::ImageFormatData) {
    let imtype = i32::from(f.imtype);
    f.media_type = if imtype == e::R_IMF_IMTYPE_FFMPEG {
        e::MEDIA_TYPE_VIDEO as i8
    } else if imtype == e::R_IMF_IMTYPE_MULTILAYER {
        e::MEDIA_TYPE_MULTI_LAYER_IMAGE as i8
    } else {
        e::MEDIA_TYPE_IMAGE as i8
    };
}

/// The storage of a File Output node's input before 5.0.54.
fn file_socket(main: &Main<'_>, tree: Tree, sock: usize) -> Option<usize> {
    main.get::<bNodeSocket>(sock, 0).and_then(|s| main.resolve(tree.owner, s.storage))
}

/// 5.0.42 for File Output nodes.
pub(super) fn file_output_media_types(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_OUTPUT_FILE) {
            if !tree.ensure_storage(main, node) {
                return;
            }
            tree.with_storage::<dna::NodeCompositorFileOutput>(main, node, |s| format_media_type(&mut s.format));
            for input in tree.sockets(main, node, In) {
                if let Some(b) = file_socket(main, tree, input) {
                    main.modify::<dna::NodeImageMultiFileSocket>(b, 0, |s| format_media_type(&mut s.format));
                }
            }
        }
    }
}

/// `do_version_file_output_node` (5.0.54): the settings of each input move from the sockets to
/// items of the node, and the base path is split into a folder and a file name.
pub(super) fn file_output_items(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_OUTPUT_FILE) {
            let Some(mut data) = tree.storage::<dna::NodeCompositorFileOutput>(main, node) else { continue };
            // `BLI_path_split_dir_file`: at the last slash.
            let path = dna::str_of(&data.directory).into_owned();
            let at = path.rfind(['/', '\\']).map_or(0, |i| i + 1);
            let (folder, file) = path.split_at(at);
            dna::set_str(&mut data.directory, folder);
            data.file_name = if file.is_empty() { Ptr::NULL } else { main.add_str(tree.owner, file) };
            let multilayer = i32::from(data.format.imtype) == e::R_IMF_IMTYPE_MULTILAYER;
            let mut items = Vec::new();
            for (i, input) in tree.sockets(main, node, In).into_iter().enumerate() {
                let Some(s) = main.get::<bNodeSocket>(input, 0) else { continue };
                let old_block = file_socket(main, tree, input);
                let old = old_block.and_then(|b| main.get::<dna::NodeImageMultiFileSocket>(b, 0));
                let mut item = dna::NodeCompositorFileOutputItem::zeroed();
                item.identifier = i as i32;
                item.socket_type = s.r#type;
                if i32::from(s.r#type) == e::SOCK_VECTOR {
                    let v = tree.value::<dna::bNodeSocketValueVector>(main, input);
                    item.vector_socket_dimensions = v.map_or(3, |v| v.dimensions) as i8;
                }
                if let Some(old) = old {
                    item.format = old.format;
                    item.save_as_render = old.save_as_render;
                    item.override_node_format = i8::from(old.use_node_format == 0);
                    let name = if multilayer { dna::str_of(&old.layer) } else { dna::str_of(&old.path) };
                    item.name = main.add_str(tree.owner, &name);
                }
                items.push(item);
                main.modify::<bNodeSocket>(input, 0, |s| {
                    dna::set_str(&mut s.identifier, &format!("Item_{i}"));
                    s.storage = Ptr::NULL;
                });
                if let Some(b) = old_block {
                    // The format's curves are the item's now.
                    main.remove(b);
                }
            }
            data.items_count = items.len() as i32;
            data.items = if items.is_empty() { Ptr::NULL } else { main.add_data(tree.owner, &items) };
            tree.with_storage::<dna::NodeCompositorFileOutput>(main, node, |d| *d = data);
        }
    }
}

/// `do_version_sun_beams` (5.0.57): the Glare node does it.
pub(super) fn sun_beams(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_SUNBEAMS_DEPRECATED).into_iter().rev() {
            let (Some(n), Some(old_image), Some(old_source), Some(old_length), Some(old_out)) = (
                tree.node(main, node),
                tree.input(main, node, "Image"),
                tree.input(main, node, "Source"),
                tree.input(main, node, "Length"),
                tree.output(main, node, "Image"),
            ) else {
                continue;
            };
            let glare = tree.add_node(main, "CompositorNodeGlare");
            tree.place(main, glare, n.parent, n.location);
            let find = |main: &Main<'_>, id: &str| tree.input(main, glare, id);
            let (Some(image), Some(ty), Some(quality), Some(threshold), Some(size), Some(source), Some(out)) = (
                find(main, "Image"),
                find(main, "Type"),
                find(main, "Quality"),
                find(main, "Highlights Threshold"),
                find(main, "Size"),
                find(main, "Sun Position"),
                tree.output(main, glare, "Glare"),
            ) else {
                continue;
            };
            tree.set_menu(main, ty, e::CMP_NODE_GLARE_SUN_BEAMS);
            tree.set_menu(main, quality, e::CMP_NODE_GLARE_QUALITY_HIGH);
            let colour = tree.rgba(main, old_image);
            tree.set_rgba(main, image, colour);
            tree.set_float(main, threshold, 0.0);
            let length = tree.float(main, old_length);
            tree.set_float(main, size, length);
            let [x, y, ..] = tree.vector(main, old_source);
            tree.set_vector(main, source, [x, y]);
            for link in tree.links(main).into_iter().rev() {
                let (Some(from), Some(to)) = (tree.link_from(main, link), tree.link_to(main, link)) else { continue };
                let new = if to.1 == old_image {
                    (from, (glare, image))
                } else if to.1 == old_source {
                    (from, (glare, source))
                } else if to.1 == old_length {
                    (from, (glare, size))
                } else if from.1 == old_out {
                    (to, (glare, out))
                } else {
                    continue;
                };
                tree.add_link(main, new.0, new.1);
                tree.remove_link(main, link);
            }
            tree.remove_node(main, node);
        }
    }
}

/// 5.0.56: which surface normal maps start from.
pub(super) fn normal_map_base(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_SHADER) {
        for node in tree.nodes_of(main, e::SH_NODE_NORMAL_MAP) {
            tree.with_storage::<dna::NodeShaderNormalMap>(main, node, |s| {
                s.base = e::SHD_NORMAL_MAP_BASE_DISPLACED as i8;
            });
        }
    }
}

/// 5.0.61: the compositor's Gamma node is the shader one.
pub(super) fn gamma_node(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        tree.rename_sockets(main, e::CMP_NODE_GAMMA_DEPRECATED, &[In, Out], &[("Image", "Color")]);
        for node in tree.nodes_of(main, e::CMP_NODE_GAMMA_DEPRECATED) {
            tree.set_node_type(main, node, e::SH_NODE_GAMMA, "ShaderNodeGamma");
        }
    }
}

/// `remove_in_and_out_node_interface` (5.0.64): interface sockets that were both an input and an
/// output become two.
pub(super) fn split_in_and_out_sockets(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        let Some(t) = tree.get(main) else { continue };
        // The root panel and every panel below it.
        let mut panels = vec![None];
        panels.extend(interface_items(main, tree).into_iter().filter(|i| i.1).map(|i| Some(i.0)));
        for panel in panels {
            let p = match panel {
                None => t.tree_interface.root_panel,
                Some(b) => match main.get::<dna::bNodeTreeInterfacePanel>(b, 0) {
                    Some(p) => p,
                    None => continue,
                },
            };
            let items = super::common::pointer_array(main, tree.owner, p.items_array, p.items_num);
            let both = e::NODE_INTERFACE_SOCKET_INPUT | e::NODE_INTERFACE_SOCKET_OUTPUT;
            let mut outputs = Vec::new();
            for &item in &items {
                let Some(s) = main.get::<dna::bNodeTreeInterfaceSocket>(item, 0) else { continue };
                if s.flag & both != both {
                    continue;
                }
                let mut new = s;
                new.flag &= !e::NODE_INTERFACE_SOCKET_INPUT;
                new.socket_data = Ptr::NULL;
                new.is_pixel_socket_forward_compat = 0;
                let copy = |main: &mut Main<'_>, p: Ptr| match main.string(tree.owner, p) {
                    Some(text) => main.add_str(tree.owner, &text),
                    None => Ptr::NULL,
                };
                new.name_ = copy(main, s.name_);
                new.description_ = copy(main, s.description_);
                new.socket_type = copy(main, s.socket_type);
                new.default_attribute_name = copy(main, s.default_attribute_name);
                new.identifier = copy(main, s.identifier);
                if let Some(b) = main.resolve(tree.owner, s.properties) {
                    let c = super::idprop::copy(main, b, tree.owner);
                    new.properties = main.address(c);
                }
                outputs.push(main.add_struct(tree.owner, &new));
                main.modify::<dna::bNodeTreeInterfaceSocket>(item, 0, |s| {
                    s.flag &= !e::NODE_INTERFACE_SOCKET_OUTPUT;
                });
            }
            if outputs.is_empty() {
                continue;
            }
            outputs.extend(items);
            let array = super::anim::add_pointer_array(main, tree.owner, &outputs);
            let set = |p: &mut dna::bNodeTreeInterfacePanel| {
                p.items_array = array;
                p.items_num = outputs.len() as i32;
            };
            match panel {
                None => main.modify::<dna::bNodeTree>(tree.block, 0, |t| set(&mut t.tree_interface.root_panel)),
                Some(b) => main.modify::<dna::bNodeTreeInterfacePanel>(b, 0, set),
            };
        }
    }
}

/// 5.0.66: options of compositor nodes become inputs.
pub(super) fn compositor_options_to_inputs(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let (custom1, custom2) = (i32::from(n.custom1), i32::from(n.custom2));
            let has = |main: &Main<'_>, identifier: &str| tree.input(main, node, identifier).is_some();
            match i32::from(n.type_legacy) {
                e::CMP_NODE_BLUR if !has(main, "Type") => {
                    from_storage!(main, tree, node, NodeBlurData, "Type" => filtertype);
                }
                e::CMP_NODE_FILTER | e::CMP_NODE_MOVIEDISTORTION => tree.option_to_menu(main, node, "Type", custom1),
                e::CMP_NODE_VIEW_LEVELS => tree.option_to_menu(main, node, "Channel", custom1),
                e::CMP_NODE_DILATEERODE if !has(main, "Type") => {
                    if tree.ensure_storage(main, node) {
                        tree.add_menu(main, node, "Type", custom1);
                        let falloff =
                            tree.storage::<dna::NodeDilateErode>(main, node).map_or(0, |s| i32::from(s.falloff));
                        tree.add_menu(main, node, "Falloff", falloff);
                    }
                }
                e::CMP_NODE_TONEMAP if !has(main, "Type") => {
                    from_storage!(main, tree, node, NodeTonemap, "Type" => r#type);
                }
                e::CMP_NODE_LENSDIST if !has(main, "Type") => {
                    from_storage!(main, tree, node, NodeLensDist, "Type" => distortion_type);
                }
                e::CMP_NODE_KUWAHARA if !has(main, "Type") => {
                    from_storage!(main, tree, node, NodeKuwaharaData, "Type" => variation);
                }
                e::CMP_NODE_DENOISE if !has(main, "Prefilter") => {
                    from_storage!(main, tree, node, NodeDenoise, "Prefilter" => prefilter, "Quality" => quality);
                }
                e::CMP_NODE_TRANSLATE if !has(main, "Interpolation") => {
                    from_storage!(main, tree, node, NodeTranslateData, "Interpolation" => interpolation,
                        "Extension X" => extension_x, "Extension Y" => extension_y);
                }
                e::CMP_NODE_TRANSFORM if !has(main, "Interpolation") => {
                    from_storage!(main, tree, node, NodeTransformData, "Interpolation" => interpolation,
                        "Extension X" => extension_x, "Extension Y" => extension_y);
                }
                e::CMP_NODE_CORNERPIN if !has(main, "Interpolation") => {
                    from_storage!(main, tree, node, NodeCornerPinData, "Interpolation" => interpolation,
                        "Extension X" => extension_x, "Extension Y" => extension_y);
                }
                e::CMP_NODE_MAP_UV if !has(main, "Interpolation") => {
                    from_storage!(main, tree, node, NodeMapUVData, "Interpolation" => interpolation,
                        "Extension X" => extension_x, "Extension Y" => extension_y);
                }
                e::CMP_NODE_SCALE if !has(main, "Interpolation") => {
                    if tree.ensure_storage(main, node) {
                        tree.add_menu(main, node, "Type", custom1);
                        tree.add_menu(main, node, "Frame Type", custom2);
                        from_storage!(main, tree, node, NodeScaleData, "Interpolation" => interpolation,
                            "Extension X" => extension_x, "Extension Y" => extension_y);
                    }
                }
                e::CMP_NODE_ROTATE if !has(main, "Interpolation") => {
                    from_storage!(main, tree, node, NodeRotateData, "Interpolation" => interpolation,
                        "Extension X" => extension_x, "Extension Y" => extension_y);
                }
                e::CMP_NODE_DISPLACE if !has(main, "Interpolation") => {
                    from_storage!(main, tree, node, NodeDisplaceData, "Interpolation" => interpolation,
                        "Extension X" => extension_x, "Extension Y" => extension_y);
                }
                e::CMP_NODE_STABILIZE2D => tree.option_to_menu(main, node, "Interpolation", custom1),
                e::CMP_NODE_MASK_BOX | e::CMP_NODE_MASK_ELLIPSE => {
                    tree.option_to_menu(main, node, "Operation", custom1);
                }
                e::CMP_NODE_TRACKPOS if !has(main, "Mode") => {
                    tree.add_menu(main, node, "Mode", custom1);
                    let frame = tree.add_socket(main, node, In, "NodeSocketInt", "Frame");
                    tree.set_int(main, frame, custom2);
                }
                e::CMP_NODE_KEYING if !has(main, "Feather Falloff") => {
                    from_storage!(main, tree, node, NodeKeyingData, "Feather Falloff" => feather_falloff);
                }
                e::CMP_NODE_MASK => tree.option_to_menu(main, node, "Size Source", custom1),
                e::CMP_NODE_GLARE if !has(main, "Type") => {
                    from_storage!(main, tree, node, NodeGlare, "Type" => r#type, "Quality" => quality);
                }
                _ => {}
            }
        }
    }
}

/// `initialize_missing_closure_and_bundle_node_storage` (5.0.67).
pub(super) fn closure_and_bundle_storage(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        for node in tree.nodes(main) {
            if tree.storage_block(main, node).is_some() {
                continue;
            }
            match tree.node_type(main, node) {
                e::NODE_CLOSURE_INPUT => tree.set_storage(main, node, &dna::NodeClosureInput::zeroed()),
                e::NODE_CLOSURE_OUTPUT => tree.set_storage(main, node, &dna::NodeClosureOutput::zeroed()),
                e::NODE_EVALUATE_CLOSURE => tree.set_storage(main, node, &dna::NodeEvaluateClosure::zeroed()),
                e::NODE_COMBINE_BUNDLE => tree.set_storage(main, node, &dna::NodeCombineBundle::zeroed()),
                e::NODE_SEPARATE_BUNDLE => tree.set_storage(main, node, &dna::NodeSeparateBundle::zeroed()),
                _ => {}
            }
        }
    }
}

/// The active output of a type that the "Use Nodes" steps replace: switched off, the last one
/// found returned.
fn deactivate_outputs(main: &mut Main<'_>, tree: Tree, idname: &str) -> Option<bNode> {
    let mut old = None;
    for node in tree.nodes(main) {
        let Some(n) = tree.node(main, node) else { continue };
        if dna::str_of(&n.idname) == idname && n.flag & e::NODE_DO_OUTPUT != 0 {
            main.modify::<bNode>(node, 0, |n| n.flag &= !e::NODE_DO_OUTPUT);
            old = Some(n);
        }
    }
    old
}

const USE_NODES_LABEL: &str = "Versioning: Use Nodes was removed";

/// `do_version_world_remove_use_nodes` (5.0.43): a world whose nodes were off gets nodes for its
/// plain colour.
pub(super) fn world_use_nodes(main: &mut Main<'_>) {
    for wo in main.ids(*b"WO") {
        let Some(world) = main.get::<dna::World>(wo, 0).filter(|w| w.use_nodes == 0) else { continue };
        let tree = match main.resolve(wo, world.nodetree) {
            Some(block) => Tree { owner: wo, block },
            None => {
                let t = add_embedded_shader_tree(main, wo, "World Node Tree Versioning");
                let ptr = main.address(t.block);
                main.modify::<dna::World>(wo, 0, |w| w.nodetree = ptr);
                t
            }
        };
        let old = deactivate_outputs(main, tree, "ShaderNodeOutputWorld");
        let output = tree.add_empty(main, "ShaderNodeOutputWorld");
        let surface = tree.add_socket(main, output, In, "NodeSocketShader", "Surface");
        tree.add_socket(main, output, In, "NodeSocketShader", "Volume");
        main.modify::<bNode>(output, 0, |n| n.flag |= e::NODE_DO_OUTPUT);
        let background = tree.add_empty(main, "ShaderNodeBackground");
        let shader = tree.add_socket(main, background, Out, "NodeSocketShader", "Background");
        let color = tree.add_socket(main, background, In, "NodeSocketColor", "Color");
        let strength = tree.add_socket(main, background, In, "NodeSocketFloat", "Strength");
        let weight = tree.add_socket(main, background, In, "NodeSocketFloat", "Weight");
        main.modify::<bNodeSocket>(weight, 0, |s| s.flag |= e::SOCK_UNAVAIL as i16);
        tree.add_link(main, (background, shader), (output, surface));
        tree.set_rgba(main, color, [world.horr, world.horg, world.horb, 1.0]);
        tree.set_float(main, strength, 1.0);
        let at = old.map_or([0.0; 2], |o| [o.location[0] + 1.5 * o.width, o.location[1]]);
        let width = tree.node(main, background).map_or(0.0, |n| n.width);
        let frame = tree.add_node(main, "NodeFrame");
        main.modify::<bNode>(frame, 0, |f| dna::set_str(&mut f.label, USE_NODES_LABEL));
        let parent = main.address(frame);
        tree.place(main, background, parent, at);
        tree.place(main, output, parent, [at[0] + 2.0 * width, at[1]]);
    }
}

/// `do_version_material_remove_use_nodes` (5.0.81): the same for materials, for EEVEE a Principled
/// BSDF with the plain settings, for Cycles a diffuse one.
pub(super) fn material_use_nodes(main: &mut Main<'_>) {
    for ma in main.ids(*b"MA") {
        let Some(mat) = main.get::<dna::Material>(ma, 0).filter(|m| m.use_nodes == 0) else { continue };
        let tree = match main.resolve(ma, mat.nodetree) {
            Some(block) => Tree { owner: ma, block },
            None => {
                let t = add_embedded_shader_tree(main, ma, "Material Node Tree Versioning");
                let ptr = main.address(t.block);
                main.modify::<dna::Material>(ma, 0, |m| m.nodetree = ptr);
                t
            }
        };
        let old = deactivate_outputs(main, tree, "ShaderNodeOutputMaterial");
        let frame = tree.add_node(main, "NodeFrame");
        main.modify::<bNode>(frame, 0, |f| dna::set_str(&mut f.label, USE_NODES_LABEL));
        let parent = main.address(frame);
        let colour = [mat.r, mat.g, mat.b, mat.a];
        for eevee in [true, false] {
            let output = tree.add_empty(main, "ShaderNodeOutputMaterial");
            let surface = tree.add_socket(main, output, In, "NodeSocketShader", "Surface");
            tree.add_socket(main, output, In, "NodeSocketShader", "Volume");
            tree.add_socket(main, output, In, "NodeSocketVector", "Displacement");
            tree.add_socket(main, output, In, "NodeSocketFloat", "Thickness");
            if eevee {
                // The original adds this one twice.
                tree.add_socket(main, output, In, "NodeSocketShader", "Volume");
            }
            main.modify::<bNode>(output, 0, |n| {
                if eevee {
                    n.flag |= e::NODE_DO_OUTPUT;
                    n.custom1 = e::SHD_OUTPUT_EEVEE as i16;
                } else {
                    n.custom1 = e::SHD_OUTPUT_CYCLES as i16;
                }
            });
            let shader = tree.add_node(main, if eevee { "ShaderNodeBsdfPrincipled" } else { "ShaderNodeBsdfDiffuse" });
            if let Some(bsdf) = tree.output(main, shader, "BSDF") {
                tree.add_link(main, (shader, bsdf), (output, surface));
            }
            let color = tree.input(main, shader, if eevee { "Base Color" } else { "Color" });
            if let Some(s) = color {
                tree.set_rgba(main, s, colour);
            }
            if eevee {
                for (identifier, value) in
                    [("Roughness", mat.roughness), ("Metallic", mat.metallic), ("Specular IOR Level", mat.spec)]
                {
                    if let Some(s) = tree.input(main, shader, identifier) {
                        tree.set_float(main, s, value);
                    }
                }
            }
            let at = old.map_or([0.0; 2], |o| {
                let up = if eevee { 0.0 } else { 2.0 * o.height };
                [o.location[0] + 1.5 * o.width, o.location[1] + up]
            });
            let width = tree.node(main, shader).map_or(0.0, |n| n.width);
            let away = if eevee { 2.0 } else { 3.0 };
            tree.place(main, shader, parent, at);
            tree.place(main, output, parent, [at[0] + away * width, at[1]]);
        }
    }
}

/// 5.0.82: options of the matte and alpha nodes become inputs.
pub(super) fn matte_options_to_inputs(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let (custom1, custom2) = (i32::from(n.custom1), i32::from(n.custom2));
            let has = |main: &Main<'_>, identifier: &str| tree.input(main, node, identifier).is_some();
            match i32::from(n.type_legacy) {
                e::CMP_NODE_SETALPHA if !has(main, "Type") => {
                    from_storage!(main, tree, node, NodeSetAlpha, "Type" => mode);
                }
                e::CMP_NODE_CHANNEL_MATTE if !has(main, "Color Space") => {
                    if !tree.ensure_storage(main, node) {
                        continue;
                    }
                    let Some(s) = tree.storage::<dna::NodeChroma>(main, node) else { continue };
                    let channel = i32::from(s.channel) - 1;
                    for (identifier, value) in [
                        ("Color Space", custom1 - 1),
                        ("RGB Key Channel", custom2 - 1),
                        ("HSV Key Channel", custom2 - 1),
                        ("YUV Key Channel", custom2 - 1),
                        ("YCbCr Key Channel", custom2 - 1),
                        ("Limit Method", i32::from(s.algorithm)),
                        ("RGB Limit Channel", channel),
                        ("HSV Limit Channel", channel),
                        ("YUV Limit Channel", channel),
                        ("YCbCr Limit Channel", channel),
                    ] {
                        tree.add_menu(main, node, identifier, value);
                    }
                }
                e::CMP_NODE_COLORBALANCE | e::CMP_NODE_PREMULKEY => tree.option_to_menu(main, node, "Type", custom1),
                e::CMP_NODE_DIST_MATTE if !has(main, "Color Space") => {
                    if tree.ensure_storage(main, node) {
                        let channel = tree.storage::<dna::NodeChroma>(main, node).map_or(1, |s| i32::from(s.channel));
                        tree.add_menu(main, node, "Color Space", channel - 1);
                    }
                }
                e::CMP_NODE_COLOR_SPILL if !has(main, "Spill Channel") => {
                    if !tree.ensure_storage(main, node) {
                        continue;
                    }
                    tree.add_menu(main, node, "Spill Channel", custom1 - 1);
                    tree.add_menu(main, node, "Limit Method", custom2);
                    let limit = tree.storage::<dna::NodeColorspill>(main, node).map_or(0, |s| i32::from(s.limchan));
                    tree.add_menu(main, node, "Limit Channel", limit);
                }
                _ => {}
            }
        }
    }
}

/// `do_version_double_edge_mask_options_to_inputs` (5.0.83).
pub(super) fn double_edge_mask_options(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_DOUBLEEDGEMASK) {
            if tree.input(main, node, "Image Edges").is_some() {
                continue;
            }
            let Some(n) = tree.node(main, node) else { continue };
            let edges = tree.add_socket(main, node, In, "NodeSocketBool", "Image Edges");
            tree.set_bool(main, edges, n.custom2 != 0);
            let inside = tree.add_socket(main, node, In, "NodeSocketBool", "Only Inside Outer");
            tree.set_bool(main, inside, n.custom1 != 0);
        }
    }
}

/// 5.0.85: the old sky models became others, for files from the versions that had them removed.
pub(super) fn sky_models(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_SHADER) {
        for node in tree.nodes_of(main, e::SH_NODE_TEX_SKY) {
            tree.with_storage::<dna::NodeTexSky>(main, node, |s| {
                if s.sky_model == 0 {
                    s.sky_model = e::SHD_SKY_SINGLE_SCATTERING;
                }
                if s.sky_model == 1 {
                    s.sky_model = e::SHD_SKY_MULTIPLE_SCATTERING;
                }
            });
        }
    }
}

/// `version_dynamic_viewer_node_items` (5.0.86).
pub(super) fn viewer_items(main: &mut Main<'_>) {
    'trees: for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes_of(main, e::GEO_NODE_VIEWER) {
            if !tree.ensure_storage(main, node) {
                continue 'trees;
            }
            let Some(mut s) = tree.storage::<dna::NodeGeometryViewer>(main, node) else { continue };
            if tree.sockets(main, node, In).len() as i32 == s.items_num + 1 {
                continue;
            }
            let mut items = [dna::NodeGeometryViewerItem::zeroed(); 2];
            let value_type = cd_type_to_socket_type(i32::from(s.data_type_legacy)).unwrap_or(e::SOCK_FLOAT);
            for (k, (item, (name, ty))) in
                items.iter_mut().zip([("Geometry", e::SOCK_GEOMETRY), ("Value", value_type)]).enumerate()
            {
                item.name = main.add_str(tree.owner, name);
                item.socket_type = ty as i16;
                item.identifier = k as i32;
            }
            s.items = main.add_data(tree.owner, &items);
            s.items_num = 2;
            s.next_identifier = 2;
            tree.with_storage::<dna::NodeGeometryViewer>(main, node, |d| *d = s);
        }
    }
}

/// `do_version_displace_node_remove_xy_scale` (5.0.88): the displacement is multiplied by the
/// scales before the node.
pub(super) fn displace_scale(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        tree.rename_sockets(main, e::CMP_NODE_DISPLACE, &[In], &[("Vector", "Displacement")]);
        for node in tree.nodes_of(main, e::CMP_NODE_DISPLACE) {
            let (Some(n), Some(displacement), Some(x), Some(y)) = (
                tree.node(main, node),
                tree.input(main, node, "Displacement"),
                tree.input(main, node, "X Scale"),
                tree.input(main, node, "Y Scale"),
            ) else {
                continue;
            };
            let multiply = tree.add_node(main, "ShaderNodeVectorMath");
            main.modify::<bNode>(multiply, 0, |m| m.custom1 = e::NODE_VECTOR_MATH_MULTIPLY as i16);
            let at = [n.location[0] - n.width - 20.0, n.location[1]];
            tree.place(main, multiply, n.parent, at);
            let (Some(a), Some(b), Some(out)) = (
                tree.input(main, multiply, "Vector"),
                tree.input(main, multiply, "Vector_001"),
                tree.output(main, multiply, "Vector"),
            ) else {
                continue;
            };
            let [dx, dy, ..] = tree.vector(main, displacement);
            tree.set_vector(main, a, [dx, dy]);
            tree.relink_input(main, displacement, (multiply, a));
            tree.add_link(main, (multiply, out), (node, displacement));
            let combine = tree.add_node(main, "ShaderNodeCombineXYZ");
            let width = tree.node(main, multiply).map_or(0.0, |m| m.width);
            tree.place(main, combine, n.parent, [at[0] - width - 20.0, at[1]]);
            let (Some(cx), Some(cy), Some(vector)) =
                (tree.input(main, combine, "X"), tree.input(main, combine, "Y"), tree.output(main, combine, "Vector"))
            else {
                continue;
            };
            tree.add_link(main, (combine, vector), (multiply, b));
            for (from, to) in [(x, cx), (y, cy)] {
                let v = tree.float(main, from);
                tree.set_float(main, to, v);
                tree.relink_input(main, from, (combine, to));
            }
        }
    }
}

/// `do_version_bokeh_blur_pixel_size` (5.0.89): the size is in pixels, no longer relative to a
/// hundredth of the image.
pub(super) fn bokeh_blur_size(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        tree.rename_sockets(main, e::CMP_NODE_BOKEHBLUR, &[In], &[("Bounding box", "Mask")]);
        for node in tree.nodes_of(main, e::CMP_NODE_BOKEHBLUR) {
            let (Some(n), Some(image), Some(size)) =
                (tree.node(main, node), tree.input(main, node, "Image"), tree.input(main, node, "Size"))
            else {
                continue;
            };
            let image_link = tree.link_into(main, image);
            let multiply = tree.add_empty(main, "ShaderNodeMath");
            let at = [n.location[0] - n.width - 20.0, n.location[1]];
            tree.place(main, multiply, n.parent, at);
            main.modify::<bNode>(multiply, 0, |m| m.custom1 = e::NODE_MATH_MULTIPLY as i16);
            let a = tree.add_socket(main, multiply, In, "NodeSocketFloat", "Value");
            let b = tree.add_socket(main, multiply, In, "NodeSocketFloat", "Value_001");
            let out = tree.add_socket(main, multiply, Out, "NodeSocketFloat", "Value");
            let v = tree.float(main, size);
            tree.set_float(main, a, v);
            tree.relink_input(main, size, (multiply, a));
            tree.add_link(main, (multiply, out), (node, size));
            relative_to_pixel(main, tree, &n, multiply, b, image_link, 0.01);
        }
    }
}

/// A Relative to Pixel node left of `multiply`, its value `value` of the image's greater dimension
/// feeding `multiply`'s input `into`.
fn relative_to_pixel(
    main: &mut Main<'_>,
    tree: Tree,
    near: &bNode,
    multiply: usize,
    into: usize,
    image_link: Option<usize>,
    value: f32,
) {
    let Some(m) = tree.node(main, multiply) else { return };
    let node = tree.add_node(main, "CompositorNodeRelativeToPixel");
    tree.place(main, node, near.parent, [m.location[0] - m.width - 20.0, m.location[1]]);
    main.modify::<bNode>(node, 0, |n| {
        n.custom1 = e::CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_FLOAT as i16;
        n.custom2 = e::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_GREATER as i16;
    });
    let (Some(image), Some(value_in), Some(out)) = (
        tree.input(main, node, "Image"),
        tree.input(main, node, "Float Value"),
        tree.output(main, node, "Float Value"),
    ) else {
        return;
    };
    tree.add_link(main, (node, out), (multiply, into));
    tree.set_float(main, value_in, value);
    if let Some(from) = image_link.and_then(|l| tree.link_from(main, l)) {
        tree.add_link(main, from, (node, image));
    }
}

/// 5.0.97: interface sockets of type Menu get the option to hide their label, implied before.
pub(super) fn menu_optional_labels(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        for (b, s) in interface_sockets(main, tree) {
            if main.string(tree.owner, s.socket_type).as_deref() == Some("NodeSocketMenu") {
                main.modify::<dna::bNodeTreeInterfaceSocket>(b, 0, |s| {
                    s.flag |= e::NODE_INTERFACE_SOCKET_OPTIONAL_LABEL;
                });
            }
        }
    }
}

/// `do_version_lift_gamma_gain_srgb_to_linear` (4.5.103, in the steps of 5.0): gamma nodes around
/// Color Balance nodes in lift/gamma/gain mode.
pub(super) fn lift_gamma_gain(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_COLORBALANCE) {
            let (Some(n), Some(image), Some(ty), Some(out)) = (
                tree.node(main, node),
                tree.input(main, node, "Image"),
                tree.input(main, node, "Type"),
                tree.output(main, node, "Image"),
            ) else {
                continue;
            };
            let mode = tree.value::<dna::bNodeSocketValueMenu>(main, ty).map_or(-1, |v| v.value);
            if tree.link_into(main, ty).is_some() || mode != e::CMP_NODE_COLOR_BALANCE_LGG {
                continue;
            }
            let image_link = tree.link_into(main, image);
            let gamma = |main: &mut Main<'_>, value: f32| {
                let g = tree.add_node(main, "ShaderNodeGamma");
                tree.place(main, g, n.parent, n.location);
                if let Some(s) = tree.input(main, g, "Gamma") {
                    tree.set_float(main, s, value);
                }
                Some(((g, tree.input(main, g, "Color")?), (g, tree.output(main, g, "Color")?)))
            };
            let Some((inverse_in, inverse_out)) = gamma(main, 1.0 / 2.2) else { continue };
            let colour = tree.rgba(main, image);
            tree.set_rgba(main, inverse_in.1, colour);
            tree.add_link(main, inverse_out, (node, image));
            if let Some(link) = image_link {
                if let Some(from) = tree.link_from(main, link) {
                    tree.add_link(main, from, inverse_in);
                }
                tree.remove_link(main, link);
            }
            let Some((gamma_in, gamma_out)) = gamma(main, 2.2) else { continue };
            tree.relink_outputs(main, out, gamma_out, None);
            tree.add_link(main, (node, out), gamma_in);
        }
    }
}

/// `repair_node_link_node_pointers` (5.0.109): links name the nodes their sockets are on.
pub(super) fn repair_links(main: &mut Main<'_>) {
    for nt in main.ids(*b"NT") {
        let tree = Tree { owner: nt, block: nt };
        let mut node_of = rustc_hash::FxHashMap::default();
        for node in tree.nodes(main) {
            let at = main.address(node);
            for s in [In, Out].into_iter().flat_map(|io| tree.sockets(main, node, io)).collect::<Vec<_>>() {
                node_of.insert(main.address(s), at);
            }
        }
        for link in tree.links(main) {
            main.modify::<dna::bNodeLink>(link, 0, |l| {
                if let Some(&n) = node_of.get(&l.tosock) {
                    l.tonode = n;
                }
                if let Some(&n) = node_of.get(&l.fromsock) {
                    l.fromnode = n;
                }
            });
        }
    }
}

/// 5.1.4 (with the steps of 5.0): nodes of types that can't be muted are not.
pub(super) fn unmute(main: &mut Main<'_>) {
    const NO_MUTING: [&str; 19] = [
        "CompositorNodeViewer",
        "NodeClosureInput",
        "NodeClosureOutput",
        "GeometryNodeForeachGeometryElementInput",
        "GeometryNodeForeachGeometryElementOutput",
        "GeometryNodeRepeatInput",
        "GeometryNodeRepeatOutput",
        "GeometryNodeSimulationInput",
        "GeometryNodeSimulationOutput",
        "GeometryNodeViewer",
        "NodeGroupInput",
        "NodeGroupOutput",
        "ShaderNodeOutputAOV",
        "ShaderNodeOutputLight",
        "ShaderNodeOutputLineStyle",
        "ShaderNodeOutputMaterial",
        "ShaderNodeOutputWorld",
        "TextureNodeOutput",
        "TextureNodeViewer",
    ];
    for nt in main.ids(*b"NT") {
        for node in (Tree { owner: nt, block: nt }).nodes(main) {
            main.modify::<bNode>(node, 0, |n| {
                if NO_MUTING.contains(&&*dna::str_of(&n.idname)) {
                    n.flag &= !e::NODE_MUTED;
                }
            });
        }
    }
}

/// 5.0.115: trees embedded in other IDs have no interface.
pub(super) fn clear_embedded_interfaces(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        if tree.owner != tree.block {
            clear_interface(main, tree);
        }
    }
}

/// `bNodeTreeInterface::clear_items`.
pub(super) fn clear_interface(main: &mut Main<'_>, tree: Tree) {
    let items = interface_items(main, tree);
    for (b, _) in items.into_iter().rev() {
        main.remove_deep(b, &[]);
    }
    main.modify::<dna::bNodeTree>(tree.block, 0, |t| {
        t.tree_interface.root_panel.items_array = Ptr::NULL;
        t.tree_interface.root_panel.items_num = 0;
    });
}

/// `do_version_texture_gradient_clamp` (5.0.117): gradients that were not clamped in geometry
/// nodes become math nodes.
pub(super) fn gradient_texture(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes_of(main, e::SH_NODE_TEX_GRADIENT).into_iter().rev() {
            if !tree.ensure_storage(main, node) {
                return;
            }
            let (Some(n), Some(kind)) =
                (tree.node(main, node), tree.storage::<dna::NodeTexGradient>(main, node).map(|s| s.gradient_type))
            else {
                continue;
            };
            if !matches!(kind, e::SHD_BLEND_LINEAR | e::SHD_BLEND_QUADRATIC | e::SHD_BLEND_DIAGONAL) {
                continue;
            }
            let (Some(factor), Some(color), Some(vector)) =
                (tree.output(main, node, "Fac"), tree.output(main, node, "Color"), tree.input(main, node, "Vector"))
            else {
                continue;
            };
            let factor_linked = !tree.links_out_of(main, factor).is_empty();
            let color_linked = !tree.links_out_of(main, color).is_empty();
            if !factor_linked && !color_linked {
                continue;
            }
            let vector_link = tree.link_into(main, vector);
            let separate = tree.add_empty(main, "ShaderNodeSeparateXYZ");
            let separate_in = tree.add_socket(main, separate, In, "NodeSocketVector", "Vector");
            let x = tree.add_socket(main, separate, Out, "NodeSocketFloat", "X");
            let y = tree.add_socket(main, separate, Out, "NodeSocketFloat", "Y");
            tree.add_socket(main, separate, Out, "NodeSocketFloat", "Z");
            let place = |main: &mut Main<'_>, node: usize, at: [f32; 2]| {
                main.modify::<bNode>(node, 0, |n| n.location = at);
            };
            let at = n.location;
            place(main, separate, at);
            let math = |main: &mut Main<'_>, operation: i32, at: [f32; 2]| {
                let m = tree.add_empty(main, "ShaderNodeMath");
                let a = tree.add_socket(main, m, In, "NodeSocketFloat", "Value");
                let b = tree.add_socket(main, m, In, "NodeSocketFloat", "Value_001");
                tree.add_socket(main, m, In, "NodeSocketFloat", "Value_002");
                let out = tree.add_socket(main, m, Out, "NodeSocketFloat", "Value");
                main.modify::<bNode>(m, 0, |n| {
                    n.custom1 = operation as i16;
                    n.location = at;
                });
                (m, a, b, out)
            };
            let (mut end, mut end_at) = ((separate, x), at);
            if kind == e::SHD_BLEND_QUADRATIC {
                // max(x, 0)^2
                let (max, a, b, out) = math(main, e::NODE_MATH_MAXIMUM, [at[0] + 20.0, at[1]]);
                tree.add_link(main, (separate, x), (max, a));
                tree.set_float(main, b, 0.0);
                end_at = [at[0] + 40.0, at[1]];
                let (mul, a, b, mul_out) = math(main, e::NODE_MATH_MULTIPLY, end_at);
                tree.add_link(main, (max, out), (mul, a));
                tree.add_link(main, (max, out), (mul, b));
                end = (mul, mul_out);
            } else if kind == e::SHD_BLEND_DIAGONAL {
                // (x + y) * 0.5
                let (add, a, b, out) = math(main, e::NODE_MATH_ADD, [at[0] + 20.0, at[1]]);
                tree.add_link(main, (separate, x), (add, a));
                tree.add_link(main, (separate, y), (add, b));
                end_at = [at[0] + 40.0, at[1]];
                let (mul, a, b, mul_out) = math(main, e::NODE_MATH_MULTIPLY, end_at);
                tree.add_link(main, (add, out), (mul, a));
                tree.set_float(main, b, 0.5);
                end = (mul, mul_out);
            }
            if factor_linked {
                tree.relink_outputs(main, factor, end, None);
            }
            if color_linked {
                let combine = tree.add_empty(main, "FunctionNodeCombineColor");
                let rgb = ["Red", "Green", "Blue"].map(|c| tree.add_socket(main, combine, In, "NodeSocketFloat", c));
                let alpha = tree.add_socket(main, combine, In, "NodeSocketFloat", "Alpha");
                let out = tree.add_socket(main, combine, Out, "NodeSocketColor", "Color");
                let mut s = dna::NodeCombSepColor::zeroed();
                s.mode = e::NODE_COMBSEP_COLOR_RGB as i8;
                tree.set_storage(main, combine, &s);
                place(main, combine, [end_at[0] + 20.0, end_at[1]]);
                for c in rgb {
                    tree.add_link(main, end, (combine, c));
                }
                tree.set_float(main, alpha, 1.0);
                tree.relink_outputs(main, color, (combine, out), None);
            }
            if let Some(link) = vector_link {
                if let Some(from) = tree.link_from(main, link) {
                    tree.add_link(main, from, (separate, separate_in));
                }
                tree.remove_link(main, link);
            } else {
                let position = tree.add_empty(main, "GeometryNodeInputPosition");
                let out = tree.add_socket(main, position, Out, "NodeSocketVector", "Position");
                place(main, position, [at[0] - 20.0, at[1] - 20.0]);
                tree.add_link(main, (position, out), (separate, separate_in));
            }
            tree.remove_node(main, node);
        }
    }
}
