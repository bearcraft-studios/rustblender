// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! `view`: the program's window: a file's areas with their editors. The edges between areas can be
//! dragged, regions scrolled, tabs and switches pressed. In a 3D view, as the original's defaults:
//! middle mouse drag orbits (turntable), shift + middle mouse pans, the wheel zooms.

use crate::program::{Painter, Program, RegionKey, STARTUP};
use blenkernel::view3d::{RV3D_CAMOB, RV3D_PERSP, viewmatrix_from_rv3d};
use blenloader::BlendFile;
use draw::{Gpu, Renderer};
use editors::screen::edit::screen_refresh;
use editors::screen::geometry::Axis;
use editors::screen::ops::{AreaMove, RegionScale};
use editors::screen::query::{self, FrameCursor};
use interface::window::PICTURE_LINEAR_FORMAT;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windowmanager::event_types::*;
use windowmanager::screen::AzoneKind;
use windowmanager::{AreaRef, read, userdef};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::{CursorIcon, Icon, Window, WindowId};

/// Quaternion product `a * b` (`mul_qt_qtqt`), `[w, x, y, z]`.
fn mul_qt(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] + a[2] * b[0] + a[3] * b[1] - a[1] * b[3],
        a[0] * b[3] + a[3] * b[0] + a[1] * b[2] - a[2] * b[1],
    ]
}

fn axis_angle_qt(axis: [f32; 3], angle: f32) -> [f32; 4] {
    let (s, c) = (angle * 0.5).sin_cos();
    [c, axis[0] * s, axis[1] * s, axis[2] * s]
}

/// `view3d_orbit`, turntable: around the world's Z, then around the view's X axis.
fn orbit(v: &mut dna::RegionView3D, dx: f32, dy: f32) {
    let s = 0.007;
    let q = mul_qt(v.viewquat, axis_angle_qt([0.0, 0.0, 1.0], dx * s));
    let conj = [q[0], -q[1], -q[2], -q[3]];
    let x = mul_qt(mul_qt(conj, [0.0, 1.0, 0.0, 0.0]), q);
    v.viewquat = mul_qt(q, axis_angle_qt([x[1], x[2], x[3]], dy * s));
    if i64::from(v.persp) == RV3D_CAMOB {
        v.persp = RV3D_PERSP as _;
    }
}

fn pan(v: &mut dna::RegionView3D, dx: f32, dy: f32) {
    let s = v.dist * 0.002;
    let m = viewmatrix_from_rv3d(v.viewquat, v.dist, v.ofs, RV3D_PERSP).0;
    let [right, up] = [[m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]]];
    for ((o, r), u) in v.ofs.iter_mut().zip(right).zip(up) {
        *o += r * dx * s + u * dy * s;
    }
}

/// What the pointer is dragging.
enum Drag {
    View(RegionKey),
    /// With where it began.
    Edge(Box<AreaMove>, [i32; 2]),
    Region(Box<RegionScale>),
}

struct Viewer {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    program: Program,
    painter: Painter,
    drag: Option<Drag>,
    /// In the window's pixels, y up.
    cursor: [i32; 2],
    mods: ModifiersState,
    /// When the window opened, for the events' times.
    opened: Instant,
    /// When the next frame of playback is due; `None` while the timeline doesn't play.
    playing: Option<Instant>,
}

struct App {
    path: Option<PathBuf>,
    viewer: Option<Viewer>,
    error: Option<String>,
}

/// The app icon (`assets/app-icon`), for the window's title bar and task bar.
fn window_icon() -> Option<Icon> {
    let (w, h, rgba) =
        crate::image::decode_png_bytes(include_bytes!("../../assets/app-icon/rustblender-64.png")).ok()?;
    Icon::from_rgba(rgba, w, h).ok()
}

