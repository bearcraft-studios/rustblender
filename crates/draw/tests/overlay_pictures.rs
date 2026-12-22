// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The overlays of the 3D view against the original's pictures of them. tests/data/overlay has, for
//! each, a file with its view set up and what Blender 5.3.1 drew of it with
//! `GPUOffScreen.draw_view3d` (`tools/overlay_reference.py --png`). Skipped without a GPU.

#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenkernel::bmain::Main;
use draw::until_imbuf::png_image;
use draw::{Gpu, Renderer};
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

#[path = "common/overlay_view.rs"]
mod overlay_view;

/// Pixels (in thousandths) that may be off by more than 8 of 255, and by more than 32: where two
/// lines meet in a pixel, either may win.
const ALLOWED_PER_MILLE: [usize; 2] = [2, 1];

/// GPU tests take turns.
static GPU: Mutex<()> = Mutex::new(());

fn data() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data/overlay")
}

/// Every picture in the folder: "SCENE.MODE".
fn names() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(data())
        .unwrap()
        .filter_map(|e| Some(e.unwrap().file_name().to_str()?.strip_suffix(".blend")?.to_owned()))
        .collect();
    names.sort();
    assert!(names.len() >= 8, "{names:?}");
    names
}

fn compare_all(gpu: &Gpu) {
    let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb);
    let mut failed = Vec::new();
    for name in names() {
        let png = png_image::read(&std::fs::read(data().join(format!("{name}.png"))).unwrap()).unwrap();
        let size = (png.width, png.height);
        let ours =
            overlay_view::draw(gpu, &mut renderer, &data().join(format!("{name}.blend")), size, true, &[]).unwrap();
        // The file's rows come bottom row first.
        let pixels: Vec<[f32; 4]> =
            png.rgba.as_chunks::<4>().0.iter().map(|p| p.map(|v| f32::from(v) / 255.0)).collect();
        let theirs: Vec<[f32; 4]> = pixels.chunks_exact(size.0 as usize).rev().flatten().copied().collect();
        let d = overlay_view::compare(&ours, &theirs);
        let [_, one, eight, many] = d.over;
        eprintln!(
            "{name}: of {} pixels {one} off by more than 1, {eight} by more than 8, {many} by more than 32",
            ours.len()
        );
        let limit = |per_mille: usize| ours.len() * per_mille / 1000;
        if eight > limit(ALLOWED_PER_MILLE[0]) || many > limit(ALLOWED_PER_MILLE[1]) {
            failed.push(format!("{name}: {eight} pixels by more than 8, {many} by more than 32"));
        }
    }
    assert!(failed.is_empty(), "too far from the original's pictures:\n{}", failed.join("\n"));
}

#[test]
fn overlays_look_like_the_originals() {
    let _turn = GPU.lock().unwrap_or_else(PoisonError::into_inner);
    let Ok(gpu) = Gpu::headless() else {
        eprintln!("no GPU: skipped");
        return;
    };
    compare_all(&gpu);
}

/// The same with the draws made on the CPU, as on devices with only what WebGPU promises.
#[test]
fn an_image_ends_at_its_edges_without_border_colors() {
    let _turn = GPU.lock().unwrap_or_else(PoisonError::into_inner);
    let Ok(mut gpu) = Gpu::headless() else {
        eprintln!("no GPU: skipped");
        return;
    };
    // All image textures with this interpolation and extension.
    let set = |interpolation: i32, extension: i32| {
        move |main: &mut Main| {
            const SH_NODE_TEX_IMAGE: i16 = 143;
            for id in main.all_ids_mut().iter_mut().flatten() {
                let Some(nodes) = id.data.own::<dna::bNodeTree>().filter(|_| &id.data.code == b"NT").map(|t| t.nodes)
                else {
                    continue;
                };
                let of_images = |(_, n): &(_, &dna::bNode)| n.type_legacy == SH_NODE_TEX_IMAGE;
                let all: Vec<_> = id.data.list::<dna::bNode>(nodes).filter(of_images).map(|(_, n)| n.storage).collect();
                for at in all {
                    let bytes = id.data.bytes_at_mut(at).unwrap();
                    let storage: &mut dna::NodeTexImage =
                        bytemuck::from_bytes_mut(&mut bytes[..size_of::<dna::NodeTexImage>()]);
                    (storage.interpolation, storage.extension) = (interpolation as _, extension as _);
                }
            }
        }
    };
    let path = data().join("drawn.after.blend");
    let draw = |gpu: &Gpu, interpolation, extension| {
        let mut renderer = Renderer::new(gpu, wgpu::TextureFormat::Rgba8UnormSrgb);
        let change = set(interpolation, extension);
        overlay_view::draw_changed(gpu, &mut renderer, &path, (640, 360), true, &[], &change).unwrap()
    };
    const EXTEND: i32 = 1;
    const CLIP: i32 = 2;
    let with: Vec<_> = [0, 1].map(|i| draw(&gpu, i, CLIP)).into();
    if !gpu.caps.clamp_to_border {
        return;
    }
    gpu.caps.clamp_to_border = false;
    for (i, with) in with.iter().enumerate() {
        let (without, extended) = (draw(&gpu, i as i32, CLIP), draw(&gpu, i as i32, EXTEND));
        let (d, smeared) = (overlay_view::compare(&without, with), overlay_view::compare(&extended, with));
        eprintln!("CLIP {i}: {:?} off, {:?} if the edges went on", d.over, smeared.over);
        assert!(smeared.over[2] > 200, "nothing shows what is outside: {:?}", smeared.over);
        assert!(d.over[2] <= 4, "{:?}", d.over);
    }
}

#[test]
fn overlays_look_the_same_on_a_plain_device() {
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
    compare_all(&gpu);
}

/// The original's flash fades with the clock, so there is no picture of it to compare with.
#[test]
fn an_object_flashes_when_a_mode_is_handed_over_to_it() {
    let _turn = GPU.lock().unwrap_or_else(PoisonError::into_inner);
    let Ok(gpu) = Gpu::headless() else {
        eprintln!("no GPU: skipped");
        return;
    };
    let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8UnormSrgb);
    let path = data().join("cameras.extras.blend");
    let mut draw = |name: &str, factor: f32| {
        let flash = [(name.to_owned(), factor)];
        overlay_view::draw(&gpu, &mut renderer, &path, (320, 180), true, &flash).unwrap()
    };
    let plain = draw("OBnone", 1.0);
    let changed = |other: &[[f32; 4]]| overlay_view::compare(&plain, other);
    assert_eq!(changed(&draw("OBcube", 0.0)).over[1], 0, "a flash that is over still shows");
    let (half, full) = (changed(&draw("OBcube", 0.5)), changed(&draw("OBcube", 1.0)));
    // Some of the picture, not all of it, and less as it fades.
    assert!(full.over[1] > 100 && full.over[1] < plain.len() / 4, "{:?}", full.over);
    assert!(half.mean > 0.0 && half.mean < full.mean, "{} and {}", half.mean, full.mean);
}
