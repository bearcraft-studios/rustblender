// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The scripts' side of the running program: the classes they registered, the data they see, and
//! drawing with them.
//!
//! Ported in behaviour from python/intern/bpy_rna.cc (types as classes, `register_class`) and
//! makesrna/intern/rna_ui.cc (how panels, headers and menus are polled and drawn) (v5.3.1).

use crate::layout::{Arg, Layout, Step};
use crate::modules;
use crate::object::{Struct, failed, pointer};
use blenfont::Icon;
use editors::context::{Context, Member, Reader};
use editors::interface::items::{Items, Operation};
use editors::interface::layout::LayoutId;
use editors::interface::panel::{Contents, Fill, PanelKind};
use editors::interface::templates;
use editors::interface::ui_list::{self, ListDyn};
use editors::space_buttons;
use python::{Class, Instance, Interp, Kwargs, PyError, Res, Value, object};
use rna::{BlenderRna, Data, PointerRna, PropId, Rna, RnaData, StructId};
use rustc_hash::FxHashMap;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// The data of the running program, shared with the scripts.
pub type Shared = Rc<RefCell<dyn RnaData>>;

/// A class a script registered.
#[derive(Clone)]
pub struct Registered {
    /// `Panel`, `Menu`, `Header`, `UIList`, `Operator` and so on.
    pub kind: &'static str,
    pub idname: String,
    pub class: Rc<Class>,
}

/// Types of one region.
pub type RegionTypes = Rc<[Registered]>;

/// What the scripts of a program know and share.
pub struct Session {
    pub brna: &'static BlenderRna,
    data: Shared,
    /// Where the pointer is, for `bpy.context`.
    pub place: RefCell<Context>,
    /// The user's settings (`U`), wherever the pointer is.
    pub preferences: Cell<Option<rna::DataPtr>>,
    classes: RefCell<FxHashMap<StructId, Rc<Class>>>,
    root: Rc<Class>,
    registered: RefCell<Vec<Registered>>,
    /// The panels and headers of each editor's regions, found once until something is registered.
    region_types: RefCell<FxHashMap<[String; 3], RegionTypes>>,
    /// What went wrong while drawing, with how often.
    pub problems: RefCell<Vec<(String, usize)>>,
    /// What the changes ask of the program, until it takes them.
    events: RefCell<Vec<rna::UpdateEvent>>,
    /// Who asked `bpy.msgbus` to be told what.
    pub(crate) subscribers: RefCell<crate::msgbus::Subscribers>,
    /// Which panels inside panels were opened or closed.
    pub open: RefCell<FxHashMap<String, bool>>,
    /// What the lists have while the program runs (`uiList::dyn_data`).
    pub lists: RefCell<FxHashMap<rna::DataPtr, ListDyn>>,
}

const KINDS: [&str; 12] = [
    "Panel",
    "Menu",
    "Header",
    "UIList",
    "Operator",
    "Macro",
    "PropertyGroup",
    "AddonPreferences",
    "AssetShelf",
    "FileHandler",
    "RenderEngine",
    "KeyingSetInfo",
];

/// A class without attributes of its own.
pub fn plain_class(name: &str, module: &str, base: Option<&Rc<Class>>) -> Rc<Class> {
    Class::new(Class {
        name: name.into(),
        module: module.into(),
        bases: base.cloned().into_iter().collect(),
        order: base.map(|b| std::iter::once(b.clone()).chain(b.order.iter().cloned()).collect()).unwrap_or_default(),
        attributes: RefCell::default(),
        names: RefCell::default(),
        made_from: RefCell::default(),
    })
}

/// `bpy_struct`, with the function `bpy_types` calls by the class instead of by the data.
fn root_class() -> Rc<Class> {
    let class = plain_class("bpy_struct", "bpy_types", None);
    let resolve = Value::native_method("path_resolve", |py, args, kwargs| {
        let me = args.first().cloned().unwrap_or(Value::None);
        match me.downcast::<Struct>() {
            // Without its value, `coerce=False` gives the property itself.
            Some(s) => {
                let path = args.get(1).and_then(Value::as_str).unwrap_or_default();
                let coerce = args.get(2).or_else(|| kwargs.iter().find(|k| &*k.0 == "coerce").map(|k| &k.1));
                if matches!(coerce, Some(Value::Bool(false))) {
                    s.resolve_property(py, path)
                } else {
                    s.resolve(py, path)
                }
            }
            None => py.error("TypeError", "path_resolve() needs data"),
        }
    });
    class.set(&"path_resolve".into(), resolve);
    class
}

