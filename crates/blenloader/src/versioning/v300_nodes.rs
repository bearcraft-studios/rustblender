// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_300.cc and the helpers it uses of
// versioning_common.cc (v5.3.1).

//! The steps of 3.x on node trees.

use super::auto_smooth::nodes_modifier;
use super::common::modifiers;
use super::enums as e;
use super::idprop;
use super::nodes::{InOut, Tree, add_group, all_trees, trees_of};
use crate::bmain::{ListAt, Main};
use InOut::{In, Out};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{bNode, bNodeLink, bNodeSocket};

fn geometry_trees(main: &Main<'_>) -> Vec<Tree> {
    trees_of(main, e::NTREE_GEOMETRY)
}

/// `version_node_socket_name` in all geometry node trees, inputs and outputs.
pub(super) fn rename(main: &mut Main<'_>, kind: i32, old: &str, new: &str) {
    rename_in(main, kind, &[In, Out], old, new);
}

/// `version_node_input_socket_name` and `version_node_output_socket_name` in geometry node trees.
pub(super) fn rename_in(main: &mut Main<'_>, kind: i32, ios: &[InOut], old: &str, new: &str) {
    for tree in geometry_trees(main) {
        tree.rename_sockets(main, kind, ios, &[(old, new)]);
    }
}

/// `version_node_id` in geometry node trees.
pub(super) fn set_idnames(main: &mut Main<'_>, names: &[(i32, &str)]) {
    for tree in geometry_trees(main) {
        for &(kind, idname) in names {
            for node in tree.nodes_of(main, kind) {
                main.modify::<bNode>(node, 0, |n| dna::set_str(&mut n.idname, idname));
            }
        }
    }
}

/// `version_switch_node_input_prefix` (3.0.2): the inputs of Switch nodes are False and True, not A
/// and B.
pub(super) fn switch_input_prefix(main: &mut Main<'_>) {
    for tree in geometry_trees(main) {
        for node in tree.nodes_of(main, e::GEO_NODE_SWITCH) {
            for s in tree.sockets(main, node, In).into_iter().skip(1) {
                main.modify::<bNodeSocket>(s, 0, |s| {
                    let name = if s.name[0] == b'A' { "False" } else { "True" };
                    let suffix = dna::str_of(&s.identifier).get(1..).unwrap_or_default().to_owned();
                    dna::set_str(&mut s.name, name);
                    dna::set_str(&mut s.identifier, &format!("{name}{suffix}"));
                });
            }
        }
    }
}

