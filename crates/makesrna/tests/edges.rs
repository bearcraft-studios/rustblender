// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Cases the bigger files don't have, against what `tools/make_edges.py` printed of them in
//! Blender 5.3.1.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

// The rest of it is for the other tests.
#[allow(dead_code)]
mod common;

use common::{context, load, value};
use rna::*;
use std::mem::offset_of;

fn id(rna: &Rna, code: &[u8; 2], name: &str) -> PointerRna {
    let ids = rna.main().unwrap().ids(*code);
    let found = ids.into_iter().find(|&i| {
        let id: &dna::ID = rna.main().unwrap().dna(i).unwrap();
        dna::str_of(&id.name[2..]) == name
    });
    rna.id_pointer_create(found.unwrap()).unwrap()
}

fn prop(rna: &Rna, p: &PointerRna, name: &str) -> PropId {
    rna.brna.struct_find_property(p.type_.unwrap(), name).unwrap()
}

fn items(rna: &Rna, p: &PointerRna, name: &str) -> Vec<PointerRna> {
    let mut iter = rna.collection_begin(p, prop(rna, p, name)).unwrap();
    let mut all = Vec::new();
    while iter.valid {
        all.push(iter.ptr.clone());
        rna.collection_next(&mut iter).unwrap();
    }
    all
}

fn text(rna: &Rna, p: &PointerRna, name: &str) -> String {
    value(rna, p, prop(rna, p, name)).unwrap()
}

#[test]
fn an_armature_constraint_s_targets_decide_its_spaces() {
    let data = load("v503_edges");
    let rna = Rna::new(makesrna::blender_rna(), &data);
    let of: Vec<(String, bool)> = items(&rna, &id(&rna, b"OB", "Object"), "constraints")
        .iter()
        .map(|c| {
            let spaces = rna.enum_items(c, prop(&rna, c, "target_space")).unwrap();
            (text(&rna, c, "name"), spaces.iter().any(|i| i.identifier == "POSE"))
        })
        .collect();
    let of: Vec<_> = of.iter().map(|(n, pose)| (n.as_str(), *pose)).collect();
    assert_eq!(of, [("to armature", true), ("to mesh", false), ("to nothing", false)]);
}

#[test]
fn attributes_of_four_numbers_are_listed() {
    let data = load("v503_edges");
    let rna = Rna::new(makesrna::blender_rna(), &data);
    let all = items(&rna, &id(&rna, b"ME", "Mesh"), "attributes");
    let listed: Vec<_> = all.iter().map(|a| (text(&rna, a, "name"), text(&rna, a, "data_type"))).collect();
    let listed: Vec<_> = listed.iter().map(|(n, t)| (n.as_str(), t.as_str())).collect();
    let there = [
        (".select_vert", "BOOLEAN"),
        ("position", "FLOAT_VECTOR"),
        (".corner_vert", "INT"),
        (".corner_edge", "INT"),
        (".select_poly", "BOOLEAN"),
        ("sharp_face", "BOOLEAN"),
        (".edge_verts", "INT32_2D"),
        (".select_edge", "BOOLEAN"),
        ("four", "FLOAT4"),
        ("after", "FLOAT"),
    ];
    assert_eq!(listed, there);
    let four = all.iter().find(|a| text(&rna, a, "name") == "four").unwrap();
    assert_eq!(&*rna.brna.srna(four.type_.unwrap()).identifier, "Float4Attribute");
    assert_eq!(text(&rna, four, "data_type"), "FLOAT4");
    let values = items(&rna, four, "data");
    assert_eq!(values.len(), 3);
    let vector = rna.float_get_array(&values[1], prop(&rna, &values[1], "vector")).unwrap();
    assert_eq!(vector, [1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn only_ids_of_their_own_can_be_renamed() {
    let data = load("v503_edges");
    let rna = Rna::new(makesrna::blender_rna(), &data);
    let can = |p: &PointerRna| rna.property_editable_info(p, prop(&rna, p, "name"), None).unwrap();
    let material = id(&rna, b"MA", "Material");
    assert!(can(&material).0);
    let tree = rna.pointer_get(&material, prop(&rna, &material, "node_tree")).unwrap();
    assert_eq!(can(&tree), (false, Some("Data-blocks not in global Main data-base cannot be renamed")));
    let scene = rna.id_pointer_create(context(&rna).scene.unwrap()).unwrap();
    assert!(can(&scene).0);
    assert!(!can(&rna.pointer_get(&scene, prop(&rna, &scene, "collection")).unwrap()).0);
}

/// `psys_get_current_num` ends at their number when none is the active one.
#[test]
fn without_an_active_particle_system_the_index_is_their_number() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let ob = id(&rna, b"OB", "Object");
    let systems = items(&rna, &ob, "particle_systems");
    assert_eq!(systems.len(), 3);
    let list = rna.collection_type_get(&ob, prop(&rna, &ob, "particle_systems")).unwrap();
    let index = prop(&rna, &list, "active_index");
    assert_eq!(rna.int_get(&list, index).unwrap(), 2);
    for s in &systems {
        rna.dna_mut::<dna::ParticleSystem>(s).unwrap().flag &= !1;
    }
    assert_eq!(rna.int_get(&list, index).unwrap(), 3);
}

/// `RE_engines_find` gives EEVEE for an engine that isn't there.
#[test]
fn an_engine_that_is_not_there_is_eevee() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let c = context(&rna);
    rna.context = Some(c);
    let name = b"GONE\0";
    let at = c.scene.unwrap().offset(offset_of!(dna::Scene, r) + offset_of!(dna::RenderData, engine));
    for (i, b) in name.iter().enumerate() {
        rna.main_mut().unwrap().write(at.offset(i), *b).unwrap();
    }
    let t = rna.brna.struct_find("Context").unwrap();
    let ptr = PointerRna::new(None, t, Data::BlenderRna);
    assert_eq!(rna.string_get(&ptr, rna.brna.struct_find_property(t, "engine").unwrap()).unwrap(), "BLENDER_EEVEE");
}

/// What an override may change is decided by code that isn't here yet: no one is told it can.
#[test]
fn data_inside_of_an_override_is_not_called_editable() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let material = id(&rna, b"MA", "Material");
    let tree = rna.pointer_get(&material, prop(&rna, &material, "node_tree")).unwrap();
    let property = prop(&rna, &tree, "use_fake_user");
    assert_eq!(rna.property_editable(&tree, property), Ok(true));
    rna.dna_mut::<dna::ID>(&tree).unwrap().flag |= 1 << 12;
    assert!(matches!(rna.property_editable(&tree, property), Err(RnaError::NotPorted(_))));
}