/// Every data-block of a type.
pub fn all_of(r: &Rna<'_>, type_: Option<StructId>) -> Vec<PointerRna> {
    let (Some(t), Ok(main)) = (type_, r.main()) else { return Vec::new() };
    let name = &*r.brna.srna(t).identifier;
    let codes = (b'A'..=b'Z').flat_map(|a| (b'A'..=b'Z').map(move |b| [a, b]));
    let code = codes.filter(|c| rna::rna_id_type_name(c) == Some(name));
    code.flat_map(|c| main.ids(c)).filter_map(|id| r.id_pointer_create(id).ok()).collect()
}

/// The place a workspace has among the tabs (`id_order_compare`): its number, then its name.
pub fn order_of(r: &Rna<'_>, p: &PointerRna) -> (i32, Vec<u8>) {
    let id = p.owner_id;
    let name = id.and_then(|id| Some(r.main().ok()?.dna::<dna::ID>(id).ok()?.name));
    let is_workspace = name.is_some_and(|n| n.starts_with(b"WS"));
    let order = id.filter(|_| is_workspace).and_then(|id| Some(r.main().ok()?.dna::<dna::WorkSpace>(id).ok()?.order));
    (order.unwrap_or(0), name.map(|n| n.iter().take_while(|c| **c != 0).copied().collect()).unwrap_or_default())
}

impl Session {
    #[must_use]
    pub fn new(brna: &'static BlenderRna, data: Shared) -> Rc<Session> {
        Rc::new(Session {
            brna,
            data,
            place: RefCell::default(),
            preferences: Cell::default(),
            classes: RefCell::default(),
            root: root_class(),
            registered: RefCell::default(),
            region_types: RefCell::default(),
            problems: RefCell::default(),
            events: RefCell::default(),
            subscribers: RefCell::default(),
            open: RefCell::default(),
            lists: RefCell::default(),
        })
    }

    /// The context's place, with the preferences.
    #[must_use]
    pub fn here(&self) -> Context {
        let place = *self.place.borrow();
        Context { preferences: place.preferences.or(self.preferences.get()), ..place }
    }

