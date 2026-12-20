// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Draws the 3D views of the files `tools/overlay_reference.py` made, overlays on, and counts how
//! far each is from the original's picture of it (`SCENE.MODE.f32` beside `SCENE.MODE.blend`).
//!
//!     cargo run --release -p rustblender-draw --example overlay_modes -- DIR WIDTH HEIGHT [PART,...]
//!
//! Only files whose name has one of the parts in it, when given. Writes ours as
//! `SCENE.MODE.ours.f32` (display values 0 to 1, RGBA, top row first).

use draw::{Gpu, Renderer};
use std::path::Path;

#[path = "../tests/common/overlay_view.rs"]
mod overlay_view;

fn main() -> Result<(), String> {
    env_logger::init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir, w, h, rest @ ..] = &args[..] else { return Err("usage: DIR WIDTH HEIGHT [PART,...]".into()) };
    let size = (w.parse().map_err(|_| "bad width")?, h.parse().map_err(|_| "bad height")?);
    let dir = Path::new(dir);
    let mut modes: Vec<String> = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| Some(e.file_name().to_str()?.strip_suffix(".blend")?.to_owned()))
        .filter(|m| rest.first().is_none_or(|parts| parts.split(',').any(|p| m.contains(p))))
        .collect();
    modes.sort();
    let gpu = Gpu::headless()?;
    let mut renderer = Renderer::new(&gpu, wgpu::TextureFormat::Rgba8UnormSrgb);
    println!("{}; {}x{}", gpu.describe(), size.0, size.1);
    println!("{:<28} {:>9} {:>9} {:>9} {:>9} {:>8} {:>5}", "mode", ">0", ">1", ">8", ">32", "mean", "max");
    for mode in &modes {
        let ours = overlay_view::draw(&gpu, &mut renderer, &dir.join(format!("{mode}.blend")), size, true, &[])?;
        let bytes: Vec<u8> = ours.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(dir.join(format!("{mode}.ours.f32")), bytes).map_err(|e| e.to_string())?;
        let theirs = std::fs::read(dir.join(format!("{mode}.f32"))).map_err(|e| format!("{mode}: {e}"))?;
        let theirs: Vec<[f32; 4]> =
            theirs.as_chunks::<16>().0.iter().map(|b| bytemuck::pod_read_unaligned(b)).collect();
        let d = overlay_view::compare(&ours, &theirs);
        let [a, b, c, e] = d.over;
        println!("{mode:<28} {a:>9} {b:>9} {c:>9} {e:>9} {:>8.4} {:>5}", d.mean, d.max);
    }
    Ok(())
}
