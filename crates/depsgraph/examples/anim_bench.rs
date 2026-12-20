// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long the animation of a file takes per frame through the graph, on one thread and on all.
//!
//!     cargo run --profile bench-release -p rustblender-depsgraph --example anim_bench -- FILE.blend
//!
//! With a FILE.json beside it (`rig` writes one) the values are compared with the original's first.
//! `tools/anim_reference.py rig` makes a rig of 1,000 bones with 100,000 keys and prints the
//! original's times. There a frame is the animation evaluated, written to the evaluated copy and
//! back to the original data; here it is a frame of the graph (`update_for_newframe`), which
//! evaluates everything else the file has as well.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use blenkernel::anim_enums::ADT_NLA_EVAL_OFF;
use blenkernel::bmain::{IdRef, Main};
use depsgraph::anim::{read_actions, read_animdata};
use depsgraph::parts::Parts;
use depsgraph::{Depsgraph, EvalMode};
use std::path::Path;
use std::time::Instant;

/// A graph that is ready to be evaluated.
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

/// Compares the bones' values with those of the original: differing, compared, not the same bits.
fn check(path: &Path, json: &Path) -> [usize; 3] {
    let json: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(json).unwrap()).unwrap();
    let mut main = Main::open(path).unwrap();
    let mut graph = graph_of(&main);
    let rig = main.find_name("OBRig").unwrap();
    let mut count = [0; 3];
    for (at, row) in json["frames"].as_array().unwrap().iter().zip(json["values"].as_array().unwrap()) {
        frame(&mut main, &mut graph, at.as_f64().unwrap() as f32);
        for (channel, hex) in ["location", "rotation_quaternion", "scale"].iter().zip(row.as_array().unwrap()) {
            let hex = hex.as_str().unwrap();
            let length = if *channel == "rotation_quaternion" { 4 } else { 3 };
            let word = |i: usize| u32::from_str_radix(&hex[i * 8..i * 8 + 8], 16).unwrap().swap_bytes();
            for i in 0..hex.len() / 8 {
                let path = format!("pose.bones[\"Bone.{:04}\"].{channel}", i / length);
                let (got, want) = (graph.value(rig, &path).unwrap()[i % length], f32::from_bits(word(i)));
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
    let json = Path::new(&path).with_extension("json");
    if json.exists() {
        let [differ, compared, bits] = check(path.as_ref(), &json);
        println!("{differ} of {compared} values differ from the original's ({bits} not bit for bit)");
    }
    for threads in [1, 0] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        pool.install(|| {
            let t = Instant::now();
            let mut main = Main::open(path.as_ref()).unwrap();
            let opened = t.elapsed();
            let t = Instant::now();
            let actions = read_actions(&main);
            let ids: Vec<IdRef> = main.all_ids().map(|(id, _)| id).collect();
            // The NLA isn't looked at when it is switched off in the file.
            let nla = ids
                .iter()
                .filter_map(|id| read_animdata(&main.id(*id)?.data))
                .any(|a| !a.nla.tracks.is_empty() && a.flag & ADT_NLA_EVAL_OFF == 0);
            let curves: usize = actions.0.values().map(|a| a.fcurves_all().count()).sum();
            let keys: usize = actions.0.values().flat_map(|a| a.fcurves_all()).map(|f| f.bezt.len()).sum();
            let mut graph = graph_of(&main);
            let read = t.elapsed();
            let t = Instant::now();
            frame(&mut main, &mut graph, 1.0);
            let first = t.elapsed();
            let mut times: Vec<f64> = (0..600)
                .map(|f| {
                    let at = 1.0 + ((f * 7) % 240) as f32;
                    let t = Instant::now();
                    frame(&mut main, &mut graph, at);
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