    /// Reads data.
    pub fn read<T>(&self, f: impl FnOnce(&Rna<'_>) -> rna::Res<T>) -> rna::Res<T> {
        let data = self.data.borrow();
        let mut r = Rna::new(self.brna, &*data);
        let place = self.here();
        r.context = Some(Reader { c: &place, rna: &r }.pointers());
        f(&r)
    }

    /// Changes data. What has to follow a change is for the program to take ([`Session::take_events`]).
    pub fn write<T>(&self, f: impl FnOnce(&mut Rna<'_>) -> rna::Res<T>) -> rna::Res<T> {
        let context = self.read(|r| Ok(r.context))?;
        let mut data = self.data.borrow_mut();
        let mut r = Rna::new_mut(self.brna, &mut *data);
        r.context = context;
        let done = f(&mut r);
        // Also of a change that failed half way.
        self.events.borrow_mut().append(&mut r.events);
        done
    }

    /// What the changes since the last time ask for, in their order (the notifiers of
    /// `wmWindowManagerRuntime::notifier_queue`, and what Blender does within the update itself).
    pub fn take_events(&self) -> Vec<rna::UpdateEvent> {
        self.events.take()
    }

    /// Asks for what has to follow a change the program made itself.
    pub fn send(&self, event: rna::UpdateEvent) {
        self.events.borrow_mut().push(event);
    }

    /// Notes something that didn't work, without stopping the rest.
    pub fn problem(&self, text: String) {
        let mut all = self.problems.borrow_mut();
        match all.iter_mut().find(|p| p.0 == text) {
            Some(p) => p.1 += 1,
            None => {
                log::debug!("{text}");
                all.push((text, 1));
            }
        }
    }

    pub fn type_name(&self, ptr: &PointerRna) -> String {
        ptr.type_.map_or_else(|| "bpy_struct".to_owned(), |t| self.brna.srna(t).identifier.to_string())
    }

    // Types.

    /// `bl_rna`: a type as data itself.
    pub fn definition(self: &Rc<Session>, t: StructId) -> Value {
        let of = self.brna.struct_find("Struct");
        of.map_or(Value::None, |s| pointer(self, PointerRna::new(None, s, Data::Struct(t))))
    }

    /// `pyrna_srna_Subtype`: the class of a type, with what `bpy_types` adds to it.
    pub fn class_of(self: &Rc<Session>, t: StructId) -> Rc<Class> {
        if let Some(c) = self.classes.borrow().get(&t) {
            return c.clone();
        }
        let base = match self.brna.srna(t).base {
            Some(b) => self.class_of(b),
            None => self.root.clone(),
        };
        let class = plain_class(&self.brna.srna(t).identifier, "bpy.types", Some(&base));
        class.set(&"bl_rna".into(), self.definition(t));
        self.classes.borrow_mut().insert(t, class.clone());
        class
    }

    /// Takes the classes of `bpy_types` for the types of their names.
    pub fn extend_types(self: &Rc<Session>, module: &Value) {
        let Value::Module(m) = module else { return };
        for (name, v) in m.vars.borrow().iter() {
            if let (Value::Class(c), Some(t)) = (v, self.brna.struct_find(name)) {
                // Its own: the one `find` gives may be that of its base.
                c.set(&"bl_rna".into(), self.definition(t));
                self.classes.borrow_mut().insert(t, c.clone());
            }
        }
    }

    #[must_use]
    pub fn root_class(&self) -> Rc<Class> {
        self.root.clone()
    }

    pub fn is_a(&self, t: StructId, class: &Class) -> bool {
        let mut at = Some(t);
        while let Some(t) = at {
            if self.classes.borrow().get(&t).is_some_and(|c| c.is_subclass(class)) {
                return true;
            }
            at = self.brna.srna(t).base;
        }
        std::ptr::eq(&*self.root, class)
    }

    /// The names of custom properties.
    pub fn custom_names(&self, ptr: &PointerRna) -> Vec<String> {
        self.read(|r| {
            let Some(group) = r.struct_idprops(ptr, false)? else { return Ok(Vec::new()) };
            let main = r.main()?;
            let all = rna::IdProp::new(main, group)?.children()?;
            all.into_iter().map(|c| rna::IdProp::new(main, c).map(|p| p.name())).collect()
        })
        .unwrap_or_default()
    }

    // Registering.

    /// `register_class`.
    pub fn register(self: &Rc<Session>, py: &mut Interp, class: &Rc<Class>) -> Res<()> {
        let Some(kind) = KINDS.iter().copied().find(|k| class.derives_from(k)) else {
            return py.error("ValueError", format!("register_class(...): {} is no type Blender knows", class.name));
        };
        let own = class.attributes.borrow().get("bl_idname").cloned();
        let idname = own.as_ref().and_then(Value::as_str).map_or_else(|| class.name.to_string(), str::to_owned);
        class.set(&"is_registered".into(), Value::Bool(true));
        if own.is_none() {
            class.set(&"bl_idname".into(), Value::str(&idname));
        }
        {
            self.region_types.borrow_mut().clear();
            let mut all = self.registered.borrow_mut();
            all.retain(|r| r.kind != kind || r.idname != idname);
            all.push(Registered { kind, idname, class: class.clone() });
        }
        // A class may want to prepare itself.
        if let Some(f) = py.find_attribute(&Value::Class(class.clone()), &"register".into())? {
            py.call(&f, &[], &[])?;
        }
        Ok(())
    }

    pub fn unregister(&self, class: &Rc<Class>) {
        class.set(&"is_registered".into(), Value::Bool(false));
        self.region_types.borrow_mut().clear();
        self.registered.borrow_mut().retain(|r| !Rc::ptr_eq(&r.class, class));
    }

    #[must_use]
    pub fn class(&self, kind: &str, idname: &str) -> Option<Rc<Class>> {
        self.registered.borrow().iter().find(|r| r.kind == kind && r.idname == idname).map(|r| r.class.clone())
    }

    /// The class scripts find in `bpy.types` under a name.
    pub fn registered_named(&self, name: &str) -> Option<Rc<Class>> {
        self.registered.borrow().iter().find(|r| r.idname == name || *r.class.name == *name).map(|r| r.class.clone())
    }

    /// Everything registered of a kind, in order.
    #[must_use]
    pub fn all(&self, kind: &str) -> Vec<Registered> {
        self.registered.borrow().iter().filter(|r| r.kind == kind).cloned().collect()
    }

    /// The `Panel` or `Header` types of a region (`ARegionType::paneltypes`, `headertypes`), in the order they
    /// ask for, then as they came.
    #[must_use]
    pub fn types_of_region(&self, kind: &str, space: &str, region: &str) -> RegionTypes {
        let key = [kind, space, region].map(str::to_owned);
        if let Some(found) = self.region_types.borrow().get(&key) {
            return found.clone();
        }
        // Headers may leave the region out.
        let of = |r: &Registered, name| self.word(&r.class, name);
        let of_region = |r: &Registered| match of(r, "bl_region_type") {
            Some(name) => name == region,
            None => kind == "Header" && region == "HEADER",
        };
        let is = |r: &&Registered| r.kind == kind && of(r, "bl_space_type").as_deref() == Some(space) && of_region(r);
        let mut found: Vec<Registered> = self.registered.borrow().iter().filter(is).cloned().collect();
        if kind == "Panel" {
            found.sort_by_key(|r| r.class.find("bl_order").and_then(|v| v.as_int()).unwrap_or(0));
        }
        let found: RegionTypes = found.into();
        self.region_types.borrow_mut().insert(key, found.clone());
        found
    }

    // Asking a class.

    #[must_use]
    pub fn word(&self, class: &Class, name: &str) -> Option<String> {
        class.find(name).and_then(|v| v.as_str().map(str::to_owned))
    }

    #[must_use]
    pub fn label(&self, class: &Class) -> String {
        self.word(class, "bl_label").unwrap_or_default()
    }

    /// Its own, or what its documentation says.
    #[must_use]
    pub fn description(&self, class: &Class) -> String {
        self.word(class, "bl_description").or_else(|| self.word(class, "__doc__")).unwrap_or_default()
    }

    /// `bpy.context`.
    pub fn context_value(self: &Rc<Session>) -> Value {
        let t = self.brna.struct_find("Context");
        t.map_or(Value::None, |t| object(Struct { s: self.clone(), ptr: PointerRna::new(None, t, Data::Main) }))
    }

    pub fn context_member(self: &Rc<Session>, py: &Interp, name: &str) -> Res<Option<Value>> {
        let place = self.here();
        let found = self.read(|r| Reader { c: &place, rna: r }.member(name));
        Ok(match found.map_err(|e| failed(py, &format!("Context.{name}"), &e))? {
            Some(Member::Pointer(p)) => Some(pointer(self, p)),
            Some(Member::List(l)) => Some(Value::list(l.into_iter().map(|p| pointer(self, p)).collect())),
            Some(Member::Text(t)) => Some(Value::str(&t)),
            Some(Member::None) => Some(Value::None),
            None => None,
        })
    }

    /// Whether a class wants to be shown now. What fails counts as no, as in the original.
    pub fn poll(self: &Rc<Session>, py: &mut Interp, class: &Rc<Class>) -> Res<bool> {
        let me = Value::Class(class.clone());
        let Some(poll) = py.find_attribute(&me, &"poll".into())? else { return Ok(true) };
        match py.call(&poll, &[self.context_value()], &[]) {
            Ok(v) => py.truth(&v),
            Err(e) => {
                self.failed_in(class, "poll", &e);
                Ok(false)
            }
        }
    }

    fn failed_in(&self, class: &Class, what: &str, e: &PyError) {
        self.problem(format!("{}.{what}(): {e}", class.name));
    }

    /// An object of a class with the layout it draws in.
    fn instance(&self, py: &mut Interp, class: &Rc<Class>, layout: Value, more: &[(&str, Value)]) -> Res<Value> {
        let me = Value::Instance(Rc::new(Instance { class: class.clone(), attributes: RefCell::default() }));
        py.set_attribute(&me, &"layout".into(), layout)?;
        for (k, v) in more {
            py.set_attribute(&me, &(*k).into(), v.clone())?;
        }
        Ok(me)
    }

    /// Lets a class draw. A mistake in it is noted; what it drew before stays.
    pub fn draw_into(
        self: &Rc<Session>,
        py: &mut Interp,
        class: &Rc<Class>,
        layout: Value,
        more: &[(&str, Value)],
    ) -> Res<()> {
        let me = self.instance(py, class, layout, more)?;
        if let Some(draw) = py.find_attribute(&me, &"draw".into())?
            && let Err(e) = py.call(&draw, &[self.context_value()], &[])
        {
            self.failed_in(class, "draw", &e);
        }
        Ok(())
    }

    #[must_use]
    pub fn draws_header(&self, class: &Class) -> bool {
        class.find("draw_header").is_some()
    }

    pub fn draw_header(self: &Rc<Session>, py: &mut Interp, class: &Rc<Class>, layout: Value) -> Res<()> {
        let me = self.instance(py, class, layout, &[("is_popover", Value::Bool(true))])?;
        let draw = py.attribute(&me, &"draw_header".into())?;
        if let Err(e) = py.call(&draw, &[self.context_value()], &[]) {
            self.failed_in(class, "draw_header", &e);
        }
        Ok(())
    }

    /// What a class draws, as steps.
    pub fn steps(
        self: &Rc<Session>,
        py: &mut Interp,
        class: &Rc<Class>,
        function: &str,
        more: &[(&str, Value)],
    ) -> Vec<Step> {
        let (layout, record) = Layout::begin(self);
        let made = self.instance(py, class, layout, more);
        let done = made.and_then(|me| match py.find_attribute(&me, &function.into())? {
            Some(f) => py.call(&f, &[self.context_value()], &[]).map(|_| ()),
            None => Ok(()),
        });
        if let Err(e) = done {
            self.failed_in(class, function, &e);
        }
        std::mem::take(&mut record.borrow_mut().steps)
    }

    /// The panels of an editor's region with a context and a category, those inside others left out.
    pub fn panels_in(&self, (space, region): (i32, i32), context: &str, category: &str) -> Vec<(String, Rc<Class>)> {
        let number = |of: &str, name: &str, word: Option<String>| -> Option<i32> {
            let t = self.brna.struct_find(of)?;
            let p = self.brna.struct_find_property(t, name)?;
            let rna::PropertyKind::Enum(k) = &self.brna.prop(p).kind else { return None };
            let items = k.items();
            rna::enum_from_identifier(items, &word?).and_then(|i| items.get(i)).map(|i| i.value)
        };
        let fits = |c: &Class| {
            number("Panel", "bl_space_type", self.word(c, "bl_space_type")) == Some(space)
                && number("Panel", "bl_region_type", self.word(c, "bl_region_type")) == Some(region)
                && self.word(c, "bl_context").unwrap_or_default() == context
                && (category.is_empty() || self.word(c, "bl_category").unwrap_or_default() == category)
                && self.word(c, "bl_parent_id").unwrap_or_default().is_empty()
        };
        self.all("Panel").into_iter().filter(|r| fits(&r.class)).map(|r| (r.idname, r.class)).collect()
    }

    /// Whether a panel inside a panel is open.
    pub fn panel_open(&self, idname: &str, other: bool) -> bool {
        *self.open.borrow_mut().entry(idname.to_owned()).or_insert(other)
    }

    // Operators.

    /// Name and description of an operator, as `object.mode_set`.
    pub fn operator_text(&self, idname: &str) -> Option<(String, String)> {
        if let Some(c) = self.class("Operator", idname) {
            return Some((self.label(&c), self.description(&c)));
        }
        crate::operators::find(idname).map(|o| (o.name.to_owned(), o.description.to_owned()))
    }

    /// Whether an operator can run now. Those of the program say so once they are there.
    pub fn operator_applies(self: &Rc<Session>, py: &mut Interp, idname: &str) -> Res<bool> {
        match self.class("Operator", idname) {
            Some(c) => self.poll(py, &c),
            None => {
                let place = self.here();
                let found = self.read(|r| crate::operators::applies(&Reader { c: &place, rna: r }, idname));
                found.map_err(|e| failed(py, idname, &e))
            }
        }
    }

    // Lists.

    /// Works on a list of a region and on what it has while the program runs.
    pub fn with_list<T>(&self, at: rna::DataPtr, f: impl FnOnce(&mut dna::uiList, &mut ListDyn) -> T) -> rna::Res<T> {
        let mut data = self.data.borrow_mut();
        let data: &mut dyn rna::RnaData = &mut *data;
        let mut list = ui_list::read(data, at)?;
        let before = bytemuck::bytes_of(&list).to_vec();
        let mut all = self.lists.borrow_mut();
        let done = f(&mut list, all.entry(at).or_default());
        if before != bytemuck::bytes_of(&list) {
            ui_list::write(data, at, &list)?;
        }
        Ok(done)
    }

    /// `uilist_ensure`: the list a script asks for in the region it draws.
    pub fn list_ensure(&self, idname: &str, list_id: &str, sort: (bool, bool), layout: i32) -> rna::Res<rna::DataPtr> {
        let region = self.here().region.ok_or(rna::RnaError::NoData)?;
        let at = ui_list::uilist_ensure(&mut *self.data.borrow_mut(), region, &format!("{idname}_{list_id}"), sort)?;
        self.with_list(at, |l, _| l.layout_type = layout)?;
        Ok(at)
    }

    /// `rna_uiGetIcon_rna_ptr`: the icon of some data.
    pub fn icon_of(&self, v: &Value) -> i64 {
        let t = crate::object::pointer_of(v).and_then(|p| p.type_);
        t.map_or(0, |t| self.brna.srna(t).icon.into())
    }

    // What isn't ported yet, answered here.

    /// A value for a property that depends on the windows.
    pub fn value_instead(&self, _ptr: &PointerRna, _prop: PropId, _name: &str) -> Option<Value> {
        None
    }

    /// A function that works on the interface instead of the data.
    pub fn call_instead(
        self: &Rc<Session>,
        py: &mut Interp,
        ptr: &PointerRna,
        name: &str,
        args: &[Value],
        kwargs: Kwargs<'_>,
    ) -> Res<Option<Value>> {
        crate::functions::call(self, py, ptr, name, args, kwargs)
    }
}

/// The interpreter with Blender's modules, and the session its scripts share.
pub struct Scripts {
    pub py: Interp,
    pub s: Rc<Session>,
}

impl Scripts {
    /// Starts with the scripts `find` gives by their modules' names.
    pub fn new(
        brna: &'static BlenderRna,
        data: Shared,
        find: impl Fn(&str) -> Option<python::Source> + 'static,
    ) -> Result<Scripts, String> {
        let mut py = Interp::new(Box::new(find));
        let manager = data.borrow().ids(*b"WM").first().copied();
        let s = Session::new(brna, data);
        // Scripts find the window manager as they load.
        s.place.borrow_mut().manager = manager;
        modules::install(&mut py, &s);
        let types = py.import("_bpy_types").map_err(|e| e.to_string())?;
        s.extend_types(&types);
        Ok(Scripts { py, s })
    }

    /// Runs the interface's scripts and registers what is in them, a file at a time: what fails in
    /// one is noted and leaves the others.
    pub fn load_interface(&mut self) -> Result<(), String> {
        let package = self.py.import("bl_ui").map_err(|e| e.to_string())?;
        self.py.call_method(&package, "register", &[]).map_err(|e| e.to_string())?;
        // Of the operators' scripts, those that are told of changes. Their operators come from the list of all.
        let told = self.py.import("bl_operators.copy_global_transform");
        if let Err(e) = told.and_then(|m| self.py.call_method(&m, "register", &[])) {
            log::warn!("bl_operators.copy_global_transform: {e}");
        }
        Ok(())
    }

    /// The header a region shows: the class of its editor and kind of region.
    pub fn header_class(&mut self, space: &str, region: &str) -> Option<Rc<Class>> {
        let s = self.s.clone();
        let types = s.types_of_region("Header", space, region);
        types.iter().find(|r| s.poll(&mut self.py, &r.class).unwrap_or(false)).map(|r| r.class.clone())
    }

    /// What a region's header shows now.
    pub fn header(&mut self, place: Context, space: &str, region: &str) -> Vec<Step> {
        *self.s.place.borrow_mut() = place;
        match self.header_class(space, region) {
            Some(c) => self.s.clone().steps(&mut self.py, &c, "draw", &[]),
            None => Vec::new(),
        }
    }
}

/// `buttons_context_register`: the panel with the path, which no script has.
const PATH_PANEL: &str = "PROPERTIES_PT_context";

/// `buttons_panel_context_draw`.
fn path_panel(s: &Session, shown: &space_buttons::Shown) -> PanelSteps {
    let step = |layout: usize, name: &str, args: Vec<(&str, Arg)>, makes: Vec<usize>| Step {
        layout,
        name: name.to_owned(),
        args: args.into_iter().map(|(n, a)| (n.to_owned(), a)).collect(),
        makes,
        operation: None,
        about: None,
    };
    let word = |t: &str| Arg::Text(t.to_owned());
    let icon = |i: Icon| ("icon", Arg::Int(i32::from(i.0)));
    let mut steps = vec![
        step(0, "row", vec![("align", Arg::Bool(true))], vec![1]),
        step(1, "set", vec![("alignment", word("LEFT"))], Vec::new()),
    ];
    for (n, p) in space_buttons::shown_path(s.brna, shown).iter().enumerate() {
        if n != 0 {
            steps.push(step(1, "label", vec![("text", word("")), icon(Icon::RIGHTARROW)], Vec::new()));
        }
        let name = s.read(|r| r.struct_name(p)).ok().flatten().unwrap_or_default();
        let of = p.type_.map_or(0, |t| s.brna.srna(t).icon);
        steps.push(step(1, "label", vec![("text", word(&name)), ("icon", Arg::Int(of))], Vec::new()));
    }
    steps.push(step(1, "row", vec![("align", Arg::Bool(false))], vec![2]));
    steps.push(step(2, "set", vec![("alignment", word("RIGHT"))], Vec::new()));
    steps.push(step(2, "separator_spacer", Vec::new(), Vec::new()));
    steps.push(step(2, "set", vec![("emboss", word("NONE"))], Vec::new()));
    let pin = if shown.is_pinned() { Icon::PINNED } else { Icon::UNPINNED };
    let mut toggle = step(2, "operator", vec![("text", word("")), icon(pin)], Vec::new());
    toggle.operation =
        Some(Operation { name: "buttons.toggle_pin".into(), context: "INVOKE_DEFAULT".into(), properties: Vec::new() });
    toggle.about = s.operator_text("buttons.toggle_pin").map(|(name, text)| (name, text, true));
    steps.push(toggle);
    let kind = PanelKind {
        idname: PATH_PANEL.into(),
        label: "Context".into(),
        no_header: true,
        wide_header: false,
        vertical_bar: false,
    };
    PanelSteps { kind, open: true, header: None, preset: None, body: Some(steps), children: Vec::new() }
}

/// What a panel asked for.
pub struct PanelSteps {
    pub kind: PanelKind,
    pub open: bool,
    pub header: Option<Vec<Step>>,
    pub preset: Option<Vec<Step>>,
    pub body: Option<Vec<Step>>,
    pub children: Vec<PanelSteps>,
}

impl PanelSteps {
    /// As the panels' layout takes it.
    #[must_use]
    pub fn contents(self) -> Contents<'static> {
        let fill = |s: Option<Vec<Step>>| {
            s.map(|s| -> Fill<'static> { Box::new(move |i, at| crate::layout::replay(i, at, &s)) })
        };
        Contents {
            kind: self.kind,
            open: self.open,
            header: fill(self.header),
            preset: fill(self.preset),
            body: fill(self.body),
            children: self.children.into_iter().map(PanelSteps::contents).collect(),
        }
    }
}

/// Which panels a region shows (`panel_add_check`).
#[derive(Clone, Copy, Debug)]
pub struct PanelsOf<'s> {
    /// `PROPERTIES`
    pub space: &'s str,
    /// `WINDOW`
    pub region: &'s str,
    pub category: Option<&'s str>,
}

impl Scripts {
    /// The panels of a region with what they ask for. `saved` says whether a panel was left open
    /// or closed, and its place among the others.
    pub fn panels(
        &mut self,
        place: Context,
        of: PanelsOf<'_>,
        saved: &dyn Fn(&str) -> Option<(bool, i32)>,
    ) -> Vec<PanelSteps> {
        *self.s.place.borrow_mut() = place;
        let s = self.s.clone();
        // `buttons_context_compute` comes before anything of the Properties editor is drawn.
        let shown = if of.space == "PROPERTIES" { self.properties_context() } else { None };
        let tab = shown.as_ref().filter(|_| of.region == "WINDOW").map(|s| space_buttons::context_string(s.mainb));
        let word = |c: &Class, n: &str| s.word(c, n).unwrap_or_default();
        let all = s.types_of_region("Panel", of.space, of.region);
        let mut top: Vec<_> = all
            .iter()
            .filter(|r| {
                let context = word(&r.class, "bl_context");
                word(&r.class, "bl_parent_id").is_empty()
                    && of.category.is_none_or(|c| word(&r.class, "bl_category") == c)
                    && tab.is_none_or(|c| context.is_empty() || context == c)
            })
            .cloned()
            .collect();
        // Those that were there before keep their order; new ones come where their types are.
        let mut last = -1;
        top.retain(|r| s.poll(&mut self.py, &r.class).unwrap_or(false));
        let mut placed: Vec<(i32, Registered)> = top
            .into_iter()
            .map(|r| {
                last = saved(&r.idname).map_or(last, |p| p.1);
                (last, r)
            })
            .collect();
        placed.sort_by_key(|p| p.0);
        let path = shown.filter(|s| tab.is_some() && s.mainb != space_buttons::tab::TOOL);
        let path = path.map(|p| (saved(PATH_PANEL).map_or(-1, |p| p.1), path_panel(&s, &p)));
        // Its type is the region's first.
        let before = path.as_ref().map_or(0, |p| placed.partition_point(|o| o.0 < p.0));
        let mut out: Vec<_> = placed.into_iter().map(|(_, r)| self.panel(&r, &all, saved, false)).collect();
        if let Some((_, p)) = path {
            out.insert(before, p);
        }
        out
    }

