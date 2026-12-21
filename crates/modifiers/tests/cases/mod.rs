// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every ported modifier on the test meshes, compared with what Blender 5.3.1 made of them
//! (`tests/data/v503_modifiers.json.gz`, from `tools/modifiers_reference.py ... some`): elements in
//! order, positions, every attribute and the vertex groups. The settings are read from the original's
//! memory.
//!
//! `MOD_TYPES=NAME,NAME` picks modifiers, `MOD_SHOW=n` prints the first `n` differences of each, and
//! `MOD_REFERENCE=file` reads another file than the one in the repository.
//!
//! The cases are shared by two tests: `crates/modifiers/tests/modifiers.rs` runs all but those with an
//! Armature modifier, and `crates/depsgraph/tests/modifier_rigs.rs` those, with the rig posed by the
//! dependency graph (the graph needs this crate, so this crate's tests can't use it).

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

#[path = "../../../bmesh/tests/common/mod.rs"]
mod common;

use blenlib::math_matrix::Float4x4;
use bmesh::MeshData;
use common::{Diff, Report, compare_mesh, fixture, load_mesh};
use modifiers::{Modifier, ModifierEvalContext, Object, PosedArmature, mesh_calc_modifiers};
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

/// The id a material of this name has.
fn material(ids: &BTreeMap<String, u32>, name: &Value) -> Option<u32> {
    name.as_str().map(|n| ids[n])
}

/// Poses the rig of the file beside a reference: its path and the name of the rig object.
pub type PoseRig<'a> = &'a dyn Fn(&str, &str) -> PosedArmature;

/// `eModifierType_Armature`.
const ARMATURE: i64 = 8;

/// Whether the stack of a case has an Armature modifier.
fn has_armature(case: &Value) -> bool {
    case["md"].as_array().unwrap().iter().any(|md| md[0].as_i64() == Some(ARMATURE))
}

/// `None` if one of the modifiers isn't ported.
fn run(
    case: &Value,
    mesh: &MeshData,
    object: &Object,
    objects: &HashMap<dna::Ptr, Object>,
    collections: &HashMap<dna::Ptr, Vec<dna::Ptr>>,
    ids: &BTreeMap<String, u32>,
) -> Option<Diff> {
    let of = |md: &Value| Modifier::from_bytes(md[0].as_i64().unwrap() as i32, &bytes(&md[1]));
    let stack: Vec<Modifier> = case["md"].as_array().unwrap().iter().map(of).collect::<Option<_>>()?;
    let mut ctx = ModifierEvalContext::new(object, objects);
    ctx.collections.clone_from(collections);
    ctx.ctime = case["ctime"].as_f64().unwrap() as f32;
    let (ours, errors) = mesh_calc_modifiers(&stack, &ctx, mesh.clone());
    let mut d = Diff::default();
    compare_mesh(&mut d, &ours, &case["mesh"]);
    // What is left out answers "not ported" at the modifier, and counts as a difference.
    for e in errors.iter().flatten().filter(|e| e.starts_with("not ported")) {
        d.checks += 1;
        d.wrong.push((*e).to_owned());
    }
    if let Some(mats) = case["mesh"].get("mats") {
        let want: Vec<Option<u32>> = mats.as_array().unwrap().iter().map(|n| material(ids, n)).collect();
        d.checks += 1;
        if ours.materials != want {
            d.wrong.push(format!("materials {:?} instead of {want:?}", ours.materials));
        }
    }
    Some(d)
}

/// With `pose_rig` the cases with an Armature modifier, without it all the others.
pub fn modifiers_as_blender(pose_rig: Option<PoseRig<'_>>) {
    let doc = fixture("MOD_REFERENCE", "v503_modifiers.json.gz");
    let only = std::env::var("MOD_TYPES").ok();
    let groups: Vec<String> = doc["groups"].as_array().unwrap().iter().map(|g| g.as_str().unwrap().into()).collect();
    // Materials are told apart by their names.
    let mut ids: BTreeMap<String, u32> = BTreeMap::new();
    for mesh in doc["meshes"].as_object().unwrap().values() {
        for name in mesh["mats"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            let next = ids.len() as u32 + 1;
            ids.entry(name.to_owned()).or_insert(next);
        }
    }
    let mats = |v: &Value| -> Vec<Option<u32>> {
        v["mats"].as_array().into_iter().flatten().map(|n| material(&ids, n)).collect()
    };
    let load = |v: &Value| MeshData { vertex_group_names: groups.clone(), materials: mats(v), ..load_mesh(v) };
    let meshes: BTreeMap<&str, Arc<MeshData>> =
        doc["meshes"].as_object().unwrap().iter().map(|(k, v)| (k.as_str(), Arc::new(load(v)))).collect();
    let mut objects: HashMap<dna::Ptr, Object> = HashMap::new();
    for (number, v) in doc["objects"].as_object().unwrap() {
        let mesh = v["mesh"].as_str().map(|name| meshes[name].clone());
        let materials = mesh.as_ref().map(|m| m.materials.clone()).unwrap_or_default();
        let ob = Object { object_to_world: matrix(&v["mat"]), totcol: 3, mesh, materials, ..Object::default() };
        objects.insert(dna::Ptr(number.parse().unwrap()), ob);
    }
    // The rig of the Armature modifiers, posed, from the file saved beside the reference.
    if let Some(pose_rig) = pose_rig {
        for (number, v) in doc["objects"].as_object().unwrap() {
            let Some(name) = v["rig"].as_str() else { continue };
            let path = std::env::var("MOD_REFERENCE").map_or_else(
                |_| format!("{}/../../tests/data/v503_modifiers_rig.blend", env!("CARGO_MANIFEST_DIR")),
                |p| p.replace(".json.gz", "_rig.blend"),
            );
            let posed = pose_rig(&path, name);
            objects.get_mut(&dna::Ptr(number.parse().unwrap())).unwrap().armature = Some(Arc::new(posed));
        }
    }
    let object = objects.remove(&dna::Ptr(0)).unwrap();
    let collections: HashMap<dna::Ptr, Vec<dna::Ptr>> = doc["collections"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(k, v)| {
            let objects = v.as_array().unwrap().iter().map(|o| dna::Ptr(o.as_u64().unwrap())).collect();
            (dna::Ptr(k.parse().unwrap()), objects)
        })
        .collect();
    let mut report = Report::new("MOD_SHOW");
    for (n, case) in doc["cases"].as_array().unwrap().iter().enumerate() {
        let op = case["op"].as_str().unwrap();
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == op)) {
            continue;
        }
        if has_armature(case) != pose_rig.is_some() {
            continue;
        }
        let input = case["in"].as_str().unwrap();
        // The object has the materials of the mesh it is given.
        let object = Object { materials: meshes[input].materials.clone(), ..object.clone() };
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run(case, &meshes[input], &object, &objects, &collections, &ids)
        }));
        report.add(op, &format!("case {n} on {input}"), &case["args"], got);
    }
    assert_eq!(report.finish(), 0, "differences to Blender");
}
