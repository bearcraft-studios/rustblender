// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `BKE_main_mesh_legacy_convert_auto_smooth` and its helpers in
// source/blender/blenkernel/intern/mesh_legacy_convert.cc, `BKE_modifier_new`,
// `BKE_modifier_unique_name` and `BKE_modifiers_persistent_uid_init` of
// source/blender/blenkernel/intern/modifier.cc, source/blender/blenlib/BLI_rand.hh (v5.3.1).

//! Automatic smoothing of files before 4.1: an option of meshes then, a modifier with a node group
//! now.

use super::attributes::{attribute_name, attributes, unique_name_with};
use super::common::modifiers;
use super::nodes::{InOut, Tree, add_group, hash_string, interface_sockets, random_id};
use super::{enums as e, idprop, strips::head, strips::modify_head};
use crate::bmain::{ListAt, Main};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{ModifierData, NodesModifierData};

/// `BKE_main_mesh_legacy_convert_auto_smooth`.
pub(super) fn convert(main: &mut Main<'_>) {
    let mut group = None;
    for ob in main.ids(*b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0).filter(|o| i32::from(o.r#type) == e::OB_MESH) else { continue };
        let Some(me) = main.resolve(ob, o.data) else { continue };
        let Some(mesh) = main.get::<dna::Mesh>(me, 0) else { continue };
        if i32::from(mesh.flag) & e::ME_AUTOSMOOTH_LEGACY == 0 || has_custom_normals(main, me) {
            continue;
        }
        let angle = mesh.smoothresh_legacy;
        let at = ListAt { block: ob, offset: offset_of!(dna::Object, modifiers) };

        // Modifiers that make normals of their own: smoothing by angle goes before one that keeps
        // sharp edges, and is of no use after it.
        let mut own_normals = false;
        let mut next = modifiers(main, ob).first().copied();
        while let Some(md) = next {
            let Some(m) = head::<ModifierData>(main, md) else { break };
            match m.r#type {
                e::eModifierType_WeightedNormal => {
                    own_normals = true;
                    let keeps = main
                        .get::<dna::WeightedNormalModifierData>(md, 0)
                        .is_some_and(|n| i32::from(n.flag) & e::MOD_WEIGHTEDNORMAL_KEEP_SHARP != 0);
                    if keeps {
                        let new = modifier(main, ob, angle, &mut group);
                        // Before the last one, as the original has it.
                        let all = modifiers(main, ob);
                        let before = all.len().checked_sub(2).and_then(|k| all.get(k)).copied();
                        main.insert_after(at, before, new);
                    }
                }
                e::eModifierType_NormalEdit => own_normals = true,
                e::eModifierType_Bevel => {
                    own_normals |= main
                        .get::<dna::BevelModifierData>(md, 0)
                        .is_some_and(|b| i32::from(b.flags) & e::MOD_BEVEL_HARDEN_NORMALS != 0);
                }
                e::eModifierType_Nodes => {
                    let nodes = main.get::<NodesModifierData>(md, 0).and_then(|n| main.resolve(ob, n.node_group));
                    if nodes.is_some_and(|nt| is_auto_smooth_tree(main, nt)) {
                        own_normals = true;
                        break;
                    }
                }
                _ => {}
            }
            next = main.resolve(ob, main.pointer_at(md, 0));
        }
        if !own_normals {
            let new = modifier(main, ob, angle, &mut group);
            main.addtail(at, new);
        }
    }
    for me in main.ids(*b"ME") {
        main.modify::<dna::Mesh>(me, 0, |m| m.flag &= !(e::ME_AUTOSMOOTH_LEGACY as u16));
    }
}

fn has_custom_normals(main: &Main<'_>, me: usize) -> bool {
    let at = offset_of!(dna::Mesh, attribute_storage);
    attributes(main, me, at).iter().any(|a| attribute_name(main, me, a) == "custom_normal")
}

/// `create_auto_smooth_modifier`: in no list yet.
fn modifier(main: &mut Main<'_>, ob: usize, angle: f32, group: &mut Option<usize>) -> usize {
    let tree = match *group {
        Some(t) => Some(t),
        None => {
            let found = main.ids(*b"NT").into_iter().find(|&nt| is_auto_smooth_tree(main, nt));
            found.or_else(|| {
                let nt = add_group(main, "Auto Smooth")?;
                // The template's angle input has its subtype in its type's name.
                for (b, s) in interface_sockets(main, Tree { owner: nt, block: nt }) {
                    let idname = main.string(nt, s.socket_type).unwrap_or_default();
                    let ptr = main.add_str(nt, super::v401::base_socket_idname(&idname));
                    main.modify::<dna::bNodeTreeInterfaceSocket>(b, 0, |s| s.socket_type = ptr);
                }
                Some(nt)
            })
        }
    };
    *group = tree;
    let md = nodes_modifier(main, ob, "Auto Smooth", tree);
    let properties = idprop::new_group(main, ob, "NodesModifierProperties");
    let inputs = idprop::new_group(main, ob, "inputs");
    idprop::add(main, properties, inputs);
    let socket = idprop::new_group(main, ob, "Socket_2");
    idprop::add(main, inputs, socket);
    // `GeometryNodesInputType::Value`.
    let kind = idprop::new_int(main, ob, "type", 1);
    idprop::add(main, socket, kind);
    let value = idprop::new_float(main, ob, "value", angle);
    idprop::add(main, socket, value);
    let b = main.add_struct(ob, &md);
    let ptr = main.address(properties);
    modify_head::<ModifierData>(main, b, |m| m.system_properties = ptr);
    b
}