fn open(path: Option<&Path>, event_loop: &ActiveEventLoop) -> Result<Viewer, String> {
    let file = match path {
        Some(p) => BlendFile::open(p).map_err(|e| format!("{}: {e}", p.display()))?,
        None => BlendFile::from_bytes(STARTUP.to_vec()).map_err(|e| e.to_string())?,
    };
    let (file, _) = read::open_ui_file(file).map_err(|e| e.to_string())?;
    let (mut ctx, win, own) = crate::ui::read_window(&file, true)?;
    let title = path.map_or_else(|| "(Unsaved)".into(), |p| p.display().to_string());
    let attrs = Window::default_attributes()
        .with_title(format!("{title} - {}", crate::APP_NAME))
        .with_inner_size(PhysicalSize::new(1600, 900))
        .with_window_icon(window_icon());
    let window = Arc::new(event_loop.create_window(attrs).map_err(|e| e.to_string())?);
    let inner = window.inner_size();
    userdef::set_dpi(&mut ctx.user, 96.0 * window.scale_factor() as f32, 1.0);
    if let Some(w) = ctx.windows.get_mut(win) {
        (w.sizex, w.sizey) = (inner.width.max(1) as i32, inner.height.max(1) as i32);
    }
    screen_refresh(&mut ctx, win);
    let program = Program::new(file, ctx, win, own)?;

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(Box::new(
        event_loop.owned_display_handle(),
    )));
    let surface = instance.create_surface(Arc::clone(&window)).map_err(|e| e.to_string())?;
    let gpu = Gpu::for_surface_cached(instance, &surface, crate::cache_dir().as_deref())?;
    let caps = surface.get_capabilities(&gpu.adapter);
    // The window's pictures hold display values already: nothing may convert them again.
    let plain = |f: &&wgpu::TextureFormat| !f.is_srgb() && f.components() == 4 && f.block_copy_size(None) == Some(4);
    let format = caps.formats.iter().find(plain).or(caps.formats.first()).copied().ok_or("no surface format")?;
    let mut config = surface
        .get_default_config(&gpu.adapter, inner.width.max(1), inner.height.max(1))
        .ok_or("surface not supported")?;
    config.format = format.remove_srgb_suffix();
    if config.format != format {
        config.view_formats.push(config.format);
        config.format = format;
    }
    surface.configure(&gpu.device, &config);
    let renderer = Renderer::new(&gpu, PICTURE_LINEAR_FORMAT);
    let painter = Painter::new(gpu, renderer, &program, config.format.remove_srgb_suffix())?;
    Ok(Viewer {
        window,
        surface,
        config,
        program,
        painter,
        drag: None,
        cursor: [-1; 2],
        mods: ModifiersState::empty(),
        opened: Instant::now(),
        playing: None,
    })
}

impl Viewer {
    /// An event for the program's handlers (`wm_event_add_ghostevent`).
    fn send(&mut self, kind: EventType, val: i16, text: &str) {
        let ms = self.opened.elapsed().as_millis() as u64;
        self.program.event(kind, val, self.cursor, text, ms);
        if self.program.is_tagged() {
            self.window.request_redraw();
        }
    }

    /// The modifier keys as events, those that changed.
    fn modifiers(&mut self, now: ModifiersState) {
        let before = self.mods;
        self.mods = now;
        for (bit, kind) in [
            (ModifiersState::SHIFT, EVT_LEFTSHIFTKEY),
            (ModifiersState::CONTROL, EVT_LEFTCTRLKEY),
            (ModifiersState::ALT, EVT_LEFTALTKEY),
            (ModifiersState::SUPER, EVT_OSKEY),
        ] {
            if before.contains(bit) != now.contains(bit) {
                self.send(kind, if now.contains(bit) { KM_PRESS } else { KM_RELEASE }, "");
            }
        }
    }

    /// A key, as Blender names it, and the text it types.
    fn key(&mut self, key: &Key, pressed: bool, text: Option<&str>) {
        let kind = match key {
            Key::Named(NamedKey::Escape) => EVT_ESCKEY,
            Key::Named(NamedKey::Enter) => EVT_RETKEY,
            Key::Named(NamedKey::Backspace) => EVT_BACKSPACEKEY,
            Key::Named(NamedKey::Delete) => EVT_DELKEY,
            Key::Named(NamedKey::Tab) => EVT_TABKEY,
            Key::Named(NamedKey::Space) => EVT_SPACEKEY,
            Key::Named(NamedKey::ArrowLeft) => EVT_LEFTARROWKEY,
            Key::Named(NamedKey::ArrowRight) => EVT_RIGHTARROWKEY,
            Key::Named(NamedKey::ArrowUp) => EVT_UPARROWKEY,
            Key::Named(NamedKey::ArrowDown) => EVT_DOWNARROWKEY,
            Key::Named(NamedKey::Home) => EVT_HOMEKEY,
            Key::Named(NamedKey::End) => EVT_ENDKEY,
            Key::Character(c) => match c.chars().next().map(|c| c.to_ascii_lowercase()) {
                Some(c @ 'a'..='z') => EVT_AKEY + (c as i16 - 'a' as i16),
                Some(c @ '0'..='9') => EVT_ZEROKEY + (c as i16 - '0' as i16),
                Some('-') => EVT_MINUSKEY,
                Some('.') => EVT_PERIODKEY,
                _ => EVT_AKEY,
            },
            _ => return,
        };
        let text = if pressed { text.unwrap_or("") } else { "" };
        self.send(kind, if pressed { KM_PRESS } else { KM_RELEASE }, text);
    }

