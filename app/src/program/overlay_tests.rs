// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Settings of objects, lights and cameras that a script changes show in the 3D view: the same script
//! (`tools/overlay_edits.py`) runs here and in Blender, and the pictures are compared
//! (`tools/overlay_reference.py --png` wrote tests/data/overlay/edited.*).

use super::upload_tests::Window;
use super::view_settings;
use draw::engines::overlay::{OverlayInput, OverlayPreferences};
use draw::engines::workbench::DrawInput;
use draw::until_imbuf::png_image;
use std::path::{Path, PathBuf};

/// The scenes and the scripts that change them.
const EDITS: [(&str, &str); 2] = [
    ("edited", include_str!("../../../tools/overlay_edits.py")),
    ("drawn", include_str!("../../../tools/drawn_edits.py")),
];

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("tests/data/overlay").join(name)
}

/// The 3D view as `GPUOffScreen.draw_view3d` draws it, the top row first.
fn view_picture(w: &mut Window, size: (u32, u32)) -> Vec<[f32; 4]> {
    // The window's own drawing takes the changes and has the meshes made for the view.
    w.picture();
    let (p, scene) = (&w.p, &w.painter.scene);
    let (view, shading, settings) = view_settings(p, w.views()[0]).unwrap();
    let (viewmat, winmat) = (view.viewmat, view.winmat(size.0, size.1));
    let input = DrawInput {
        viewmat,
        winmat,
        size,
        view_shading: Some(shading),
        display: scene.display.clone(),
        world_color: p.display.world_color,
        film_transparent: false,
        is_scene_render: false,
        camera: None,
        clip_planes: Vec::new(),
        viewport_aa: 8,
        is_navigating: false,
        pixelsize: 1.0,
        scene_update: scene.update(),
    };
    let overlays = OverlayInput {
        settings,
        prefs: OverlayPreferences::default(),
        viewmat,
        winmat,
        size,
        world_color: p.display.world_color,
        camera_scene: scene.camera_scene,
        is_viewport_image_render: true,
        draw_background: true,
        mode_transfer: Vec::new(),
        scene_update: scene.update(),
    };
    w.painter.renderer.viewport_display(&w.painter.scene, &input, &overlays).unwrap()
}

/// A picture Blender wrote, the top row first, and its size.
fn blenders(name: &str) -> (Vec<[f32; 4]>, (u32, u32)) {
    let png = png_image::read(&std::fs::read(data(&format!("{name}.png"))).unwrap()).unwrap();
    let pixels = png.rgba.as_chunks::<4>().0;
    // The file's rows come bottom row first.
    let rows = pixels.chunks_exact(png.width as usize).rev().flatten();
    (rows.map(|p| p.map(|v| f32::from(v) / 255.0)).collect(), (png.width, png.height))
}

/// Pixels off by more than 1, 8 and 32 of 255.
fn off(ours: &[[f32; 4]], theirs: &[[f32; 4]]) -> [usize; 3] {
    assert_eq!(ours.len(), theirs.len());
    let worst = |a: &[f32; 4], b: &[f32; 4]| {
        a.iter().zip(b).map(|(a, b)| ((a.clamp(0.0, 1.0) - b) * 255.0).abs().round() as i32).max().unwrap()
    };
    let all: Vec<i32> = ours.iter().zip(theirs).map(|(a, b)| worst(a, b)).collect();
    [1, 8, 32].map(|limit| all.iter().filter(|d| **d > limit).count())
}

#[test]
fn a_changed_setting_shows_as_in_blender() {
    for ((scene, edits), view) in EDITS.into_iter().flat_map(|e| [(e, ""), (e, "_through")]) {
        let Some(mut w) = Window::open(&data(&format!("{scene}.before{view}.blend"))) else { return };
        let (theirs, size) = blenders(&format!("{scene}.after{view}"));
        let before = view_picture(&mut w, size);
        w.p.scripts.py.run("edits", edits, false).unwrap_or_else(|e| panic!("{e}"));
        w.p.do_notifiers();
        let after = view_picture(&mut w, size);
        let (had, [one, eight, many]) = (off(&before, &theirs), off(&after, &theirs));
        println!("EDITED {scene}{view} before {had:?}, after {:?} of {}", [one, eight, many], theirs.len());
        // As tests/overlay_pictures.rs in the draw crate: where lines cross either may win.
        let per_mille = |n: usize| theirs.len() * n / 1000;
        assert!(had[1] > 10 * per_mille(2), "{scene}: the changes don't show in Blender: {had:?}");
        assert!(
            eight <= per_mille(2) && many <= per_mille(1),
            "{scene}: {eight} pixels by more than 8, {many} by more than 32"
        );

        // The whole window as from the file Blender changed.
        let ours = w.picture();
        let mut theirs = Window::open(&data(&format!("{scene}.after{view}.blend"))).unwrap();
        let theirs = theirs.picture();
        let differ = ours.chunks(4).zip(theirs.chunks(4)).filter(|(a, b)| a != b).count();
        println!("EDITED {scene}{view} {differ} pixels of the window differ from the file Blender changed");
        let again = w.cost(Window::redraw_views);
        println!("EDITED {scene}{view} a redraw: {again:?}");
        assert!(again.bytes < 6_000);
    }
}

/// Each switch of a view shows at once: tools/view_switches.py sets them here and in Blender.
#[test]
fn the_switches_of_a_view_show_as_in_blender() {
    let script = include_str!("../../../tools/view_switches.py");
    let Some(mut w) = Window::open(&data("switches.start.blend")) else { return };
    let mut wrong = Vec::new();
    let mut last = Vec::new();
    // The start again at the end: nothing of the others stays.
    let names = script.split("\n    (\"").skip(1).map(|s| s.split('"').next().unwrap());
    let mut names: Vec<_> = names.enumerate().collect();
    assert!(names.len() >= 12);
    names.push(names[0]);
    for (n, name) in names {
        let (theirs, size) = blenders(&format!("switches.{name}"));
        w.p.scripts.py.run("switch", &format!("{script}\napply({n})\n"), false).unwrap_or_else(|e| panic!("{e}"));
        w.p.do_notifiers();
        let ours = view_picture(&mut w, size);
        let [one, eight, many] = off(&ours, &theirs);
        let changed = if last.is_empty() { theirs.len() } else { off(&last, &theirs)[0] };
        println!("SWITCH {name}: {one}, {eight}, {many} of {} off, {changed} changed", theirs.len());
        assert!(changed > theirs.len() / 500, "{name} doesn't show in Blender");
        if eight > theirs.len() * 2 / 1000 || many > theirs.len() / 1000 {
            wrong.push(name);
        }
        last = theirs;
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}
