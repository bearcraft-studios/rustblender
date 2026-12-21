// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the graph evaluates, drawn through the scene's camera beside the original's pictures:
//! meshes through modifiers (one moving with the frame), vertex and collection instances, a rig
//! posed by an action with an object on a bone, an object moved by keys. The file and pictures
//! are from `tools/depsgraph_picture_reference.py` (Blender 5.3.1's Workbench engine). Skipped
//! without a GPU.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use blenkernel::view3d;
use blenloader::BlendFile;
use depsgraph::EvalMode;
use depsgraph::display::EvaluatedScene;
use draw::engines::workbench::DrawInput;
use draw::until_imbuf::png_image;
use draw::{Gpu, GpuScene, Renderer};
use std::path::PathBuf;
use std::sync::Arc;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

/// Linear to 8-bit sRGB, as the reference pictures were made.
fn srgb8(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (s * 255.0 + 0.5) as u8
}

/// Pixels (in thousandths) that may be off by more than 2 of 255 in a channel: edges that run
/// through a pixel's centre, as in draw's tests of the solid mode.
const ALLOWED_PER_MILLE: usize = 2;

/// Pictures that are not yet the original's, and how many pixels differ in them. Before: "v503_graph_curves" differed
/// in 9,085 pixels while the meshes of curves were drawn as curve objects, which the engines skip (the iterator gives
/// mesh objects for them); the Subsurf cube with byte colours of "v503_graph_attrs_vertex" differed in 593 pixels
/// while its colours were spread in sRGB as the CPU does, where Blender's GPU subdivision spreads them in linear
/// space.
const KNOWN_GAPS: [(&str, u16, usize); 0] = [];

