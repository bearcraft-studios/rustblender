// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every option of the solid mode against the original's picture of it. The pictures in
//! tests/data/workbench were drawn by Blender 5.3.1's Workbench engine (`tools/workbench_reference.py
//! --png`) from scene.blend (`tools/make_workbench_scene.py`); `modes.json` has the settings of each,
//! which are applied here the way the original's Python does there. Skipped without a GPU.

#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenkernel::DisplayScene;
use blenkernel::view3d;
use blenloader::BlendFile;
use draw::engines::workbench::{ColorType, DrawInput, SceneDisplay, shading_flag};
use draw::intern::draw_curves::CurveShape;
use draw::until_imbuf::png_image;
use draw::{Gpu, GpuScene, Renderer};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data/workbench")
}

fn f(v: &Value) -> f32 {
    v.as_f64().unwrap() as f32
}

fn f3(v: &Value) -> [f32; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

/// What a mode changes besides the display settings.
#[derive(Default)]
struct Extra {
    ortho_scale: Option<f32>,
    film_transparent: bool,
    curve_shape: CurveShape,
}

/// One setting, by its RNA path.
fn apply(d: &mut SceneDisplay, e: &mut Extra, path: &str, v: &Value) {
    let s = &mut d.shading;
    let mut flag = |bit: i64| {
        s.flag = if v.as_bool().unwrap() { s.flag | bit } else { s.flag & !bit };
    };
    match path {
        "display.render_aa" => {
            d.render_aa = match v.as_str().unwrap() {
                "OFF" => 0,
                "FXAA" => 1,
                n => n.parse().unwrap(),
            }
        }
        "display.light_direction" => d.light_direction = f3(v),
        "display.shadow_shift" => d.shadow_shift = f(v),
        "display.shadow_focus" => d.shadow_focus = f(v),
        "render.hair_type" => {
            e.curve_shape = match v.as_str().unwrap() {
                "STRIP" => CurveShape::Strip,
                "CYLINDER" => CurveShape::Cylinder,
                _ => CurveShape::Strand,
            }
        }
        "camera.data.type" => {}
        "camera.data.ortho_scale" => e.ortho_scale = Some(f(v)),
        "render.film_transparent" => e.film_transparent = v.as_bool().unwrap(),
        "display.shading.light" => {
            s.light = ["FLAT", "STUDIO", "MATCAP"].iter().position(|n| v == n).unwrap() as i64;
        }
        "display.shading.studio_light" => {
            let name = v.as_str().unwrap().to_owned();
            if name.ends_with(".exr") { s.matcap = name } else { s.studio_light = name }
        }
        "display.shading.studiolight_rotate_z" => s.studiolight_rot_z = f(v),
        "display.shading.color_type" => {
            s.color_type = match v.as_str().unwrap() {
                "SINGLE" => ColorType::Single,
                "OBJECT" => ColorType::Object,
                "RANDOM" => ColorType::Random,
                "VERTEX" => ColorType::Vertex,
                "TEXTURE" => ColorType::Texture,
                _ => ColorType::Material,
            }
        }
        "display.shading.single_color" => s.single_color = f3(v),
        "display.shading.object_outline_color" => s.object_outline_color = f3(v),
        "display.shading.shadow_intensity" => s.shadow_intensity = f(v),
        "display.shading.xray_alpha" => s.xray_alpha = f(v),
        "display.shading.cavity_type" => {
            s.cavity_type = ["WORLD", "SCREEN", "BOTH"].iter().position(|n| v == n).unwrap() as i64;
        }
        "display.shading.cavity_ridge_factor" => s.cavity_ridge_factor = f(v),
        "display.shading.cavity_valley_factor" => s.cavity_valley_factor = f(v),
        "display.shading.curvature_ridge_factor" => s.curvature_ridge_factor = f(v),
        "display.shading.curvature_valley_factor" => s.curvature_valley_factor = f(v),
        "display.shading.show_object_outline" => flag(shading_flag::OBJECT_OUTLINE),
        "display.shading.show_shadows" => flag(shading_flag::SHADOW),
        "display.shading.show_cavity" => flag(shading_flag::CAVITY),
        "display.shading.show_specular_highlight" => flag(shading_flag::SPECULAR_HIGHLIGHT),
        "display.shading.show_backface_culling" => flag(shading_flag::BACKFACE_CULLING),
        "display.shading.show_xray" => flag(shading_flag::XRAY),
        "display.shading.use_dof" => flag(shading_flag::DEPTH_OF_FIELD),
        "display.shading.use_world_space_lighting" => flag(shading_flag::WORLD_ORIENTATION),
        _ => panic!("{path} is not applied"),
    }
}

/// Linear to 8-bit sRGB, as the reference pictures were made.
fn srgb8(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5) as u8
}