/// `rna_Area_ui_type_itemf`: what an editor is divided into is in the menu with a context only.
#[test]
fn the_menu_of_editors_is_divided_with_a_context_only() {
    let data = load("v503_edges");
    let mut rna = Rna::new(makesrna::blender_rna(), &data);
    let c = context(&rna);
    let screen = rna.id_pointer_create(c.screen.unwrap()).unwrap();
    let area = items(&rna, &screen, "areas").remove(0);
    let property = prop(&rna, &area, "ui_type");
    let has = |rna: &Rna, name: &str| rna.enum_items(&area, property).unwrap().iter().any(|i| i.identifier == name);
    assert!(has(&rna, "NODE_EDITOR") && !has(&rna, "ShaderNodeTree"));
    rna.context = Some(c);
    assert!(!has(&rna, "NODE_EDITOR") && has(&rna, "ShaderNodeTree"));
}

/// `BKE_nurb_order_clamp_u` and `BKE_nurb_knot_calc_u`: the same splines, changed by the original.
#[test]
fn the_order_of_a_spline_makes_its_knots_again() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let splines = |rna: &Rna, name: &str| items(rna, &id(rna, b"CU", name), "splines");
    let (before, after) = (splines(&rna, "Before"), splines(&rna, "After"));
    let knots = |rna: &Rna, p: &PointerRna, member: usize, count: i32| -> Option<Vec<f32>> {
        let main = rna.main().unwrap();
        let at = main.follow(p.dna().unwrap().offset(member)).unwrap()?;
        Some(bytemuck::pod_collect_to_vec(main.slice(at, count as usize * 4).unwrap()))
    };
    let orders = [3, 3, 3, 3, 3, 3, 4, 5, 6];
    assert_eq!((before.len(), after.len()), (orders.len(), orders.len()));
    let mut without = 0;
    for (i, ((b, a), order)) in before.iter().zip(&after).zip(orders).enumerate() {
        for (name, value) in [("order_u", order), ("order_v", 5)] {
            let property = prop(&rna, b, name);
            rna.int_set(b, property, value).unwrap();
            rna.property_update(b, property).unwrap();
        }
        let (nb, na) = (*rna.dna::<dna::Nurb>(b).unwrap(), *rna.dna::<dna::Nurb>(a).unwrap());
        assert_eq!((nb.orderu, nb.orderv, nb.flagu, nb.flagv), (na.orderu, na.orderv, na.flagu, na.flagv), "{i}");
        let (order, cyclic) = (i32::from(na.orderu), na.flagu & 1 != 0);
        let count = na.pntsu + order + if cyclic { order - 1 } else { 0 };
        for (member, count) in [(offset_of!(dna::Nurb, knotsu), count), (offset_of!(dna::Nurb, knotsv), 0)] {
            let ours = knots(&rna, b, member, count);
            assert_eq!(ours, knots(&rna, a, member, count), "{i}");
            without += usize::from(ours.is_none());
        }
    }
    // Those of the other direction, and the cyclic one with too few points.
    assert_eq!(without, orders.len() + 1);
}

