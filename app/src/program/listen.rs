// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the listening part of wm_event_do_notifiers
// (source/blender/windowmanager/intern/wm_event_system.cc), the message subscriptions of
// ED_region_do_draw (editors/screen/area.cc) and block_message_subscribe
// (editors/interface/interface.cc), v5.3.1.

//! Notifiers and messages reach the window's areas and regions, which say what is drawn again
//! ([`editors::screen::listen`]).

use super::{Content, Program, RegionKey, panel};
use dna::Ptr;
use editors::screen::listen::{self, Lookup, Subject};
use rna::{Data, DataPtr, FileData, PointerRna, PropId, PropRef, RnaData, StructId, UpdateEvent};
use windowmanager::handlers::HandlerContext;
use windowmanager::message_bus::{MsgBus, RnaMessage};
use windowmanager::notifier::Notifier;
use windowmanager::space::SpaceData;

/// Data as messages tell it apart: what kind of pointer it is, and where it points.
type DataKey = (u8, u64);

/// What a subscribed region does with a message.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Notify {
    /// `ED_region_do_msg_notify_tag_redraw`.
    TagRedraw,
    /// `WM_toolsystem_do_msg_notify_tag_refresh`.
    ToolRefresh,
    /// `bpy_msgbus_notify`: a function of a script, by its number.
    Script(u32),
}

/// Who subscribed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Owner {
    Region(RegionKey),
    /// An owner of a script, by its number.
    Script(u32),
}

pub(super) type Bus = MsgBus<StructId, PropId, DataKey, Owner, Notify>;
type Message = RnaMessage<StructId, PropId, DataKey>;

fn data_key(data: &Data) -> Option<DataKey> {
    match data {
        Data::Null => None,
        Data::Dna(at) => Some((1, at.addr.0)),
        // What isn't the file's has no address: one for each is enough, their types differ.
        _ => Some((2, 0)),
    }
}

fn message(ptr: &PointerRna, prop: Option<PropId>) -> Option<Message> {
    let owner = ptr.owner_id.map(|o| (1, o.addr.0));
    Some(RnaMessage { owner, type_: ptr.type_?, data: data_key(&ptr.data), prop })
}

/// The interface's data, which has what was just written.
struct Written<'a>(&'a FileData);

impl Written<'_> {
    fn dna<T: dna::DnaStruct>(&self, codes: &[&[u8; 2]], at: Ptr) -> Option<&T> {
        let id = codes.iter().flat_map(|c| self.0.ids(**c)).find(|i| i.addr == at)?;
        (self.0 as &dyn RnaData).dna::<T>(id).ok()
    }
}

impl Lookup for Written<'_> {
    fn scene_camera(&self, scene: Ptr) -> Ptr {
        self.dna::<dna::Scene>(&[b"SC"], scene).map(|s| s.camera).unwrap_or_default()
    }

    fn object_data(&self, object: Ptr) -> Ptr {
        self.dna::<dna::Object>(&[b"OB"], object).map(|o| o.data).unwrap_or_default()
    }

    fn local_view_maybe_empty(&self, localvd: Ptr) -> bool {
        const LOCAL_MAYBE_EMPTY: i32 = 1 << 2;
        let data: &dyn RnaData = self.0;
        let mut screens = data.ids(*b"SR").into_iter().chain(data.ids(*b"SN"));
        let view = screens.find_map(|s| data.find(s, localvd)).and_then(|at| data.dna::<dna::View3D>(at).ok());
        view.is_some_and(|v| v.runtime.flag & LOCAL_MAYBE_EMPTY != 0)
    }
}

impl Program {
    /// Where the window's workspace is among the data (`WM_window_get_active_workspace`).
    pub(super) fn workspace_address(&self) -> Ptr {
        let workspace = self.ctx.windows.get(self.win).and_then(|w| w.workspace);
        workspace.and_then(|w| self.ctx.workspaces.get(w)).map(|w| w.address).unwrap_or_default()
    }

    /// Gives notifiers to every area and region of the window (`ED_area_do_listen`,
    /// `ED_region_do_listen`).
    pub(super) fn listen(&mut self, notes: &[Notifier], scene: Ptr) {
        let screen = self.ctx.active_screen(self.win).map(|s| s.address).unwrap_or_default();
        {
            let data = self.data.borrow();
            let lookup = Written(&data);
            for aref in self.ctx.area_refs(self.win) {
                let Some(area) = self.ctx.area_mut(self.win, aref) else { continue };
                for note in notes {
                    listen::area_listen(area, note, screen, scene, &lookup);
                }
            }
        }
        self.store_cameras();
    }

