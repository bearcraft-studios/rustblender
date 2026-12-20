// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long evaluation takes, on one thread and on all:
//!
//!     cargo run --release -p blendercraft-depsgraph --example depsgraph_bench -- FILE.blend
//!
//! The same steps as `depsgraph_reference.py time` does in Blender (with `-t 1` for one thread): the least
//! and the middle time of 25 (10 for the last two), in milliseconds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::*;
use depsgraph::parts::Parts;
use depsgraph::{Depsgraph, EvalMode, ObjectIterSettings, UpdateSource, collection_sync_remap};
use dna::Object;
use std::time::Instant;

fn best(name: &str, n: usize, mut step: impl FnMut(usize) -> f64) {
    let mut times: Vec<f64> = (0..n).map(&mut step).collect();
    times.sort_by(f64::total_cmp);
    println!("  {name:<26} {:9.4} {:9.4} ms", times[0], times[n / 2]);
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn run(path: &str) {
    let t = Instant::now();
    let mut main = Main::open(path.as_ref()).unwrap();
    println!("  open {:.1} ms", ms(t));
    let scene = main.curscene.unwrap();
    let layer = blenkernel::layer::view_layers(&main, scene).next().unwrap().0;
    let mut graph = Depsgraph::new(&main, scene, layer, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    graph.tag_on_visible_update(true);
    let t = Instant::now();
    graph.relations_update(&mut main);
    let built = ms(t);
    let t = Instant::now();
    graph.update_tagged(&mut main);
    println!("  first build {built:.2} ms, first evaluation {:.2} ms, {:?}", ms(t), graph.stats());

    let mut objects: Vec<IdRef> = main.ids(*b"OB").to_vec();
    objects.sort_by_key(|id| main.id(*id).unwrap().name.clone());
    let ob = objects[1];
    let roots: Vec<IdRef> =
        objects.iter().copied().filter(|id| main.own::<Object>(*id).unwrap().parent.is_null()).collect();
    let tag = |main: &mut Main, graph: &mut Depsgraph, id: IdRef, flags: u32| {
        graph.id_tag_update(main, id, flags, UpdateSource::UserEdit);
    };
    best("frame", 25, |i| {
        let t = Instant::now();
        main.scene_frame_set(scene, (2 + i % 28) as f32);
        graph.update_for_newframe(&mut main);
        ms(t)
    });
    best("move one object", 25, |i| {
        main.modify::<Object>(ob, |ob| ob.loc[0] = 0.1 * i as f32);
        tag(&mut main, &mut graph, ob, ID_RECALC_TRANSFORM);
        let t = Instant::now();
        graph.update_tagged(&mut main);
        ms(t)
    });
    best("move all", 25, |_| {
        for id in &roots {
            tag(&mut main, &mut graph, *id, ID_RECALC_TRANSFORM);
        }
        let t = Instant::now();
        graph.update_tagged(&mut main);
        ms(t)
    });
    best("build and evaluate again", 10, |_| {
        // What the object's `hide_viewport` does.
        main.modify::<Object>(ob, |ob| ob.visibility_flag ^= OB_HIDE_VIEWPORT);
        collection_sync_remap(&mut main, &mut [&mut graph]);
        tag(&mut main, &mut graph, ob, ID_RECALC_SYNC_TO_EVAL);
        graph.tag_relations_update(&mut main);
        let t = Instant::now();
        graph.update_tagged(&mut main);
        ms(t)
    });
    best("draw list", 10, |_| {
        let t = Instant::now();
        let n = graph.object_iter(&main, ObjectIterSettings::RENDER_ENGINE).count();
        assert!(n > 0);
        ms(t)
    });
}

fn main() {
    let path = std::env::args().nth(1).expect("depsgraph_bench FILE.blend");
    for threads in [1, 0] {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap();
        println!("{} threads", pool.current_num_threads());
        pool.install(|| run(&path));
    }
}
