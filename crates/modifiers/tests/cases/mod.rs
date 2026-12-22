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

use blenkernel::attribute_storage::AttrDomain;
use blenlib::math_matrix::Float4x4;
use bmesh::MeshData;
use common::{Diff, Report, compare_mesh, fixture, floats, groups, ints, load_mesh};
use modifiers::mod_meshdeform::{MeshDeformBind, MeshDeformBound};
use modifiers::mod_surfacedeform::{SDefVert, SurfaceBound};
use modifiers::modifier::{Bound, ModifierCaches};
use modifiers::{Modifier, ModifierEvalContext, Object, PosedArmature, mesh_calc_modifiers};
use serde_json::Value;
use std::cell::RefCell;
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

/// Whether the stack of a case has a Boolean modifier with the Float solver. Blender doesn't repeat the order of
/// its elements from run to run (it hashes the addresses of edges), so those cases are compared up to order.
fn has_float_boolean(case: &Value) -> bool {
    case["args"].to_string().contains("\"FLOAT\"")
}

/// Our mesh with its elements in the order of Blender's: vertices matched by position (the nearest one left, within
/// 0.0001), edges by their two vertices (and given Blender's direction), faces by the cycle of their corners'
/// vertices, started at Blender's first corner. `None` when they don't all match; the plain comparison then shows
/// the differences.
fn reorder_like(ours: &MeshData, theirs: &Value) -> Option<MeshData> {
    let their_pos: Vec<[f32; 3]> = groups(&floats(&theirs["v"]));
    let their_edges: Vec<[i32; 2]> = groups(&ints(&theirs["e"]));
    let (their_sizes, their_cv) = (ints(&theirs["fs"]), ints(&theirs["cv"]));
    let counts = [ours.positions.len(), ours.edges.len(), ours.faces_num(), ours.corner_verts.len()];
    if counts != [their_pos.len(), their_edges.len(), their_sizes.len(), their_cv.len()] {
        return None;
    }
    let mut v_from = Vec::with_capacity(their_pos.len());
    let mut taken = vec![false; ours.positions.len()];
    for p in &their_pos {
        let dist = |i: usize| ours.positions[i].iter().zip(p).map(|(a, b)| (a - b) * (a - b)).sum::<f32>();
        let best = (0..taken.len()).filter(|&i| !taken[i]).min_by(|&a, &b| dist(a).total_cmp(&dist(b)))?;
        if dist(best) > 1e-8 {
            return None;
        }
        taken[best] = true;
        v_from.push(best);
    }
    let mut v_to = vec![0; v_from.len()];
    for (t, &o) in v_from.iter().enumerate() {
        v_to[o] = t;
    }
    let key = |a: usize, b: usize| (a.min(b), a.max(b));
    let our_edges: HashMap<(usize, usize), usize> =
        ours.edges.iter().enumerate().map(|(i, e)| (key(v_to[e[0] as usize], v_to[e[1] as usize]), i)).collect();
    let e_from: Vec<usize> = their_edges
        .iter()
        .map(|e| our_edges.get(&key(e[0] as usize, e[1] as usize)).copied())
        .collect::<Option<_>>()?;
    let mut e_to = vec![0; e_from.len()];
    for (t, &o) in e_from.iter().enumerate() {
        e_to[o] = t;
    }
    // Faces by their vertices from the least one on.
    let cycle = |verts: Vec<usize>| {
        let start = (0..verts.len()).min_by_key(|&i| verts[i]).unwrap_or(0);
        let mut c = verts;
        c.rotate_left(start);
        c
    };
    let mut our_faces: HashMap<Vec<usize>, Vec<usize>> = HashMap::new();
    for f in (0..ours.faces_num()).rev() {
        let verts = ours.face(f).map(|c| v_to[ours.corner_verts[c] as usize]).collect();
        our_faces.entry(cycle(verts)).or_default().push(f);
    }
    let (mut f_from, mut c_from, mut at) = (Vec::new(), Vec::new(), 0);
    for &size in &their_sizes {
        let verts: Vec<usize> = their_cv[at..at + size as usize].iter().map(|&v| v as usize).collect();
        at += size as usize;
        let f = our_faces.get_mut(&cycle(verts.clone()))?.pop()?;
        let corners: Vec<usize> = ours.face(f).collect();
        let start = corners.iter().position(|&c| v_to[ours.corner_verts[c] as usize] == verts[0])?;
        f_from.push(f);
        c_from.extend(corners[start..].iter().chain(&corners[..start]));
    }
    let mut out = MeshData {
        positions: v_from.iter().map(|&i| ours.positions[i]).collect(),
        edges: their_edges,
        face_offsets: std::iter::once(0)
            .chain(their_sizes.iter().scan(0, |s, &n| {
                *s += n;
                Some(*s)
            }))
            .collect(),
        corner_verts: c_from.iter().map(|&c| v_to[ours.corner_verts[c] as usize] as i32).collect(),
        corner_edges: c_from.iter().map(|&c| e_to[ours.corner_edges[c] as usize] as i32).collect(),
        materials: ours.materials.clone(),
        vertex_group_names: ours.vertex_group_names.clone(),
        ..MeshData::default()
    };
    for (domain, from) in [
        (AttrDomain::Point, &v_from),
        (AttrDomain::Edge, &e_from),
        (AttrDomain::Face, &f_from),
        (AttrDomain::Corner, &c_from),
    ] {
        modifiers::mesh_build::gather_domain(ours, &mut out, domain, from);
    }
    Some(out)
}