    /// `WM_windows_scene_data_sync`: the views that follow the scene take its camera.
    pub(super) fn windows_scene_data_sync(&mut self, scene: Ptr) {
        {
            let data = self.data.borrow();
            for aref in self.ctx.area_refs(self.win) {
                if let Some(area) = self.ctx.area_mut(self.win, aref) {
                    editors::space_view3d::listen::area_scene_sync(area, scene, &Written(&data));
                }
            }
        }
        self.store_cameras();
    }

    /// The cameras of the 3D views, written where buttons and scripts read them.
    fn store_cameras(&mut self) {
        let mut data = self.data.borrow_mut();
        let data: &mut dyn RnaData = &mut *data;
        let Some(manager) = data.ids(*b"WM").first().copied() else { return };
        for aref in self.ctx.area_refs(self.win) {
            let Some(space) = self.ctx.area(self.win, aref).and_then(|a| a.spacedata.first()) else { continue };
            let SpaceData::View3D(view) = &space.data else { continue };
            let at = data.find(manager, space.address).filter(|_| !space.address.is_null());
            let Some(at) = at.filter(|a| data.dna::<dna::View3D>(*a).is_ok_and(|v| v.camera != view.camera)) else {
                continue;
            };
            if let Ok(v) = data.dna_mut::<dna::View3D>(at) {
                v.camera = view.camera;
            }
        }
    }

    /// `WM_msg_publish_rna`.
    pub(super) fn publish(&mut self, ptr: &PointerRna, prop: Option<PropId>) {
        if let Some(m) = message(ptr, prop) {
            self.bus.publish(m);
        }
    }

    /// `WM_msg_publish_rna_prop`, with the names of the type and the property.
    pub(super) fn publish_prop(&mut self, owner: DataPtr, data: DataPtr, type_: &str, prop: &str) {
        let brna = self.scripts.s.brna;
        let Some(t) = brna.struct_find(type_) else { return };
        if let Some(prop) = brna.struct_find_property(t, prop) {
            self.publish(&PointerRna::new(Some(owner), t, Data::Dna(data)), Some(prop));
        }
    }

    /// `WM_msgbus_handle`.
    pub(super) fn msgbus_handle(&mut self) {
        for (owner, notify) in self.bus.handle() {
            match (notify, owner) {
                (Notify::Script(n), _) => self.scripts.msgbus_notify(n),
                (Notify::TagRedraw, Owner::Region((aref, region))) => {
                    if let Some(area) = self.ctx.area_mut(self.win, aref) {
                        listen::region_do_msg_notify_tag_redraw(area, region);
                    }
                }
                (Notify::TagRedraw, Owner::Script(_)) => {}
                (Notify::ToolRefresh, _) => {
                    self.not_ported("the tool system's refresh (WM_toolsystem_do_msg_notify_tag_refresh)");
                }
            }
        }
    }

    /// What scripts ask of the message bus, and of areas and regions.
    pub(super) fn script_event(&mut self, event: UpdateEvent) {
        match event {
            UpdateEvent::MsgSubscribeRna { owner, data, type_: Some(t), prop, by, subscriber } => {
                let ptr =
                    PointerRna { owner_id: owner, ..PointerRna::new(None, t, data.map_or(Data::Null, Data::Dna)) };
                if let Some(m) = message(&ptr, prop) {
                    self.bus.subscribe(m, Owner::Script(by), Notify::Script(subscriber));
                }
            }
            UpdateEvent::MsgClearByOwner { by } => self.bus.clear_by_owner(Owner::Script(by)),
            UpdateEvent::TagRedraw { at } => {
                for aref in self.ctx.area_refs(self.win) {
                    let Some(area) = self.ctx.area_mut(self.win, aref) else { continue };
                    let whole = area.address == at.addr;
                    area.regionbase.iter_mut().filter(|r| whole || r.address == at.addr).for_each(|r| r.tag_redraw());
                }
            }
            _ => {}
        }
    }

