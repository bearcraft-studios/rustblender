// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a change costs: only what the depsgraph evaluated again is extracted and sent to the GPU, a
//! view that is only drawn again sends no geometry, and the picture is the one of a scene built anew.
//! `tests/data/v503_many.blend` and `v503_many_changed.blend` are made by `tools/make_many_objects_scene.py`.

use super::outliner_ops::tests::open;
use super::*;
use draw::engine::{GpuStart, Offscreen, wait_idle};
use gpu::uploads;
use std::path::Path;
use std::time::Instant;

const SIZE: (u32, u32) = (1920, 1080);

pub(super) struct Window {
    pub(super) p: Program,
    pub(super) painter: Painter,
    out: Offscreen,
}

/// What one change took: following it and the first drawing in ms, all bytes until the view had settled,
/// and the redraws until then.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cost {
    notify: f64,
    draw: f64,
    pub(super) bytes: u64,
    redraws: usize,
}

impl Window {
    pub(super) fn open(path: &Path) -> Option<Window> {
        let Ok((gpu, renderer)) = GpuStart::headless(interface::window::PICTURE_LINEAR_FORMAT, None).wait() else {
            println!("no GPU, nothing drawn");
            return None;
        };
        let p = open(path);
        let out = Offscreen::new(&gpu, SIZE.0, SIZE.1, WINDOW_FORMAT);
        let painter = Painter::new(gpu, renderer, &p, WINDOW_FORMAT).unwrap();
        Some(Window { p, painter, out })
    }

    fn draw(&mut self) -> usize {
        self.painter.draw(&mut self.p, &self.out.view, SIZE, false)
    }

    /// Draws until every view has all its samples.
    fn settle(&mut self) -> usize {
        (0..64).take_while(|_| self.p.is_tagged() && self.draw() != 0).count()
    }

    pub(super) fn views(&self) -> Vec<RegionKey> {
        let views = window_paint(&self.p.ctx, self.p.win).regions.into_iter();
        views.filter(|r| r.spacetype == 1 && r.regiontype == 0).map(|r| (r.area, r.region)).collect()
    }

    pub(super) fn redraw_views(&mut self) {
        self.views().into_iter().for_each(|v| self.p.tag(v));
    }

    pub(super) fn cost(&mut self, change: impl FnOnce(&mut Window)) -> Cost {
        self.settle();
        wait_idle(&self.painter.gpu).unwrap();
        let before = uploads::bytes();
        change(self);
        let t = Instant::now();
        self.p.do_notifiers();
        let notify = t.elapsed().as_secs_f64() * 1e3;
        let t = Instant::now();
        self.draw();
        let sent = t.elapsed();
        wait_idle(&self.painter.gpu).unwrap();
        log::debug!("window: FIRST sent in {sent:?}, the GPU done at {:?}", t.elapsed());
        let draw = t.elapsed().as_secs_f64() * 1e3;
        let redraws = 1 + self.settle();
        Cost { notify, draw, bytes: uploads::bytes() - before, redraws }
    }

    /// A script's assignment to a number of `id`, or of what `path` finds in it.
    fn set(&mut self, code: [u8; 2], name: &str, path: &str, prop: &str, index: i32, value: f32) {
        let done = self.p.scripts.s.write(|r| {
            let main = r.main()?;
            let is = |at: &rna::DataPtr| main.dna::<dna::ID>(*at).is_ok_and(|i| dna::str_of(&i.name[2..]) == name);
            let at = main.ids(code).into_iter().find(is).unwrap_or_else(|| panic!("no {name}"));
            let mut data = r.id_pointer_create(at)?;
            if !path.is_empty() {
                let found = r.path_resolve(&data, path)?.unwrap_or_else(|| panic!("no {name} {path}"));
                data = if found.item.is_null() { found.ptr } else { found.item };
            }
            let prop = r.brna.struct_find_property(data.type_.unwrap(), prop).unwrap();
            match r.brna.prop(prop).type_ {
                rna::PROP_INT => r.int_set(&data, prop, value as i32)?,
                rna::PROP_BOOLEAN => r.boolean_set_array(&data, prop, &[value != 0.0; 1])?,
                _ if index < 0 => r.float_set(&data, prop, value)?,
                _ => {
                    let mut all = r.float_get_array(&data, prop)?;
                    all[index as usize] = value;
                    r.float_set_array(&data, prop, &all)?;
                }
            }
            if let Err(e) = r.property_update(&data, prop) {
                println!("{e}");
            }
            Ok(())
        });
        done.unwrap();
    }

    pub(super) fn picture(&mut self) -> Vec<u8> {
        self.settle();
        self.out.read_rgba(&self.painter.gpu).unwrap()
    }
}

/// The changes of `tools/make_many_objects_scene.py`'s second file, with what each may send in all the
/// drawings until the view is still: what differs besides the settings that go with every drawing.
const CHANGES: [(&str, Change, u64); 5] = [
    ("an object moved", (b"OB", "Object0007", "", "location", 2, 0.7), 4_000),
    ("a vertex moved", (b"ME", "Mesh0007", "vertices[3]", "co", 2, 0.8), 6_000),
    ("an object with modifiers moved", (b"OB", "Object0010", "", "location", 2, 0.6), 4_000),
    ("a modifier changed", (b"OB", "Object0010", "modifiers[\"Subdivision\"]", "levels", -1, 2.0), 30_000),
    ("a parent moved", (b"OB", "Parent0013", "", "location", 2, 0.5), 4_000),
];
type Change = (&'static [u8; 2], &'static str, &'static str, &'static str, i32, f32);