/// `BKE_mball_properties_copy`: what the original made of one group is made of the other.
#[test]
fn settings_of_a_meta_ball_go_to_its_group() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let meta = id(&rna, b"MB", "Fam.001");
    for (name, value) in [("resolution", 0.25), ("threshold", 0.3)] {
        let property = prop(&rna, &meta, name);
        rna.float_set(&meta, property, value).unwrap();
        rna.property_update(&meta, property).unwrap();
    }
    let method = prop(&rna, &meta, "update_method");
    let never = rna.enum_items(&meta, method).unwrap().iter().find(|i| i.identifier == "NEVER").unwrap().value;
    rna.enum_set(&meta, method, never).unwrap();
    rna.property_update(&meta, method).unwrap();
    for name in ["", ".001", ".003", "ous"] {
        let of = |group: &str| {
            let m: dna::MetaBall = *rna.dna(&id(&rna, b"MB", &format!("{group}{name}"))).unwrap();
            (m.wiresize, m.rendersize, m.thresh, m.flag)
        };
        assert_eq!(of("Fam"), of("Gam"), "{name}");
    }
    // Those that were changed are evaluated again, the others not.
    let tagged = |name: &str| {
        let at = id(&rna, b"MB", name).owner_id.unwrap();
        rna.events.iter().any(|e| matches!(e, UpdateEvent::IdTagUpdate { id, .. } if *id == at))
    };
    assert_eq!(["Fam", "Fam.001", "Fam.003", "Famous", "Gam"].map(tagged), [true, true, true, false, false]);
}

fn vector(rna: &Rna, p: &PointerRna, name: &str) -> [f32; 3] {
    rna.float_get_array(p, prop(rna, p, name)).unwrap().try_into().unwrap()
}

/// The modes of painting a mesh exclude each other, and whoever draws it is told.
#[test]
fn painting_masks_of_a_mesh_exclude_each_other() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let mesh = id(&rna, b"ME", "Mesh");
    let (faces, vertices, bones) = ("use_paint_mask", "use_paint_mask_vertex", "use_paint_bone_selection");
    for (set, left) in [(faces, [true, false]), (vertices, [false, true]), (bones, [false, false])] {
        rna.events.clear();
        let property = prop(&rna, &mesh, set);
        rna.boolean_set(&mesh, property, true).unwrap();
        rna.property_update(&mesh, property).unwrap();
        let of = |name| rna.boolean_get(&mesh, prop(&rna, &mesh, name)).unwrap();
        assert_eq!([of(faces), of(vertices)], left, "{set}");
        let drawn = makesrna::consts::NC_GEOM | makesrna::consts::ND_DATA;
        assert!(rna.events.iter().any(|e| matches!(e, UpdateEvent::Notifier { type_, .. } if *type_ == drawn)));
    }
}

/// `Mesh::vert_normals` and `Mesh::corner_normals`, with the original's answers beside them.
#[test]
fn normals_follow_the_kind_and_domain_of_the_custom_ones() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    for kind in ["SMOOTH", "FLAT", "MIXED", "SPLIT", "POINT", "FACE", "CORNER", "EDGE"] {
        let mesh = id(&rna, b"ME", &format!("Normals {kind}"));
        for (list, answer) in [("vertices", "answer POINT"), ("loops", "answer CORNER")] {
            let attributes = items(&rna, &mesh, "attributes");
            let answer = attributes.iter().find(|a| text(&rna, a, "name") == answer).unwrap();
            let answer = items(&rna, answer, "data");
            let elements = items(&rna, &mesh, list);
            assert_eq!(elements.len(), answer.len());
            for (i, (e, a)) in elements.iter().zip(&answer).enumerate() {
                let (ours, theirs) = (vector(&rna, e, "normal"), vector(&rna, a, "vector"));
                let near = ours.iter().zip(theirs).all(|(o, t)| (o - t).abs() < 1e-6);
                assert!(near, "{kind} {list} {i}: {theirs:?}, ours {ours:?}");
            }
        }
    }
    // They are made again after something is written.
    let mesh = id(&rna, b"ME", "Normals SMOOTH");
    let vertex = items(&rna, &mesh, "vertices").remove(0);
    let before = vector(&rna, &vertex, "normal");
    rna.main_mut().unwrap().write(vertex.dna().unwrap(), [-1.0f32, 0.5, -3.0]).unwrap();
    let after = vector(&rna, &vertex, "normal");
    assert_ne!(before, after);
    let fresh = Rna::new(makesrna::blender_rna(), &data);
    assert_eq!(vector(&fresh, &vertex, "normal"), after);
}

