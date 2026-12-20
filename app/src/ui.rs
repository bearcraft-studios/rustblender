// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! `ui`: the whole window as a file has it, drawn without a window: its areas and regions with
//! the theme's colours and the solid view in the 3D views.

use crate::Args;
use crate::image::write_png;
use crate::memory::peak_of_self;
use crate::scene_view::frame_settings;
use blenkernel::DisplayScene;
use blenkernel::camera::{CameraParams, ZOOM_INIT_PERSP, sensor_size};
use blenkernel::view3d::{self, RV3D_CAMOB, RV3D_ORTHO, RV3D_PERSP, Shading, ViewSetup};
use blenloader::BlendFile;
use draw::engine::{GpuStart, Offscreen, wait_idle};
use draw::{Gpu, GpuScene, Renderer};
use editors::screen::draw::{RegionPaint, WindowPaint, window_drawn, window_paint};
use editors::screen::edit::{screen_refresh, workspace_change};
use interface::window::{PICTURE_LINEAR_FORMAT, clear_pictures, color};
use interface::{Frame, Placed, Shape, Target, WindowPainter};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windowmanager::rct;
use windowmanager::screen::{RegionData, region_type};
use windowmanager::space::{SpaceData, space_type};
use windowmanager::{AreaRef, Context, RegionId, WindowId, read, userdef};

/// The default start-up file, as Blender 5.3.1 has it.
static STARTUP: &[u8] = include_bytes!("../../assets/startup.blend");

/// Window pictures hold display values, so writing them converts nothing.
const WINDOW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

type RegionKey = (AreaRef, RegionId);

/// A window drawn off screen.
struct UiWindow {
    ctx: Context,
    win: WindowId,
    file: BlendFile,
    display: DisplayScene,
    gpu: Gpu,
    renderer: Renderer,
    scene: GpuScene,
    painter: WindowPainter<RegionKey>,
    output: Offscreen,
}

/// The device the solid view draws with, as the interface's drawing takes it.
fn target(gpu: &Gpu) -> Target<'_> {
    Target { device: &gpu.device, queue: &gpu.queue, pipeline_cache: gpu.pipeline_cache.as_ref().map(|c| &c.cache) }
}

/// The window, in a context of its own: the file's, or the start-up file's when the file has none
/// or `load_ui` is off (the original's "Load UI").
fn read_window(file: &BlendFile, load_ui: bool) -> Result<(Context, WindowId), String> {
    let mut ctx = editors::new_context();
    if !(load_ui && ctx.read_ui(file)) {
        let startup = BlendFile::from_bytes(STARTUP.to_vec()).map_err(|e| e.to_string())?;
        if !ctx.read_ui(&startup) {
            return Err("the start-up file has no window".into());
        }
    }
    let win = ctx.window.ok_or("no window")?;
    Ok((ctx, win))
}

/// What a 3D view region shows, from its saved view.
fn region_view(file: &BlendFile, display: &DisplayScene, v3d: &dna::View3D, rv3d: &dna::RegionView3D) -> ViewSetup {
    let s = &v3d.shading;
    let shading = Shading {
        light: i64::from(s.light),
        color_type: i64::from(s.color_type),
        flag: i64::from(s.flag),
        single_color: s.single_color,
        background_type: i64::from(s.background_type),
        background_color: s.background_color,
        object_outline_color: s.object_outline_color,
        studio_light: dna::str_of(&s.studio_light).into_owned(),
        studiolight_rot_z: s.studiolight_rot_z,
    };
    let persp = i64::from(rv3d.persp);
    let scene = display.scene.and_then(|b| file.block(b));
    if persp == RV3D_CAMOB
        && let (Some(scene), Some((world, data))) = (scene, display.camera)
    {
        return ViewSetup { shading, ..view3d::camera_view(file, scene, world, data) };
    }
    let persp = if persp == RV3D_CAMOB { RV3D_PERSP } else { persp };
    let mut params = CameraParams {
        lens: v3d.lens,
        clip_start: v3d.clip_start,
        clip_end: v3d.clip_end,
        zoom: ZOOM_INIT_PERSP,
        ..Default::default()
    };
    if persp == RV3D_ORTHO {
        params.clip_end *= 0.5;
        params.clip_start = -params.clip_end;
        params.is_ortho = true;
        params.ortho_scale = rv3d.dist * sensor_size(params.sensor_fit, params.sensor_x, params.sensor_y) / params.lens;
    }
    params.clamp();
    let viewmat = view3d::viewmatrix_from_rv3d(rv3d.viewquat, rv3d.dist, rv3d.ofs, persp);
    ViewSetup { viewmat, params, size: [1, 1], shading, persp }
}

fn placed(r: &RegionPaint) -> Placed<RegionKey> {
    Placed {
        key: (r.area, r.region),
        x: r.rect.xmin,
        y: r.rect.ymin,
        width: (rct::size_x(&r.rect) + 1).max(1) as u32,
        height: (rct::size_y(&r.rect) + 1).max(1) as u32,
        blend: r.overlap,
    }
}