/// 3.0.20: the size of the Cube node has three axes.
pub(super) fn cube_sizes(main: &mut Main<'_>) {
    for tree in geometry_trees(main) {
        for node in tree.nodes_of(main, e::GEO_NODE_MESH_PRIMITIVE_CUBE) {
            let Some(old) = tree.input(main, node, "Size") else { continue };
            if main.get::<bNodeSocket>(old, 0).is_none_or(|s| i32::from(s.r#type) != e::SOCK_FLOAT) {
                continue;
            }
            let value = tree.float(main, old);
            let from = tree.link_into(main, old).and_then(|l| tree.link_from(main, l));
            tree.remove_socket(main, node, In, old);
            let new = tree.add_static_socket(main, node, In, "NodeSocketVectorTranslation", "Size");
            tree.set_vector(main, new, [value; 3]);
            if let Some(f) = from {
                tree.add_link(main, f, (node, new));
            }
        }
    }
}

/// `do_version_subsurface_methods` (3.0.25).
pub(super) fn subsurface_methods(main: &mut Main<'_>) {
    let keep = |v: i16| matches!(i32::from(v), e::SHD_SUBSURFACE_BURLEY | e::SHD_SUBSURFACE_RANDOM_WALK_SKIN);
    let legacy = e::SHD_SUBSURFACE_RANDOM_WALK_LEGACY as i16;
    for tree in trees_of(main, e::NTREE_SHADER) {
        for node in tree.nodes(main) {
            main.modify::<bNode>(node, 0, |n| match i32::from(n.type_legacy) {
                e::SH_NODE_SUBSURFACE_SCATTERING if !keep(n.custom1) => n.custom1 = legacy,
                e::SH_NODE_BSDF_PRINCIPLED if !keep(n.custom2) => n.custom2 = legacy,
                _ => {}
            });
        }
    }
}

/// `version_geometry_nodes_add_attribute_input_settings` (3.0.26): each input of a geometry nodes
/// modifier may read an attribute.
pub(super) fn attribute_input_settings(main: &mut Main<'_>) {
    let of_attribute = |name: &str| name.contains("_use_attribute") || name.contains("_attribute_name");
    for ob in main.ids(*b"OB") {
        for md in modifiers(main, ob) {
            let Some(m) = main.get::<dna::NodesModifierData>(md, 0) else { continue };
            let Some(group) = main.resolve(ob, m.settings_legacy.properties) else { continue };
            let items: Vec<(String, i32)> = idprop::items(main, group)
                .into_iter()
                .filter_map(|p| main.get::<dna::IDProperty>(p, 0))
                .map(|p| (dna::str_of(&p.name).into_owned(), i32::from(p.r#type)))
                .collect();
            if items.iter().any(|(n, _)| of_attribute(n)) {
                continue;
            }
            for (name, kind) in items {
                if matches!(kind, e::IDP_FLOAT | e::IDP_INT | e::IDP_ARRAY) {
                    let on = idprop::new_int(main, ob, &format!("{name}_use_attribute"), 0);
                    idprop::add(main, group, on);
                    let attribute = idprop::new_string(main, ob, &format!("{name}_attribute_name"), "");
                    idprop::add(main, group, attribute);
                }
            }
        }
    }
}

/// 3.0.40: names of nodes and sockets once more, offsets of Set Position, storage of Viewers.
pub(super) fn geometry_socket_names(main: &mut Main<'_>) {
    set_idnames(main, &[(e::FN_NODE_SLICE_STRING, "FunctionNodeSliceString")]);
    for tree in geometry_trees(main) {
        set_position_offset(main, tree);
        for node in tree.nodes_of(main, e::GEO_NODE_VIEWER) {
            if tree.storage_block(main, node).is_none() {
                let mut v = dna::NodeGeometryViewer::zeroed();
                v.data_type_legacy = e::CD_PROP_FLOAT as i8;
                tree.set_storage(main, node, &v);
            }
        }
    }
    let both: &[InOut] = &[In, Out];
    for (kind, ios, old, new) in [
        (e::GEO_NODE_DISTRIBUTE_POINTS_ON_FACES, &[In][..], "Geometry", "Mesh"),
        (e::GEO_NODE_POINTS_TO_VOLUME, &[In], "Geometry", "Points"),
        (e::GEO_NODE_POINTS_TO_VOLUME, &[Out], "Geometry", "Volume"),
        (e::GEO_NODE_SUBDIVISION_SURFACE, both, "Geometry", "Mesh"),
        (e::GEO_NODE_RESAMPLE_CURVE, both, "Geometry", "Curve"),
        (e::GEO_NODE_SUBDIVIDE_CURVE, both, "Geometry", "Curve"),
        (e::GEO_NODE_SET_CURVE_RADIUS, both, "Geometry", "Curve"),
        (e::GEO_NODE_SET_CURVE_TILT, both, "Geometry", "Curve"),
        (e::GEO_NODE_SET_CURVE_HANDLES, both, "Geometry", "Curve"),
        (e::GEO_NODE_TRANSLATE_INSTANCES, both, "Geometry", "Instances"),
        (e::GEO_NODE_ROTATE_INSTANCES, both, "Geometry", "Instances"),
        (e::GEO_NODE_SCALE_INSTANCES, both, "Geometry", "Instances"),
        (e::GEO_NODE_MESH_BOOLEAN, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_BOOLEAN, &[In], "Geometry 1", "Mesh 1"),
        (e::GEO_NODE_MESH_BOOLEAN, &[In], "Geometry 2", "Mesh 2"),
        (e::GEO_NODE_SUBDIVIDE_MESH, both, "Geometry", "Mesh"),
        (e::GEO_NODE_TRIANGULATE, both, "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_PRIMITIVE_CONE, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_PRIMITIVE_CUBE, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_PRIMITIVE_CYLINDER, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_PRIMITIVE_GRID, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_PRIMITIVE_ICO_SPHERE, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_PRIMITIVE_CIRCLE, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_PRIMITIVE_LINE, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_MESH_PRIMITIVE_UV_SPHERE, &[Out], "Geometry", "Mesh"),
        (e::GEO_NODE_SET_POINT_RADIUS, both, "Geometry", "Points"),
    ] {
        rename_in(main, kind, ios, old, new);
    }
}

/// `version_geometry_nodes_set_position_node_offset`: the offset was a switch next to the position.
fn set_position_offset(main: &mut Main<'_>, tree: Tree) {
    let nodes = tree.nodes_of(main, e::GEO_NODE_SET_POSITION);
    for &node in &nodes {
        let Some(&old) = tree.sockets(main, node, In).get(3) else { return };
        if main.get::<bNodeSocket>(old, 0).is_some_and(|s| i32::from(s.r#type) == e::SOCK_VECTOR) {
            return;
        }
        main.modify::<bNodeSocket>(old, 0, |s| dna::set_str(&mut s.identifier, "Offset_old"));
        tree.add_static_socket(main, node, In, "NodeSocketVectorTranslation", "Offset");
    }
    for &node in &nodes {
        let inputs = tree.sockets(main, node, In);
        let (Some(&old), Some(&new)) = (inputs.get(3), inputs.get(4)) else { continue };
        let is_offset = tree.value::<dna::bNodeSocketValueBoolean>(main, old).is_some_and(|v| v.value != 0);
        let position = tree.input(main, node, "Position").and_then(|p| tree.link_into(main, p));
        if let Some(link) = position.filter(|_| is_offset) {
            let to = main.address(new);
            main.modify::<bNodeLink>(link, 0, |l| l.tosock = to);
        }
        tree.remove_socket(main, node, In, old);
    }
}

/// `version_node_socket_id_delim` (3.0.43): the number after a socket's identifier follows `_`.
pub(super) fn socket_id_delimiters(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        if tree.kind(main) == e::NTREE_CUSTOM {
            continue;
        }
        for node in tree.nodes(main) {
            for s in [In, Out].into_iter().flat_map(|io| tree.sockets(main, node, io)).collect::<Vec<_>>() {
                main.modify::<bNodeSocket>(s, 0, |s| {
                    let (name, id) = (dna::str_of(&s.name).into_owned(), dna::str_of(&s.identifier).into_owned());
                    if let Some(rest) = id.strip_prefix(&name).and_then(|r| r.strip_prefix('.')) {
                        dna::set_str(&mut s.identifier, &format!("{name}_{rest}"));
                    }
                });
            }
        }
    }
}

/// 3.1.4: Spline Parameter has an index, Compare nodes other types than numbers.
pub(super) fn compare_storage(main: &mut Main<'_>) {
    set_idnames(main, &[(e::GEO_NODE_CURVE_SPLINE_PARAMETER, "GeometryNodeSplineParameter")]);
    for tree in geometry_trees(main) {
        for node in tree.nodes_of(main, e::GEO_NODE_CURVE_SPLINE_PARAMETER) {
            if tree.output(main, node, "Index").is_none() {
                tree.add_static_socket(main, node, Out, "NodeSocketInt", "Index");
            }
        }
        for node in tree.nodes_of(main, e::FN_NODE_COMPARE) {
            if tree.storage_block(main, node).is_none() {
                let mut c = dna::NodeFunctionCompare::zeroed();
                c.data_type = e::SOCK_FLOAT as i16;
                c.operation = tree.node(main, node).map_or(0, |n| n.custom1) as i8;
                main.modify::<bNode>(node, 0, |n| dna::set_str(&mut n.idname, "FunctionNodeCompare"));
                tree.set_storage(main, node, &c);
            }
        }
    }
}

/// 3.1.6: Map Range nodes map vectors too.
pub(super) fn map_range_storage(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        for node in tree.nodes_of(main, e::SH_NODE_MAP_RANGE) {
            if let Some(n) = tree.node(main, node).filter(|_| tree.storage_block(main, node).is_none()) {
                let mut m = dna::NodeMapRange::zeroed();
                m.clamp = n.custom1 as u8;
                m.data_type = e::CD_PROP_FLOAT as u8;
                m.interpolation_type = n.custom2 as u8;
                tree.set_storage(main, node, &m);
            }
        }
    }
}

/// 3.2.12: Merge by Distance has a mode, Subdivision Surface a crease of its own for vertices.
pub(super) fn merge_by_distance(main: &mut Main<'_>) {
    for tree in geometry_trees(main) {
        for node in tree.nodes_of(main, e::GEO_NODE_MERGE_BY_DISTANCE) {
            if tree.storage_block(main, node).is_none() {
                let mut m = dna::NodeGeometryMergeByDistance::zeroed();
                m.mode = e::GEO_NODE_MERGE_BY_DISTANCE_MODE_ALL as u8;
                tree.set_storage(main, node, &m);
            }
        }
    }
    rename_in(main, e::GEO_NODE_SUBDIVISION_SURFACE, &[In], "Crease", "Edge Crease");
}

/// 3.3.1: Set Spline Type uses the types of the Curves data.
pub(super) fn spline_types(main: &mut Main<'_>) {
    for tree in geometry_trees(main) {
        for node in tree.nodes_of(main, e::GEO_NODE_CURVE_SPLINE_TYPE) {
            if tree.ensure_storage(main, node) {
                tree.with_storage::<dna::NodeGeometryCurveSplineType>(main, node, |s| {
                    s.spline_type = match s.spline_type {
                        0 => e::CURVE_TYPE_BEZIER as u8,
                        1 => e::CURVE_TYPE_NURBS as u8,
                        2 => e::CURVE_TYPE_POLY as u8,
                        other => other,
                    };
                });
            }
        }
    }
}

/// `versioning_replace_legacy_mix_rgb_node` (3.4.1): Mix RGB nodes are Mix nodes for colours.
pub(super) fn mix_rgb(main: &mut Main<'_>) {
    for tree in all_trees(main) {
        let kind = e::SH_NODE_MIX_RGB_LEGACY;
        let inputs = [("Fac", "Factor_Float"), ("Color1", "A_Color"), ("Color2", "B_Color")];
        tree.rename_sockets(main, kind, &[In], &inputs);
        tree.rename_sockets(main, kind, &[Out], &[("Color", "Result_Color")]);
        for node in tree.nodes_of(main, kind) {
            let Some(n) = tree.node(main, node) else { continue };
            tree.set_node_type(main, node, e::SH_NODE_MIX, "ShaderNodeMix");
            let mut m = dna::NodeShaderMix::zeroed();
            m.blend_type = n.custom1 as i8;
            m.clamp_result = i8::from(i32::from(n.custom2) & e::SHD_MIXRGB_CLAMP != 0);
            m.clamp_factor = 1;
            m.data_type = e::SOCK_RGBA as i16;
            m.factor_mode = e::NODE_MIX_MODE_UNIFORM as i8;
            tree.set_storage(main, node, &m);
        }
    }
}

/// 3.4.6: Sample Curve samples all curves unless told otherwise, and any type of value.
pub(super) fn sample_all_curves(main: &mut Main<'_>) {
    for tree in geometry_trees(main) {
        for node in tree.nodes_of(main, e::GEO_NODE_SAMPLE_CURVE) {
            if tree.ensure_storage(main, node) {
                tree.with_storage::<dna::NodeGeometryCurveSample>(main, node, |s| {
                    s.use_all_curves = 1;
                    s.data_type = e::CD_PROP_FLOAT as i8;
                });
                let curve = tree.input(main, node, "Curve");
                tree.rename_socket(main, curve, "Curves", "Curves");
            }
        }
    }
}

/// Moves nodes to the head of their tree's list, one after the other.
fn nodes_first(main: &mut Main<'_>, tree: Tree, nodes: &[usize]) {
    for &n in nodes {
        main.remlink(tree.nodes_at(), n);
        main.insert_after(tree.nodes_at(), None, n);
    }
}

/// `version_geometry_nodes_primitive_uv_maps` (3.5.4): primitives put their UV map out instead of
/// storing it; a Store Named Attribute node does that now.
pub(super) fn primitive_uv_maps(main: &mut Main<'_>) {
    for tree in geometry_trees(main) {
        let mut new = Vec::new();
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let kind = i32::from(n.type_legacy);
            if !matches!(
                kind,
                e::GEO_NODE_MESH_PRIMITIVE_CONE
                    | e::GEO_NODE_MESH_PRIMITIVE_CUBE
                    | e::GEO_NODE_MESH_PRIMITIVE_CYLINDER
                    | e::GEO_NODE_MESH_PRIMITIVE_GRID
                    | e::GEO_NODE_MESH_PRIMITIVE_ICO_SPHERE
                    | e::GEO_NODE_MESH_PRIMITIVE_UV_SPHERE
            ) {
                continue;
            }
            let outputs: Vec<(usize, bNodeSocket)> = tree
                .sockets(main, node, Out)
                .into_iter()
                .filter_map(|s| main.get::<bNodeSocket>(s, 0).map(|v| (s, v)))
                .collect();
            if outputs.iter().any(|(_, s)| dna::str_of(&s.name) == "UV Map") {
                continue;
            }
            let mesh = outputs.iter().rev().find(|(_, s)| i32::from(s.r#type) == e::SOCK_GEOMETRY);
            let Some(&(mesh, _)) = mesh else { continue };
            let uv = tree.add_socket(main, node, Out, "NodeSocketVector", "UV Map");
            let store = tree.add_empty(main, "GeometryNodeStoreNamedAttribute");
            new.push(store);
            tree.place_legacy(main, store, &n, 25.0, 0.0);
            let mut s = dna::NodeGeometryStoreNamedAttribute::zeroed();
            // `AttrDomain::Corner`.
            s.domain = 3;
            s.data_type = e::CD_PROP_FLOAT3 as i8;
            tree.set_storage(main, store, &s);
            let geometry = tree.add_socket(main, store, In, "NodeSocketGeometry", "Geometry");
            let name = tree.add_socket(main, store, In, "NodeSocketString", "Name");
            let value = tree.add_socket(main, store, In, "NodeSocketVector", "Value");
            let out = tree.add_socket(main, store, Out, "NodeSocketGeometry", "Geometry");
            let end = (main.address(store), main.address(out));
            for link in tree.links_out_of(main, mesh) {
                main.modify::<bNodeLink>(link, 0, |l| (l.fromnode, l.fromsock) = end);
            }
            let map = if kind == e::GEO_NODE_MESH_PRIMITIVE_ICO_SPHERE { "UVMap" } else { "uv_map" };
            tree.with_value::<dna::bNodeSocketValueString>(main, name, |v| dna::set_str(&mut v.value, map));
            tree.add_link(main, (node, mesh), (store, geometry));
            tree.add_link(main, (node, uv), (store, value));
        }
        nodes_first(main, tree, &new);
    }
}

/// `version_geometry_nodes_extrude_smooth_propagation` (3.6.3): extruding edges no longer passes on
/// whether faces are smooth; nodes that do it are added, unless they are there.
pub(super) fn extrude_smooth(main: &mut Main<'_>) {
    for tree in geometry_trees(main) {
        let mut new = Vec::new();
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            if dna::str_of(&n.idname) != "GeometryNodeExtrudeMesh" || !tree.ensure_storage(main, node) {
                continue;
            }
            let mode = tree.storage::<dna::NodeGeometryExtrudeMesh>(main, node).map_or(-1, |s| i32::from(s.mode));
            if mode != e::GEO_NODE_EXTRUDE_MESH_EDGES {
                continue;
            }
            let (Some(mesh_in), Some(mesh_out)) = (tree.input(main, node, "Mesh"), tree.output(main, node, "Mesh"))
            else {
                continue;
            };
            let Some(link_in) = tree.link_into(main, mesh_in) else { continue };
            let links_out = tree.links_out_of(main, mesh_out);
            if links_out.is_empty() || keeps_smooth(main, tree, link_in, &links_out) {
                continue;
            }
            let capture = tree.add_empty(main, "GeometryNodeCaptureAttribute");
            tree.place_legacy(main, capture, &n, -25.0, 0.0);
            new.push(capture);
            let mut s = dna::NodeGeometryAttributeCapture::zeroed();
            s.data_type_legacy = e::CD_PROP_BOOL as i8;
            // `AttrDomain::Face`.
            s.domain = 2;
            tree.set_storage(main, capture, &s);
            let capture_in = tree.add_socket(main, capture, In, "NodeSocketGeometry", "Geometry");
            let capture_out = tree.add_socket(main, capture, Out, "NodeSocketGeometry", "Geometry");
            let value = tree.add_socket(main, capture, In, "NodeSocketBool", "Value_003");
            let attribute = tree.add_socket(main, capture, Out, "NodeSocketBool", "Attribute_003");

            let is_smooth = tree.add_empty(main, "GeometryNodeInputShadeSmooth");
            tree.place_legacy(main, is_smooth, &n, -50.0, 0.0);
            let smooth = tree.add_socket(main, is_smooth, Out, "NodeSocketBool", "Smooth");
            new.push(is_smooth);
            tree.add_link(main, (is_smooth, smooth), (capture, value));
            tree.add_link(main, (capture, capture_out), (node, mesh_in));
            let end = (main.address(capture), main.address(capture_in));
            main.modify::<bNodeLink>(link_in, 0, |l| (l.tonode, l.tosock) = end);

            let set = tree.add_empty(main, "GeometryNodeSetShadeSmooth");
            tree.place_legacy(main, set, &n, 25.0, 0.0);
            main.modify::<bNode>(set, 0, |n| n.custom1 = 2);
            new.push(set);
            let set_in = tree.add_socket(main, set, In, "NodeSocketGeometry", "Geometry");
            let set_out = tree.add_socket(main, set, Out, "NodeSocketGeometry", "Geometry");
            let shade = tree.add_socket(main, set, In, "NodeSocketBool", "Shade Smooth");
            tree.add_link(main, (node, mesh_out), (set, set_in));
            let end = (main.address(set), main.address(set_out));
            for link in links_out {
                main.modify::<bNodeLink>(link, 0, |l| (l.fromnode, l.fromsock) = end);
            }
            tree.add_link(main, (capture, attribute), (set, shade));
        }
        nodes_first(main, tree, &new);
    }
}

/// `versioning_already_done` of the step above: the nodes it adds are there.
fn keeps_smooth(main: &Main<'_>, tree: Tree, link_in: usize, links_out: &[usize]) -> bool {
    let idname = |node: usize| tree.node(main, node).map(|n| dna::str_of(&n.idname).into_owned()).unwrap_or_default();
    let Some((capture, _)) = tree.link_from(main, link_in) else { return false };
    if idname(capture) != "GeometryNodeCaptureAttribute" {
        return false;
    }
    let storage = tree.storage::<dna::NodeGeometryAttributeCapture>(main, capture);
    if storage.is_none_or(|s| i32::from(s.data_type_legacy) != e::CD_PROP_BOOL || s.domain != 2) {
        return false;
    }
    let source = |node: usize, socket: &str| {
        tree.input(main, node, socket).and_then(|s| tree.link_into(main, s)).and_then(|l| tree.link_from(main, l))
    };
    if source(capture, "Value_003").is_none_or(|(n, _)| idname(n) != "GeometryNodeInputShadeSmooth") {
        return false;
    }
    let [link] = links_out else { return false };
    let Some((set, _)) = tree.link_to(main, *link) else { return false };
    idname(set) == "GeometryNodeSetShadeSmooth" && source(set, "Shade Smooth").is_some_and(|(n, _)| n == capture)
}

/// `version_geometry_nodes_add_realize_instance_nodes` (3.0.28): these nodes worked on instances as
/// if they were real.
pub(super) fn realize_instances(main: &mut Main<'_>) {
    for kind in [
        e::GEO_NODE_CAPTURE_ATTRIBUTE,
        e::GEO_NODE_SEPARATE_COMPONENTS,
        e::GEO_NODE_CONVEX_HULL,
        e::GEO_NODE_CURVE_LENGTH,
        e::GEO_NODE_MESH_BOOLEAN,
        e::GEO_NODE_FILLET_CURVE,
        e::GEO_NODE_RESAMPLE_CURVE,
        e::GEO_NODE_CURVE_TO_MESH,
        e::GEO_NODE_TRIM_CURVE,
        e::GEO_NODE_REPLACE_MATERIAL,
        e::GEO_NODE_SUBDIVIDE_MESH,
        e::GEO_NODE_TRIANGULATE,
    ] {
        realize_before(main, kind, 0);
    }
    realize_before(main, e::GEO_NODE_CURVE_TO_MESH, 1);
}

/// `add_realize_instances_before_socket` for one input of every node of a type.
pub(super) fn realize_before(main: &mut Main<'_>, kind: i32, input: usize) {
    for tree in geometry_trees(main) {
        for node in tree.nodes_of(main, kind) {
            let (Some(n), Some(&socket)) = (tree.node(main, node), tree.sockets(main, node, In).get(input)) else {
                continue;
            };
            let links: Vec<usize> =
                tree.links(main).into_iter().filter(|&l| tree.link_to(main, l) == Some((node, socket))).collect();
            for link in links {
                let Some(from) = tree.link_from(main, link) else { continue };
                if tree.node_type(main, from.0) == e::GEO_NODE_REALIZE_INSTANCES {
                    break;
                }
                let realize = tree.add_node(main, "GeometryNodeRealizeInstances");
                tree.place_legacy(main, realize, &n, -100.0, 0.0);
                let inputs = tree.sockets(main, realize, In);
                let outputs = tree.sockets(main, realize, Out);
                let (Some(&geometry), Some(&out)) = (inputs.first(), outputs.first()) else { continue };
                tree.add_link(main, from, (realize, geometry));
                let end = (main.address(realize), main.address(out));
                main.modify::<bNodeLink>(link, 0, |l| (l.fromnode, l.fromsock) = end);
            }
        }
    }
}

/// 3.0.32: links to the switch of Switch nodes of these types went to its second socket.
pub(super) fn switch_links(main: &mut Main<'_>) {
    for tree in geometry_trees(main) {
        for link in tree.links(main) {
            let Some((node, socket)) = tree.link_to(main, link) else { continue };
            let is_switch = main.get::<bNodeSocket>(socket, 0).is_some_and(|s| dna::str_of(&s.identifier) == "Switch");
            if tree.node_type(main, node) != e::GEO_NODE_SWITCH || !is_switch || !tree.ensure_storage(main, node) {
                continue;
            }
            let kind = tree.storage::<dna::NodeSwitch>(main, node).map_or(-1, |s| i32::from(s.input_type));
            if matches!(
                kind,
                e::SOCK_GEOMETRY | e::SOCK_OBJECT | e::SOCK_COLLECTION | e::SOCK_TEXTURE | e::SOCK_MATERIAL
            ) {
                let next = main.pointer_at(socket, 0);
                main.modify::<bNodeLink>(link, 0, |l| l.tosock = next);
            }
        }
    }
}

/// 3.0.35: a geometry nodes modifier before a modifier of another kind is followed by one that
/// realizes instances, as they were passed on.
pub(super) fn realize_modifiers(main: &mut Main<'_>) {
    const NAME: &str = "Realize Instances 2.93 Legacy";
    let at = |block: usize| ListAt { block, offset: offset_of!(dna::Object, modifiers) };
    let mut group = None;
    for ob in main.ids(*b"OB") {
        let all = modifiers(main, ob);
        for (k, &md) in all.iter().enumerate() {
            let Some(nodes) = main.get::<dna::NodesModifierData>(md, 0) else { continue };
            let Some(&next) = all.get(k + 1) else { break };
            let next_is_nodes = main.get::<dna::NodesModifierData>(next, 0).is_some();
            let tree = main.resolve(ob, nodes.node_group).filter(|&g| main.get::<dna::bNodeTree>(g, 0).is_some());
            if next_is_nodes || tree.is_none() {
                continue;
            }
            if group.is_none() {
                group = add_group(main, NAME);
            }
            let new = nodes_modifier(main, ob, NAME, group);
            let b = main.add_struct(ob, &new);
            main.insert_after(at(ob), Some(md), b);
        }
    }
}

/// `node_tree_relink_with_socket_id_map`: the links of a node go to another one, by the names the
/// sockets have there.
fn relink(main: &mut Main<'_>, tree: Tree, old: usize, new: usize, names: &[(&str, &str)]) {
    let target = |main: &Main<'_>, end: (usize, usize), io: InOut| {
        let s = main.get::<bNodeSocket>(end.1, 0)?;
        let id = dna::str_of(&s.identifier);
        let (_, to) = names.iter().find(|(from, _)| *from == id)?;
        (end.0 == old && i32::from(s.flag) & e::SOCK_UNAVAIL == 0).then_some(())?;
        tree.find_socket(main, new, io, to)
    };
    for link in tree.links(main) {
        if let Some(s) = tree.link_to(main, link).and_then(|end| target(main, end, In)) {
            let end = (main.address(new), main.address(s));
            main.modify::<bNodeLink>(link, 0, |l| (l.tonode, l.tosock) = end);
        }
        if let Some(s) = tree.link_from(main, link).and_then(|end| target(main, end, Out)) {
            let end = (main.address(new), main.address(s));
            main.modify::<bNodeLink>(link, 0, |l| (l.fromnode, l.fromsock) = end);
        }
    }
}

/// `version_geometry_nodes_replace_transfer_attribute_node` (3.4.1): Transfer Attribute is split into
/// nodes for each of its modes.
pub(super) fn transfer_attribute(main: &mut Main<'_>) {
    const VALUES: [(&str, &str); 5] = [
        ("Attribute", "Value"),
        ("Attribute_001", "Value"),
        ("Attribute_002", "Value"),
        ("Attribute_003", "Value"),
        ("Attribute_004", "Value"),
    ];
    let with = |more: &[(&'static str, &'static str)]| [&VALUES[..], more].concat();
    for tree in geometry_trees(main) {
        for node in tree.nodes_of(main, e::GEO_NODE_TRANSFER_ATTRIBUTE_DEPRECATED) {
            if !tree.ensure_storage(main, node) {
                continue;
            }
            let (Some(n), Some(old)) =
                (tree.node(main, node), tree.storage::<dna::NodeGeometryTransferAttribute>(main, node))
            else {
                continue;
            };
            let source = tree
                .input(main, node, "Source")
                .and_then(|s| tree.socket_link(main, s))
                .and_then(|l| tree.link_from(main, l));
            match i32::from(old.mode) {
                e::GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST_FACE_INTERPOLATED => {
                    let sample = tree.add_node(main, "GeometryNodeSampleNearestSurface");
                    tree.place_legacy(main, sample, &n, 0.0, 0.0);
                    main.modify::<bNode>(sample, 0, |s| s.custom1 = old.data_type.into());
                    relink(
                        main,
                        tree,
                        node,
                        sample,
                        &with(&[("Source", "Mesh"), ("Source Position", "Sample Position")]),
                    );
                }
                e::GEO_NODE_ATTRIBUTE_TRANSFER_NEAREST => {
                    // Instances and curves have no nearest one: points.
                    let domain = if matches!(old.domain, 4 | 5) { 0 } else { old.domain };
                    let index = tree.add_node(main, "GeometryNodeSampleIndex");
                    tree.with_storage::<dna::NodeGeometrySampleIndex>(main, index, |s| {
                        (s.data_type, s.domain) = (old.data_type, domain);
                    });
                    tree.place_legacy(main, index, &n, 25.0, 0.0);
                    if let (Some(from), Some(s)) = (source, tree.input(main, index, "Geometry")) {
                        tree.add_link(main, from, (index, s));
                    }
                    let nearest = tree.add_node(main, "GeometryNodeSampleNearest");
                    tree.place_legacy(main, nearest, &n, -25.0, 0.0);
                    main.modify::<bNode>(nearest, 0, |s| {
                        (s.custom1, s.custom2) = (old.data_type.into(), domain.into());
                    });
                    if let (Some(from), Some(s)) = (source, tree.input(main, nearest, "Geometry")) {
                        tree.add_link(main, from, (nearest, s));
                    }
                    relink(main, tree, node, nearest, &[("Source Position", "Sample Position")]);
                    relink(main, tree, node, index, &with(&[("Source Position", "Sample Position")]));
                    if let (Some(a), Some(b)) = (tree.output(main, nearest, "Index"), tree.input(main, index, "Index"))
                    {
                        tree.add_link(main, (nearest, a), (index, b));
                    }
                }
                e::GEO_NODE_ATTRIBUTE_TRANSFER_INDEX => {
                    let sample = tree.add_node(main, "GeometryNodeSampleIndex");
                    tree.with_storage::<dna::NodeGeometrySampleIndex>(main, sample, |s| {
                        (s.data_type, s.domain, s.clamp) = (old.data_type, old.domain, 1);
                    });
                    tree.place_legacy(main, sample, &n, 0.0, 0.0);
                    let linked = tree.input(main, node, "Index").is_some_and(|s| tree.socket_link(main, s).is_some());
                    relink(main, tree, node, sample, &with(&[("Source", "Geometry"), ("Index", "Index")]));
                    if !linked {
                        let index = tree.add_node(main, "GeometryNodeInputIndex");
                        tree.place_legacy(main, index, &n, -25.0, -25.0);
                        if let (Some(a), Some(b)) =
                            (tree.output(main, index, "Index"), tree.input(main, sample, "Index"))
                        {
                            tree.add_link(main, (index, a), (sample, b));
                        }
                    }
                }
                _ => {}
            }
            tree.remove_node(main, node);
        }
    }
}