/// `bke::node_socket_label`, with the original's answers in a custom property of each tree.
#[test]
fn labels_of_sockets_follow_their_node() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    for kind in ["ShaderNodeTree", "GeometryNodeTree", "CompositorNodeTree", "TextureNodeTree"] {
        let tree = id(&rna, b"NT", &format!("Labels {kind}"));
        let answer = rna.path_resolve_property(&tree, r#"["labels"]"#).unwrap().unwrap();
        let answer = rna.string_get(&answer.ptr, answer.prop.unwrap()).unwrap();
        let shown = |rna: &Rna, p: &PointerRna, name: &str| rna.string_get(p, prop(rna, p, name)).unwrap();
        let (mut ours, mut first) = (Vec::new(), None);
        for node in items(&rna, &tree, "nodes") {
            for list in ["inputs", "outputs"] {
                for s in items(&rna, &node, list) {
                    let of = |name| shown(&rna, &s, name);
                    ours.push(format!("{} {} {}", shown(&rna, &node, "name"), of("identifier"), of("label")));
                    first.get_or_insert(s);
                }
            }
        }
        assert!(ours.len() > 10);
        assert_eq!(ours, answer.lines().collect::<Vec<_>>(), "{kind}");
        // A label of the socket's own counts only where nothing is declared.
        let socket = first.unwrap();
        rna.dna_mut::<dna::bNodeSocket>(&socket).unwrap().label[..4].copy_from_slice(b"Own\0");
        let label = shown(&rna, &socket, "label");
        assert_eq!(label == "Own", kind == "TextureNodeTree", "{kind}: {label}");
    }
}