    /// What a region wants to hear about once it was drawn: its editor's settings, what its kind asks
    /// for and the properties of its buttons.
    pub(super) fn subscribe(&mut self, key: RegionKey) {
        const OB_MODE_PARTICLE_EDIT: i32 = 1 << 5;
        self.bus.clear_by_owner(Owner::Region(key));
        let place = self.place(key);
        let mode = self.scripts.s.read(|r| {
            let object = r.context.as_ref().and_then(|c| c.object);
            Ok(object.map(|o| r.main()?.dna::<dna::Object>(o).map(|o| o.mode)).transpose()?.unwrap_or(0))
        });
        let particles = mode.is_ok_and(|m| m & OB_MODE_PARTICLE_EDIT != 0);
        let brna = self.scripts.s.brna;
        let anon = |type_: &str, prop: Option<&str>| {
            let t = brna.struct_find(type_)?;
            let prop = match prop {
                Some(p) => Some(brna.struct_find_property(t, p)?),
                None => None,
            };
            Some(RnaMessage { owner: None, type_: t, data: None, prop })
        };
        let mut wanted: Vec<(Message, Notify)> = Vec::new();
        let mut unknown = Vec::new();
        if let (Some(area), Some(region)) = (self.ctx.area(self.win, key.0), self.ctx.region(self.win, key.0, key.1)) {
            let workspace = self.workspace_address();
            for subject in listen::region_message_subscribe(area, region, particles) {
                let (m, notify) = match subject {
                    Subject::Type(t) => (anon(t, None), Notify::TagRedraw),
                    Subject::Prop(t, p) => (anon(t, Some(p)), Notify::TagRedraw),
                    Subject::ToolRefresh(t, p) => (anon(t, Some(p)), Notify::ToolRefresh),
                    Subject::WorkSpace(p) => {
                        let at = Some((1, workspace.0));
                        (anon("WorkSpace", Some(p)).map(|m| RnaMessage { owner: at, data: at, ..m }), Notify::TagRedraw)
                    }
                    Subject::Space => {
                        // An editor this version doesn't read has no settings to change.
                        let Some(space) = place.space else { continue };
                        let ptr = self.scripts.s.read(|r| {
                            let t = r.brna.struct_find("Space").ok_or(rna::RnaError::WrongType)?;
                            r.pointer_create(place.screen, t, Data::Dna(space))
                        });
                        (ptr.ok().and_then(|p| message(&p, None)), Notify::TagRedraw)
                    }
                };
                match m {
                    Some(m) => wanted.push((m, notify)),
                    None => unknown.push((format!("no messages about {subject:?}"), 1)),
                }
            }
        }
        if let Some(shown) = self.shown.get(&key) {
            let mut of_block = |b: &super::Block| {
                for l in b.buttons.iter().filter_map(|b| b.link.as_deref()) {
                    if let (PropRef::Rna(prop), Some(m)) = (l.prop, message(&l.ptr, None)) {
                        wanted.push((RnaMessage { prop: Some(prop), ..m }, Notify::TagRedraw));
                    }
                }
            };
            match &shown.content {
                Content::Header(b) => of_block(b),
                Content::Tree(t) => of_block(&t.block),
                Content::Panels(all, _) => panel::flat(all).iter().for_each(|p| of_block(&p.block)),
            }
        }
        for (m, notify) in wanted {
            self.bus.subscribe(m, Owner::Region(key), notify);
        }
        self.note(unknown);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::super::outliner_ops::tests::{lay_out, open};
    use super::*;
    use editors::screen::draw::{window_drawn, window_paint};
    use std::path::Path;
    use windowmanager::screen::{region_draw, region_type as rgn};
    use windowmanager::space::space_type as st;

    /// Draws everything, as far as listeners and messages know.
    fn draw(p: &mut Program) {
        p.do_notifiers();
        for r in window_paint(&p.ctx, p.win).regions {
            p.subscribe((r.area, r.region));
        }
        lay_out(p);
        window_drawn(&mut p.ctx, p.win);
        assert!(tagged(p).is_empty());
    }

    /// The tagged regions of the three editors: editor, region, and whether the layout stays.
    fn tagged(p: &Program) -> Vec<(u8, i16, bool)> {
        let mut out = Vec::new();
        for a in p.ctx.area_refs(p.win) {
            let area = p.ctx.area(p.win, a).unwrap();
            if !matches!(area.spacetype, st::VIEW3D | st::OUTLINER | st::PROPERTIES) {
                continue;
            }
            for r in area.regionbase.iter().filter(|r| r.runtime.visible && r.runtime.do_draw != 0) {
                out.push((area.spacetype, r.regiontype, r.runtime.do_draw == region_draw::NO_REBUILD));
            }
        }
        out.sort_unstable();
        out
    }

    fn key(p: &Program, spacetype: u8) -> RegionKey {
        let refs = p.ctx.area_refs(p.win);
        let a = refs.into_iter().find(|a| p.ctx.area(p.win, *a).unwrap().spacetype == spacetype).unwrap();
        (a, p.ctx.area(p.win, a).unwrap().region_of_type(rgn::WINDOW).unwrap())
    }

    fn set(p: &mut Program, ptr: impl Fn(&rna::Rna<'_>) -> PointerRna, prop: &str, value: i32) {
        p.scripts
            .s
            .write(|r| {
                let ptr = ptr(r);
                let Some(PropRef::Rna(prop)) = r.struct_find_property(&ptr, prop)? else { panic!("{prop}") };
                if r.brna.prop(prop).type_ == rna::PROP_ENUM {
                    r.enum_set(&ptr, prop, value)?;
                } else {
                    r.boolean_set(&ptr, prop, value != 0)?;
                }
                r.property_update(&ptr, prop)
            })
            .unwrap();
        p.pull_spaces();
        p.do_notifiers();
    }

    /// `tests/data/msgbus_steps.py`, after whose steps Blender's bus told the functions
    /// `msgbus_steps.json` names (tools/msgbus_reference.py).
    #[test]
    fn scripts_are_told_what_blender_tells_them() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut p = open(&root.join("assets/startup.blend"));
        p.do_notifiers();
        // Blender's script that is told of changes runs too.
        p.scripts.py.import("bl_operators.copy_global_transform").unwrap_or_else(|e| panic!("{e}"));
        let read = |name: &str| std::fs::read_to_string(root.join("tests/data").join(name)).unwrap();
        let want: Vec<(String, Vec<String>)> = serde_json::from_str(&read("msgbus_steps.json")).unwrap();
        let module =
            p.scripts.py.run("msgbus_steps", &read("msgbus_steps.py"), false).unwrap_or_else(|e| panic!("{e}"));
        let of = |name: &str| module.vars.borrow().get(name).unwrap().clone();
        let steps = p.scripts.py.iterate(&of("steps")).unwrap();
        assert_eq!(steps.len(), want.len());
        for (step, (name, told)) in steps.iter().zip(&want) {
            p.scripts.py.call_method(&of("log"), "clear", &[]).unwrap();
            p.scripts.py.call(step, &[], &[]).unwrap_or_else(|e| panic!("{name}: {e}"));
            p.do_notifiers();
            let log: Vec<String> =
                p.scripts.py.iterate(&of("log")).unwrap().iter().map(|v| v.display().to_string()).collect();
            assert_eq!(&log, told, "{name}");
        }
    }

    #[test]
    fn names_and_orders_change_as_in_blender() {
        steps_leave_what_blenders_leave("v503_setters.blend", "setters_steps");
    }

    #[test]
    fn active_items_and_names_of_lists_change_as_in_blender() {
        steps_leave_what_blenders_leave("v503_index.blend", "index_steps");
    }

    /// A script of tests/data, with what each of its steps left in Blender (tools/steps.py).
    fn steps_leave_what_blenders_leave(file: &str, name: &str) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut p = open(&root.join("tests/data").join(file));
        p.do_notifiers();
        let read = |name: &str| std::fs::read_to_string(root.join("tests/data").join(name)).unwrap();
        let want: Vec<(String, Vec<String>)> = serde_json::from_str(&read(&format!("{name}.json"))).unwrap();
        let script = read(&format!("{name}.py"));
        let module = p.scripts.py.run(name, &script, false).unwrap_or_else(|e| panic!("{e}"));
        let of = |name: &str| module.vars.borrow().get(name).unwrap().clone();
        let steps = p.scripts.py.iterate(&of("steps")).unwrap();
        assert_eq!(steps.len(), want.len());
        let mut wrong = Vec::new();
        for (step, (name, left)) in steps.iter().zip(&want) {
            p.scripts.py.call_method(&of("log"), "clear", &[]).unwrap();
            for f in [step, &of("state")] {
                if let Err(e) = p.scripts.py.call(f, &[], &[]) {
                    wrong.push(format!("{name}: {e}"));
                }
            }
            p.do_notifiers();
            let log = p.scripts.py.iterate(&of("log")).unwrap();
            let log: Vec<String> = log.iter().map(python::Value::repr).collect();
            if log.len() != left.len() {
                wrong.push(format!("{name}: {} lines, Blender {}", log.len(), left.len()));
            }
            let differ = log.iter().zip(left).filter(|(a, b)| a != b);
            wrong.extend(differ.map(|(a, b)| format!("{name}: {a}\n  Blender: {b}")));
        }
        println!("{name}: {} steps, {} lines differ", steps.len(), wrong.len());
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The value is set, the script goes on, and it is said once.
    #[test]
    fn an_update_that_is_missing_stops_no_script() {
        let mut p = open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/startup.blend"));
        let script = "import bpy\nscene = bpy.data.scenes[0]\nfor n in (True, False, True):\n    \
                      scene.show_subframe = n\nnow = scene.show_subframe\n";
        let module = p.scripts.py.run("changes", script, false).unwrap_or_else(|e| panic!("{e}"));
        assert!(matches!(module.vars.borrow().get("now"), Some(python::Value::Bool(true))));
        p.do_notifiers();
        assert_eq!(p.problems.iter().filter(|m| m.contains("Scene.show_subframe was changed")).count(), 1);
    }

    /// What Blender's listeners and subscriptions give for these changes, by their code.
    #[test]
    fn a_change_draws_the_regions_that_show_it() {
        let mut p = open(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../assets/startup.blend"));
        let view = key(&p, st::VIEW3D);
        let place = p.place(view);
        let (screen, v3d) = (place.screen.unwrap(), place.space.unwrap());
        let shading = v3d.offset(std::mem::offset_of!(dna::View3D, shading));
        let shading = move |r: &rna::Rna<'_>| {
            PointerRna::new(Some(screen), r.brna.struct_find("View3DShading").unwrap(), Data::Dna(shading))
        };
        draw(&mut p);
        let in_view = |all: &[(u8, i16, bool)]| all.iter().all(|t| t.0 == st::VIEW3D && !t.2);
        // Wire, solid, material preview, rendered: the view and its bars, nothing of the others.
        for t in [4, 6, 2, 3] {
            set(&mut p, shading, "type", t);
            let SpaceData::View3D(v) = &p.ctx.area(p.win, view.0).unwrap().spacedata.first().unwrap().data else {
                panic!()
            };
            assert_eq!(i32::from(v.shading.r#type), t);
            let now = tagged(&p);
            assert!(in_view(&now), "{now:?}");
            assert!(now.contains(&(st::VIEW3D, rgn::WINDOW, false)), "{now:?}");
            assert!(now.contains(&(st::VIEW3D, rgn::HEADER, false)), "{now:?}");
            draw(&mut p);
        }
        // The Outliner's own setting: the Outliner alone, both regions by its notifier.
        let place = p.place(key(&p, st::OUTLINER));
        let (screen, outliner) = (place.screen, place.space.unwrap());
        let space = move |r: &rna::Rna<'_>| {
            PointerRna::new(screen, r.brna.struct_find("SpaceOutliner").unwrap(), Data::Dna(outliner))
        };
        set(&mut p, space, "show_restrict_column_select", 1);
        assert_eq!(tagged(&p), [(st::OUTLINER, rgn::WINDOW, false), (st::OUTLINER, rgn::HEADER, false)]);
        draw(&mut p);
        // A new frame: the Outliner's tree is drawn but not made again.
        let scene = p.data.borrow().ids(*b"SC")[0];
        let type_ = (windowmanager::notifier::NC_SCENE | windowmanager::notifier::ND_FRAME) as i32;
        p.scripts.s.send(rna::UpdateEvent::Notifier { type_, id: Some(scene) });
        p.do_notifiers();
        let now = tagged(&p);
        assert!(now.contains(&(st::OUTLINER, rgn::WINDOW, true)) && now.contains(&(st::VIEW3D, rgn::WINDOW, false)));
        assert!(!now.iter().any(|t| (t.0, t.1) == (st::OUTLINER, rgn::HEADER)), "{now:?}");
        draw(&mut p);
        // One about another scene: nothing.
        let other = DataPtr { addr: Ptr(1), ..scene };
        p.scripts.s.send(rna::UpdateEvent::Notifier { type_, id: Some(other) });
        p.do_notifiers();
        assert!(tagged(&p).is_empty());
    }
}