#[test]
fn evaluated_scene_looks_like_the_original() {
    let Ok(gpu) = Gpu::headless() else {
        eprintln!("no GPU: skipped");
        return;
    };
    let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8UnormSrgb);
    let mut failed = Vec::new();
    // The scene, its original's picture, and whether it has a world: without one the background is
    // transparent black (`workbench_state.cc`), not the world's default grey.
    let cases = [
        ("v503_graph_picture", 1_u16, true),
        ("v503_graph_picture", 12, true),
        ("v503_graph_noworld", 1, false),
        // What the evaluated objects are drawn with: vertex colours and a texture on meshes that modifiers
        // rebuild, an object colour and a material that keys move.
        ("v503_graph_attrs_vertex", 1, true),
        ("v503_graph_attrs_texture", 1, true),
        ("v503_graph_attrs_object", 1, true),
        ("v503_graph_attrs_object", 12, true),
        ("v503_graph_attrs_material", 1, true),
        ("v503_graph_attrs_material", 12, true),
        // The materials of an evaluated object's slots (`BKE_object_material_get_eval`): a Boolean in Transfer mode
        // brings its operand's, slots the object overrides, with a material and without.
        ("v503_graph_materials", 1, true),
        // Legacy curves and surfaces as the meshes they evaluate to (`BKE_displist_make_curveTypes`): a bevel, a
        // fill with an extrusion, a NURBS sphere, bevel and taper objects, and a curve of lines that isn't drawn.
        ("v503_graph_curves", 1, true),
        // Metaball families as the surfaces their basis objects have (`BKE_mball_polygonize`), at the render
        // resolution.
        ("v503_graph_metaballs", 1, true),
    ];
    for (blend, frame, has_world) in cases {
        let file = Arc::new(BlendFile::open(data(&format!("{blend}.blend"))).unwrap());
        let mut evaluated = EvaluatedScene::new(&file, EvalMode::Render).unwrap().unwrap();
        evaluated.frame_set(f32::from(frame));
        let scene = evaluated.display_scene(&file);
        let raw = blenkernel::DisplayScene::read(&file);
        let gpu_scene = GpuScene::build(&gpu, &file, &scene).unwrap();
        let (world, camera) = scene.camera.unwrap();
        let view = view3d::camera_view(&file, file.block(scene.scene.unwrap()).unwrap(), world, camera);
        let theirs = png_image::read(&std::fs::read(data(&format!("{blend}_{frame:02}.png"))).unwrap()).unwrap();
        assert_eq!(scene.world_color.is_some(), has_world, "{blend}: the world's colour");
        let clear = theirs.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] == 0).count();
        assert_eq!(clear > 0, !has_world, "{blend}: {clear} pixels of the original's picture are clear");
        let size = (theirs.width, theirs.height);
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
        let ours = renderer.render_linear(&gpu_scene, &input).unwrap();
        let differing: Vec<usize> = ours
            .iter()
            .zip(theirs.rgba.as_chunks::<4>().0)
            .enumerate()
            .filter(|(_, (a, b))| {
                let a = [srgb8(a[0]), srgb8(a[1]), srgb8(a[2]), (a[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8];
                a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 2)
            })
            .map(|(i, _)| i)
            .collect();
        let off = differing.len();
        // `PICTURE_DUMP=folder` keeps our pictures that differ there, as binary PPM files (8-bit sRGB).
        if let Some(dir) = std::env::var_os("PICTURE_DUMP").filter(|_| off > 0) {
            let mut ppm = format!("P6\n{} {}\n255\n", size.0, size.1).into_bytes();
            ppm.extend(ours.iter().flat_map(|p| [srgb8(p[0]), srgb8(p[1]), srgb8(p[2])]));
            std::fs::write(PathBuf::from(dir).join(format!("{blend}_{frame:02}.ppm")), ppm).unwrap();
        }
        if off > 0 {
            // Where the pictures differ (columns and rows of the picture, top row first).
            let w = size.0 as usize;
            let (x0, x1) = differing.iter().fold((usize::MAX, 0), |(a, b), i| (a.min(i % w), b.max(i % w)));
            let (y0, y1) = differing.iter().fold((usize::MAX, 0), |(a, b), i| (a.min(i / w), b.max(i / w)));
            eprintln!("  {blend} frame {frame}: differences in columns {x0}..={x1}, rows {y0}..={y1}");
            // A few of them, ours against the original's (8-bit sRGB).
            for &i in differing.iter().step_by((off / 6).max(1)).take(6) {
                let a = ours[i];
                let a = [srgb8(a[0]), srgb8(a[1]), srgb8(a[2]), (a[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8];
                let b = &theirs.rgba[i * 4..i * 4 + 4];
                eprintln!("    pixel ({}, {}): ours {a:?}, original {b:?}", i % w, i / w);
            }
        }
        let evaluated_meshes = scene.evaluated_meshes.len();
        if blend.contains("attrs") {
            let coloured = scene.evaluated_attributes.values().filter(|a| a.storage.iter().next().is_some()).count();
            eprintln!("  {coloured} evaluated meshes carry colours or UV maps");
        }
        if blend.ends_with("_object") {
            // The colour of the moving object is the evaluated one, not the file's.
            let mover = scene.objects.iter().find(|o| o.name == "ColorMover").unwrap();
            let saved = blenkernel::scene::object_color(file.block(mover.object));
            eprintln!("  ColorMover: {:?} evaluated, {saved:?} in the file", mover.color);
            assert_eq!(frame == 1, mover.color == saved, "{blend} frame {frame}: the animated colour");
        }
        let mut meshes: Vec<_> = scene.evaluated_meshes.values().collect();
        meshes.sort_by(|a, b| a.name.cmp(&b.name));
        for m in meshes {
            let sharp = m.sharp_faces.as_ref().map_or(0, |s| s.iter().filter(|s| **s).count());
            eprintln!("  {}: {} faces, {sharp} flat", m.name, m.faces_num());
        }
        eprintln!(
            "frame {frame}: {off} of {} pixels off by more than 2; {} objects drawn ({} in the file's view layer), {evaluated_meshes} evaluated meshes, {} posed rigs",
            ours.len(),
            scene.objects.len(),
            raw.objects.len(),
            scene.objects.iter().filter(|o| o.pose.is_some()).count()
        );
        // Pixels known to differ and not understood yet (see KNOWN_GAPS): the number may not grow.
        let known = KNOWN_GAPS.iter().find(|(b, f, _)| *b == blend && *f == frame).map_or(0, |g| g.2);
        if known > 0 {
            eprintln!("  known gap: {off} of {known} allowed pixels differ");
        }
        if off > known && off * 1000 / ours.len() > ALLOWED_PER_MILLE {
            failed.push(format!("frame {frame}: {off} of {} pixels", ours.len()));
        }
    }
    assert!(failed.is_empty(), "too far from the original's pictures:\n{}", failed.join("\n"));
}