/// What modifiers of a case are bound to, by the number the settings have for it.
#[derive(Default)]
struct Binds {
    surface: HashMap<dna::Ptr, Arc<[SDefVert]>>,
    mesh: HashMap<dna::Ptr, Arc<MeshDeformBind>>,
}

/// Compares what a Mesh Deform modifier was bound to with Blender's, of long arrays the numbers the reference has.
fn mesh_deform_bind(d: &mut Diff, bound: &MeshDeformBound, theirs: &Value) {
    fn sampled<T: Copy>(items: impl Iterator<Item = T>) -> Vec<T> {
        let items: Vec<T> = items.collect();
        items.iter().step_by((items.len() / 1000).max(1)).copied().collect()
    }
    let bind = &*bound.bind;
    let mut mat = bound.bindmat.as_flattened().to_vec();
    if let Some(grid) = bound.grid {
        mat.extend([grid.cellmin.as_slice(), &[grid.cellwidth]].concat());
    }
    d.floats("bind matrix", &mat, &floats(&theirs["mat"]));
    d.floats("bound cage", bind.cagecos.as_flattened(), &floats(&theirs["cagecos"]));
    let influences = if bound.grid.is_some() { &bind.dyninfluences } else { &bind.influences };
    let size = bound.grid.map_or(0, |grid| grid.size);
    let counts = [bound.verts_num as i32, bind.cagecos.len() as i32, influences.len() as i32, size];
    d.equal("bind counts", &counts, &ints(&theirs["counts"]));
    let vertices = sampled(influences.iter().map(|i| i.vertex));
    let whole = if bound.grid.is_some() {
        let cells = bind.dyngrid.iter();
        let inside = sampled(bind.dynverts.iter().copied());
        vec![sampled(cells.clone().map(|c| c.offset)), sampled(cells.map(|c| c.influences_num)), inside, vertices]
    } else {
        vec![sampled(bind.offsets.iter().copied()), vertices]
    };
    for (n, whole) in whole.iter().enumerate() {
        d.equal(&format!("bind array {n}"), whole, &ints(&theirs["ints"][n]));
    }
    d.floats("bind weights", &sampled(influences.iter().map(|i| i.weight)), &floats(&theirs["weights"]));
}