fn frame_shapes(paint: &WindowPaint) -> Frame {
    Frame {
        borders: paint
            .borders
            .iter()
            .map(|b| Shape { rect: b.rect, color: color(b.color), params: [b.scale, b.width, 0.0, 0.0] })
            .collect(),
        outlines: paint
            .outlines
            .iter()
            .map(|o| Shape { rect: o.rect, color: color(o.color), params: [o.line_width, o.radius, 0.0, 0.0] })
            .collect(),
    }
}

impl UiWindow {
    /// Draws the regions that are tagged and puts the window together: only the pixels of those
    /// regions, unless the frame itself changed. Returns how many regions were drawn.
    fn draw(&mut self) -> usize {
        let paint = window_paint(&self.ctx, self.win);
        let places: Vec<Placed<RegionKey>> = paint.regions.iter().map(placed).collect();
        let whole = self.ctx.active_screen(self.win).is_some_and(|s| s.do_draw);
        let mut dirty: Vec<(&RegionPaint, Placed<RegionKey>)> = Vec::new();
        for (r, p) in paint.regions.iter().zip(&places) {
            let (_, fresh) = self.painter.picture(target(&self.gpu), p.key, p.width, p.height);
            if fresh || r.do_draw != 0 {
                dirty.push((r, *p));
            }
        }
        let mut clear = Vec::new();
        for (r, p) in &dirty {
            if r.spacetype == space_type::VIEW3D && r.regiontype == region_type::WINDOW && self.draw_view(r, p) {
                continue;
            }
            clear.push((p.key, p.width, p.height, r.background, r.overlap));
        }
        for (key, w, h, background, overlap) in clear {
            let (picture, _) = self.painter.picture(target(&self.gpu), key, w, h);
            clear_pictures(target(&self.gpu), std::iter::once((picture, background, overlap)));
        }
        if dirty.is_empty() && !whole {
            return 0;
        }
        let damage = if whole { None } else { union_of(dirty.iter().map(|(_, p)| p)) };
        let frame = frame_shapes(&paint);
        self.painter.compose(target(&self.gpu), &self.output.view, self.output.size, &places, &frame, damage);
        let drawn = dirty.len();
        window_drawn(&mut self.ctx, self.win);
        drawn
    }

    /// The solid view of a 3D view region. `false` when it has none.
    fn draw_view(&mut self, r: &RegionPaint, p: &Placed<RegionKey>) -> bool {
        let Some(area) = self.ctx.area(self.win, r.area) else { return false };
        let data = area.regionbase.get(r.region).map(|r| &r.data);
        let (Some(SpaceData::View3D(v3d)), Some(RegionData::View3D(rv3d))) =
            (area.spacedata.first().map(|s| &s.data), data)
        else {
            return false;
        };
        let view = region_view(&self.file, &self.display, v3d, rv3d);
        let settings = frame_settings(&view, &self.display, false, p.width, p.height);
        let (picture, _) = self.painter.picture(target(&self.gpu), p.key, p.width, p.height);
        self.renderer.render(&self.gpu, &self.scene, &settings, &picture.linear, p.width, p.height);
        true
    }
}

