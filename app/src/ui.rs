// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! `ui`: the whole window as a file has it, drawn without a window: its areas, headers and panels
//! with the theme's colours and the solid view in the 3D views.

use crate::Args;
use crate::image::write_png;
use crate::memory::peak_of_self;
use crate::program::{Painter, Program, STARTUP, WINDOW_FORMAT};
use blenloader::BlendFile;
use draw::engine::{GpuStart, Offscreen, wait_idle};
use editors::screen::edit::{screen_refresh, workspace_change};
use interface::window::PICTURE_LINEAR_FORMAT;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use windowmanager::event_types::*;
use windowmanager::screen::region_type;
use windowmanager::space::space_type;
use windowmanager::{Context, WindowId, read, userdef};

/// A window drawn off screen.
struct UiWindow {
    program: Program,
    painter: Painter,
    output: Offscreen,
}

impl UiWindow {
    fn draw(&mut self) -> usize {
        self.painter.draw(&mut self.program, &self.output.view, self.output.size, false)
    }
}

/// The window, in a context of its own: the file's, or the start-up file's when the file has none
/// or `load_ui` is off (the original's "Load UI"). With whether it is the file's.
pub fn read_window(file: &BlendFile, load_ui: bool) -> Result<(Context, WindowId, bool), String> {
    let mut ctx = editors::new_context();
    let own = load_ui && ctx.read_ui(file);
    if !own {
        let startup = BlendFile::from_bytes(STARTUP.to_vec()).map_err(|e| e.to_string())?;
        if !ctx.read_ui(&startup) {
            return Err("the start-up file has no window".into());
        }
    }
    let win = ctx.window.ok_or("no window")?;
    Ok((ctx, win, own))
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

/// Runs `ui [FILE] --out PNG [--size WxH] [--scale S] [--workspace NAME] [--no-load-ui] [--runs N]
/// [--click X,Y;X,Y] [--events STEPS]`.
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
    let (mut ctx, win, own) = read_window(&file, !args.flag("no-load-ui"))?;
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
    let t = Instant::now();
    let program = Program::new(file, ctx, win, own)?;
    let scripts = t.elapsed();
    let (gpu, renderer) = start.wait()?;
    let t = Instant::now();
    let output = Offscreen::new(&gpu, w.max(1) as u32, h.max(1) as u32, WINDOW_FORMAT);
    let painter = Painter::new(gpu, renderer, &program, WINDOW_FORMAT)?;
    let mut window = UiWindow { program, painter, output };
    let drawn = window.draw();
    let buttons = window.program.layout_time;
    wait_idle(&window.painter.gpu)?;
    let (first_frame, since_start) = (t.elapsed(), started.elapsed());
    // Presses at places of the window, from its lower left corner, as if with the pointer.
    for at in args.value("click").into_iter().flat_map(|c| c.split(';')) {
        let (x, y) = at.split_once(',').ok_or("--click takes X,Y;X,Y")?;
        let xy = [
            x.trim().parse().map_err(|_| "--click takes numbers")?,
            y.trim().parse().map_err(|_| "--click takes numbers")?,
        ];
        let p = &mut window.program;
        p.event(MOUSEMOVE, KM_NOTHING, xy, "", 0);
        p.event(LEFTMOUSE, KM_PRESS, xy, "", 0);
        p.event(LEFTMOUSE, KM_RELEASE, xy, "", 1);
        window.draw();
    }
    // Events as the window would send them: `move X,Y`, `press KEY`, `release KEY`, `click`,
    // `type TEXT`, `wheel STEPS`, `show` (what the button under the pointer shows), `draw`.
    let mut xy = [0, 0];
    for (n, step) in args.value("events").into_iter().flat_map(|c| c.split(';')).enumerate() {
        let (verb, rest) = step.trim().split_once(' ').unwrap_or((step.trim(), ""));
        let time = n as u64 * 400;
        let p = &mut window.program;
        let key = |k: &str| match k {
            "LEFTMOUSE" | "" => Some(LEFTMOUSE),
            "RIGHTMOUSE" => Some(RIGHTMOUSE),
            "ESC" => Some(EVT_ESCKEY),
            "RET" => Some(EVT_RETKEY),
            "BACKSPACE" => Some(EVT_BACKSPACEKEY),
            "SHIFT" => Some(EVT_LEFTSHIFTKEY),
            "CTRL" => Some(EVT_LEFTCTRLKEY),
            "SPACE" => Some(EVT_SPACEKEY),
            "MIDDLEMOUSE" => Some(MIDDLEMOUSE),
            "PAGE_UP" => Some(EVT_PAGEUPKEY),
            "PAGE_DOWN" => Some(EVT_PAGEDOWNKEY),
            "HOME" => Some(EVT_HOMEKEY),
            "NUMPAD_PLUS" => Some(EVT_PADPLUSKEY),
            "NUMPAD_MINUS" => Some(EVT_PADMINUS),
            _ => None,
        };
        let done = match verb {
            "move" => {
                let (x, y) = rest.split_once(',').ok_or("move takes X,Y")?;
                xy = [
                    x.trim().parse().map_err(|_| "move takes numbers")?,
                    y.trim().parse().map_err(|_| "move takes numbers")?,
                ];
                p.event(MOUSEMOVE, KM_NOTHING, xy, "", time)
            }
            "by" => {
                let (x, y) = rest.split_once(',').ok_or("by takes DX,DY")?;
                xy[0] += x.trim().parse::<i32>().map_err(|_| "by takes numbers")?;
                xy[1] += y.trim().parse::<i32>().map_err(|_| "by takes numbers")?;
                p.event(MOUSEMOVE, KM_NOTHING, xy, "", time)
            }
            "press" | "release" => {
                let k = key(rest.trim()).ok_or_else(|| format!("no key {rest}"))?;
                p.event(k, if verb == "press" { KM_PRESS } else { KM_RELEASE }, xy, "", time)
            }
            "click" => p.event(LEFTMOUSE, KM_PRESS, xy, "", time) | p.event(LEFTMOUSE, KM_RELEASE, xy, "", time + 1),
            "type" => rest.chars().fold(0, |a, c| {
                a | p.event(EVT_AKEY, KM_PRESS, xy, &c.to_string(), time) | p.event(EVT_AKEY, KM_RELEASE, xy, "", time)
            }),
            "wheel" => {
                let steps: i32 = rest.trim().parse().map_err(|_| "wheel takes a number")?;
                let kind = if steps > 0 { WHEELUPMOUSE } else { WHEELDOWNMOUSE };
                (0..steps.abs()).fold(0, |a, _| a | p.event(kind, KM_PRESS, xy, "", time))
            }
            "find" => {
                // `find TEXT` or `find TEXT@TENTHS`: the pointer onto a button made with that text.
                let (text, tenths) = rest.rsplit_once('@').map_or((rest, 5), |(t, n)| (t, n.parse().unwrap_or(5)));
                window.draw();
                let p = &mut window.program;
                xy = p
                    .find(text.trim(), tenths)
                    .ok_or_else(|| format!("no button {text}; laid out:\n{}", p.button_names()))?;
                p.event(MOUSEMOVE, KM_NOTHING, xy, "", time)
            }
            "show" => {
                window.draw();
                println!("at {},{}: {:?}", xy[0], xy[1], window.program.button_text(xy));
                continue;
            }
            "draw" => {
                window.draw();
                continue;
            }
            _ => return Err(format!("no event {verb}")),
        };
        let playing = if window.program.animation_play { ", playing" } else { "" };
        println!("{step}: {}{playing}", if done == 0 { "not used" } else { "used" });
        window.draw();
    }
    write_png(&out, window.output.size.0, window.output.size.1, &window.output.read_rgba(&window.painter.gpu)?)?;

    let areas = window.program.ctx.area_refs(win).len();
    println!(
        "{}: written by {}.{}{}; {w}x{h} at scale {scale}, {areas} areas, {drawn} regions drawn, on {}",
        path.map_or("start-up file".into(), |p| p.display().to_string()),
        version / 100,
        version % 100,
        if upgraded { " (brought to the current version)" } else { "" },
        window.painter.gpu.describe()
    );
    println!(
        "open {:.2} ms, read the interface {:.2}, lay it out {:.3}, start its scripts {:.1}, meshes and first frame {:.1} (headers and panels {:.1}); program start to frame done {:.0} ms",
        ms(opened),
        ms(read),
        ms(laid_out),
        ms(scripts),
        ms(first_frame),
        ms(buttons),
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
    for p in &window.program.problems {
        println!("not shown as it should: {p}");
    }
    println!("-> {}", out.display());
    Ok(())
}

/// Draws until nothing is tagged: the 3D views gather the samples of their edges over some frames.
fn settle(window: &mut UiWindow) -> Result<(), String> {
    for _ in 0..200 {
        if window.draw() == 0 {
            return wait_idle(&window.painter.gpu);
        }
    }
    Err("the window never comes to rest".into())
}

/// Times drawing again after one region is tagged, the whole window, and laying it out again.
fn redraw_times(window: &mut UiWindow, runs: usize) -> Result<(), String> {
    let win = window.program.win;
    let pick = |window: &UiWindow, spacetype: u8, regiontype: i16| {
        window.program.ctx.area_refs(win).into_iter().find_map(|a| {
            let area = window.program.ctx.area(win, a)?;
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
        settle(window)?;
        for _ in 0..runs {
            if let Some(r) = window.program.ctx.region_mut(win, area, region) {
                r.tag_redraw();
            }
            let t = Instant::now();
            let n = window.draw();
            wait_idle(&window.painter.gpu)?;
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
        screen_refresh(&mut window.program.ctx, win);
        layout.push(ms(t.elapsed()));
        for a in window.program.ctx.area_refs(win) {
            if let Some(a) = window.program.ctx.area_mut(win, a) {
                a.tag_redraw();
            }
        }
        let t = Instant::now();
        window.draw();
        wait_idle(&window.painter.gpu)?;
        whole.push(ms(t.elapsed()));
    }
    settle(window)?;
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