/// The nodes a texture gets with its first use of them aren't made yet: that is told.
#[test]
fn a_texture_without_nodes_tells_that_they_are_missing() {
    let mut data = load("v503_edges");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let texture = id(&rna, b"TE", "Texture");
    let property = prop(&rna, &texture, "use_nodes");
    rna.boolean_set(&texture, property, true).unwrap();
    assert!(matches!(rna.property_update(&texture, property), Err(RnaError::NotPorted(_))));
    assert_eq!(rna.dna::<dna::Tex>(&texture).unwrap().r#type, 0);
}

/// A `char` with its highest bit set is a positive number, also where a setter changes other bits of it.
#[test]
fn chars_above_127_are_read_and_written_as_positive_numbers() {
    let mut data = load("v503_everything");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let first = |rna: &Rna, code: [u8; 2]| {
        let at = rna.main().unwrap().ids(code)[0];
        rna.id_pointer_create(at).unwrap()
    };
    let scene = first(&rna, *b"SC");
    rna.id_mut::<dna::Scene>(&scene).unwrap().r.im_format.quality = 200;
    let render = rna.pointer_get(&scene, prop(&rna, &scene, "render")).unwrap();
    let settings = rna.pointer_get(&render, prop(&rna, &render, "image_settings")).unwrap();
    assert_eq!(rna.int_get(&settings, prop(&rna, &settings, "quality")).unwrap(), 200);

    let material = first(&rna, *b"MA");
    let shadow = prop(&rna, &material, "use_transparent_shadow");
    let flag = makesrna::consts::MA_BL_TRANSPARENT_SHADOW as u8;
    rna.id_mut::<dna::Material>(&material).unwrap().blend_flag = 0x80;
    for (on, wanted) in [(true, 0x80 | flag), (false, 0x80)] {
        rna.boolean_set(&material, shadow, on).unwrap();
        assert_eq!(rna.id::<dna::Material>(&material).unwrap().blend_flag, wanted);
    }
}

/// A layer collection of the scene's first view layer, by its path from the scene.
fn layer_collection(rna: &Rna, scene: &PointerRna, path: &str) -> Option<PointerRna> {
    let found = rna.path_resolve(scene, &format!("view_layers[0].layer_collection{path}")).ok()??;
    Some(if found.item.is_null() { found.ptr } else { found.item })
}

/// The Outliner's switches of collections (`rna_LayerCollection_flag_set`,
/// `rna_Collection_flag_set`, `layer_collection_flag_recursive_set`): never on the scene's own
/// collection; excluding goes for those inside, and including again leaves excluded what was
/// excluded before.
#[test]
fn collection_switches_are_the_originals() {
    const EXCLUDE: i16 = 16;
    const PREVIOUSLY_EXCLUDED: i16 = 1 << 8;
    let mut data = load("v503_scene");
    let mut rna = Rna::new_mut(makesrna::blender_rna(), &mut data);
    let at = rna.main().unwrap().ids(*b"SC")[0];
    let scene = rna.id_pointer_create(at).unwrap();
    let flag = |rna: &Rna, p: &PointerRna| rna.dna::<dna::LayerCollection>(p).unwrap().flag;
    // The scene's own collection takes no switch.
    let master = layer_collection(&rna, &scene, "").unwrap();
    let hide = prop(&rna, &master, "hide_viewport");
    rna.boolean_set(&master, hide, true).unwrap();
    assert_eq!(flag(&rna, &master) & 128, 0);
    let own = rna.pointer_get(&master, prop(&rna, &master, "collection")).unwrap();
    let hide_select = prop(&rna, &own, "hide_select");
    rna.boolean_set(&own, hide_select, true).unwrap();
    assert!(!rna.boolean_get(&own, hide_select).unwrap());
    // Another collection's do, and say what the rest of the program has to do.
    let child = layer_collection(&rna, &scene, ".children[0]").unwrap();
    rna.boolean_set(&child, prop(&rna, &child, "hide_viewport"), true).unwrap();
    assert_eq!(flag(&rna, &child) & 128, 128);
    rna.property_update(&child, prop(&rna, &child, "hide_viewport")).unwrap();
    assert!(rna.events.iter().any(|e| matches!(e, UpdateEvent::ViewLayerNeedResync { .. })));
    let collection = rna.pointer_get(&child, prop(&rna, &child, "collection")).unwrap();
    for (name, bit) in [("hide_select", 2u8), ("hide_viewport", 1), ("hide_render", 8)] {
        let p = prop(&rna, &collection, name);
        rna.boolean_set(&collection, p, true).unwrap();
        assert_eq!(rna.dna::<dna::Collection>(&collection).unwrap().flag & bit, bit, "{name}");
        rna.property_update(&collection, p).unwrap();
        rna.boolean_set(&collection, p, false).unwrap();
        assert_eq!(rna.dna::<dna::Collection>(&collection).unwrap().flag & bit, 0, "{name}");
    }
    // One inside excluded before stays excluded when the one around it is included again.
    let inner = layer_collection(&rna, &scene, ".children[0].children[0]");
    let exclude = prop(&rna, &child, "exclude");
    if let Some(inner) = &inner {
        rna.boolean_set(inner, exclude, true).unwrap();
        rna.property_update(inner, exclude).unwrap();
    }
    rna.events.clear();
    rna.boolean_set(&child, exclude, true).unwrap();
    rna.property_update(&child, exclude).unwrap();
    assert_eq!(flag(&rna, &child) & (EXCLUDE | PREVIOUSLY_EXCLUDED), EXCLUDE);
    if let Some(inner) = &inner {
        assert_eq!(flag(&rna, inner) & (EXCLUDE | PREVIOUSLY_EXCLUDED), EXCLUDE | PREVIOUSLY_EXCLUDED);
    }
    assert!(rna.events.iter().any(|e| matches!(e, UpdateEvent::MsgPublishRnaProp { prop: "active", .. })));
    rna.events.clear();
    rna.boolean_set(&child, exclude, false).unwrap();
    rna.property_update(&child, exclude).unwrap();
    assert_eq!(flag(&rna, &child) & EXCLUDE, 0);
    if let Some(inner) = &inner {
        assert_eq!(flag(&rna, inner) & EXCLUDE, EXCLUDE);
    }
    assert!(rna.events.iter().any(|e| matches!(e, UpdateEvent::ViewLayerObjectsTagUpdate { flags: 4, .. })));
    let seams = makesrna::blender_rna().seams();
    for name in ["rna_LayerCollection_exclude_update", "rna_Collection_flag_update", "rna_Object_hide_update"] {
        assert!(seams.iter().all(|(n, _)| *n != name), "{name}");
    }
}