    fn redraw(&mut self) {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                self.surface.configure(&self.painter.gpu.device, &self.config);
                return;
            }
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.config.format.remove_srgb_suffix()),
            ..Default::default()
        });
        let size = (self.config.width, self.config.height);
        self.play();
        // Each picture of the window is put together anew: what was on the last but one isn't known.
        self.painter.draw(&mut self.program, &view, size, true);
        self.painter.gpu.queue.present(frame);
        if self.program.is_tagged() || self.playing.is_some() {
            self.window.request_redraw();
        }
    }

    /// Steps the timeline while it plays, a frame each `1 / fps` (frames aren't skipped).
    fn play(&mut self) {
        let Some(due) = self.playing else { return };
        let now = Instant::now();
        if now < due {
            return;
        }
        if self.program.frame_step().is_none() {
            self.playing = None;
            return;
        }
        if let Err(e) = self.painter.frame_changed(&self.program) {
            log::warn!("{e}");
        }
        let step = Duration::from_secs_f64(1.0 / self.program.fps().max(1e-3));
        self.playing = Some(due.max(now - step) + step);
    }

    fn resize(&mut self, size: PhysicalSize<u32>) {
        (self.config.width, self.config.height) = (size.width.max(1), size.height.max(1));
        self.surface.configure(&self.painter.gpu.device, &self.config);
        let p = &mut self.program;
        if let Some(w) = p.ctx.windows.get_mut(p.win) {
            (w.sizex, w.sizey) = (size.width.max(1) as i32, size.height.max(1) as i32);
        }
        screen_refresh(&mut p.ctx, p.win);
        self.window.request_redraw();
    }

    /// The pointer moved to a place of the window.
    fn moved(&mut self, to: [i32; 2]) {
        let by = [(to[0] - self.cursor[0]) as f32, (to[1] - self.cursor[1]) as f32];
        self.cursor = to;
        let p = &mut self.program;
        let win = p.win;
        match &mut self.drag {
            Some(Drag::View(key)) => {
                let key = *key;
                let shift = self.mods.shift_key();
                if let Some(v) = p.view(key) {
                    if shift { pan(v, by[0], by[1]) } else { orbit(v, by[0], -by[1]) }
                }
                p.tag(key);
                self.painter.set_navigating(true);
            }
            Some(Drag::Edge(m, from)) => {
                let delta = if m.axis == Axis::Vertical { to[0] - from[0] } else { to[1] - from[1] };
                m.apply(&mut p.ctx, delta);
                screen_refresh(&mut p.ctx, win);
            }
            Some(Drag::Region(r)) => {
                r.drag(&mut p.ctx, to);
                screen_refresh(&mut p.ctx, win);
            }
            None => {
                let frame = query::set_active_region(&mut p.ctx, win, to);
                let cursor = match frame {
                    Some(FrameCursor::MoveX) => CursorIcon::EwResize,
                    Some(FrameCursor::MoveY) => CursorIcon::NsResize,
                    Some(FrameCursor::MoveBoth) => CursorIcon::Move,
                    Some(FrameCursor::Edit) => CursorIcon::Crosshair,
                    Some(FrameCursor::Default) | None => CursorIcon::Default,
                };
                self.window.set_cursor(cursor);
                let ms = self.opened.elapsed().as_millis() as u64;
                p.event(MOUSEMOVE, KM_NOTHING, to, "", ms);
            }
        }
        if self.program.is_tagged() {
            self.window.request_redraw();
        }
    }

    fn pressed(&mut self, button: MouseButton) {
        let (at, p) = (self.cursor, &mut self.program);
        let win = p.win;
        match button {
            MouseButton::Middle => self.drag = p.view_at(at).map(|(key, _)| Drag::View(key)),
            MouseButton::Left if !p.popups.is_empty() => {
                return self.send(LEFTMOUSE, KM_PRESS, "");
            }
            MouseButton::Right => return self.send(RIGHTMOUSE, KM_PRESS, ""),
            MouseButton::Left => {
                // The zones along regions that can be dragged wider, then the edges between areas.
                let zone = p.ctx.area_refs(win).into_iter().find_map(|aref| {
                    let a = p.ctx.area(win, aref).filter(|_| matches!(aref, AreaRef::Screen(_)))?;
                    match query::actionzone_find_xy(&p.ctx.user, a, at)?.kind {
                        AzoneKind::Region(region, edge) => Some((aref, region, edge)),
                        _ => None,
                    }
                });
                if let Some((aref, region, edge)) = zone {
                    self.drag = RegionScale::start(&mut p.ctx, win, aref, (region, edge), at)
                        .map(|r| Drag::Region(Box::new(r)));
                } else if let Some(m) = AreaMove::start(&mut p.ctx, win, at, false, false) {
                    self.drag = Some(Drag::Edge(Box::new(m), at));
                } else {
                    return self.send(LEFTMOUSE, KM_PRESS, "");
                }
            }
            _ => {}
        }
        if self.program.is_tagged() {
            self.window.request_redraw();
        }
    }

    fn released(&mut self, button: MouseButton) {
        let p = &mut self.program;
        match self.drag.take() {
            Some(Drag::View(key)) => {
                self.painter.set_navigating(false);
                p.tag(key);
            }
            Some(Drag::Edge(m, _)) => m.finish(&mut p.ctx),
            Some(Drag::Region(r)) => r.finish(&mut p.ctx, self.cursor, 3),
            None => {
                let kind = match button {
                    MouseButton::Left => LEFTMOUSE,
                    MouseButton::Right => RIGHTMOUSE,
                    MouseButton::Middle => MIDDLEMOUSE,
                    _ => return,
                };
                return self.send(kind, KM_RELEASE, "");
            }
        }
        screen_refresh(&mut p.ctx, p.win);
        self.window.request_redraw();
    }

    fn wheel(&mut self, steps: f32) {
        let p = &mut self.program;
        if let Some((key, v)) = p.view_at(self.cursor) {
            v.dist = (v.dist * 1.2f32.powf(-steps)).max(1e-3);
            p.tag(key);
        } else if steps != 0.0 {
            return self.send(if steps > 0.0 { WHEELUPMOUSE } else { WHEELDOWNMOUSE }, KM_PRESS, "");
        }
        if self.program.is_tagged() {
            self.window.request_redraw();
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.viewer.is_none() {
            match open(self.path.as_deref(), event_loop) {
                Ok(v) => self.viewer = Some(v),
                Err(e) => {
                    self.error = Some(e);
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(v) = self.viewer.as_mut() else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => v.resize(size),
            WindowEvent::RedrawRequested => v.redraw(),
            WindowEvent::ModifiersChanged(m) => v.modifiers(m.state()),
            WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => v.pressed(button),
            WindowEvent::MouseInput { state: ElementState::Released, button, .. } => v.released(button),
            WindowEvent::CursorMoved { position, .. } => {
                let y = v.config.height as i32 - 1 - position.y as i32;
                v.moved([position.x as i32, y]);
            }
            // The default key map's Space: play or stop (`screen.animation_play`).
            WindowEvent::KeyboardInput { event, .. }
                if event.state.is_pressed() && !event.repeat && event.logical_key == Key::Named(NamedKey::Space) =>
            {
                v.playing = match v.playing {
                    Some(_) => None,
                    None => Some(Instant::now()),
                };
                v.window.request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                v.key(&event.logical_key, event.state.is_pressed(), event.text.as_deref());
            }
            WindowEvent::MouseWheel { delta, .. } => v.wheel(match delta {
                MouseScrollDelta::LineDelta(_, y) => y,
                MouseScrollDelta::PixelDelta(p) => (p.y / 50.0) as f32,
            }),
            _ => {}
        }
    }
}

/// Opens a file, or the start-up file, in the program's window.
pub fn run(path: Option<&Path>) -> Result<(), String> {
    let event_loop = EventLoop::new().map_err(|e| e.to_string())?;
    let mut app = App { path: path.map(Path::to_path_buf), viewer: None, error: None };
    event_loop.run_app(&mut app).map_err(|e| e.to_string())?;
    match app.error {
        Some(e) => Err(e),
        None => Ok(()),
    }
}
