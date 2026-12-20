// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the animation of a file takes per frame, on one thread and on all.
//!
//!     cargo run --profile bench-release -p blendercraft-blenkernel --example anim_bench -- FILE.blend
//!
//! With a FILE.json beside it (`rig` writes one) the values are compared with the original's first.
//! `tools/anim_reference.py rig` makes a rig of 1,000 bones with 100,000 keys and prints the
//! original's times. There a frame is the animation evaluated, written to the evaluated copy and
//! back to the original data; what else a frame takes is measured without the animation.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use blenkernel::anim_dna::AnimScene;
use blenkernel::anim_enums::ADT_NLA_EVAL_OFF;
use std::time::Instant;

/// Compares the bones' values with those of the original: differing, compared, not the same bits.
fn check(file: &blenloader::BlendFile, path: &std::path::Path) -> [usize; 3] {
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let mut scene = AnimScene::read(file, makesrna::blender_rna()).unwrap();
    let mut count = [0; 3];
    for (frame, row) in json["frames"].as_array().unwrap().iter().zip(json["values"].as_array().unwrap()) {
        scene.evaluate(frame.as_f64().unwrap() as f32);
        let rig = scene.find("OBRig").unwrap();
        for (channel, hex) in ["location", "rotation_quaternion", "scale"].iter().zip(row.as_array().unwrap()) {
            let hex = hex.as_str().unwrap();
            let length = if *channel == "rotation_quaternion" { 4 } else { 3 };
            let word = |i: usize| u32::from_str_radix(&hex[i * 8..i * 8 + 8], 16).unwrap().swap_bytes();
            for i in 0..hex.len() / 8 {
                let path = format!("pose.bones[\"Bone.{:04}\"].{channel}", i / length);
                let (got, want) = (scene.value(rig, &path).unwrap()[i % length], f32::from_bits(word(i)));
                count[0] += usize::from((got - want).abs() > 1e-5 * want.abs().max(1e-3));
                count[1] += 1;
                count[2] += usize::from(got.to_bits() != want.to_bits());
            }
        }
    }
    count
}

fn main() {
    let path = std::env::args().nth(1).expect("anim_bench FILE");
    let t = Instant::now();
    let file = blenloader::BlendFile::open(&path).unwrap();
    let opened = t.elapsed();
    let json = std::path::Path::new(&path).with_extension("json");
    if json.exists() {
        let [differ, compared, bits] = check(&file, &json);
        println!("{differ} of {compared} values differ from the original's ({bits} not bit for bit)");
    }
    for threads in [1, 0] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let t = Instant::now();
            let mut scene = AnimScene::read(&file, makesrna::blender_rna()).unwrap();
            let read = t.elapsed();
            // The NLA isn't looked at when it is switched off in the file.
            let nla = scene.ids.values().any(|i| !i.adt.nla.tracks.is_empty() && i.adt.flag & ADT_NLA_EVAL_OFF == 0);
            let curves: usize = scene.actions.0.values().map(|a| a.fcurves_all().count()).sum();
            let keys: usize = scene.actions.0.values().flat_map(|a| a.fcurves_all()).map(|f| f.bezt.len()).sum();
            let t = Instant::now();
            scene.evaluate(1.0);
            let first = t.elapsed();
            let mut times: Vec<f64> = (0..600)
                .map(|f| {
                    let frame = 1.0 + ((f * 7) % 240) as f32;
                    let t = Instant::now();
                    scene.evaluate(frame);
                    t.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(f64::total_cmp);
            println!(
                "{} threads: {curves} F-Curves, {keys} keys{}: {:.3} ms a frame (best {:.3}), the first {:.3}; \
                 read in {:.1} ms, the file opened in {:.1} ms",
                rayon::current_num_threads(),
                if nla { ", NLA" } else { "" },
                times[times.len() / 2],
                times[0],
                first.as_secs_f64() * 1000.0,
                read.as_secs_f64() * 1000.0,
                opened.as_secs_f64() * 1000.0,
            );
        });
    }
}