/// Binds the Surface Deform and Mesh Deform modifiers of a case as the operator does it, and compares what each vertex is bound to
/// with Blender's, or why it failed. The binds by the number the settings have for them: ours, which then deform the mesh.
/// And what the modifiers keep: one that couldn't be bound says so once, until its settings are copied again.
fn surface_binds(
    d: &mut Diff,
    case: &Value,
    mesh: &MeshData,
    object: &Object,
    objects: &HashMap<dna::Ptr, Object>,
) -> (Binds, ModifierCaches) {
    let mut binds = Binds::default();
    let mut caches = ModifierCaches::default();
    for surface in case["surfaces"].as_array().into_iter().flatten() {
        let of = |md: &Value| Modifier::from_bytes(md[0].as_i64().unwrap() as i32, &bytes(&md[1])).unwrap();
        let mut stack: Vec<Modifier> = surface["md"].as_array().unwrap().iter().map(of).collect();
        match stack.last_mut().filter(|_| case["target"].is_object()) {
            Some(Modifier::SurfaceDeform(md)) => md.flags |= modifiers::dna_modifier_types::MOD_SDEF_BIND,
            Some(Modifier::MeshDeform(md)) => md.bindfunc = dna::Ptr(1),
            _ => {}
        }
        let mut ctx = ModifierEvalContext::new(object, objects);
        ctx.surface_binds.clone_from(&binds.surface);
        ctx.mesh_binds.clone_from(&binds.mesh);
        let (_, errors) = mesh_calc_modifiers(&stack, &ctx, mesh.clone());
        d.checks += 1;
        let error = errors.last().and_then(Option::as_deref);
        if surface["error"].as_str() != error {
            d.wrong.push(format!("error {error:?} at the bind instead of {}", surface["error"]));
        }
        caches = ctx.caches.take();
        let theirs = &surface["bind"];
        let number = dna::Ptr(surface["number"].as_u64().unwrap());
        let bound = match ctx.take_bound().pop() {
            Some((_, Bound::Surface(bound))) => bound,
            Some((_, Bound::Cage(bound))) => {
                d.checks += 1;
                if theirs.is_null() {
                    d.wrong.push("bound, Blender not".into());
                } else {
                    mesh_deform_bind(d, &bound, theirs);
                }
                binds.mesh.insert(number, bound.bind);
                continue;
            }
            _ => SurfaceBound::default(),
        };
        d.checks += 1;
        if theirs.is_null() != bound.verts.is_none() {
            d.wrong.push(format!("bound {}, Blender {}", bound.verts.is_some(), !theirs.is_null()));
        }
        let Some(verts) = bound.verts.filter(|_| !theirs.is_null()) else { continue };
        d.floats("bind matrix", bound.mat.unwrap_or_default().as_flattened(), &floats(&theirs["mat"]));
        let counts = bound.counts.unwrap_or_default();
        let counts = [counts.mesh_verts_num, counts.bind_verts_num, counts.target_verts_num, counts.target_polys_num];
        d.equal("bind counts", &counts.map(|n| n as i32), &ints(&theirs["counts"]));
        // The vertices, their modes and corners; the influences, distances and weights.
        let (mut whole, mut numbers) = (Vec::new(), Vec::new());
        for v in verts.iter() {
            whole.extend([v.vertex_idx as i32, v.binds.len() as i32]);
            for b in &v.binds {
                whole.extend([b.mode, b.vert_inds.len() as i32]);
                whole.extend(b.vert_inds.iter().map(|&v| v as i32));
                numbers.extend([b.normal_dist, b.influence]);
                numbers.extend(&b.vert_weights);
            }
        }
        let (mut their_whole, mut their_numbers) = (Vec::new(), Vec::new());
        for v in theirs["verts"].as_array().unwrap() {
            let places = v[1].as_array().unwrap();
            their_whole.extend([v[0].as_i64().unwrap() as i32, places.len() as i32]);
            for b in places {
                let inds = ints(&b[2]);
                their_whole.extend([b[0].as_i64().unwrap() as i32, inds.len() as i32]);
                their_whole.extend(inds);
                their_numbers.extend(floats(&b[1]));
            }
        }
        d.equal("bind places", &whole, &their_whole);
        d.floats("bind weights", &numbers, &their_numbers);
        binds.surface.insert(number, verts);
    }
    (binds, caches)
}

