// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Constraints, chains, parents, drivers and bendy bones evaluated through the dependency graph, against
//! the values of the original (`tests/data/v503_{constraints,chains,bones}`, made by
//! `tools/rig_reference.py`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenkernel::bmain::{IdRef, Main};
use blenkernel::constraint::{Constraint, ConstraintData};
use blenlib::Float4x4;
use depsgraph::mesh_data_update::EvaluatedMesh;
use depsgraph::parts::Parts;
use depsgraph::rig::{EvalPose, armature_deformed};
use depsgraph::{Depsgraph, EvalMode};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;
use std::path::PathBuf;

const UNSETTLED: &str = "unsettled in the original itself";

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

fn floats(s: &str) -> Vec<f32> {
    let nibble = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    let bytes: Vec<u8> = s.as_bytes().chunks(2).map(|c| nibble(c[0]) << 4 | nibble(c[1])).collect();
    bytes.chunks(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()
}

fn rows(m: &Float4x4) -> Vec<f32> {
    m.0.iter().flat_map(|c| [c[0], c[1], c[2]]).collect()
}

#[derive(Default)]
struct Count {
    differ: usize,
    compared: usize,
    first: String,
}

/// Numbers in threes: one differs when it is off by more than 1e-5 of the length of its three, or of 1
/// for places. The same rule as in `blenkernel/tests/rigs.rs`.
fn compare(count: &mut Count, what: &str, got: &[f32], want: &[f32]) {
    assert_eq!(got.len(), want.len(), "{what}");
    for (t, (a, b)) in got.chunks(3).zip(want.chunks(3)).enumerate() {
        let len = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        let size = if t % 4 == 3 { len.max(1.0) } else { len };
        for (a, b) in a.iter().zip(b) {
            count.compared += 1;
            if a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan() {
                continue;
            }
            let off = (a - b).abs() / size;
            if off.is_nan() || off > 1e-5 {
                count.differ += 1;
                if count.first.is_empty() {
                    count.first = format!("{what} [{t}]: {a} instead of {b}");
                }
            }
        }
    }
}

/// The constraints of an evaluated object, as its data has them.
fn object_constraints(data: &blenkernel::bmain::IdData) -> Vec<Constraint> {
    let ob = data.own::<dna::Object>().unwrap();
    blenkernel::constraint::constraints_read(&blenkernel::id_read::IdReader::of(data), ob.constraints)
}

/// A file with its graph, not evaluated yet.
fn graph_of(mode: &str) -> (Main, Depsgraph) {
    let main = Main::open(&data(&format!("v503_{mode}.blend"))).unwrap();
    let scene = main.curscene.unwrap();
    let layer = blenkernel::layer::view_layers(&main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(&main, scene, layer, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    graph.tag_on_visible_update(true);
    (main, graph)
}

/// A file with its graph evaluated at the file's frame.
fn evaluated(mode: &str) -> (Main, Depsgraph) {
    let (mut main, mut graph) = graph_of(mode);
    graph.update_for_newframe(&mut main);
    (main, graph)
}

/// Evaluates a file at the frames of its reference; how many numbers differ, without those that the
/// original itself doesn't settle.
fn run(mode: &str, threads: usize) -> usize {
    let gz = std::fs::read(data(&format!("v503_{mode}.json.gz"))).unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(gz.as_slice()).read_to_string(&mut text).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();
    let frames: Vec<f32> = json["frames"].as_array().unwrap().iter().map(|f| f.as_f64().unwrap() as f32).collect();
    let values: BTreeMap<&String, Vec<f32>> =
        json["values"].as_object().unwrap().iter().map(|(k, v)| (k, floats(v.as_str().unwrap()))).collect();
    let is_unsettled = |key: &str, f: usize| {
        json["unsettled"][key].as_array().is_some_and(|at| at.iter().any(|a| a.as_u64() == Some(f as u64)))
    };

    let (mut main, mut graph) = graph_of(mode);
    let scene = main.curscene.unwrap();
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
    let mut counts: BTreeMap<String, Count> = BTreeMap::new();
    // Meshes at a frame that aren't compared.
    let mut waiting = 0;
    for (f, &frame) in frames.iter().enumerate() {
        main.scene_frame_set(scene, frame);
        pool.install(|| graph.update_for_newframe(&mut main));
        for (key, want) in &values {
            let length = want.len() / frames.len();
            let want = &want[f * length..(f + 1) * length];
            let mut parts = key.split('|');
            let (name, bone, part) = (parts.next().unwrap(), parts.next(), parts.next());
            let id = main.find_name(&format!("OB{name}")).unwrap_or_else(|| panic!("no {name}"));
            if bone == Some("vertices") {
                let e = graph.evaluated(id).unwrap_or_else(|| panic!("{name} isn't in the graph"));
                let mesh = EvaluatedMesh::of(e.object.data_eval.as_ref()).unwrap_or_else(|| panic!("no mesh: {name}"));
                // **Waits for** the Armature modifier in the crate `modifiers`: its work is done by hand.
                let got = if mesh.not_ported == ["Armature"] {
                    waiting += 1;
                    armature_deformed(&graph, &main, id).unwrap_or_else(|| panic!("{name}: no deformed points"))
                } else {
                    assert!(mesh.not_ported.is_empty(), "{name}: {:?}", mesh.not_ported);
                    mesh.mesh_data().positions.clone()
                }
                .concat();
                compare(counts.entry("vertices".to_owned()).or_default(), &format!("{key} at {frame}"), &got, want);
                continue;
            }
            // Objects that aren't in the view layer aren't in the graph.
            let Some(e) = graph.evaluated(id) else { panic!("{name} isn't in the graph") };
            let kind = name.split(".o.").next().unwrap().to_owned();
            let kind = if is_unsettled(key, f) { UNSETTLED.to_owned() } else { kind };
            let count = counts.entry(kind).or_default();
            let what = format!("{key} at {frame}");
            let Some(bone) = bone else {
                compare(count, &what, &rows(&e.object.object_to_world), want);
                continue;
            };
            let pose = &EvalPose::of(e.object.data_eval.as_ref()).unwrap_or_else(|| panic!("no pose: {what}")).pose;
            let c = pose.at(pose.armature.find(bone).unwrap());
            if part.is_none() {
                compare(count, &what, &rows(&c.pose_mat), want);
                continue;
            }
            let cache = c.bbone.as_ref().unwrap_or_else(|| panic!("no segments: {what}"));
            let got: Vec<f32> = cache.pose_mats.iter().chain(&cache.rest_mats).flat_map(rows).collect();
            compare(count, &what, &got, want);
        }
    }
    let total = |of: fn(&Count) -> usize| counts.values().map(of).sum::<usize>();
    println!("{mode}: {waiting} meshes deformed by hand until the Armature modifier is in the stack");
    println!("{mode} on {threads} threads: {} of {} numbers differ", total(|c| c.differ), total(|c| c.compared));
    for (kind, c) in counts.iter().filter(|(_, c)| c.differ > 0) {
        println!("  {kind}: {} of {}, first {}", c.differ, c.compared, c.first);
    }
    counts.iter().filter(|(k, _)| *k != UNSETTLED).map(|(_, c)| c.differ).sum()
}

#[test]
fn constraints_through_the_graph_are_blenders() {
    assert_eq!(run("constraints", 1) + run("constraints", 8), 0);
}

#[test]
fn chains_parents_and_drivers_through_the_graph_are_blenders() {
    assert_eq!(run("chains", 1) + run("chains", 8), 0);
}

#[test]
fn bones_through_the_graph_are_blenders() {
    assert_eq!(run("bones", 1) + run("bones", 8), 0);
}

/// New constraints have the settings, names and spaces the original gives them.
#[test]
fn new_constraints_are_blenders() {
    use blenkernel::constraint_edit::{constraint_add, constraints_active_get};
    use blenkernel::rig_enums::{
        CONSTRAINT_ACTIVE, CONSTRAINT_DISABLE, CONSTRAINT_TYPE_KINEMATIC, CONSTRAINT_TYPE_SPLINEIK,
        NUM_CONSTRAINT_TYPES,
    };

    /// The bytes of the settings.
    fn bytes(c: &Constraint) -> Vec<u8> {
        use ConstraintData as C;
        use bytemuck::bytes_of;
        match &c.data {
            C::ChildOf(d) => bytes_of(&**d).to_vec(),
            C::TrackTo(d) => bytes_of(&**d).to_vec(),
            C::Kinematic(d) => bytes_of(&**d).to_vec(),
            C::FollowPath(d) => bytes_of(d).to_vec(),
            C::RotLimit(d) => bytes_of(d).to_vec(),
            C::LocLimit(d) => bytes_of(d).to_vec(),
            C::SizeLimit(d) => bytes_of(d).to_vec(),
            C::RotLike(d) => bytes_of(&**d).to_vec(),
            C::LocLike(d) => bytes_of(&**d).to_vec(),
            C::SizeLike(d) => bytes_of(&**d).to_vec(),
            C::Action(d) => bytes_of(&**d).to_vec(),
            C::LockTrack(d) => bytes_of(&**d).to_vec(),
            C::DistLimit(d) => bytes_of(&**d).to_vec(),
            C::StretchTo(d) => bytes_of(&**d).to_vec(),
            C::MinMax(d) => bytes_of(&**d).to_vec(),
            C::ClampTo(d) => bytes_of(d).to_vec(),
            C::Transform(d) => bytes_of(&**d).to_vec(),
            C::Shrinkwrap(d) => bytes_of(d).to_vec(),
            C::DampTrack(d) => bytes_of(&**d).to_vec(),
            C::SplineIk(d) => bytes_of(&dna::bSplineIKConstraint { points: dna::Ptr::NULL, ..d.dna }).to_vec(),
            C::TransLike(d) => bytes_of(&**d).to_vec(),
            C::SameVolume(d) => bytes_of(d).to_vec(),
            C::Pivot(d) => bytes_of(&**d).to_vec(),
            C::Armature(d) => d.flag.to_le_bytes().to_vec(),
            C::GeometryAttribute(d) => {
                let mut b =
                    bytes_of(&dna::bGeometryAttributeConstraint { attribute_name: dna::Ptr::NULL, ..d.dna }).to_vec();
                b.extend(d.attribute_name.bytes());
                b
            }
            C::Other(_) => panic!("{}", c.name),
        }
    }

    let (main, graph) = evaluated("bones");
    let e = graph.evaluated(main.find_name("OBNEW").unwrap()).unwrap();
    let pose = &EvalPose::of(e.object.data_eval.as_ref()).unwrap().pose.at(0).constraints;
    let mut compared = 0;
    for (theirs, for_bone) in [(&object_constraints(&e.data), false), (pose, true)] {
        let mut ours = Vec::new();
        for kind in 1..NUM_CONSTRAINT_TYPES {
            let chain = matches!(kind, CONSTRAINT_TYPE_KINEMATIC | CONSTRAINT_TYPE_SPLINEIK);
            if !chain || for_bone {
                constraint_add(&mut ours, None, kind, for_bone);
            }
        }
        assert_eq!(ours.len(), theirs.len());
        assert_eq!(constraints_active_get(&ours), Some(ours.len() - 1));
        for c in &ours {
            let want = theirs.iter().find(|t| t.name == c.name).unwrap_or_else(|| panic!("no {}", c.name));
            assert_eq!(bytes(c), bytes(want), "{} (bone: {for_bone})", c.name);
            assert_eq!(
                (c.ownspace, c.tarspace, c.enforce, c.headtail),
                (want.ownspace, want.tarspace, want.enforce, want.headtail)
            );
            // The active one differs, and the original's interface marks those without a target.
            let flag = |c: &Constraint| c.flag & !(CONSTRAINT_ACTIVE | CONSTRAINT_DISABLE);
            assert_eq!(flag(c), flag(want));
            compared += 1;
        }
        // A second one gets another name.
        let i = constraint_add(&mut ours, None, 1, for_bone).unwrap();
        assert_eq!(ours[i].name, "Child Of.001");
    }
    println!("{compared} new constraints compared");
}

/// What is animated on rigs is found through RNA, and what sets it is there. A callback that isn't
/// ported would leave a property still without a word.
#[test]
fn what_rigs_animate_can_be_set_through_the_graph() {
    const OBJECT: [&str; 12] = [
        "location",
        "rotation_euler",
        "rotation_quaternion",
        "rotation_axis_angle",
        "scale",
        "delta_location",
        "delta_rotation_euler",
        "delta_rotation_quaternion",
        "delta_scale",
        "color",
        "hide_viewport",
        "hide_render",
    ];
    const BONE: [&str; 16] = [
        "location",
        "rotation_euler",
        "rotation_quaternion",
        "rotation_axis_angle",
        "scale",
        "bbone_rollin",
        "bbone_rollout",
        "bbone_easein",
        "bbone_easeout",
        "bbone_curveinx",
        "bbone_curveinz",
        "bbone_curveoutx",
        "bbone_curveoutz",
        "bbone_scalein",
        "bbone_scaleout",
        "ik_stretch",
    ];
    // Every constraint has the first three, the others are those of some types.
    const CONSTRAINT: [&str; 11] = [
        "influence",
        "mute",
        "enabled",
        "head_tail",
        "offset",
        "offset_factor",
        "eval_time",
        "pole_angle",
        "distance",
        "rest_length",
        "bulge",
    ];
    let (mut found, mut still, mut missing) = (BTreeMap::<String, usize>::new(), Vec::new(), BTreeSet::new());
    for mode in ["constraints", "chains", "bones"] {
        let (main, graph) = evaluated(mode);
        // The ID, the path up to the property, its name, and whether it has to be there.
        let mut all: Vec<(IdRef, String, &str, bool)> = Vec::new();
        for &id in main.ids(*b"OB") {
            let Some(e) = graph.evaluated(id) else { continue };
            all.extend(OBJECT.map(|n| (id, String::new(), n, true)));
            let mut add = |of: &str, constraints: &[Constraint]| {
                for c in constraints {
                    let of = format!("{of}constraints[\"{}\"].", c.name);
                    all.extend(CONSTRAINT.iter().enumerate().map(|(i, n)| (id, of.clone(), *n, i < 3)));
                }
            };
            add("", &object_constraints(&e.data));
            let Some(rig) = EvalPose::of(e.object.data_eval.as_ref()) else { continue };
            let arm = &rig.pose.armature;
            for (i, bone) in arm.bones.iter().enumerate() {
                add(&format!("pose.bones[\"{}\"].", bone.name), &rig.pose.at(i).constraints);
            }
            for bone in &arm.bones {
                all.extend(BONE.map(|n| (id, format!("pose.bones[\"{}\"].", bone.name), n, true)));
            }
        }
        for (code, names) in [(*b"KE", ["value", "mute"]), (*b"CU", ["eval_time", "path_duration"])] {
            for &id in main.ids(code) {
                let of = if code == *b"KE" { "key_blocks[1]." } else { "" };
                all.extend(names.map(|n| (id, of.to_owned(), n, true)));
            }
        }
        for (id, of, name, has_to_be) in all {
            let path = format!("{of}{name}");
            let probe = graph.animatable(id, &path);
            let (is_found, can_set) =
                probe.as_ref().map_or((false, false), |p| (p.is_found, p.is_found && p.missing.is_empty()));
            missing.extend(probe.into_iter().flat_map(|p| p.missing));
            if can_set {
                *found.entry(name.to_owned()).or_default() += 1;
            } else if is_found || has_to_be {
                still.push(format!("{mode}: {path}"));
            }
        }
        // A bone that isn't there leads nowhere, the same on every object.
        for &id in main.ids(*b"OB") {
            if graph.evaluated(id).is_some() {
                assert!(graph.value(id, "pose.bones[\"not there\"].location").is_none(), "{mode}");
            }
        }
        missing.extend(graph.missing_callbacks());
        assert!(missing.is_empty(), "{mode}: callbacks RNA doesn't have yet: {missing:?}");
    }
    println!("can be set: {found:?}");
    assert!(still.is_empty(), "{} can't be set, first {:?}", still.len(), &still[..still.len().min(8)]);
    for name in OBJECT.iter().chain(&BONE).chain(&CONSTRAINT) {
        assert!(found.contains_key(*name), "no {name} in the files");
    }
}
