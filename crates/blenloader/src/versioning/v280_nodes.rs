// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_280.cc (v5.3.1).

//! The steps of 2.81 to 2.83 on shader nodes.

use super::anim::{escape, paths_of_tree, set_string};
use super::enums as e;
use super::nodes::{End, InOut, Tree, trees_of};
use crate::bmain::Main;
use InOut::{In, Out};
use dna::{bNode, bNodeSocket};

fn shader_trees(main: &Main<'_>) -> Vec<Tree> {
    trees_of(main, e::NTREE_SHADER)
}

/// A node `right` of `n` by its width, with its first two inputs and the outputs `Vector` and
/// `Value` it has.
struct Near {
    node: usize,
    a: usize,
    b: Option<usize>,
    vector: Option<usize>,
    value: Option<usize>,
}

fn near(main: &mut Main<'_>, tree: Tree, n: &bNode, idname: &str, operation: i32, x: f32, y: f32) -> Option<Near> {
    let node = tree.add_node(main, idname);
    main.modify::<bNode>(node, 0, |m| {
        m.custom1 = operation as i16;
        (m.locx_legacy, m.locy_legacy) = (n.locx_legacy + x, n.locy_legacy + y);
    });
    let inputs = tree.sockets(main, node, In);
    Some(Near {
        node,
        a: *inputs.first()?,
        b: inputs.get(1).copied(),
        vector: tree.output(main, node, "Vector"),
        value: tree.output(main, node, "Value"),
    })
}

const VECTOR_MATH: &str = "ShaderNodeVectorMath";

/// Links everything an output goes to from another one instead (as the original: new links at the
/// end, from the last to the first).
fn move_links(main: &mut Main<'_>, tree: Tree, from: usize, to: End) {
    for link in tree.links_out_of(main, from).into_iter().rev() {
        if let Some(end) = tree.link_to(main, link) {
            tree.add_link(main, to, end);
        }
        tree.remove_link(main, link);
    }
}

/// `update_vector_math_node_operators_enum_mapping` (2.81.3).
pub(super) fn vector_math_numbers(main: &mut Main<'_>) {
    for tree in shader_trees(main) {
        for node in tree.nodes_of(main, e::SH_NODE_VECTOR_MATH) {
            main.modify::<bNode>(node, 0, |n| {
                n.custom1 = match n.custom1 {
                    2 => -1,
                    3 => 7,
                    5 => 11,
                    other => other,
                };
            });
        }
    }
}

