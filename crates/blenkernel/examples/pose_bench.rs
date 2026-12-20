// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the rigs of a file take per frame: the animation alone, with transforms, constraints and
//! poses, and with a mesh deformed by an armature.
//!
//!     cargo run --profile bench-release -p blendercraft-blenkernel --example pose_bench -- FILE.blend
//!
//! `tools/rig_reference.py -- bench OUT_DIR TAG` makes a file of 40 characters and prints the original's
//! times. Its whole frame also has what we don't do yet (the copies of the data for the evaluated
//! scene, bounds, the modifier stack around the deforming), so the two aren't the same work. With a
//! FILE.json.gz beside it the values are compared with the original's first.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use blenkernel::anim_dna::AnimScene;
use blenkernel::armature_deform::ArmatureDeform;
use blenkernel::id_read::IdReader;
use blenkernel::object_eval::EvalMesh;
use blenloader::BlendFile;
use std::io::Read;
use std::path::Path;
use std::time::Instant;

/// Compares objects and bones with the original's: differing, compared, not the same bits.
fn check(file: &BlendFile, path: &Path) -> [usize; 3] {
    let mut text = String::new();
    flate2::read::GzDecoder::new(std::fs::read(path).unwrap().as_slice()).read_to_string(&mut text).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let frames = json["frames"].as_array().unwrap();
    let mut scene = AnimScene::read(file, makesrna::blender_rna()).unwrap();
    let mut count = [0; 3];
    for (f, frame) in frames.iter().enumerate() {
        scene.evaluate(frame.as_f64().unwrap() as f32);
        for (key, hex) in json["values"].as_object().unwrap() {
            let (name, bone) = key.split_once('|').map_or((key.as_str(), None), |(n, b)| (n, Some(b)));
            let ob = scene.object_named(name).unwrap();
            let m = match bone {
                None => ob.object_to_world,
                Some(b) => {
                    let Some((arm, pose)) = ob.posed() else { continue };
                    let Some(i) = arm.find(b) else { continue };
                    pose.at(i).pose_mat
                }
            };
            let hex = hex.as_str().unwrap();
            let word = |i: usize| u32::from_str_radix(&hex[i * 8..i * 8 + 8], 16).unwrap().swap_bytes();
            for (i, got) in m.0.iter().flat_map(|c| [c[0], c[1], c[2]]).enumerate() {
                let want = f32::from_bits(word(f * 12 + i));
                count[0] += usize::from((got - want).abs() > 1e-5 * want.abs().max(1.0));
                count[1] += 1;
                count[2] += usize::from(got.to_bits() != want.to_bits());
            }
        }
    }
    count
}

/// Middle and best of many frames, in milliseconds.
fn time(n: usize, mut run: impl FnMut(f32)) -> [f64; 2] {
    let mut times: Vec<f64> = (0..n)
        .map(|f| {
            let frame = 1.0 + ((f * 7) % 31) as f32;
            let t = Instant::now();
            run(frame);
            t.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    [times[times.len() / 2], times[0]]
}

fn main() {
    let path = std::env::args().nth(1).expect("pose_bench FILE");
    let file = BlendFile::open(&path).unwrap();
    let reference = Path::new(&path).with_extension("json.gz");
    if reference.exists() {
        let [differ, compared, bits] = check(&file, &reference);
        println!("{differ} of {compared} values differ from the original's ({bits} not bit for bit)");
    }
    for threads in [1, 0] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let mut scene = AnimScene::read(&file, makesrna::blender_rna()).unwrap();
            scene.evaluate(1.0);
            let bones: usize = scene.objects.map.values().filter_map(|o| Some(o.posed()?.0.bones.len())).sum();
            let [animation, animation_best] = time(300, |f| scene.evaluate_animation(f));
            let [whole, whole_best] = time(300, |f| scene.evaluate(f));
            println!(
                "{} threads, {bones} bones: animation {animation:.3} ms a frame (best {animation_best:.3}), \
                 with transforms and poses {whole:.3} (best {whole_best:.3})",
                rayon::current_num_threads()
            );
            let Some(ob) = scene.object_named("DEFORM.o.0") else { return };
            let block = file.block(ob.ob.block).unwrap();
            let r = IdReader::new(block);
            let d = block.typed_first::<dna::Object>().unwrap();
            let (_, m) = r.list::<dna::ArmatureModifierData>(d.modifiers).remove(0);
            let mesh = EvalMesh::read(r.block(ob.data).unwrap()).unwrap();
            let arm = scene.objects.get(m.object).unwrap();
            let mut coords = mesh.mesh.positions.to_vec();
            let [deform, deform_best] = time(200, |_| {
                coords.copy_from_slice(&mesh.mesh.positions);
                let deform = ArmatureDeform::new(
                    arm.posed().unwrap(),
                    &arm.object_to_world,
                    &ob.world_to_object,
                    &mesh.vertex_groups,
                    m.deformflag,
                    "",
                );
                deform.deform_coords(&mut coords, None, None, Some(&mesh.deform_verts));
            });
            println!("  {} points deformed: {deform:.3} ms (best {deform_best:.3})", coords.len());
        });
    }
}
