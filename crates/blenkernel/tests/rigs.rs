// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rigs posed as the original poses them: every constraint with its options drawn by chance, stacks
//! of them, inverse kinematics, bones along curves, parents, drivers that read bones, bendy bones
//! and deformed meshes (`tests/data/v503_{constraints,chains,bones}.blend` and `.json.gz`, made by
//! `tools/rig_reference.py` in Blender 5.3.1). Prints the number of differing values by feature.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use blenkernel::anim_dna::AnimScene;
use blenkernel::armature_deform::ArmatureDeform;
use blenkernel::constraint::{Constraint, ConstraintData};
use blenkernel::id_read::IdReader;
use blenkernel::key::KeyOwner;
use blenkernel::object_eval::{EvalMesh, EvalObject};
use blenlib::Float4x4;
use blenloader::BlendFile;
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

fn floats(s: &str) -> Vec<f32> {
    let nibble = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    let bytes: Vec<u8> = s.as_bytes().chunks(2).map(|c| nibble(c[0]) << 4 | nibble(c[1])).collect();
    bytes.chunks(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect()
}

/// Three rows of each column, as the reference has them.
fn rows(m: &Float4x4) -> Vec<f32> {
    m.0.iter().flat_map(|c| [c[0], c[1], c[2]]).collect()
}

#[derive(Default, Clone)]
struct Count {
    differ: usize,
    compared: usize,
    bits: usize,
    worst: f32,
    first: String,
}

/// Differing numbers by feature. They come in threes (axes and places); one differs when it is off by
/// more than 1e-5 of the length of its three, or of 1 for places and points.
#[derive(Default)]
struct Counts(BTreeMap<String, Count>);

impl Counts {
    fn add(&mut self, feature: &str, what: &str, got: &[f32], want: &[f32], is_matrix: bool) {
        assert_eq!(got.len(), want.len(), "{what}");
        let c = self.0.entry(feature.to_owned()).or_default();
        for (t, (a, b)) in got.chunks(3).zip(want.chunks(3)).enumerate() {
            let len = b.iter().map(|x| x * x).sum::<f32>().sqrt();
            let size = if is_matrix && t % 4 != 3 { len } else { len.max(1.0) };
            for (a, b) in a.iter().zip(b) {
                c.compared += 1;
                if a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan() {
                    continue;
                }
                c.bits += 1;
                let off = (a - b).abs() / size;
                if !off.is_nan() {
                    c.worst = c.worst.max(off);
                }
                if off.is_nan() || off > 1e-5 {
                    c.differ += 1;
                    if std::env::var_os("RIGS_VERBOSE").is_some() {
                        println!("    {what} [{t}]: {a} instead of {b}");
                    }
                    if c.first.is_empty() {
                        c.first = format!("{what} [{t}]: {a} instead of {b}");
                    }
                }
            }
        }
    }

    /// Prints the counts; the number that differ in all, without the unsettled.
    fn print(&self, title: &str) -> usize {
        println!("{title}:");
        for (feature, c) in &self.0 {
            println!(
                "  {feature}: {} of {} differ ({} not bit for bit, off by {:.1e} at most){}",
                c.differ,
                c.compared,
                c.bits,
                c.worst,
                if c.first.is_empty() { String::new() } else { format!(", first {}", c.first) }
            );
        }
        self.0.iter().filter(|(k, _)| *k != UNSETTLED).map(|(_, c)| c.differ).sum()
    }
}

struct Reference {
    frames: Vec<f32>,
    /// For each name its values at one frame after another.
    values: BTreeMap<String, Vec<f32>>,
    /// The frames at which a value of the original moves when only the last bits of its input do.
    unsettled: BTreeMap<String, Vec<usize>>,
}

/// The line the unsettled values are counted in. They are compared, but nothing is asked of them.
const UNSETTLED: &str = "unsettled in the original itself";

fn reference(mode: &str) -> Reference {
    let gz = std::fs::read(data(&format!("v503_{mode}.json.gz"))).unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(gz.as_slice()).read_to_string(&mut text).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();
    let frames = json["frames"].as_array().unwrap().iter().map(|f| f.as_f64().unwrap() as f32).collect();
    let values = json["values"].as_object().unwrap();
    let numbers = |v: &Value| v.as_array().unwrap().iter().map(|f| f.as_u64().unwrap() as usize).collect();
    Reference {
        frames,
        values: values.iter().map(|(k, v)| (k.clone(), floats(v.as_str().unwrap()))).collect(),
        unsettled: json["unsettled"]
            .as_object()
            .map(|u| u.iter().map(|(k, v)| (k.clone(), numbers(v))).collect())
            .unwrap_or_default(),
    }
}

/// The vertices of a mesh after its Armature modifier.
fn deformed(file: &BlendFile, scene: &AnimScene<'_>, ob: &EvalObject<'_>) -> Vec<f32> {
    let r = IdReader::new(file.block(ob.ob.block).unwrap());
    let d = file.block(ob.ob.block).unwrap().typed_first::<dna::Object>().unwrap();
    let (_, m) = r.list::<dna::ArmatureModifierData>(d.modifiers).remove(0);
    let mesh = EvalMesh::read(r.block(ob.data).unwrap()).unwrap();
    let arm = scene.objects.get(m.object).unwrap();
    let deform = ArmatureDeform::new(
        arm.posed().unwrap(),
        &arm.object_to_world,
        &ob.world_to_object,
        &mesh.vertex_groups,
        m.deformflag,
        &dna::str_of(&m.defgrp_name),
    );
    let mut coords = mesh.mesh.positions.to_vec();
    deform.deform_coords(&mut coords, None, None, Some(&mesh.deform_verts));
    coords.into_iter().flatten().collect()
}

/// The vertices of a mesh with its shape keys.
fn shaped(file: &BlendFile, scene: &AnimScene<'_>, ob: &EvalObject<'_>) -> Vec<f32> {
    let r = IdReader::new(file.block(ob.ob.block).unwrap());
    let block = r.block(ob.data).unwrap();
    let mesh = EvalMesh::read(block).unwrap();
    let key = &scene.objects.keys[&block.typed_first::<dna::Mesh>().unwrap().key];
    let owner = KeyOwner {
        elements: mesh.mesh.positions.len(),
        vertex_groups: &mesh.vertex_groups,
        deform_verts: Some(&mesh.deform_verts),
        only: ob.shape_only,
    };
    key.evaluate(&owner, None).unwrap().into_iter().flatten().collect()
}

/// Evaluates a file at the frames of its reference and compares everything in it.
fn compare(mode: &str, feature: impl Fn(&str, &str) -> String) -> Counts {
    let file = BlendFile::open(data(&format!("v503_{mode}.blend"))).unwrap();
    let Reference { frames, values, unsettled } = reference(mode);
    let mut scene = AnimScene::read(&file, makesrna::blender_rna()).unwrap();
    let mut counts = Counts::default();
    for (f, &frame) in frames.iter().enumerate() {
        scene.evaluate(frame);
        for (key, want) in &values {
            let length = want.len() / frames.len();
            let want = &want[f * length..(f + 1) * length];
            let mut parts = key.split('|');
            let (name, bone, part) = (parts.next().unwrap(), parts.next(), parts.next());
            let ob = scene.object_named(name).unwrap_or_else(|| panic!("no {name}"));
            let what = format!("{key} at {frame}");
            let feature = match unsettled.get(key) {
                Some(at) if at.contains(&f) => UNSETTLED.to_owned(),
                _ => feature(name, bone.unwrap_or("")),
            };
            let Some(bone) = bone else {
                counts.add(&feature, &what, &rows(&ob.object_to_world), want, true);
                continue;
            };
            if bone == "vertices" {
                let (feature, got) = if name.starts_with("SHAPE") {
                    ("shape keys", shaped(&file, &scene, ob))
                } else {
                    ("vertices", deformed(&file, &scene, ob))
                };
                counts.add(feature, &what, &got, want, false);
                continue;
            }
            let (arm, pose) = ob.posed().unwrap();
            let c = pose.at(arm.find(bone).unwrap());
            if part.is_none() {
                counts.add(&feature, &what, &rows(&c.pose_mat), want, true);
                continue;
            }
            let cache = c.bbone.as_ref().unwrap();
            let got: Vec<f32> = cache.pose_mats.iter().chain(&cache.rest_mats).flat_map(rows).collect();
            counts.add("segments", &what, &got, want, true);
        }
    }
    println!("callbacks RNA doesn't have yet: {:?}", scene.missing_callbacks());
    counts
}

#[test]
fn constraints_as_in_the_original() {
    let counts = compare("constraints", |name, bone| match name.split_once(".o.") {
        Some((kind, _)) => format!("{kind}, objects"),
        None if bone.starts_with("own") || bone.starts_with("end") => format!("{name}, bones"),
        None => "targets".to_owned(),
    });
    assert_eq!(counts.print("constraints"), 0);
}

#[test]
fn chains_parents_and_drivers_as_in_the_original() {
    let counts = compare("chains", |name, bone| match name.split_once(".o.") {
        Some((kind, _)) => kind.to_owned(),
        None if bone.is_empty() => "targets".to_owned(),
        None => name.to_owned(),
    });
    assert_eq!(counts.print("chains"), 0);
}

/// New constraints have the settings, names and spaces the original gives them.
#[test]
fn new_constraints_as_in_the_original() {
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

    let file = BlendFile::open(data("v503_bones.blend")).unwrap();
    let scene = AnimScene::read(&file, makesrna::blender_rna()).unwrap();
    let ob = scene.object_named("NEW").unwrap();
    let pose = &ob.pose.as_ref().unwrap().channels[0].constraints;
    let mut compared = 0;
    for (theirs, for_bone) in [(&ob.constraints, false), (pose, true)] {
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

#[test]
fn bones_and_deformed_meshes_as_in_the_original() {
    let counts = compare("bones", |name, bone| match bone {
        _ if name.starts_with("SHAPE.") => "paths with shape keys".to_owned(),
        "" => "objects".to_owned(),
        _ => name.to_owned(),
    });
    assert_eq!(counts.print("bones"), 0);
}

/// What is animated on rigs is found through RNA, and what sets it is there. A callback that isn't
/// ported would leave a property still without a word.
#[test]
fn what_rigs_animate_can_be_set() {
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
    let (mut found, mut still) = (BTreeMap::<String, usize>::new(), Vec::new());
    for mode in ["constraints", "chains", "bones"] {
        let file = BlendFile::open(data(&format!("v503_{mode}.blend"))).unwrap();
        let mut scene = AnimScene::read(&file, makesrna::blender_rna()).unwrap();
        // The ID, the path up to the property, its name, and whether it has to be there.
        let mut all: Vec<(dna::Ptr, String, &str, bool)> = Vec::new();
        for (id, ob) in &scene.objects.map {
            all.extend(OBJECT.map(|n| (*id, String::new(), n, true)));
            let mut add = |of: &str, constraints: &[blenkernel::constraint::Constraint]| {
                for c in constraints {
                    let of = format!("{of}constraints[\"{}\"].", c.name);
                    all.extend(CONSTRAINT.iter().enumerate().map(|(i, n)| (*id, of.clone(), *n, i < 3)));
                }
            };
            add("", &ob.constraints);
            let Some((arm, pose)) = ob.posed() else { continue };
            for (bone, c) in arm.bones.iter().zip(&pose.channels) {
                add(&format!("pose.bones[\"{}\"].", bone.name), &c.constraints);
            }
            for bone in &arm.bones {
                all.extend(BONE.map(|n| (*id, format!("pose.bones[\"{}\"].", bone.name), n, true)));
            }
        }
        for (id, i) in &scene.ids {
            match i.id.name.get(..2) {
                Some("KE") => all.extend(["value", "mute"].map(|n| (*id, "key_blocks[1].".to_owned(), n, true))),
                Some("CU") => all.extend(["eval_time", "path_duration"].map(|n| (*id, String::new(), n, true))),
                _ => {}
            }
        }
        for (id, of, name, has_to_be) in all {
            let path = format!("{of}{name}");
            let there = scene.value(id, &path).is_some();
            let props = &scene.ids[&id].props;
            if props.find(&path).is_some_and(|p| props.is_writable(p)) {
                *found.entry(name.to_owned()).or_default() += 1;
            } else if there || has_to_be {
                still.push(format!("{mode}: {path}"));
            }
        }
        // A bone that isn't there leads nowhere, the same on every object.
        let objects: Vec<dna::Ptr> = scene.objects.map.keys().copied().collect();
        for id in objects {
            assert!(scene.value(id, "pose.bones[\"not there\"].location").is_none(), "{mode}");
        }
        assert_eq!(scene.missing_callbacks(), Vec::<String>::new(), "{mode}");
    }
    println!("can be set: {found:?}");
    assert!(still.is_empty(), "{} can't be set, first {:?}", still.len(), &still[..still.len().min(8)]);
    for name in OBJECT.iter().chain(&BONE).chain(&CONSTRAINT) {
        assert!(found.contains_key(*name), "no {name} in the files");
    }
}