/// `update_musgrave_node_color_output` (2.81.10): Musgrave textures had their value as a colour too.
pub(super) fn musgrave_color(main: &mut Main<'_>) {
    for tree in shader_trees(main) {
        for link in tree.links(main) {
            let Some((node, socket)) = tree.link_from(main, link) else { continue };
            let color = main.get::<bNodeSocket>(socket, 0).is_some_and(|s| i32::from(s.r#type) == e::SOCK_RGBA);
            if tree.node_type(main, node) == e::SH_NODE_TEX_MUSGRAVE_DEPRECATED && color {
                let next = main.pointer_at(socket, 0);
                main.modify::<dna::bNodeLink>(link, 0, |l| l.fromsock = next);
            }
        }
    }
}

/// `update_voronoi_node_f3_and_f4` and `update_voronoi_node_fac_output` (2.81.11).
pub(super) fn voronoi_features(main: &mut Main<'_>) {
    for tree in shader_trees(main) {
        for node in tree.nodes_of(main, e::SH_NODE_TEX_VORONOI) {
            tree.with_storage::<dna::NodeTexVoronoi>(main, node, |t| {
                if matches!(t.feature, 2 | 3) {
                    t.feature = e::SHD_VORONOI_F2;
                }
            });
            let fac = tree.sockets(main, node, Out).get(1).copied();
            tree.rename_socket(main, fac, "Distance", "Distance");
        }
    }
}

/// `do_versions_material_convert_legacy_blend_mode` (2.81.2): the blend modes Additive and Multiply
/// of EEVEE are made by nodes.
pub(super) fn blend_modes(main: &mut Main<'_>) {
    const ADD: i8 = 1;
    const MULTIPLY: i8 = 2;
    for ma in main.ids(*b"MA") {
        let Some(m) = main.get::<dna::Material>(ma, 0).filter(|m| matches!(m.blend_method, ADD | MULTIPLY)) else {
            continue;
        };
        if let Some(block) = main.resolve(ma, m.nodetree).filter(|_| m.use_nodes != 0) {
            let tree = Tree { owner: ma, block };
            for link in tree.links(main).into_iter().rev() {
                let (Some(from), Some(to)) = (tree.link_from(main, link), tree.link_to(main, link)) else { continue };
                let (Some(f), Some(t)) = (tree.node(main, from.0), tree.node(main, to.0)) else { continue };
                let surface = main.get::<bNodeSocket>(to.1, 0).is_some_and(|s| dna::str_of(&s.identifier) == "Surface");
                let all = matches!(i32::from(t.custom1), e::SHD_OUTPUT_ALL | e::SHD_OUTPUT_EEVEE);
                if i32::from(t.type_legacy) != e::SH_NODE_OUTPUT_MATERIAL || !surface || !all {
                    continue;
                }
                tree.remove_link(main, link);
                if m.blend_method == ADD {
                    add_blend(main, tree, (from, &f), (to, &t));
                } else {
                    multiply_blend(main, tree, (from, &f), (to, &t));
                }
            }
            tree.update_is_used(main);
        }
        main.modify::<dna::Material>(ma, 0, |m| m.blend_method = e::MA_BM_BLEND as i8);
    }
}

/// Places a node `t` of the way from one to another, `down` below.
fn between(main: &mut Main<'_>, node: usize, f: &bNode, t: &bNode, part: f32, rest: f32, down: f32) {
    main.modify::<bNode>(node, 0, |n| {
        n.locx_legacy = rest * f.locx_legacy + part * t.locx_legacy;
        n.locy_legacy = rest * f.locy_legacy + part * t.locy_legacy - down;
    });
}

fn add_blend(main: &mut Main<'_>, tree: Tree, (from, f): (End, &bNode), (to, t): (End, &bNode)) -> Option<()> {
    let add = tree.add_node(main, "ShaderNodeAddShader");
    between(main, add, f, t, 0.5, 0.5, 0.0);
    let transparent = tree.add_node(main, "ShaderNodeBsdfTransparent");
    between(main, transparent, f, t, 0.5, 0.5, 110.0);
    let inputs = tree.sockets(main, add, In);
    let out = tree.output(main, transparent, "BSDF")?;
    tree.add_link(main, from, (add, *inputs.first()?));
    tree.add_link(main, (transparent, out), (add, *inputs.last()?));
    let shader = tree.output(main, add, "Shader")?;
    tree.add_link(main, (add, shader), to);
    Some(())
}

fn multiply_blend(main: &mut Main<'_>, tree: Tree, (from, f): (End, &bNode), (to, t): (End, &bNode)) -> Option<()> {
    let transparent = tree.add_node(main, "ShaderNodeBsdfTransparent");
    let (color, out) = (tree.input(main, transparent, "Color")?, tree.output(main, transparent, "BSDF")?);
    if main.get::<bNodeSocket>(from.1, 0).is_some_and(|s| i32::from(s.r#type) == e::SOCK_SHADER) {
        between(main, transparent, f, t, 0.66, 0.33, 0.0);
        let to_color = tree.add_node(main, "ShaderNodeShaderToRGB");
        between(main, to_color, f, t, 0.33, 0.66, 0.0);
        let (shader, rgba) = (tree.input(main, to_color, "Shader")?, tree.output(main, to_color, "Color")?);
        tree.add_link(main, from, (to_color, shader));
        tree.add_link(main, (to_color, rgba), (transparent, color));
    } else {
        between(main, transparent, f, t, 0.5, 0.5, 0.0);
        tree.add_link(main, from, (transparent, color));
    }
    tree.add_link(main, (transparent, out), to);
    Some(())
}

/// `update_math_node_single_operand_operators` (2.81.2): functions of one value take the first input.
pub(super) fn math_operands(main: &mut Main<'_>) {
    for tree in shader_trees(main) {
        for node in tree.nodes_of(main, e::SH_NODE_MATH) {
            let operation = tree.node(main, node).map_or(-1, |n| i32::from(n.custom1));
            if !matches!(
                operation,
                e::NODE_MATH_SQRT
                    | e::NODE_MATH_CEIL
                    | e::NODE_MATH_SINE
                    | e::NODE_MATH_ROUND
                    | e::NODE_MATH_FLOOR
                    | e::NODE_MATH_COSINE
                    | e::NODE_MATH_ARCSINE
                    | e::NODE_MATH_TANGENT
                    | e::NODE_MATH_ABSOLUTE
                    | e::NODE_MATH_FRACTION
                    | e::NODE_MATH_ARCCOSINE
                    | e::NODE_MATH_ARCTANGENT
            ) {
                continue;
            }
            let inputs = tree.sockets(main, node, In);
            let (Some(&a), Some(&b)) = (inputs.first(), inputs.get(1)) else { continue };
            if let (None, Some(link)) = (tree.socket_link(main, a), tree.socket_link(main, b)) {
                if let Some(from) = tree.link_from(main, link) {
                    tree.add_link(main, from, (node, a));
                }
                tree.remove_link(main, link);
            }
        }
    }
}

/// The five steps of 2.81.3 on Vector Math nodes, whose operations had a vector and a value at once.
pub(super) fn vector_math(main: &mut Main<'_>) {
    for step in [add_and_subtract, dot_product, cross_product, normalize, average] {
        for tree in shader_trees(main) {
            for node in tree.nodes_of(main, e::SH_NODE_VECTOR_MATH) {
                let (Some(n), Some(vector), Some(value)) =
                    (tree.node(main, node), tree.output(main, node, "Vector"), tree.output(main, node, "Value"))
                else {
                    continue;
                };
                step(main, tree, (node, &n), vector, value);
            }
            tree.update_is_used(main);
        }
    }
}

fn is_used(main: &Main<'_>, tree: Tree, socket: usize) -> bool {
    !tree.links_out_of(main, socket).is_empty()
}

/// `update_vector_math_node_add_and_subtract_operators`: their value was the mean of the parts
/// without signs.
fn add_and_subtract(
    main: &mut Main<'_>,
    tree: Tree,
    (node, n): (usize, &bNode),
    vector: usize,
    value: usize,
) -> Option<()> {
    let operation = i32::from(n.custom1);
    if !matches!(operation, e::NODE_VECTOR_MATH_ADD | e::NODE_VECTOR_MATH_SUBTRACT) || !is_used(main, tree, value) {
        return None;
    }
    let absolute = near(main, tree, n, VECTOR_MATH, e::NODE_VECTOR_MATH_ABSOLUTE, n.width + 20.0, 0.0)?;
    let a = tree.node(main, absolute.node)?;
    let dot = near(main, tree, &a, VECTOR_MATH, e::NODE_VECTOR_MATH_DOT_PRODUCT, a.width + 20.0, 0.0)?;
    tree.set_vector(main, dot.b?, [1.0 / 3.0; 3]);
    move_links(main, tree, value, (dot.node, dot.value?));
    tree.add_link(main, (node, vector), (absolute.node, absolute.a));
    tree.add_link(main, (absolute.node, absolute.vector?), (dot.node, dot.a));
    Some(())
}

/// `update_vector_math_node_dot_product_operator`: its vector was always zero.
fn dot_product(main: &mut Main<'_>, tree: Tree, (_, n): (usize, &bNode), vector: usize, _value: usize) -> Option<()> {
    if i32::from(n.custom1) != e::NODE_VECTOR_MATH_DOT_PRODUCT {
        return None;
    }
    for link in tree.links_out_of(main, vector) {
        if let Some((_, s)) = tree.link_to(main, link) {
            match main.get::<bNodeSocket>(s, 0).map_or(-1, |s| i32::from(s.r#type)) {
                e::SOCK_FLOAT => tree.set_float(main, s, 0.0),
                e::SOCK_VECTOR => tree.set_vector(main, s, [0.0; 3]),
                e::SOCK_RGBA => tree.set_rgba(main, s, [0.0; 4]),
                _ => {}
            }
        }
        tree.remove_link(main, link);
    }
    Some(())
}

/// `update_vector_math_node_cross_product_operator`: its vector was normalized, its value the length
/// before that.
fn cross_product(main: &mut Main<'_>, tree: Tree, node: (usize, &bNode), vector: usize, value: usize) -> Option<()> {
    if i32::from(node.1.custom1) != e::NODE_VECTOR_MATH_CROSS_PRODUCT {
        return None;
    }
    normalized_and_length(main, tree, node, vector, value)
}

/// `update_vector_math_node_average_operator`: the average was a normalized sum.
fn average(main: &mut Main<'_>, tree: Tree, node: (usize, &bNode), vector: usize, value: usize) -> Option<()> {
    if node.1.custom1 != -1 {
        return None;
    }
    main.modify::<bNode>(node.0, 0, |n| n.custom1 = e::NODE_VECTOR_MATH_ADD as i16);
    normalized_and_length(main, tree, node, vector, value)
}

fn normalized_and_length(
    main: &mut Main<'_>,
    tree: Tree,
    (node, n): (usize, &bNode),
    vector: usize,
    value: usize,
) -> Option<()> {
    let (vector_used, value_used) = (is_used(main, tree, vector), is_used(main, tree, value));
    let x = n.width + 20.0;
    if vector_used {
        let normalize = near(main, tree, n, VECTOR_MATH, e::NODE_VECTOR_MATH_NORMALIZE, x, 0.0)?;
        move_links(main, tree, vector, (normalize.node, normalize.vector?));
        tree.add_link(main, (node, vector), (normalize.node, normalize.a));
    }
    if value_used {
        let length = near(main, tree, n, VECTOR_MATH, e::NODE_VECTOR_MATH_LENGTH, x, 0.0)?;
        if vector_used {
            main.modify::<bNode>(length.node, 0, |l| l.locy_legacy = n.locy_legacy - l.height - 20.0);
        }
        move_links(main, tree, value, (length.node, length.value?));
        tree.add_link(main, (node, vector), (length.node, length.a));
    }
    Some(())
}

/// `update_vector_math_node_normalize_operator`: its value was the length.
fn normalize(main: &mut Main<'_>, tree: Tree, (node, n): (usize, &bNode), vector: usize, value: usize) -> Option<()> {
    if i32::from(n.custom1) != e::NODE_VECTOR_MATH_NORMALIZE || !is_used(main, tree, value) {
        return None;
    }
    if !is_used(main, tree, vector) {
        main.modify::<bNode>(node, 0, |n| n.custom1 = e::NODE_VECTOR_MATH_LENGTH as i16);
        return Some(());
    }
    let length = near(main, tree, n, VECTOR_MATH, e::NODE_VECTOR_MATH_LENGTH, n.width + 20.0, 0.0)?;
    move_links(main, tree, value, (length.node, length.value?));
    let a = *tree.sockets(main, node, In).first()?;
    match tree.socket_link(main, a).and_then(|l| tree.link_from(main, l)) {
        Some(from) => {
            tree.add_link(main, from, (length.node, length.a));
        }
        None => {
            let [x, y, z, _] = tree.vector(main, a);
            tree.set_vector(main, length.a, [x, y, z]);
        }
    }
    Some(())
}

/// `update_mapping_node_inputs_and_properties` (2.81.8): the settings of Mapping nodes are inputs, and
/// its limits nodes of their own.
pub(super) fn mapping(main: &mut Main<'_>) {
    for tree in shader_trees(main) {
        for node in tree.nodes_of(main, e::SH_NODE_MAPPING) {
            if let Some(m) = tree.storage::<dna::TexMapping>(main, node) {
                mapping_node(main, tree, node, &m);
            }
        }
        tree.update_is_used(main);
    }
}

fn mapping_node(main: &mut Main<'_>, tree: Tree, node: usize, m: &dna::TexMapping) -> Option<()> {
    main.modify::<bNode>(node, 0, |n| (n.custom1, n.width) = (m.r#type as i16, 140.0));
    for (name, value) in [("Location", m.loc), ("Rotation", m.rot), ("Scale", m.size)] {
        if let Some(s) = tree.input(main, node, name) {
            tree.set_vector(main, s, value);
        }
    }
    tree.free_storage(main, node);
    let n = tree.node(main, node)?;
    let result = tree.output(main, node, "Vector")?;
    let (at_least, at_most) = (m.flag & e::TEXMAP_CLIP_MIN != 0, m.flag & e::TEXMAP_CLIP_MAX != 0);
    let x = n.width + 20.0;
    let mut maximum = None;
    if at_least {
        let x = if at_most { x * 2.0 } else { x };
        let max = near(main, tree, &n, VECTOR_MATH, e::NODE_VECTOR_MATH_MAXIMUM, x, 0.0)?;
        tree.set_vector(main, max.b?, m.min);
        move_links(main, tree, result, (max.node, max.vector?));
        if !at_most {
            tree.add_link(main, (node, result), (max.node, max.a));
        }
        maximum = Some(max);
    }
    let mut minimum = None;
    if at_most {
        let min = near(main, tree, &n, VECTOR_MATH, e::NODE_VECTOR_MATH_MINIMUM, x, 0.0)?;
        tree.set_vector(main, min.b?, m.max);
        match &maximum {
            Some(max) => {
                tree.add_link(main, (min.node, min.vector?), (max.node, max.a));
            }
            None => move_links(main, tree, result, (min.node, min.vector?)),
        }
        tree.add_link(main, (node, result), (min.node, min.a));
        minimum = Some(min);
    }

    // `update_mapping_node_fcurve_rna_path_callback`: the settings' animation.
    let prefix = |main: &Main<'_>, node: usize| {
        tree.node(main, node).map(|n| format!("nodes[\"{}\"]", escape(&dna::str_of(&n.name))))
    };
    let own = prefix(main, node)?;
    let limit = |main: &Main<'_>, n: &Option<Near>| n.as_ref().and_then(|n| prefix(main, n.node));
    let (minimum, maximum) = (limit(main, &minimum), limit(main, &maximum));
    for block in paths_of_tree(main, tree) {
        let path = dna::str_of(main.data(block)).into_owned();
        if !path.starts_with(&own) || path.ends_with("default_value") {
            continue;
        }
        let new = if path.ends_with("translation") {
            Some(format!("{own}.inputs[1].default_value"))
        } else if path.ends_with("rotation") {
            Some(format!("{own}.inputs[2].default_value"))
        } else if path.ends_with("scale") {
            Some(format!("{own}.inputs[3].default_value"))
        } else if path.ends_with("max") {
            minimum.as_ref().map(|p| format!("{p}.inputs[1].default_value"))
        } else if path.ends_with("min") {
            maximum.as_ref().map(|p| format!("{p}.inputs[1].default_value"))
        } else {
            None
        };
        if let Some(p) = new {
            set_string(main, block, &p);
        }
    }
    Some(())
}

/// The steps of 2.81.11 on Voronoi textures.
pub(super) fn voronoi(main: &mut Main<'_>) {
    for tree in shader_trees(main) {
        let nodes = tree.nodes_of(main, e::SH_NODE_TEX_VORONOI);
        for &node in &nodes {
            tree.with_storage::<dna::NodeTexVoronoi>(main, node, |t| t.dimensions = 3);
        }
        for &node in &nodes {
            crackle(main, tree, node);
        }
        // `update_voronoi_node_coloring`: what a texture had on one output for both.
        for link in tree.links(main).into_iter().rev() {
            let Some((node, socket)) = tree.link_from(main, link) else { continue };
            if tree.node_type(main, node) != e::SH_NODE_TEX_VORONOI {
                continue;
            }
            let Some(t) = tree.storage::<dna::NodeTexVoronoi>(main, node) else { continue };
            let (color, distance) = (tree.output(main, node, "Color"), tree.output(main, node, "Distance"));
            let (old, new) = if t.coloring == 0 { (color, distance) } else { (distance, color) };
            if old == Some(socket)
                && let (Some(new), Some(to)) = (new, tree.link_to(main, link))
            {
                tree.add_link(main, (node, new), to);
                tree.remove_link(main, link);
            }
        }
        // `update_voronoi_node_square_distance`: the distance was the square of it.
        for node in tree.nodes_of(main, e::SH_NODE_TEX_VORONOI) {
            square_distance(main, tree, node);
        }
        tree.update_is_used(main);
    }
}

/// `update_voronoi_node_crackle`: the feature Crackle is F2 less F1.
fn crackle(main: &mut Main<'_>, tree: Tree, node: usize) -> Option<()> {
    let t = tree.storage::<dna::NodeTexVoronoi>(main, node)?;
    let (n, distance) = (tree.node(main, node)?, tree.output(main, node, "Distance")?);
    let color = tree.output(main, node, "Color")?;
    if t.feature != 4 || !(is_used(main, tree, distance) || is_used(main, tree, color)) {
        return None;
    }
    tree.with_storage::<dna::NodeTexVoronoi>(main, node, |t| t.feature = e::SHD_VORONOI_F1);
    let second = tree.add_node(main, "ShaderNodeTexVoronoi");
    tree.with_storage::<dna::NodeTexVoronoi>(main, second, |s| {
        (s.feature, s.distance, s.dimensions) = (e::SHD_VORONOI_F2, t.distance, 3);
    });
    main.modify::<bNode>(second, 0, |s| {
        (s.locx_legacy, s.locy_legacy) = (n.locx_legacy + n.width + 20.0, n.locy_legacy);
    });
    for name in ["Vector", "Scale", "Exponent"] {
        let (Some(a), Some(b)) = (tree.input(main, node, name), tree.input(main, second, name)) else { continue };
        if name != "Vector" {
            let v = tree.float(main, a);
            tree.set_float(main, b, v);
        }
        if let Some(from) = tree.socket_link(main, a).and_then(|l| tree.link_from(main, l)) {
            tree.add_link(main, from, (second, b));
        }
    }
    let s = tree.node(main, second)?;
    let subtract = near(main, tree, &s, "ShaderNodeMath", e::NODE_MATH_SUBTRACT, s.width + 20.0, 0.0)?;
    for link in tree.links(main).into_iter().rev() {
        if tree.link_from(main, link).is_some_and(|(f, _)| f == node) {
            if let Some(to) = tree.link_to(main, link) {
                tree.add_link(main, (subtract.node, subtract.value?), to);
            }
            tree.remove_link(main, link);
        }
    }
    let far = tree.output(main, second, "Distance")?;
    tree.add_link(main, (node, distance), (subtract.node, subtract.b?));
    tree.add_link(main, (second, far), (subtract.node, subtract.a));
    Some(())
}

fn square_distance(main: &mut Main<'_>, tree: Tree, node: usize) -> Option<()> {
    let t = tree.storage::<dna::NodeTexVoronoi>(main, node)?;
    let (n, distance) = (tree.node(main, node)?, tree.output(main, node, "Distance")?);
    if t.distance != e::SHD_VORONOI_EUCLIDEAN
        || !matches!(t.feature, e::SHD_VORONOI_F1 | e::SHD_VORONOI_F2)
        || !is_used(main, tree, distance)
    {
        return None;
    }
    let multiply = near(main, tree, &n, "ShaderNodeMath", e::NODE_MATH_MULTIPLY, n.width + 20.0, 0.0)?;
    move_links(main, tree, distance, (multiply.node, multiply.value?));
    tree.add_link(main, (node, distance), (multiply.node, multiply.a));
    tree.add_link(main, (node, distance), (multiply.node, multiply.b?));
    Some(())
}

/// `update_noise_and_wave_distortion` (2.82.4): distortion counts twice as much.
pub(super) fn distortion(main: &mut Main<'_>) {
    for tree in shader_trees(main) {
        for node in tree.nodes(main) {
            if !matches!(tree.node_type(main, node), e::SH_NODE_TEX_NOISE | e::SH_NODE_TEX_WAVE) {
                continue;
            }
            let (Some(n), Some(s)) = (tree.node(main, node), tree.input(main, node, "Distortion")) else { continue };
            if let Some(link) = tree.socket_link(main, s) {
                let from = tree.link_from(main, link);
                let half = near(main, tree, &n, "ShaderNodeMath", e::NODE_MATH_MULTIPLY, 0.0, -240.0);
                if let (Some(from), Some(Near { node: m, a, b: Some(b), value: Some(out), .. })) = (from, half) {
                    main.modify::<bNode>(m, 0, |n| n.flag |= e::NODE_COLLAPSED);
                    tree.set_float(main, b, 0.5);
                    tree.remove_link(main, link);
                    tree.add_link(main, from, (m, a));
                    tree.add_link(main, (m, out), (node, s));
                }
            } else {
                let v = tree.float(main, s);
                tree.set_float(main, s, v * 0.5);
            }
        }
        tree.update_is_used(main);
    }
}

/// `update_wave_node_directions_and_offset` (2.83.4).
pub(super) fn wave_directions(main: &mut Main<'_>) {
    for tree in shader_trees(main) {
        for node in tree.nodes_of(main, e::SH_NODE_TEX_WAVE) {
            if !tree.ensure_storage(main, node) {
                continue;
            }
            let mut sine = false;
            tree.with_storage::<dna::NodeTexWave>(main, node, |t| {
                t.bands_direction = e::SHD_WAVE_BANDS_DIRECTION_DIAGONAL;
                t.rings_direction = e::SHD_WAVE_RINGS_DIRECTION_SPHERICAL;
                sine = t.wave_profile == e::SHD_WAVE_PROFILE_SIN;
            });
            if let Some(s) = tree.input(main, node, "Phase Offset").filter(|_| sine) {
                tree.set_float(main, s, std::f32::consts::FRAC_PI_2);
            }
        }
    }
}