/// The picture is Blender's: its own changes to the file, opened by us, give the same one.
#[test]
fn a_change_sends_only_what_changed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("tests/data");
    let Some(mut w) = Window::open(&root.join("v503_many.blend")) else { return };
    let start = w.picture();
    let redraw = w.cost(Window::redraw_views);
    println!("UPLOAD a redraw: {redraw:?}");
    assert!(redraw.bytes < 6_000);
    // The same scene again: every sample's settings, which don't depend on what is in it.
    let still = w.cost(|w| {
        w.painter.frame_changed(&w.p).unwrap();
        w.redraw_views();
    });
    println!("UPLOAD all samples again: {still:?}");
    assert!(still.redraws > 1 && still.bytes < 80_000);
    for (what, (code, name, path, prop, index, value), most) in CHANGES {
        let c = w.cost(|w| w.set(*code, name, path, prop, index, value));
        assert_eq!(c.redraws, still.redraws);
        let sent = c.bytes.saturating_sub(still.bytes);
        println!("UPLOAD {what}: {sent} bytes besides the settings, {c:?}");
        assert!(sent < most, "{what}: {sent} bytes");
        let again = w.cost(|_| ());
        assert_eq!(again.bytes, 0, "{what}: nothing is left to do");
    }
    let changed = w.picture();
    let mut theirs = Window::open(&root.join("v503_many_changed.blend")).unwrap();
    let theirs = theirs.picture();
    let differ = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a != b).count();
    let (moved, wrong) = (differ(&start, &changed), differ(&theirs, &changed));
    println!("UPLOAD {moved} pixels changed, {wrong} differ from the file Blender changed");
    assert!(moved > 100 && wrong == 0, "{moved} pixels changed, {wrong} are wrong");
}

/// The points of a mesh with arrays of more than 64 KB, changed by a script as Blender's script changed them
/// (`make_many_objects_scene.py -- v503_grid.blend 0 90 v503_grid_changed.blend`).
#[test]
fn a_script_edits_a_big_mesh() {
    const EDIT: &str = "import bpy\nvertices = bpy.data.meshes['Grid'].vertices\nfor i in range(90):\n    \
                        vertices[90 * 45 + i].co.z = 1.5\n";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("tests/data");
    let Some(mut w) = Window::open(&root.join("v503_grid.blend")) else { return };
    let start = w.picture();
    // What opening the window has left.
    w.p.data.borrow_mut().take_changes();
    w.p.scripts.py.run("edit", EDIT, false).unwrap_or_else(|e| panic!("{e}"));
    let written: Vec<_> = w.p.data.borrow_mut().take_changes();
    let bytes: usize =
        written.iter().map(|c| if let rna::ChangeKind::Bytes(_, b) = &c.what { b.len() } else { 0 }).sum();
    assert_eq!(bytes, 90 * 4, "only what the script wrote goes on to the scene");
    drop(w);
    let mut w = Window::open(&root.join("v503_grid.blend")).unwrap();
    w.p.scripts.py.run("edit", EDIT, false).unwrap_or_else(|e| panic!("{e}"));
    w.p.do_notifiers();
    let changed = w.picture();
    let mut theirs = Window::open(&root.join("v503_grid_changed.blend")).unwrap();
    let theirs = theirs.picture();
    let differ = |a: &[u8], b: &[u8]| a.chunks(4).zip(b.chunks(4)).filter(|(a, b)| a != b).count();
    let (moved, wrong) = (differ(&start, &changed), differ(&theirs, &changed));
    println!("UPLOAD big mesh: {moved} pixels changed, {wrong} differ from the file Blender changed");
    assert!(moved > 100 && wrong == 0, "{moved} pixels changed, {wrong} are wrong");
}

/// Prints what changes cost in the scene `RUSTBLENDER_SCENE` names.
#[test]
#[ignore = "a measurement"]
fn cost_of_changes() {
    let Some(path) = std::env::var_os("RUSTBLENDER_SCENE") else { return };
    let _ = env_logger::Builder::from_default_env().is_test(true).try_init();
    let mut w = Window::open(Path::new(&path)).unwrap();
    w.settle();
    let mut say = |what: &str, change: &dyn Fn(&mut Window)| {
        let mut all: Vec<Cost> = (0..21).map(|_| w.cost(change)).collect();
        let bytes = all[0].bytes;
        all.sort_by(|a, b| (a.notify + a.draw).total_cmp(&(b.notify + b.draw)));
        let c = all[10];
        println!("UPLOAD {what}: notifiers {:.2} ms, first drawing {:.2} ms, {bytes} bytes", c.notify, c.draw);
    };
    let step = std::cell::Cell::new(0.0);
    let next = || {
        step.set(step.get() + 0.01);
        step.get()
    };
    say("a redraw", &Window::redraw_views);
    say("all samples again", &|w| {
        w.painter.frame_changed(&w.p).unwrap();
        w.redraw_views();
    });
    let grid = path.to_string_lossy().contains("grid");
    if grid {
        say("Grid moved", &|w| w.set(*b"OB", "Grid", "", "location", 2, next()));
        say("Grid's modifier", &|w| w.set(*b"OB", "Grid", "modifiers[\"Smooth\"]", "factor", -1, next()));
    } else {
        for (what, (code, name, path, prop, index, _), _) in CHANGES {
            let value = |n: f32| if index < 0 { ((n * 100.0) as i32 % 2 + 1) as f32 } else { n };
            say(what, &|w| w.set(*code, name, path, prop, index, value(next())));
        }
    }
}
