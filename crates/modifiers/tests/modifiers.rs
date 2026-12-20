// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every ported modifier on the test meshes, compared with what Blender 5.3.1 made of them
//! (`tests/data/v503_modifiers.json.gz`, from `tools/modifiers_reference.py ... some`): elements in
//! order, positions, every attribute and the vertex groups. The settings are read from the original's
//! memory.
//!
//! `MOD_TYPES=NAME,NAME` picks modifiers, `MOD_SHOW=n` prints the first `n` differences of each, and
//! `MOD_REFERENCE=file` reads another file than the one in the repository.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

#[path = "../../bmesh/tests/common/mod.rs"]
mod common;

use blenlib::math_matrix::Float4x4;
use bmesh::MeshData;
use common::{Diff, Report, compare_mesh, fixture, load_mesh};
use modifiers::{Modifier, ModifierEvalContext, Object, mesh_calc_modifiers};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

fn bytes(v: &Value) -> Vec<u8> {
    let digits: Vec<u8> = v.as_str().unwrap().chars().map(|c| c.to_digit(16).unwrap() as u8).collect();
    digits.chunks(2).map(|d| d[0] << 4 | d[1]).collect()
}

fn matrix(v: &Value) -> Float4x4 {
    let x: Vec<f32> = v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
    Float4x4([0, 1, 2, 3].map(|c| [0, 1, 2, 3].map(|r| x[c * 4 + r])))
}

/// `None` if one of the modifiers isn't ported.
fn run(case: &Value, mesh: &MeshData, object: &Object, objects: &HashMap<dna::Ptr, Object>) -> Option<Diff> {
    let of = |md: &Value| Modifier::from_bytes(md[0].as_i64().unwrap() as i32, &bytes(&md[1]));
    let stack: Vec<Modifier> = case["md"].as_array().unwrap().iter().map(of).collect::<Option<_>>()?;
    let mut ctx = ModifierEvalContext::new(object, objects);
    ctx.ctime = case["ctime"].as_f64().unwrap() as f32;
    let (ours, _) = mesh_calc_modifiers(&stack, &ctx, mesh.clone());
    let mut d = Diff::default();
    compare_mesh(&mut d, &ours, &case["mesh"]);
    Some(d)
}

#[test]
fn modifiers_as_blender() {
    let doc = fixture("MOD_REFERENCE", "v503_modifiers.json.gz");
    let only = std::env::var("MOD_TYPES").ok();
    let groups: Vec<String> = doc["groups"].as_array().unwrap().iter().map(|g| g.as_str().unwrap().into()).collect();
    let load = |v: &Value| MeshData { vertex_group_names: groups.clone(), ..load_mesh(v) };
    let meshes: BTreeMap<&str, Arc<MeshData>> =
        doc["meshes"].as_object().unwrap().iter().map(|(k, v)| (k.as_str(), Arc::new(load(v)))).collect();
    let mut objects: HashMap<dna::Ptr, Object> = HashMap::new();
    for (number, v) in doc["objects"].as_object().unwrap() {
        let mesh = v["mesh"].as_str().map(|name| meshes[name].clone());
        let ob = Object { object_to_world: matrix(&v["mat"]), totcol: 3, mesh };
        objects.insert(dna::Ptr(number.parse().unwrap()), ob);
    }
    let object = objects.remove(&dna::Ptr(0)).unwrap();
    let mut report = Report::new("MOD_SHOW");
    for (n, case) in doc["cases"].as_array().unwrap().iter().enumerate() {
        let op = case["op"].as_str().unwrap();
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == op)) {
            continue;
        }
        let input = case["in"].as_str().unwrap();
        let got =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(case, &meshes[input], &object, &objects)));
        report.add(op, &format!("case {n} on {input}"), &case["args"], got);
    }
    assert_eq!(report.finish(), 0, "differences to Blender");
}
