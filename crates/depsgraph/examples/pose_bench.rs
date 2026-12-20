// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the rigs of a file take per frame through the graph: the frame with animation, transforms,
//! constraints and poses, and a mesh deformed by an armature.
//!
//!     cargo run --profile bench-release -p rustblender-depsgraph --example pose_bench -- FILE.blend
//!
//! `tools/rig_reference.py -- bench OUT_DIR TAG` makes a file of 40 characters and prints the original's
//! times. Its whole frame also has what we don't do yet (bounds, the modifier stack around the
//! deforming), so the two aren't the same work. With a FILE.json.gz beside it the values are compared
//! with the original's first.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use blenkernel::bmain::Main;
use depsgraph::parts::Parts;
use depsgraph::rig::{EvalPose, armature_deformed};
use depsgraph::{Depsgraph, EvalMode};
use std::io::Read;
use std::path::Path;
use std::time::Instant;

fn graph_of(main: &Main) -> Depsgraph {
    let scene = main.curscene.unwrap();
    let layer = blenkernel::layer::view_layers(main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(main, scene, layer, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    graph.tag_on_visible_update(true);
    graph
}

fn frame(main: &mut Main, graph: &mut Depsgraph, frame: f32) {
    main.scene_frame_set(main.curscene.unwrap(), frame);
    graph.update_for_newframe(main);
}

/// Compares objects and bones with the original's: differing, compared, not the same bits.
fn check(path: &Path, reference: &Path) -> [usize; 3] {
    let mut text = String::new();
    flate2::read::GzDecoder::new(std::fs::read(reference).unwrap().as_slice()).read_to_string(&mut text).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let mut main = Main::open(path).unwrap();
    let mut graph = graph_of(&main);
    let mut count = [0; 3];
    for (f, at) in json["frames"].as_array().unwrap().iter().enumerate() {
        frame(&mut main, &mut graph, at.as_f64().unwrap() as f32);
        for (key, hex) in json["values"].as_object().unwrap() {
            let (name, bone) = key.split_once('|').map_or((key.as_str(), None), |(n, b)| (n, Some(b)));
            let e = graph.evaluated(main.find_name(&format!("OB{name}")).unwrap()).unwrap();
            let m = match bone {
                None => e.object.object_to_world,
                Some(b) => {
                    let Some(rig) = EvalPose::of(e.object.data_eval.as_ref()) else { continue };
                    let Some(i) = rig.pose.armature.find(b) else { continue };
                    rig.pose.at(i).pose_mat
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
            let at = 1.0 + ((f * 7) % 31) as f32;
            let t = Instant::now();
            run(at);
            t.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    [times[times.len() / 2], times[0]]
}

fn main() {
    let path = std::env::args().nth(1).expect("pose_bench FILE");
    let reference = Path::new(&path).with_extension("json.gz");
    if reference.exists() {
        let [differ, compared, bits] = check(path.as_ref(), &reference);
        println!("{differ} of {compared} values differ from the original's ({bits} not bit for bit)");
    }
    for threads in [1, 0] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let mut main = Main::open(path.as_ref()).unwrap();
            let mut graph = graph_of(&main);
            frame(&mut main, &mut graph, 1.0);
            let bones: usize = main
                .ids(*b"OB")
                .iter()
                .filter_map(|id| Some(EvalPose::of(graph.evaluated(*id)?.object.data_eval.as_ref())?.pose.armature.bones.len()))
                .sum();
            let [whole, whole_best] = time(300, |f| frame(&mut main, &mut graph, f));
            println!(
                "{} threads, {bones} bones: animation with transforms and poses {whole:.3} ms a frame (best {whole_best:.3})",
                rayon::current_num_threads()
            );
            let Some(ob) = main.find_name("OBDEFORM.o.0") else { return };
            let mut points = 0;
            let [deform, deform_best] = time(200, |_| points = armature_deformed(&graph, &main, ob).unwrap().len());
            println!("  {points} points deformed: {deform:.3} ms (best {deform_best:.3}), the modifier's work and the copy of the points");
        });
    }
}