/// `None` if one of the modifiers isn't ported.
fn run(
    case: &Value,
    mesh: &MeshData,
    object: &Object,
    // As they are when modifiers are bound, and when the stack is evaluated.
    objects: (&HashMap<dna::Ptr, Object>, &HashMap<dna::Ptr, Object>),
    collections: &HashMap<dna::Ptr, Vec<dna::Ptr>>,
    ids: &BTreeMap<String, u32>,
) -> Option<Diff> {
    let of = |md: &Value| Modifier::from_bytes(md[0].as_i64().unwrap() as i32, &bytes(&md[1]));
    let stack: Vec<Modifier> = case["md"].as_array().unwrap().iter().map(of).collect::<Option<_>>()?;
    let mut d = Diff::default();
    let (binds, caches) = surface_binds(&mut d, case, mesh, object, objects.0);
    let mut ctx = ModifierEvalContext::new(object, objects.1);
    (ctx.surface_binds, ctx.mesh_binds) = (binds.surface, binds.mesh);
    // A setting made after the bind copies the modifiers, a target that moves doesn't.
    if case["args"].get("then").is_none() {
        ctx.caches = RefCell::new(caches);
    }
    ctx.collections.clone_from(collections);
    ctx.ctime = case["ctime"].as_f64().unwrap() as f32;
    // The mesh as stored, which Corrective Smooth takes as its rest shape, and the points it was bound to.
    ctx.original_positions = Some(mesh.positions.clone());
    for (number, coords) in case.get("bind").and_then(Value::as_object).into_iter().flatten() {
        let coords = coords.as_array().unwrap().iter().map(|c| {
            let c = c.as_array().unwrap();
            [0, 1, 2].map(|i| c[i].as_f64().unwrap() as f32)
        });
        ctx.bind_coords.insert(dna::Ptr(number.parse().unwrap()), coords.collect());
    }
    // The frame before: what the modifiers keep is still there for this one.
    if let Some(before) = case.get("before") {
        let before: Vec<Modifier> = before.as_array().unwrap().iter().map(of).collect::<Option<_>>()?;
        let _ = mesh_calc_modifiers(&before, &ctx, mesh.clone());
    }
    let (ours, errors) = mesh_calc_modifiers(&stack, &ctx, mesh.clone());
    for (want, ours) in case.get("errors").and_then(Value::as_array).into_iter().flatten().zip(&errors) {
        d.checks += 1;
        if want.as_str() != ours.as_deref() {
            d.wrong.push(format!("error {ours:?} instead of {want}"));
        }
    }
    if has_float_boolean(case) {
        let mut exact = Diff::default();
        compare_mesh(&mut exact, &ours, &case["mesh"]);
        // How often our order is Blender's: the test's output says it per case.
        eprintln!(
            "float boolean on {}: {} in Blender's order",
            case["in"],
            if exact.wrong.is_empty() { "exactly" } else { "not" }
        );
        let reordered = reorder_like(&ours, &case["mesh"]);
        compare_mesh(&mut d, reordered.as_ref().unwrap_or(&ours), &case["mesh"]);
    } else {
        compare_mesh(&mut d, &ours, &case["mesh"]);
    }
    // What is left out answers "not ported" at the modifier, and counts as a difference.
    for e in errors.iter().flatten().filter(|e| e.starts_with("not ported")) {
        d.checks += 1;
        d.wrong.push(e.clone().into_owned());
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
        let mut object = Object { materials: meshes[input].materials.clone(), ..object.clone() };
        // Surface Deform's target or Mesh Deform's cage, before and after the bind.
        let target = case.get("target").map(|target| {
            object.object_to_world = matrix(&case["own"]);
            ["bind", "now"].map(|when| {
                let mut objects = objects.clone();
                let mesh = Some(meshes[target[when]["mesh"].as_str().unwrap()].clone());
                let ob = Object { object_to_world: matrix(&target[when]["mat"]), mesh, ..Object::default() };
                objects.insert(dna::Ptr(300), ob);
                objects
            })
        });
        let both = target.as_ref().map_or((&objects, &objects), |[bind, now]| (bind, now));
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run(case, &meshes[input], &object, both, &collections, &ids)
        }));
        report.add(op, &format!("case {n} on {input}"), &case["args"], got);
    }
    assert_eq!(report.finish(), 0, "differences to Blender");
}
