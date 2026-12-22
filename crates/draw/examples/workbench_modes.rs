// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Draws the files `tools/workbench_reference.py --save-modes` made, and counts how far each is
//! from the original's picture of it (`MODE.f32` beside `MODE.blend`).
//!
//!     cargo run --release -p rustblender-draw --example workbench_modes -- DIR WIDTH HEIGHT [MODE,...]
//!
//! With `--viewport`, the files `tools/viewport_reference.py` made, drawn as their 3D views are.
//!
//! Writes ours as `MODE.ours.f32` (scene linear RGBA floats, top row first). Colours are compared
//! as the 8-bit sRGB values a viewer sees.

use blenkernel::DisplayScene;
use blenkernel::bmain::Main;
use blenkernel::view3d;
use blenloader::BlendFile;
use draw::engine::merged_shading;
use draw::engines::workbench::DrawInput;
use draw::{Gpu, GpuScene, Renderer};
use std::path::Path;
use std::sync::Arc;

/// Linear to 8-bit sRGB.
fn srgb8(v: f32) -> i32 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5) as i32
}

struct Difference {
    /// Pixels with any channel off by more than 0, 1, 8 and 32 of 255.
    over: [usize; 4],
    mean: f64,
    max: i32,
}

fn compare(ours: &[[f32; 4]], theirs: &[[f32; 4]]) -> Difference {
    let mut d = Difference { over: [0; 4], mean: 0.0, max: 0 };
    for (a, b) in ours.iter().zip(theirs) {
        let mut worst = 0;
        for (x, y) in a.iter().zip(b).take(3) {
            let off = (srgb8(*x) - srgb8(*y)).abs();
            worst = worst.max(off);
            d.mean += f64::from(off);
        }
        worst = worst.max(((a[3] - b[3]).abs() * 255.0) as i32);
        for (n, limit) in d.over.iter_mut().zip([0, 1, 8, 32]) {
            *n += usize::from(worst > limit);
        }
        d.max = d.max.max(worst);
    }
    d.mean /= ours.len().max(1) as f64 * 3.0;
    d
}

/// Draws the 3D view of a file, top row first.
fn viewport(gpu: &Gpu, renderer: &mut Renderer, path: &Path, size: (u32, u32)) -> Result<Vec<[f32; 4]>, String> {
    let file = Arc::new(BlendFile::open(path).map_err(|e| e.to_string())?);
    let main = Main::from_file(&file).map_err(|e| e.to_string())?;
    let scene = DisplayScene::read(&file).with_originals(&file, &main);
    let view = view3d::saved_view(&file, |ob| scene.object_world(ob)).ok_or("no 3D view")?;
    let gpu_scene = GpuScene::build(gpu, &file, &scene)?;
    let input = DrawInput {
        viewmat: view.viewmat,
        winmat: view.winmat(size.0, size.1),
        size,
        view_shading: Some(merged_shading(&gpu_scene.view_shading, &view.shading)),
        display: gpu_scene.display.clone(),
        world_color: scene.world_color,
        film_transparent: false,
        is_scene_render: false,
        camera: None,
        clip_planes: Vec::new(),
        viewport_aa: 8,
        is_navigating: false,
        pixelsize: 1.0,
        scene_update: gpu_scene.update(),
    };
    let mut pixels = renderer.viewport_linear(&gpu_scene, &input)?;
    // The background is the overlays' to draw.
    const WORLD: i64 = 1;
    let background = if view.shading.background_type == WORLD {
        scene.world_color.unwrap_or_default()
    } else {
        view.shading.background_color
    };
    for p in &mut pixels {
        let [r, g, b, a] = p;
        for (c, back) in [r, g, b].into_iter().zip(background) {
            *c += (1.0 - *a) * back;
        }
        *a = 1.0;
    }
    Ok(pixels.chunks_exact(size.0 as usize).rev().flatten().copied().collect())
}

/// Draws the render of a file through its camera, top row first.
fn render(gpu: &Gpu, renderer: &mut Renderer, path: &Path, size: (u32, u32)) -> Result<Vec<[f32; 4]>, String> {
    let file = Arc::new(BlendFile::open(path).map_err(|e| e.to_string())?);
    let main = Main::from_file(&file).map_err(|e| e.to_string())?;
    let scene = DisplayScene::read(&file).with_originals(&file, &main);
    let (block, (world, data)) =
        scene.scene.and_then(|s| file.block(s)).zip(scene.camera).ok_or("no scene with a camera")?;
    let view = view3d::camera_view(&file, block, world, data);
    let gpu_scene = GpuScene::build(gpu, &file, &scene)?;
    let input = DrawInput {
        viewmat: view.viewmat,
        winmat: view.winmat(size.0, size.1),
        size,
        view_shading: None,
        display: gpu_scene.display.clone(),
        world_color: scene.world_color,
        film_transparent: gpu_scene.film_transparent,
        is_scene_render: true,
        camera: gpu_scene.camera_dof,
        clip_planes: Vec::new(),
        viewport_aa: 0,
        is_navigating: false,
        pixelsize: 1.0,
        scene_update: gpu_scene.update(),
    };
    let pixels = renderer.render_linear(&gpu_scene, &input)?;
    Ok(pixels.chunks_exact(size.0 as usize).rev().flatten().copied().collect())
}

fn main() -> Result<(), String> {
    env_logger::init();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let as_viewport = args.iter().any(|a| a == "--viewport");
    args.retain(|a| a != "--viewport");
    let [dir, w, h, rest @ ..] = &args[..] else { return Err("usage: DIR WIDTH HEIGHT [MODE,...]".into()) };
    let size = (w.parse().map_err(|_| "bad width")?, h.parse().map_err(|_| "bad height")?);
    let mut modes: Vec<String> = match rest.first() {
        Some(list) => list.split(',').map(str::to_owned).collect(),
        None => std::fs::read_dir(dir)
            .map_err(|e| e.to_string())?
            .flatten()
            .filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".blend")?.to_owned()))
            .collect(),
    };
    modes.sort();
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8UnormSrgb);
    println!("{}; {}x{}", gpu.describe(), size.0, size.1);
    println!("{:<22} {:>9} {:>9} {:>9} {:>9} {:>8} {:>5}", "mode", ">0", ">1", ">8", ">32", "mean", "max");
    for mode in &modes {
        let dir = Path::new(dir);
        let draw = if as_viewport { viewport } else { render };
        let ours = draw(&gpu, &mut renderer, &dir.join(format!("{mode}.blend")), size)?;
        let bytes: Vec<u8> = ours.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(dir.join(format!("{mode}.ours.f32")), bytes).map_err(|e| e.to_string())?;
        let theirs = std::fs::read(dir.join(format!("{mode}.f32"))).map_err(|e| format!("{mode}: {e}"))?;
        let theirs: Vec<[f32; 4]> =
            theirs.as_chunks::<16>().0.iter().map(|b| bytemuck::pod_read_unaligned(b)).collect();
        let d = compare(&ours, &theirs);
        let [a, b, c, e] = d.over;
        println!("{mode:<22} {a:>9} {b:>9} {c:>9} {e:>9} {:>8.4} {:>5}", d.mean, d.max);
    }
    Ok(())
}
