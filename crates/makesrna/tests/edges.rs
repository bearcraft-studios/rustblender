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