/// The smallest rectangle around all: first pixel and size, y up.
fn union_of<'a>(list: impl Iterator<Item = &'a Placed<RegionKey>>) -> Option<[u32; 4]> {
    let mut all: Option<[i32; 4]> = None;
    for p in list {
        let (x2, y2) = (p.x + p.width as i32, p.y + p.height as i32);
        all = Some(match all {
            Some([a, b, c, d]) => [a.min(p.x), b.min(p.y), c.max(x2), d.max(y2)],
            None => [p.x, p.y, x2, y2],
        });
    }
    let [x1, y1, x2, y2] = all?.map(|v| v.max(0) as u32);
    Some([x1, y1, x2.saturating_sub(x1), y2.saturating_sub(y1)])
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

fn parse_size(s: &str) -> Option<(i32, i32)> {
    let (w, h) = s.split_once(['x', 'X'])?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

/// Runs `ui [FILE] --out PNG [--size WxH] [--scale S] [--workspace NAME] [--no-load-ui] [--runs N]`.
/// `started` is when the program started.
pub fn run(path: Option<&Path>, args: &Args, started: Instant) -> Result<(), String> {
    let out = PathBuf::from(args.value("out").ok_or("--out PNG is missing")?);
    let (w, h) = match args.value("size") {
        Some(s) => parse_size(s).ok_or("--size takes WIDTHxHEIGHT")?,
        None => (1920, 1080),
    };
    let scale: f32 = args.value("scale").map_or(Ok(1.0), str::parse).map_err(|_| "--scale takes a number")?;

    // The GPU comes up on another thread while the file opens.
    let start = GpuStart::headless(PICTURE_LINEAR_FORMAT, crate::cache_dir());
    let t = Instant::now();
    let file = match path {
        Some(p) => BlendFile::open(p).map_err(|e| format!("{}: {e}", p.display()))?,
        None => BlendFile::from_bytes(STARTUP.to_vec()).map_err(|e| e.to_string())?,
    };
    let opened = t.elapsed();
    let t = Instant::now();
    let version = file.header.version;
    let (file, upgraded) = read::open_ui_file(file).map_err(|e| e.to_string())?;
    let (mut ctx, win) = read_window(&file, !args.flag("no-load-ui"))?;
    let read = t.elapsed();
    let t = Instant::now();
    ctx.user.ui_scale = scale;
    userdef::set_dpi(&mut ctx.user, 96.0, 1.0);
    if let Some(window) = ctx.windows.get_mut(win) {
        (window.sizex, window.sizey) = (w, h);
    }
    if let Some(name) = args.value("workspace") {
        let ws = ctx.workspaces.iter_ids().find(|(_, ws)| ws.name == name).map(|(id, _)| id);
        workspace_change(&mut ctx, win, ws.ok_or("no such workspace")?);
    }
    screen_refresh(&mut ctx, win);
    let laid_out = t.elapsed();
    let display = DisplayScene::read(&file);
    let (gpu, renderer) = start.wait()?;
    let t = Instant::now();
    let scene = GpuScene::build(&gpu, &file, &display)?;
    let painter = WindowPainter::new(target(&gpu), WINDOW_FORMAT);
    gpu.save_pipeline_cache();
    let output = Offscreen::new(&gpu, w.max(1) as u32, h.max(1) as u32, WINDOW_FORMAT);
    let mut window = UiWindow { ctx, win, file, display, gpu, renderer, scene, painter, output };
    let drawn = window.draw();
    wait_idle(&window.gpu)?;
    let (first_frame, since_start) = (t.elapsed(), started.elapsed());
    write_png(&out, window.output.size.0, window.output.size.1, &window.output.read_rgba(&window.gpu)?)?;

    let areas = window.ctx.area_refs(win).len();
    println!(
        "{}: written by {}.{}{}; {w}x{h} at scale {scale}, {areas} areas, {drawn} regions drawn, on {}",
        path.map_or("start-up file".into(), |p| p.display().to_string()),
        version / 100,
        version % 100,
        if upgraded { " (brought to the current version)" } else { "" },
        window.gpu.describe()
    );
    println!(
        "open {:.2} ms, read the interface {:.2}, lay it out {:.3}, meshes and first frame {:.1}; program start to frame done {:.0} ms",
        ms(opened),
        ms(read),
        ms(laid_out),
        ms(first_frame),
        ms(since_start)
    );
    let runs = args.value("runs").and_then(|n| n.parse().ok()).unwrap_or(0usize);
    if runs > 0 {
        redraw_times(&mut window, runs)?;
    }
    let bytes = window.painter.picture_bytes();
    println!(
        "memory: {} MB at most, region pictures {:.1} MB on the GPU",
        peak_of_self().map_or("?".into(), |b| format!("{:.0}", b as f64 / 1e6)),
        bytes as f64 / 1e6
    );
    println!("-> {}", out.display());
    Ok(())
}

/// Times drawing again after one region is tagged, the whole window, and laying it out again.
fn redraw_times(window: &mut UiWindow, runs: usize) -> Result<(), String> {
    let win = window.win;
    let pick = |window: &UiWindow, spacetype: i8, regiontype: i16| {
        window.ctx.area_refs(win).into_iter().find_map(|a| {
            let area = window.ctx.area(win, a)?;
            (area.spacetype == spacetype).then(|| area.region_of_type(regiontype).map(|r| (a, r)))?
        })
    };
    let targets = [
        ("a header", pick(window, space_type::OUTLINER, region_type::HEADER)),
        ("the 3D view", pick(window, space_type::VIEW3D, region_type::WINDOW)),
    ];
    let mut line = Vec::new();
    for (name, target) in targets {
        let Some((area, region)) = target else { continue };
        let mut times = Vec::new();
        for _ in 0..runs {
            if let Some(r) = window.ctx.region_mut(win, area, region) {
                r.tag_redraw();
            }
            let t = Instant::now();
            let n = window.draw();
            wait_idle(&window.gpu)?;
            times.push(ms(t.elapsed()));
            if n != 1 {
                return Err(format!("{n} regions drawn for one tagged"));
            }
        }
        line.push(format!("{name} {:.2} ms", median(times)));
    }
    let mut whole = Vec::new();
    let mut layout = Vec::new();
    for _ in 0..runs {
        let t = Instant::now();
        screen_refresh(&mut window.ctx, win);
        layout.push(ms(t.elapsed()));
        for a in window.ctx.area_refs(win) {
            if let Some(a) = window.ctx.area_mut(win, a) {
                a.tag_redraw();
            }
        }
        let t = Instant::now();
        window.draw();
        wait_idle(&window.gpu)?;
        whole.push(ms(t.elapsed()));
    }
    // Nothing tagged: nothing is drawn.
    if window.draw() != 0 {
        return Err("regions drawn with none tagged".into());
    }
    println!(
        "drawn again (median of {runs}): {}, the whole window {:.2} ms; laid out again {:.3} ms",
        line.join(", "),
        median(whole),
        median(layout)
    );
    Ok(())
}
