// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Curve and surface objects of all settings as the meshes Blender 5.3.1 makes of them, bit for bit
//! (`tests/data/v503_legacy.blend` and `.json`, made by `tools/blenlib_reference.py ... legacyfile` and `... legacy`).

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

mod common;

use blenkernel::curve_bevel::BevelObject;
use blenkernel::curve_bevlist::Curve;
use blenkernel::displist::{
    CurveObjects, DispList, curve_displists, curve_geometry, is_converted_to_mesh, surface_displists,
};
use blenkernel::id_read::IdReader;
use blenkernel::rig_enums::{CU_BEV_MODE_OBJECT, OB_SURF};
use blenloader::BlendFile;
use common::compare;
use serde_json::Value;
use std::collections::BTreeMap;

fn data(name: &str) -> String {
    format!("{}/../../tests/data/{name}", env!("CARGO_MANIFEST_DIR"))
}

struct Object {
    curve: Curve,
    is_surface: bool,
    scale: [f32; 2],
    /// The names of the bevel and the taper object.
    others: [Option<String>; 2],
}

/// The display lists of an object, with those of the objects that shape it.
fn lists(objects: &BTreeMap<String, Object>, name: &str) -> Vec<DispList> {
    let ob = &objects[name];
    if ob.is_surface {
        return surface_displists(&ob.curve, false);
    }
    let made = ob.others.each_ref().map(|other| other.as_ref().map(|name| (&objects[name], lists(objects, name))));
    let shape = &ob.curve.shape;
    assert_eq!(shape.has_bevel_object, made[0].is_some(), "{name}");
    let bevel = made[0].as_ref().filter(|_| shape.bevel_mode == CU_BEV_MODE_OBJECT).map(|(other, lists)| BevelObject {
        lists,
        scale: other.scale,
        has_own_bevel: other.curve.shape.extrude != 0.0 || other.curve.shape.bevel_radius != 0.0,
    });
    let taper = made[1].as_ref().map(|(_, lists)| lists.as_slice());
    curve_displists(&ob.curve, &CurveObjects { bevel, taper }, false)
}

#[test]
fn curve_objects_make_the_originals_meshes() {
    let file = BlendFile::open(data("v503_legacy.blend")).unwrap();
    let expect: Value = serde_json::from_str(&std::fs::read_to_string(data("v503_legacy.json")).unwrap()).unwrap();
    let expect = expect["meshes"].as_object().unwrap();
    let objects: BTreeMap<String, Object> = file
        .ids(*b"OB")
        .map(|b| {
            let ob = b.typed_first::<dna::Object>().unwrap();
            let data = IdReader::new(b).block(ob.data).unwrap();
            let curve = Curve::read(&IdReader::new(data), &data.typed_first::<dna::Curve>().unwrap());
            let others = serde_json::from_value(expect[&b.id_name()]["objects"].clone()).unwrap();
            let [x, y, _] = ob.scale;
            (b.id_name(), Object { curve, is_surface: ob.r#type == OB_SURF, scale: [x, y], others })
        })
        .collect();
    assert_eq!(objects.len(), expect.len());
    let (mut total, mut differing, mut wrong, mut with_faces) = (0, 0, 0, 0);
    for (name, want) in expect {
        let ob = &objects[name];
        let to_mesh = is_converted_to_mesh(&ob.curve, false, false);
        let geometry = curve_geometry(&ob.curve, &lists(&objects, name), ob.is_surface, to_mesh);
        let mesh = geometry.and_then(|g| g.into_mesh()).unwrap_or_default();
        let mut parts = want.clone();
        for key in ["objects", "scale", "size"] {
            parts.as_object_mut().unwrap().remove(key);
        }
        let [all, off] = compare(name, &mesh, &parts);
        total += all;
        differing += off;
        wrong += usize::from(off != 0);
        with_faces += usize::from(mesh.face_offsets.len() > 1);
        if off != 0 {
            println!(
                "{name}: {} vertices, {} faces, want {}",
                mesh.positions.len(),
                mesh.face_offsets.len() as i32 - 1,
                want["size"]
            );
        }
    }
    println!(
        "curve objects: {wrong} of {} differ, {differing} of {total} parts; {with_faces} have faces",
        objects.len()
    );
    assert!(objects.len() > 200 && with_faces > 140, "{with_faces}");
    assert_eq!(differing, 0);
}
