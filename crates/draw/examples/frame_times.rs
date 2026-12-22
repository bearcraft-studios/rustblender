// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Times the 3D view of a file, off screen, for `tools/blender_view_times.py`'s times of the
//! original to be held against: the same view, turned by the same half degree every frame.
//!
//!     cargo run --release -p rustblender-draw --example frame_times -- FILE [WIDTH HEIGHT [FRAMES [MODE,... [LINES]]]]
//!
//! Prints the extraction of the meshes with one thread and with all, then for each mode the first
//! frame, the middle one of the rest with one sample (the view moves), the processor's part of it,
//! and what a view at rest takes to gather its eight samples. Overlays are on. LINES is how many
//! lines of hair or wires are drawn as quads at most.

use blenkernel::DisplayScene;
use blenkernel::bmain::Main;
use blenkernel::view3d::{saved_view, shading_flag};
use blenlib::math_rotation::axis_angle_to_mat3;
use blenloader::BlendFile;
use draw::engine::{Offscreen, extract_scene, wait_idle};
use draw::engines::overlay::overlay_private::overlay_flag;
use draw::engines::workbench::shading_flag::XRAY;
use draw::intern::draw_cache_extract::{MeshBatchRequest, extract_meshes, read_meshes};
use draw::intern::draw_context::draw_type;
use draw::{FrameSettings, Gpu, GpuScene, Renderer};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

fn median(v: &mut [f64]) -> (f64, f64, f64) {
    v.sort_by(f64::total_cmp);
    let at = |i: usize| v.get(i).copied().unwrap_or(f64::NAN);
    (at(v.len() / 2), at(0), at(v.len().saturating_sub(1)))
}

fn main() -> Result<(), String> {
    env_logger::init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(path) = args.first() else { return Err("usage: FILE [WIDTH HEIGHT [FRAMES [MODE,...]]]".into()) };
    let number = |i: usize, d: u32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
    let (w, h, frames) = (number(1, 1574), number(2, 954), number(3, 30));
    let modes = args.get(4).cloned().unwrap_or_else(|| "solid,cavity,shadow,xray,wires,wire".into());

    let file = Arc::new(BlendFile::open(path).map_err(|e| e.to_string())?);
    let main = Main::from_file(&file).map_err(|e| e.to_string())?;
    let scene = DisplayScene::read(&file).with_originals(&file, &main);
    let pool = rayon::ThreadPoolBuilder::new().num_threads(1).build().map_err(|e| e.to_string())?;
    let mut one = (0..3)
        .map(|_| {
            let t = Instant::now();
            let _ = pool.install(|| extract_scene(&file, &scene));
            ms(t)
        })
        .collect::<Vec<_>>();
    let mut all = (0..3)
        .map(|_| {
            let t = Instant::now();
            let _ = extract_scene(&file, &scene);
            ms(t)
        })
        .collect::<Vec<_>>();
    println!("extraction: {:.1} ms with one thread, {:.1} ms with all", median(&mut one).0, median(&mut all).0);

    let shadows = MeshBatchRequest { materials: 1, edge_detection: true, ..MeshBatchRequest::default() };
    let wanted: Vec<_> = scene.meshes().into_iter().map(|m| (m, shadows)).collect();
    let meshes = read_meshes(&file, &wanted);
    let edges = || extract_meshes(&file, &meshes).iter().map(|(_, _, d)| d.timings.adjacency).sum::<Duration>();
    println!("edges for shadows, all meshes one after the other: {:?} with one thread", pool.install(edges));
    if let [_, _] = meshes.as_slice() {
        println!("edges for shadows: {:?} with all threads", edges());
    }

    let view = saved_view(&file, |ob| scene.object_world(ob)).ok_or("the file has no 3D view")?;
    let gpu = Gpu::headless()?;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut renderer = Renderer::new(&gpu, format);
    let target = Offscreen::new(&gpu, w, h, format);
    let t = Instant::now();
    let mut gpu_scene = GpuScene::build(&gpu, &file, &scene)?;
    println!("{}; {w}x{h}; scene built in {:.1} ms", gpu.describe(), ms(t));
    gpu_scene.quad_lines_max = number(5, gpu_scene.quad_lines_max);
    let mut turn = 0;
    for (i, mode) in modes.split(',').enumerate() {
        let mut shading = view.shading.clone();
        shading.flag &= !(shading_flag::CAVITY | shading_flag::SHADOW | XRAY);
        shading.flag |= match mode {
            "cavity" => shading_flag::CAVITY,
            "shadow" => shading_flag::SHADOW,
            "xray" => XRAY,
            _ => 0,
        };
        // Wires over the surfaces, or nothing but wires.
        let kind = if mode == "wire" { draw_type::WIRE } else { draw_type::SOLID };
        (gpu_scene.view_shading.shading_type, gpu_scene.overlay.shading_type) = (kind, kind);
        gpu_scene.overlay.flag &= !overlay_flag::WIREFRAMES;
        if mode == "wires" {
            gpu_scene.overlay.flag |= overlay_flag::WIREFRAMES;
        }
        let mut merged = draw::engine::merged_shading(&gpu_scene.view_shading, &shading);
        // Screen and world both.
        merged.cavity_type = 2;
        gpu_scene.view_shading.cavity_type = 2;
        let draw = |renderer: &mut Renderer, gpu_scene: &GpuScene, turned: u32| -> Result<(f64, f64), String> {
            let spin = axis_angle_to_mat3([0.0, 0.0, 1.0], (0.5 * turned as f32).to_radians()).to_4x4();
            let frame = FrameSettings {
                view_shading: None,
                view_overlays: None,
                viewmat: view.viewmat.mul(&spin),
                winmat: view.winmat(w, h),
                is_persp: !view.params.is_ortho,
                clip_end: view.params.clip_end,
                shading: shading.clone(),
                overlays: true,
                background: Some(FrameSettings::theme_background()),
            };
            let t = Instant::now();
            renderer.render(&gpu, gpu_scene, &frame, &target.view, w, h);
            let cpu = ms(t);
            wait_idle(&gpu)?;
            Ok((ms(t), cpu))
        };
        let t = Instant::now();
        gpu_scene.ensure(&gpu, &file, &scene, &[&merged])?;
        let ensured = ms(t);
        let first = draw(&mut renderer, &gpu_scene, turn)?.0 + ensured;
        let (mut whole, mut cpu) = (Vec::new(), Vec::new());
        for _ in 0..frames {
            turn += 1;
            let (a, b) = draw(&mut renderer, &gpu_scene, turn)?;
            whole.push(a);
            cpu.push(b);
        }
        // At rest: from the first sample to the last.
        let mut rest = Vec::new();
        for _ in 0..(frames / 5).max(3) {
            turn += 1;
            let t = Instant::now();
            draw(&mut renderer, &gpu_scene, turn)?;
            while renderer.needs_redraw() {
                draw(&mut renderer, &gpu_scene, turn)?;
            }
            rest.push(ms(t));
        }
        let (m, lo, hi) = median(&mut whole);
        println!(
            "{mode:<8} first {first:>8.2} ms, moving {m:>7.2} ms ({lo:.2}-{hi:.2}), processor {:>6.2} ms, 8 samples {:>7.2} ms",
            median(&mut cpu).0,
            median(&mut rest).0
        );
        if i == 0 {
            let s = gpu_scene.stats;
            println!(
                "         {} objects, {} meshes, {} vertices, {} triangles",
                s.objects, s.meshes, s.vertices, s.triangles
            );
        }
    }
    Ok(())
}