    /// The tabs and the path of the Properties editor the context is in, kept with the editor too.
    fn properties_context(&mut self) -> Option<space_buttons::Shown> {
        let s = &self.s;
        let place = s.here();
        let found = s.read(|r| space_buttons::compute(&Reader { c: &place, rna: r }));
        let shown = found.map_err(|e| s.problem(format!("buttons_context_compute: {e}"))).ok().flatten()?;
        let kept = s.write(|r| space_buttons::store(r.main_mut()?, place.space.ok_or(rna::RnaError::NoData)?, &shown));
        if let Err(e) = kept {
            s.problem(format!("buttons_context_compute: {e}"));
        }
        Some(shown)
    }

    fn panel(
        &mut self,
        r: &Registered,
        all: &[Registered],
        saved: &dyn Fn(&str) -> Option<(bool, i32)>,
        popover: bool,
    ) -> PanelSteps {
        let s = self.s.clone();
        let options = r.class.find("bl_options");
        let options: Vec<String> = options
            .and_then(|o| self.py.iterate(&o).ok())
            .map(|o| o.iter().filter_map(|w| w.as_str().map(str::to_owned)).collect())
            .unwrap_or_default();
        let has = |w: &str| options.iter().any(|o| o == w);
        let no_header = has("HIDE_HEADER");
        let open = no_header || saved(&r.idname).map_or(!has("DEFAULT_CLOSED"), |p| p.0);
        let how = [("is_popover", Value::Bool(popover))];
        let mut steps = |function: &str, wanted: bool| {
            (wanted && r.class.find(function).is_some()).then(|| s.steps(&mut self.py, &r.class, function, &how))
        };
        let preset = steps("draw_header_preset", !no_header);
        let header = steps("draw_header", !no_header);
        let body = steps("draw", open);
        let mut children = Vec::new();
        if open {
            let inside = |c: &&Registered| s.word(&c.class, "bl_parent_id").as_deref() == Some(&r.idname);
            for c in all.iter().filter(inside) {
                if s.poll(&mut self.py, &c.class).unwrap_or(false) {
                    children.push(self.panel(c, all, saved, popover));
                }
            }
        }
        let kind = PanelKind {
            idname: r.idname.clone(),
            label: s.label(&r.class),
            no_header,
            wide_header: has("HEADER_LAYOUT_EXPAND"),
            // `buttons_navigation_bar_region_draw` marks all of its panels.
            vertical_bar: s.word(&r.class, "bl_region_type").as_deref() == Some("NAVIGATION_BAR")
                && s.word(&r.class, "bl_space_type").as_deref() == Some("PROPERTIES"),
        };
        PanelSteps { kind, open, header, preset, body, children }
    }
}

impl Scripts {
    /// What a menu shows now, with its name; nothing if there is no such menu or it doesn't apply.
    pub fn menu(&mut self, place: Context, idname: &str) -> Option<(String, Vec<Step>)> {
        *self.s.place.borrow_mut() = place;
        let s = self.s.clone();
        let class = s.class("Menu", idname)?;
        if !s.poll(&mut self.py, &class).unwrap_or(false) {
            return None;
        }
        let steps = s.steps(&mut self.py, &class, "draw", &[]);
        Some((s.label(&class), steps))
    }