/// `BKE_modifier_new(eModifierType_Nodes)` for an object, with a unique name and id
/// (`BKE_modifiers_persistent_uid_init`: random, seeded by the name).
pub(super) fn nodes_modifier(main: &Main<'_>, ob: usize, name: &str, group: Option<usize>) -> NodesModifierData {
    let others: Vec<ModifierData> =
        modifiers(main, ob).into_iter().filter_map(|m| head::<ModifierData>(main, m)).collect();
    let mut md = NodesModifierData::zeroed();
    let m = &mut md.modifier;
    m.r#type = e::eModifierType_Nodes;
    m.mode = (e::eModifierMode_Realtime | e::eModifierMode_Render | e::eModifierMode_Editmode) as u32;
    m.flag = e::eModifierFlag_OverrideLibrary_Local as i16;
    m.ui_expand_flag = 1;
    // `init_data` of the type.
    m.layout_panel_open_flag |= 1 << e::NODES_MODIFIER_PANEL_WARNINGS;
    let name = unique_name_with('.', name, |n| others.iter().any(|o| dna::str_of(&o.name) == n));
    dna::set_str(&mut m.name, &name);
    m.persistent_uid = random_id(hash_string(&name) as u32, |id| others.iter().any(|o| o.persistent_uid == id));
    md.bake_target = e::NODES_MODIFIER_BAKE_TARGET_PACKED as i8;
    md.node_group = group.map_or(dna::Ptr::NULL, |t| main.address(t));
    md
}

/// `is_auto_smooth_node_tree`: a group as this makes it.
fn is_auto_smooth_tree(main: &Main<'_>, nt: usize) -> bool {
    const NODES: [&str; 10] = [
        "NodeGroupOutput",
        "NodeGroupInput",
        "NodeGroupInput",
        "GeometryNodeSetShadeSmooth",
        "GeometryNodeSetShadeSmooth",
        "GeometryNodeInputMeshEdgeAngle",
        "GeometryNodeInputEdgeSmooth",
        "GeometryNodeInputShadeSmooth",
        "FunctionNodeBooleanMath",
        "FunctionNodeCompare",
    ];
    const FROM: [usize; 9] = [16, 15, 3, 36, 19, 5, 18, 11, 22];
    const TO: [usize; 9] = [23, 0, 24, 20, 21, 8, 9, 12, 10];
    let tree = Tree { owner: nt, block: nt };
    let nodes = tree.nodes(main);
    let traits = tree
        .get(main)
        .filter(|t| t.r#type == e::NTREE_GEOMETRY)
        .and_then(|t| main.resolve(nt, t.geometry_node_asset_traits))
        .and_then(|b| main.get::<dna::GeometryNodeAssetTraits>(b, 0));
    if nodes.len() != NODES.len() || traits.is_none_or(|t| t.flag != e::GEO_NODE_ASSET_MODIFIER) {
        return false;
    }
    let all: Vec<_> = nodes.iter().filter_map(|&n| tree.node(main, n)).collect();
    if !all.iter().map(|n| dna::str_of(&n.idname)).eq(NODES.iter().copied()) {
        return false;
    }
    // `AttrDomain::Edge`, `AttrDomain::Face`, and the options of the last two.
    let custom = [(3, 1), (4, 2), (8, e::NODE_BOOLEAN_MATH_AND)];
    if custom.iter().any(|&(k, v)| all.get(k).is_none_or(|n| i32::from(n.custom1) != v)) {
        return false;
    }
    let smooth = nodes.get(4).and_then(|&n| tree.sockets(main, n, InOut::In).last().copied());
    let on = smooth.and_then(|s| tree.value::<dna::bNodeSocketValueBoolean>(main, s)).is_some_and(|v| v.value == 1);
    let compare = nodes.get(9).and_then(|&n| tree.storage::<dna::NodeFunctionCompare>(main, n));
    if !on || compare.is_none_or(|c| i32::from(c.operation) != e::NODE_COMPARE_LESS_EQUAL) {
        return false;
    }
    let mut sockets = Vec::new();
    for &n in &nodes {
        sockets.extend(tree.sockets(main, n, InOut::In));
        sockets.extend(tree.sockets(main, n, InOut::Out));
    }
    let index = |end: Option<(usize, usize)>| end.and_then(|(_, s)| sockets.iter().position(|&t| t == s));
    let links = tree.links(main);
    links.len() == FROM.len()
        && links.iter().zip(FROM.iter().zip(&TO)).all(|(&l, (&from, &to))| {
            index(tree.link_from(main, l)) == Some(from) && index(tree.link_to(main, l)) == Some(to)
        })
}
