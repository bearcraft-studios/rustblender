// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The saved 3D view of a file with its overlays, as `GPUOffScreen.draw_view3d` draws it, and how
//! far two such pictures are apart. Shared by a test and an example.

use blenkernel::bmain::Main;
use blenkernel::{DisplayScene, view3d};
use blenloader::BlendFile;
use draw::engine::merged_shading;
use draw::engines::overlay::{OverlayInput, OverlayPreferences};
use draw::engines::workbench::DrawInput;
use draw::{Gpu, GpuScene, Renderer};
use std::path::Path;
use std::sync::Arc;

pub struct Difference {
    /// Pixels with any channel off by more than 0, 1, 8 and 32 of 255.
    pub over: [usize; 4],
    pub mean: f64,
    pub max: i32,
}

/// Compares display values as a display of 8 bits shows them.
pub fn compare(ours: &[[f32; 4]], theirs: &[[f32; 4]]) -> Difference {
    let to8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as i32;
    let mut d = Difference { over: [0; 4], mean: 0.0, max: 0 };
    for (a, b) in ours.iter().zip(theirs) {
        let mut worst = 0;
        for (x, y) in a.iter().zip(b).take(3) {
            let off = (to8(*x) - to8(*y)).abs();
            worst = worst.max(off);
            d.mean += f64::from(off);
        }
        for (n, limit) in d.over.iter_mut().zip([0, 1, 8, 32]) {
            *n += usize::from(worst > limit);
        }
        d.max = d.max.max(worst);
    }
    d.mean /= ours.len().max(1) as f64 * 3.0;
    d
}

/// Draws the view, the top row first. `is_image_render` leaves out what only the program shows.
pub fn draw(
    gpu: &Gpu,
    renderer: &mut Renderer,
    path: &Path,
    size: (u32, u32),
    is_image_render: bool,
    mode_transfer: &[(String, f32)],
) -> Result<Vec<[f32; 4]>, String> {
    draw_changed(gpu, renderer, path, size, is_image_render, mode_transfer, &|_| ())
}

/// As [`draw`], of the file's data after `change`.
pub fn draw_changed(
    gpu: &Gpu,
    renderer: &mut Renderer,
    path: &Path,
    size: (u32, u32),
    is_image_render: bool,
    mode_transfer: &[(String, f32)],
    change: &dyn Fn(&mut Main),
) -> Result<Vec<[f32; 4]>, String> {
    let file = Arc::new(BlendFile::open(path).map_err(|e| e.to_string())?);
    let mut main = Main::from_file(&file).map_err(|e| e.to_string())?;
    change(&mut main);
    let scene = DisplayScene::read(&file).with_originals(&file, &main);
    let view = view3d::saved_view(&file, |ob| scene.object_world(ob)).ok_or("no 3D view")?;
    let gpu_scene = GpuScene::build(gpu, &file, &scene)?;
    let (viewmat, winmat) = (view.viewmat, view.winmat(size.0, size.1));
    let input = DrawInput {
        viewmat,
        winmat,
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
    let overlays = OverlayInput {
        settings: gpu_scene.overlay.clone(),
        prefs: OverlayPreferences::default(),
        viewmat,
        winmat,
        size,
        world_color: scene.world_color,
        camera_scene: gpu_scene.camera_scene,
        is_viewport_image_render: is_image_render,
        draw_background: true,
        mode_transfer: mode_transfer.to_vec(),
        scene_update: gpu_scene.update(),
    };
    renderer.viewport_display(&gpu_scene, &input, &overlays)
}