    /// What a panel shows as a pop-over, with its width in units.
    pub fn popover(&mut self, place: Context, idname: &str) -> Option<(f32, PanelSteps)> {
        *self.s.place.borrow_mut() = place;
        let s = self.s.clone();
        let class = s.class("Panel", idname)?;
        if !s.poll(&mut self.py, &class).unwrap_or(false) {
            return None;
        }
        let width = class.find("bl_ui_units_x").and_then(|v| v.as_float()).unwrap_or(0.0) as f32;
        let all = s.all("Panel");
        let this = all.iter().find(|r| r.idname == idname)?.clone();
        let open = |name: &str| s.open.borrow().get(name).map(|o| (*o, 0));
        let mut steps = self.panel(&this, &all, &open, true);
        if steps.body.is_none() {
            // Its own header doesn't show, so it can't be closed.
            let how = [("is_popover", Value::Bool(true))];
            steps.body = Some(s.steps(&mut self.py, &class, "draw", &how));
        }
        Some((width, steps))
    }
}

/// Puts a panel and those in it into a pop-over (`paneltype_draw_impl`).
pub fn replay_popover(i: &mut Items<'_, '_>, root: LayoutId, p: &PanelSteps) {
    if let Some(s) = &p.body {
        crate::layout::replay(i, root, s);
    }
    for c in &p.children {
        let (header, body) = if c.kind.no_header {
            (i.b.row(root, false), Some(i.b.column(root, false)))
        } else {
            let at = templates::panel(i, root, &c.kind.idname, c.open);
            (at.first().copied().unwrap_or(root), at.get(1).copied())
        };
        let before = i.b.block.buttons.len();
        if let Some(s) = &c.header {
            crate::layout::replay(i, header, s);
        }
        // A checkbox may have the name already.
        if !i.b.block.buttons.iter().skip(before).any(|b| b.str == c.kind.label) {
            i.label(header, &c.kind.label, Icon::NONE);
        }
        if let Some(body) = body {
            replay_popover(i, body, c);
        }
    }
}

/// The panels a region was left with: name, open or not, place (`region->panels`).
pub fn saved_panels(r: &Rna<'_>, region: rna::DataPtr) -> Vec<(String, bool, i32)> {
    const CLOSED: i16 = 1 << 2;
    let Ok(main) = r.main() else { return Vec::new() };
    let Ok(list) = main.dna::<dna::ARegion>(region).map(|r| r.panels) else { return Vec::new() };
    let mut out = Vec::new();
    let mut lists = vec![list];
    while let Some(list) = lists.pop() {
        for p in editors::context::list_items(main, region, &list) {
            let Ok(p) = main.dna::<dna::Panel>(p) else { continue };
            let name: Vec<u8> = p.panelname.iter().copied().take_while(|c| *c != 0).collect();
            out.push((String::from_utf8_lossy(&name).into_owned(), p.flag & CLOSED == 0, p.sortorder));
            lists.push(p.children);
        }
    }
    out
}