/// Pixels (in thousandths) that may be off by more than 2 of 255 in a channel. Triangle edges are
/// what is left: the two programs' matrices differ in the last bits, so an edge that runs exactly
/// through a pixel's centre can fall to either side.
const ALLOWED_PER_MILLE: usize = 2;

/// GPU tests take turns.
static GPU: Mutex<()> = Mutex::new(());

#[test]
fn every_mode_looks_like_the_original() {
    let _turn = GPU.lock().unwrap_or_else(PoisonError::into_inner);
    let Ok(gpu) = Gpu::headless() else {
        eprintln!("no GPU: skipped");
        return;
    };
    compare_modes(&gpu);
}

/// The same on a device that has only what WebGPU promises: draws made on the CPU, view clipping
/// and blending done another way.
#[test]
fn every_mode_looks_the_same_on_a_plain_device() {
    let _turn = GPU.lock().unwrap_or_else(PoisonError::into_inner);
    let Ok(mut gpu) = Gpu::headless() else {
        eprintln!("no GPU: skipped");
        return;
    };
    gpu.caps.indirect_first_instance = false;
    gpu.caps.clip_distances = false;
    gpu.caps.dual_source_blending = false;
    gpu.caps.clamp_to_border = false;
    gpu.caps.depth_copies = false;
    compare_modes(&gpu);
}

fn compare_modes(gpu: &Gpu) {
    let file = BlendFile::open(data().join("scene.blend")).unwrap();
    let modes: Value = serde_json::from_str(&std::fs::read_to_string(data().join("modes.json")).unwrap()).unwrap();
    let size = (modes["width"].as_u64().unwrap() as u32, modes["height"].as_u64().unwrap() as u32);
    let scene = DisplayScene::read(&file);
    let (world, camera) = scene.camera.unwrap();
    let base_view = view3d::camera_view(&file, file.block(scene.scene.unwrap()).unwrap(), world, camera);
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb);
    let mut gpu_scene = GpuScene::build(gpu, &file, &scene).unwrap();
    let mut failed = Vec::new();
    for (mode, settings) in modes["modes"].as_object().unwrap() {
        let mut display = gpu_scene.display.clone();
        let mut extra = Extra::default();
        for list in [&modes["base"], settings] {
            for (path, v) in list.as_object().unwrap() {
                apply(&mut display, &mut extra, path, v);
            }
        }
        gpu_scene.curve_shape = extra.curve_shape;
        gpu_scene.ensure(gpu, &file, &scene, &[&display.shading]).unwrap();
        let mut view = base_view.clone();
        if let Some(scale) = extra.ortho_scale {
            view.params.is_ortho = true;
            view.params.ortho_scale = scale;
        }
        let input = DrawInput {
            viewmat: view.viewmat,
            winmat: view.winmat(size.0, size.1),
            size,
            view_shading: None,
            display,
            world_color: Some(scene.world_color),
            film_transparent: extra.film_transparent,
            is_scene_render: true,
            camera: gpu_scene.camera_dof,
            clip_planes: Vec::new(),
            viewport_aa: 0,
            is_navigating: false,
            pixelsize: 1.0,
            scene_update: gpu_scene.update(),
        };
        let ours = renderer.render_linear(&gpu_scene, &input).unwrap();
        // Both are bottom row first here.
        let theirs = png_image::read(&std::fs::read(data().join(format!("{mode}.png"))).unwrap()).unwrap();
        assert_eq!((theirs.width, theirs.height), size, "{mode}");
        let off = ours
            .iter()
            .zip(theirs.rgba.as_chunks::<4>().0)
            .filter(|(a, b)| {
                let a = [srgb8(a[0]), srgb8(a[1]), srgb8(a[2]), (a[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8];
                a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 2)
            })
            .count();
        let per_mille = off * 1000 / ours.len();
        eprintln!("{mode}: {off} of {} pixels off by more than 2", ours.len());
        if per_mille > ALLOWED_PER_MILLE {
            failed.push(format!("{mode}: {off} of {} pixels", ours.len()));
        }
    }
    assert!(failed.is_empty(), "too far from the original's pictures:\n{}", failed.join("\n"));
}

/// The scene is public: it must not name a user's folders (see crates/blenloader's test of the same).
#[test]
fn the_scene_carries_no_user_paths() {
    let f = BlendFile::open(data().join("scene.blend")).unwrap();
    let needle = b"\\Users\\";
    for (i, w) in f.bytes().windows(needle.len() + 6).enumerate() {
        assert!(!w.starts_with(needle) || w.ends_with(b"Public"), "a user folder at byte {i}");
    }
}
