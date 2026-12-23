// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! `UILayout` for scripts. What a script asks of it is written down first ([`Step`]), and put into
//! a real layout afterwards ([`replay`]): so a script never holds on to what is being laid out, and
//! what it said can be looked at, compared and kept.
//!
//! Ported from makesrna/intern/rna_ui_api.cc and rna_ui.cc (v5.3.1). The parameters, their order
//! and their defaults are those of the definitions in `makesrna`.

use crate::object::{enum_number, failed, pointer, pointer_of};
use crate::session::Session;
use blenfont::Icon;
use editors::interface::button::{ButtonType, Emboss, flag};
use editors::interface::items::{Items, Link, MenuOf, Operation, OperatorText, OperatorValue, Separator, item};
use editors::interface::layout::{LayoutAlign, LayoutId};
use editors::interface::property::WHOLE;
use editors::interface::style::Align;
use editors::interface::templates;
use editors::interface::{tree_view, ui_list};
use python::Res;
use python::{Interp, Kwargs, Object, Value, object};
use rna::{Data, PointerRna, PropRef, PropertyKind};
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

type Text = Rc<str>;

/// A value given to a function of a layout.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    None,
    Bool(bool),
    Int(i32),
    Float(f32),
    Text(String),
    Data(PointerRna),
}

/// One thing done to a layout.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// Which layout, 0 being the one the script was given; every step that makes a layout gives it
    /// the next number.
    pub layout: usize,
    pub name: String,
    pub args: Vec<(String, Arg)>,
    /// The number of the layouts it makes.
    pub makes: Vec<usize>,
    pub operation: Option<Operation>,
    /// Name, description and whether it applies: of an operator, menu or panel.
    pub about: Option<(String, String, bool)>,
}

impl Step {
    fn arg(&self, name: &str) -> &Arg {
        self.args.iter().find(|a| a.0 == name).map_or(&Arg::None, |a| &a.1)
    }

    fn text(&self, name: &str) -> Option<&str> {
        if let Arg::Text(t) = self.arg(name) { Some(t) } else { None }
    }

    fn on(&self, name: &str) -> bool {
        matches!(self.arg(name), Arg::Bool(true))
    }

    fn int(&self, name: &str) -> i32 {
        match self.arg(name) {
            Arg::Int(v) => *v,
            _ => 0,
        }
    }

    fn float(&self, name: &str) -> f32 {
        match self.arg(name) {
            Arg::Float(v) => *v,
            Arg::Int(v) => *v as f32,
            _ => 0.0,
        }
    }

    fn data(&self, name: &str) -> PointerRna {
        if let Arg::Data(p) = self.arg(name) { p.clone() } else { PointerRna::default() }
    }

    /// `icon_value` wins over `icon`.
    fn icon(&self) -> Icon {
        match (self.int("icon_value"), self.int("icon")) {
            (0, i) | (i, _) => Icon(i as u16),
        }
    }
}

/// The settings of a layout scripts can read back.
#[derive(Clone)]
struct State {
    values: Vec<(Text, Value)>,
}

/// Everything asked of the layouts of one region, panel or menu.
#[derive(Default)]
pub struct Record {
    pub steps: Vec<Step>,
    states: Vec<State>,
}

/// What a list a script draws keeps its `uiList` under.
const OWN_DATA: &str = " uiList";

/// `UILayout`.
pub struct Layout {
    s: Rc<Session>,
    record: Rc<RefCell<Record>>,
    index: usize,
}

/// What `layout.operator()` gives: the operator's properties.
struct Properties {
    s: Rc<Session>,
    record: Rc<RefCell<Record>>,
    step: usize,
}

const SETTINGS: [(&str, Value); 13] = [
    ("active", Value::Bool(true)),
    ("active_default", Value::Bool(false)),
    ("activate_init", Value::Bool(false)),
    ("enabled", Value::Bool(true)),
    ("alert", Value::Bool(false)),
    ("scale_x", Value::Float(0.0)),
    ("scale_y", Value::Float(0.0)),
    ("ui_units_x", Value::Float(0.0)),
    ("ui_units_y", Value::Float(0.0)),
    ("use_property_split", Value::Bool(false)),
    ("use_property_decorate", Value::Bool(true)),
    ("direction", Value::None),
    // `Layout::PROPERTY_SPLIT_FACTOR`, which scripts only read.
    ("property_split_factor", Value::Float(0.4000000059604645)),
];

/// Those that layouts inside take over.
const INHERITED: [&str; 4] = ["alert", "use_property_split", "use_property_decorate", "emboss"];

impl Record {
    fn new_state(&mut self, parent: Option<usize>) -> usize {
        let mut values: Vec<(Text, Value)> = SETTINGS.iter().map(|(k, v)| ((*k).into(), v.clone())).collect();
        values.push(("alignment".into(), Value::str("EXPAND")));
        values.push(("emboss".into(), Value::str("NORMAL")));
        values.push(("operator_context".into(), Value::str("INVOKE_DEFAULT")));
        if let Some(p) = parent.and_then(|p| self.states.get(p)) {
            for name in INHERITED.iter().chain(&["operator_context"]) {
                let from = p.values.iter().find(|v| *v.0 == **name).map(|v| v.1.clone());
                if let (Some(v), Some(to)) = (from, values.iter_mut().find(|v| *v.0 == **name)) {
                    to.1 = v;
                }
            }
        }
        self.states.push(State { values });
        self.states.len() - 1
    }
}

impl Layout {
    /// A layout to give to a script, with the record of what it does.
    pub fn begin(s: &Rc<Session>) -> (Value, Rc<RefCell<Record>>) {
        let record = Rc::new(RefCell::new(Record::default()));
        let index = record.borrow_mut().new_state(None);
        (object(Layout { s: s.clone(), record: record.clone(), index }), record)
    }

    fn inside(&self, index: usize) -> Value {
        object(Layout { s: self.s.clone(), record: self.record.clone(), index })
    }

    fn state(&self, name: &str) -> Option<Value> {
        let record = self.record.borrow();
        let state = record.states.get(self.index)?;
        state.values.iter().find(|v| *v.0 == *name).map(|v| v.1.clone())
    }

    fn push(&self, step: Step) -> usize {
        let mut r = self.record.borrow_mut();
        r.steps.push(step);
        r.steps.len() - 1
    }

    /// Makes `n` layouts inside this one.
    fn make(&self, n: usize) -> Vec<usize> {
        let mut r = self.record.borrow_mut();
        (0..n).map(|_| r.new_state(Some(self.index))).collect()
    }

    /// Puts what was given to a function of `UILayout` with its parameters' names.
    fn bind(&self, py: &mut Interp, name: &str, args: &[Value], kwargs: Kwargs<'_>) -> Res<Vec<(String, Arg)>> {
        let brna = self.s.brna;
        let t = brna.struct_find("UILayout");
        let Some(func) = t.and_then(|t| brna.struct_find_function(t, name)) else {
            return py.error("AttributeError", format!("'UILayout' object has no attribute '{name}'"));
        };
        let mut out = Vec::new();
        let mut given = args.iter();
        for &id in &brna.func(func).properties {
            let p = brna.prop(id);
            if p.flag_parameter & rna::PARM_OUTPUT != 0 {
                continue;
            }
            let named = kwargs.iter().find(|k| *k.0 == *p.identifier).map(|k| &k.1);
            let value = match named.or_else(|| given.next()) {
                None if p.flag_parameter & rna::PARM_REQUIRED != 0 => {
                    let n = &p.identifier;
                    return py
                        .error("TypeError", format!("UILayout.{name}(): required parameter \"{n}\" not specified"));
                }
                None => match &p.kind {
                    PropertyKind::Bool(k) => Arg::Bool(k.defaultvalue),
                    PropertyKind::Int(k) => Arg::Int(k.defaultvalue),
                    PropertyKind::Float(k) => Arg::Float(k.defaultvalue),
                    PropertyKind::Enum(k) => Arg::Int(k.defaultvalue),
                    PropertyKind::String(k) if !k.defaultvalue.is_empty() => Arg::Text(k.defaultvalue.to_string()),
                    _ => Arg::None,
                },
                Some(Value::None) => Arg::None,
                Some(v) => match &p.kind {
                    PropertyKind::Bool(_) => Arg::Bool(py.truth(v)?),
                    PropertyKind::Int(_) => match v.as_int() {
                        Some(v) => Arg::Int(v as i32),
                        None => {
                            return py
                                .error("TypeError", format!("UILayout.{name}(): \"{}\" isn't an int", p.identifier));
                        }
                    },
                    PropertyKind::Float(_) => Arg::Float(v.as_float().unwrap_or(0.0) as f32),
                    PropertyKind::Enum(k) => Arg::Int(enum_number(py, k.items(), v)?),
                    PropertyKind::String(_) => match v.as_str() {
                        Some(t) => Arg::Text(t.to_owned()),
                        None => {
                            return py
                                .error("TypeError", format!("UILayout.{name}(): \"{}\" isn't a str", p.identifier));
                        }
                    },
                    // A collection stands for its own type: `template_ID(view_layer.objects, "active")`.
                    _ => match pointer_of(v).cloned().or_else(|| crate::object::collection_pointer(v)) {
                        Some(p) => Arg::Data(p),
                        // `UIList.draw_filter()` shows the list's own properties.
                        None if matches!(v, Value::Instance(_)) => {
                            let own = py.find_attribute(v, &OWN_DATA.into())?;
                            own.and_then(|o| pointer_of(&o).cloned()).map_or(Arg::None, Arg::Data)
                        }
                        None => Arg::None,
                    },
                },
            };
            out.push((p.identifier.to_string(), value));
        }
        if let Some(k) = kwargs.iter().find(|k| !out.iter().any(|o| *o.0 == *k.0)) {
            return py
                .error("TypeError", format!("UILayout.{name}(): was called with invalid keyword argument {}", k.0));
        }
        Ok(out)
    }

    /// A function of the layout.
    fn run(&self, py: &mut Interp, name: &str, args: &[Value], kwargs: Kwargs<'_>) -> Res<Value> {
        let bound = self.bind(py, name, args, kwargs)?;
        let mut step = Step {
            layout: self.index,
            name: name.to_owned(),
            args: bound,
            makes: Vec::new(),
            operation: None,
            about: None,
        };
        let s = self.s.clone();
        match name {
            "row" | "column" | "box" | "split" | "column_flow" | "grid_flow" | "menu_pie" => {
                let made = self.make(1);
                let at = made.first().copied().unwrap_or(0);
                step.makes = made;
                self.push(step);
                Ok(self.inside(at))
            }
            // A header and a body, which isn't there when the panel is closed.
            "panel" | "panel_prop" => {
                let open = if name == "panel" {
                    s.panel_open(step.text("idname").unwrap_or_default(), !step.on("default_closed"))
                } else {
                    let data = pointer(&s, step.data("data"));
                    let property: Text = step.text("property").unwrap_or_default().into();
                    let v = py.attribute(&data, &property)?;
                    py.truth(&v)?
                };
                let made = self.make(if open { 2 } else { 1 });
                step.makes.clone_from(&made);
                step.args.push(("open".into(), Arg::Bool(open)));
                self.push(step);
                let mut out: Vec<_> = made.iter().map(|i| self.inside(*i)).collect();
                out.resize(2, Value::None);
                Ok(Value::tuple(out))
            }
            "operator" | "operator_enum" | "operator_menu_enum" | "operator_menu_hold" => {
                let idname = step.text("operator").unwrap_or_default().to_owned();
                let context = self.state("operator_context").and_then(|v| v.as_str().map(str::to_owned));
                let (about, applies) = (s.operator_text(&idname), s.operator_applies(py, &idname)?);
                let Some((name, description)) = about else {
                    return py.error("KeyError", format!("UILayout.{name}(): unknown operator '{idname}'"));
                };
                step.about = Some((name, description, applies));
                step.operation =
                    Some(Operation { name: idname, context: context.unwrap_or_default(), properties: Vec::new() });
                let at = self.push(step);
                Ok(object(Properties { s, record: self.record.clone(), step: at }))
            }
            "menu" | "menu_contents" => {
                let idname = step.text("menu").unwrap_or_default().to_owned();
                let Some(class) = s.class("Menu", &idname) else {
                    s.problem(format!("UILayout.{name}(): not found {idname}"));
                    return Ok(Value::None);
                };
                if !s.poll(py, &class)? {
                    return Ok(Value::None);
                }
                if name == "menu_contents" {
                    s.draw_into(py, &class, self.inside(self.index), &[])?;
                    return Ok(Value::None);
                }
                step.about = Some((s.label(&class), s.description(&class), true));
                self.push(step);
                Ok(Value::None)
            }
            "popover" => {
                let idname = step.text("panel").unwrap_or_default().to_owned();
                self.popover(py, &idname, step)?;
                Ok(Value::None)
            }
            "popover_group" => {
                let wanted = |n: &str| step.text(n).unwrap_or_default().to_owned();
                let (context, category) = (wanted("context"), wanted("category"));
                let place = (step.int("space_type"), step.int("region_type"));
                for (idname, class) in s.panels_in(place, &context, &category) {
                    if s.poll(py, &class)? {
                        let mut one = step.clone();
                        one.name = "popover".into();
                        one.args.clear();
                        self.popover(py, &idname, one)?;
                    }
                }
                Ok(Value::None)
            }
            "template_list" => {
                self.list(py, step)?;
                Ok(Value::None)
            }
            "context_pointer_set" | "context_string_set" => {
                // What operators started from here find in the context.
                self.push(step);
                Ok(Value::None)
            }
            "template_ID" | "template_ID_preview" | "template_search" => {
                for word in ["new", "open", "unlink"] {
                    if let Some(idname) = step.text(word).map(str::to_owned) {
                        let off = !s.operator_applies(py, &idname)?;
                        step.args.push((format!("{word} off"), Arg::Bool(off)));
                    }
                }
                self.push(step);
                Ok(Value::None)
            }
            "template_shape_key_tree" => {
                // `context_active_object`: the one the editor shows, or the active one.
                for name in ["object", "active_object"] {
                    let ob = py.attribute(&s.context_value(), &name.into())?;
                    if let Some(p) = pointer_of(&ob).filter(|p| !p.is_null()) {
                        step.args.push(("object".into(), Arg::Data(p.clone())));
                        break;
                    }
                }
                self.push(step);
                Ok(Value::None)
            }
            "icon" | "enum_item_name" | "enum_item_description" | "enum_item_icon" => self.ask(py, name, &step),
            _ => {
                self.push(step);
                Ok(Value::None)
            }
        }
    }

    /// `Layout::popover`: the panel's header is drawn before its button.
    fn popover(&self, py: &mut Interp, idname: &str, mut step: Step) -> Res<()> {
        let s = self.s.clone();
        let Some(class) = s.class("Panel", idname) else {
            s.problem(format!("UILayout.popover(): Panel type not found '{idname}'"));
            return Ok(());
        };
        let applies = s.poll(py, &class)?;
        step.about = Some((s.label(&class), s.description(&class), applies));
        step.args.push(("panel_type".into(), Arg::Text(idname.to_owned())));
        if applies && s.draws_header(&class) {
            let made = self.make(1);
            let at = made.first().copied().unwrap_or(0);
            self.push(Step {
                layout: self.index,
                name: "row".into(),
                args: vec![("align".into(), Arg::Bool(true))],
                makes: made,
                operation: None,
                about: None,
            });
            s.draw_header(py, &class, self.inside(at))?;
            step.layout = at;
        }
        self.push(step);
        Ok(())
    }

    /// A step that isn't a function of `UILayout`, in the layout `at`; the layouts it makes.
    fn also(&self, at: usize, name: &str, args: Vec<(&str, Arg)>, makes: usize) -> Vec<usize> {
        let made = self.make(makes);
        let args = args.into_iter().map(|(n, a)| (n.to_owned(), a)).collect();
        let makes = made.clone();
        self.push(Step { layout: at, name: name.to_owned(), args, makes, operation: None, about: None });
        made
    }

    /// `template_uilist`: a list whose items are drawn by its `UIList`.
    #[allow(clippy::too_many_lines)]
    fn list(&self, py: &mut Interp, mut step: Step) -> Res<()> {
        const COMPACT: i32 = 1;
        const DOT: i64 = blenfont::Icon::DOT.0 as i64;
        let s = &self.s;
        let kind = step.text("listtype_name").unwrap_or_default().to_owned();
        let id = step.text("list_id").unwrap_or_default().to_owned();
        if kind == "UI_UL_list" && id.is_empty() {
            s.problem(format!("template_list using default '{kind}' UIList class must provide a custom list_id"));
            return Ok(());
        }
        let Some(class) = s.class("UIList", &kind) else {
            s.problem(format!("List type {kind} not found"));
            return Ok(());
        };
        let (data_ptr, active_ptr) = (step.data("dataptr"), step.data("active_dataptr"));
        if active_ptr.is_null() {
            s.problem("template_list: No active data".into());
            return Ok(());
        }
        let (data, active_data) = (pointer(s, data_ptr), pointer(s, active_ptr));
        let [propname, active_propname] =
            ["propname", "active_propname"].map(|n| -> Text { step.text(n).unwrap_or_default().into() });
        let items = match &data {
            Value::None => Vec::new(),
            data => {
                let items = py.attribute(data, &propname)?;
                py.iterate(&items)?
            }
        };
        let active = py.attribute(&active_data, &active_propname)?.as_int().unwrap_or(0) as i32;

        let layout_type = step.int("type");
        let sort = (step.on("sort_reverse"), step.on("sort_lock"));
        let at = s.list_ensure(&kind, &id, sort, layout_type).map_err(|e| failed(py, "template_list", &e))?;
        let ptr = PointerRna::new(None, s.brna.struct_find("UIList").unwrap_or(rna::StructId(0)), Data::Dna(at));
        // When the active item is another than when it was drawn last, it is scrolled to.
        let found = s.with_list(at, |l, _| {
            if active != l.list_last_activei {
                l.flag |= ui_list::SCROLL_TO_ACTIVE_ITEM;
                l.list_last_activei = active;
            }
            *l
        });
        let own = found.map_err(|e| failed(py, "template_list", &e))?;

        let list = py.construct(&class, &[], &[])?;
        let mut values = vec![(OWN_DATA.into(), pointer(s, ptr.clone()))];
        for n in [
            "layout_type",
            "use_filter_show",
            "filter_name",
            "use_filter_invert",
            "use_filter_sort_alpha",
            "use_filter_sort_reverse",
            "use_filter_sort_lock",
        ] {
            let n: Text = n.into();
            values.push((n.clone(), py.attribute(&pointer(s, ptr.clone()), &n)?));
        }
        values.push(("list_id".into(), Value::str(&ui_list::list_id(&own, &kind))));
        values.push(("bitflag_filter_item".into(), Value::Int(ui_list::FLT_ITEM.into())));
        values.push(("bitflag_item_never_show".into(), Value::Int(ui_list::FLT_ITEM_NEVER_SHOW.into())));
        for (k, v) in values {
            py.set_attribute(&list, &k, v)?;
        }
        let context = s.context_value();

        // Which items to show, and in which order.
        let mut dyn_ = s.lists.borrow().get(&at).cloned().unwrap_or_default();
        let filter = py.find_attribute(&list, &"filter_items".into())?;
        if layout_type == COMPACT {
            (dyn_.filter_flags, dyn_.neworder) = (None, None);
            (dyn_.items_len, dyn_.items_shown) = (items.len() as i32, items.len() as i32);
        } else if let Some(f) = filter {
            let answer = py.call(&f, &[context.clone(), data.clone(), Value::Str(propname.clone())], &[])?;
            let mut both = py.iterate(&answer)?.into_iter();
            let mut numbers = || -> Res<Vec<i32>> {
                let all = both.next().unwrap_or(Value::None);
                let all = if matches!(all, Value::None) { Vec::new() } else { py.iterate(&all)? };
                Ok(all.iter().map(|v| v.as_int().unwrap_or(0) as i32).collect())
            };
            let (flags, order) = (numbers()?, numbers()?);
            for what in dyn_.filtered_by_script(items.len(), flags, order) {
                s.problem(format!("{kind}.filter_items(): {what} has another length than the items"));
            }
        } else {
            dyn_.filter_and_sort(&own, items.len(), |i| {
                let one = items.get(i).and_then(pointer_of);
                one.map_or_else(String::new, |p| s.read(|r| Ok(ui_list::item_name(r, p))).unwrap_or_default())
            });
        }
        let (order, active_row) = dyn_.collect(&own, active);
        let index = |n: i32| usize::try_from(n).ok().and_then(|n| order.get(n).copied());

        let draw = py.find_attribute(&list, &"draw_item".into())?;
        let draw_item = |py: &mut Interp, row: usize, org: usize, flags: i32| -> Res<()> {
            let Some(one) = items.get(org) else { return Ok(()) };
            let icon = match s.icon_of(one) {
                DOT => 0,
                i => i,
            };
            let Some(f) = &draw else {
                // `uilist_draw_item_default`
                let p = pointer_of(one).cloned().unwrap_or_default();
                let named = s.read(|r| Ok(p.type_.and_then(|t| r.brna.srna(t).nameproperty)));
                let named = named.ok().flatten().map(|n| s.brna.prop(n).identifier.to_string());
                let (word, args) = match named {
                    Some(n) => ("prop", vec![("data", Arg::Data(p)), ("property", Arg::Text(n))]),
                    None => ("label", Vec::new()),
                };
                let more = [("text", Arg::Text(String::new())), ("icon_value", Arg::Int(icon as i32))];
                let all = args.into_iter().chain(more).chain([("emboss", Arg::Bool(false))]).collect();
                self.also(row, word, all, 0);
                return Ok(());
            };
            let all = [
                context.clone(),
                self.inside(row),
                data.clone(),
                one.clone(),
                Value::Int(icon),
                active_data.clone(),
                Value::Str(active_propname.clone()),
                Value::Int(org as i64),
                Value::Int(flags.into()),
            ];
            let takes = match f {
                Value::Bound(b) => match &b.1 {
                    Value::Function(f) => python::parameter_names(f).len().saturating_sub(1),
                    _ => all.len(),
                },
                _ => all.len(),
            };
            // Older ones don't ask for the index and the filter's flags.
            py.call(f, all.get(..takes.clamp(7, all.len())).unwrap_or(&all), &[]).map(|_| ())
        };

        if layout_type == COMPACT {
            step.name = "list row compact".into();
            step.args.push(("items".into(), Arg::Int(dyn_.items_shown)));
            let made = self.make(1);
            step.makes.clone_from(&made);
            let end = step.clone();
            self.push(step.clone());
            let row = made.first().copied().unwrap_or(0);
            match index(active_row) {
                Some(org) => draw_item(py, row, org, 0)?,
                None => drop(self.also(row, "label", Vec::new(), 0)),
            }
            self.push(Step { layout: row, name: "list number".into(), makes: Vec::new(), ..end });
            s.lists.borrow_mut().insert(at, dyn_);
            return Ok(());
        }

        let (rows, maxrows) = (step.int("rows"), step.int("maxrows"));
        let shown = s.with_list(at, |l, d| {
            *d = dyn_.clone();
            d.prepare(l, order.len() as i32, active_row, rows, maxrows)
        });
        let shown = shown.map_err(|e| failed(py, "template_list", &e))?;
        step.args.push(("list".into(), Arg::Data(ptr.clone())));
        let made = self.make(3);
        step.makes.clone_from(&made);
        let &[column, beside, all] = made.as_slice() else { return Ok(()) };
        self.push(step.clone());
        for n in shown.start_idx..shown.end_idx {
            let Some(org) = index(n) else { continue };
            let is_active = ("active", Arg::Bool(n == active_row));
            let args = vec![
                is_active.clone(),
                ("index", Arg::Int(org as i32)),
                ("active_dataptr", step.arg("active_dataptr").clone()),
                ("active_propname", step.arg("active_propname").clone()),
            ];
            let &[row, whole] = self.also(column, "list row", args, 2).as_slice() else { continue };
            let flags = dyn_.filter_flags.as_ref().and_then(|f| f.get(org).copied()).unwrap_or(0);
            draw_item(py, row, org, flags)?;
            self.also(whole, "list row end", vec![is_active], 0);
        }
        for _ in shown.end_idx.max(shown.start_idx)..shown.start_idx + shown.visual_items {
            self.also(column, "label", Vec::new(), 0);
        }
        let own_arg = ("list", Arg::Data(ptr));
        let len = order.len() as i32;
        if len > shown.visual_items {
            let numbers = [("at", shown.start_idx), ("rows", shown.visual_items), ("len", len)];
            let numbers = numbers.map(|(n, v)| (n, Arg::Int(v)));
            self.also(beside, "list scroll", [own_arg.clone()].into_iter().chain(numbers).collect(), 0);
        }
        let show = own.filter_flag & ui_list::FLT_SHOW != 0;
        let made = self.also(all, "list bottom", vec![own_arg.clone()], usize::from(show));
        if let Some(&at) = made.first() {
            match py.find_attribute(&list, &"draw_filter".into())? {
                Some(f) => drop(py.call(&f, &[context, self.inside(at)], &[])?),
                None => drop(self.also(at, "list filter", vec![own_arg], 0)),
            }
        }
        Ok(())
    }

    /// Questions about icons and enums, which need no layout.
    fn ask(&self, py: &mut Interp, name: &str, step: &Step) -> Res<Value> {
        let ptr = step.data("data");
        if name == "icon" {
            return Ok(Value::Int(self.s.icon_of(&pointer(&self.s, ptr))));
        }
        let prop = step.text("property").unwrap_or_default();
        let word = step.text("identifier").unwrap_or_default();
        let found = self.s.read(|r| {
            let Some(p) = ptr.type_.and_then(|t| r.brna.struct_find_property(t, prop)) else { return Ok(None) };
            let items = r.enum_items(&ptr, p)?;
            Ok(rna::enum_from_identifier(&items, word).and_then(|i| items.get(i)).cloned())
        });
        let found = found.map_err(|e| failed(py, prop, &e))?;
        Ok(match (name, found) {
            ("enum_item_icon", i) => Value::Int(i.map_or(0, |i| i.icon.into())),
            ("enum_item_name", i) => Value::str(i.and_then(|i| i.name).as_deref().unwrap_or_default()),
            (_, i) => Value::str(i.and_then(|i| i.description).as_deref().unwrap_or_default()),
        })
    }
}

impl Object for Layout {
    fn type_name(&self) -> Text {
        "UILayout".into()
    }

    fn get(&self, py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        if let Some(v) = self.state(name) {
            return Ok(Some(v));
        }
        let brna = self.s.brna;
        let t = brna.struct_find("UILayout");
        if t.and_then(|t| brna.struct_find_function(t, name)).is_none() {
            let class = t.map(|t| self.s.class_of(t));
            let me = self.inside(self.index);
            return class.map_or(Ok(None), |c| py.class_attribute(&me, &c, name));
        }
        let me = Layout { s: self.s.clone(), record: self.record.clone(), index: self.index };
        let function = name.clone();
        Ok(Some(Value::native(name, move |py, args, kwargs| me.run(py, &function, args, kwargs))))
    }

    fn set(&self, py: &mut Interp, name: &Text, value: Value) -> Res<()> {
        let known = self.state(name).is_some();
        if !known {
            return py
                .error("AttributeError", format!("bpy_struct: attribute \"{name}\" from \"UILayout\" is not there"));
        }
        let arg = match &value {
            Value::Bool(v) => Arg::Bool(*v),
            Value::Int(v) => Arg::Float(*v as f32),
            Value::Float(v) => Arg::Float(*v as f32),
            Value::Str(v) => Arg::Text(v.to_string()),
            // `layout.active = some_object` is whether there is one.
            v => Arg::Bool(py.truth(v)?),
        };
        // Settings that are on or off take numbers too.
        let switch = matches!(self.state(name), Some(Value::Bool(_)));
        let arg = match arg {
            Arg::Float(v) if switch => Arg::Bool(v != 0.0),
            a => a,
        };
        let mut r = self.record.borrow_mut();
        if let Some(v) = r.states.get_mut(self.index).and_then(|s| s.values.iter_mut().find(|v| *v.0 == **name)) {
            v.1 = value;
        }
        r.steps.push(Step {
            layout: self.index,
            name: "set".into(),
            args: vec![(name.to_string(), arg)],
            makes: Vec::new(),
            operation: None,
            about: None,
        });
        Ok(())
    }

    fn same(&self, other: &dyn Object) -> bool {
        let other = other.as_any().downcast_ref::<Layout>();
        other.is_some_and(|o| Rc::ptr_eq(&o.record, &self.record) && o.index == self.index)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn operator_value(py: &mut Interp, v: &Value) -> Res<OperatorValue> {
    Ok(match v {
        Value::Bool(v) => OperatorValue::Bool(*v),
        Value::Int(v) => OperatorValue::Int(*v),
        Value::Float(v) => OperatorValue::Float(*v),
        Value::Str(v) => OperatorValue::Text(v.to_string()),
        Value::Set(_) => {
            let words = py.iterate(v)?;
            OperatorValue::Words(words.iter().filter_map(|w| w.as_str().map(str::to_owned)).collect())
        }
        v => match pointer_of(v) {
            Some(p) => OperatorValue::Data(p.clone()),
            None => {
                let all = py.iterate(v)?;
                OperatorValue::List(all.iter().map(|v| operator_value(py, v)).collect::<Res<_>>()?)
            }
        },
    })
}

impl Object for Properties {
    fn type_name(&self) -> Text {
        "OperatorProperties".into()
    }

    fn get(&self, _py: &mut Interp, name: &Text) -> Res<Option<Value>> {
        let r = self.record.borrow();
        let found = r.steps.get(self.step).and_then(|s| s.operation.as_ref());
        let v = found.and_then(|o| o.properties.iter().find(|p| *p.0 == **name)).map(|p| &p.1);
        Ok(v.map(|v| match v {
            OperatorValue::Bool(v) => Value::Bool(*v),
            OperatorValue::Int(v) => Value::Int(*v),
            OperatorValue::Float(v) => Value::Float(*v),
            OperatorValue::Text(v) => Value::str(v),
            OperatorValue::Words(v) => Value::set_of(v.iter().map(String::as_str)),
            OperatorValue::List(_) => Value::list(Vec::new()),
            OperatorValue::Data(p) => pointer(&self.s, p.clone()),
        }))
    }

    fn set(&self, py: &mut Interp, name: &Text, value: Value) -> Res<()> {
        let value = operator_value(py, &value)?;
        let mut r = self.record.borrow_mut();
        if let Some(o) = r.steps.get_mut(self.step).and_then(|s| s.operation.as_mut()) {
            o.properties.retain(|p| *p.0 != **name);
            o.properties.push((name.to_string(), value));
        }
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// Puts everything a script asked for into a layout.
pub fn replay(i: &mut Items<'_, '_>, root: LayoutId, steps: &[Step]) {
    let mut layouts = vec![root];
    for s in steps {
        let Some(&at) = layouts.get(s.layout) else { continue };
        let made = one(i, at, s);
        // Steps are numbered as they were made, so they come in order.
        layouts.extend(made.into_iter().take(s.makes.len()));
        while layouts.len() < s.makes.last().map_or(0, |m| m + 1) {
            layouts.push(at);
        }
    }
}

fn set(i: &mut Items<'_, '_>, at: LayoutId, name: &str, v: &Arg) {
    let on = matches!(v, Arg::Bool(true));
    let number = if let Arg::Float(v) = v { *v } else { 0.0 };
    let word = if let Arg::Text(t) = v { t.as_str() } else { "" };
    let b = &mut i.b;
    match name {
        "active" => b.set_active(at, on),
        "active_default" => b.set_active_default(at, on),
        "activate_init" => b.set_activate_init(at, on),
        "enabled" => b.set_enabled(at, on),
        "alert" => b.set_alert(at, on),
        "scale_x" => b.set_scale(at, [number, b.scale(at)[1]]),
        "scale_y" => b.set_scale(at, [b.scale(at)[0], number]),
        "ui_units_x" => b.set_ui_units(at, [number, b.ui_units(at)[1]]),
        "ui_units_y" => b.set_ui_units(at, [b.ui_units(at)[0], number]),
        "use_property_split" => {
            // `rna_UILayout_property_split_set` is for the items that follow.
            b.set_use_property_split(at, on);
        }
        "use_property_decorate" => b.set_use_property_decorate(at, on),
        "alignment" => b.set_alignment(
            at,
            match word {
                "LEFT" => LayoutAlign::Left,
                "CENTER" => LayoutAlign::Center,
                "RIGHT" => LayoutAlign::Right,
                _ => LayoutAlign::Expand,
            },
        ),
        "emboss" => b.set_emboss(
            at,
            match word {
                "NONE" => Emboss::None,
                "PULLDOWN_MENU" => Emboss::Pulldown,
                "PIE_MENU" => Emboss::PieMenu,
                "NONE_OR_STATUS" => Emboss::NoneOrStatus,
                _ => Emboss::Emboss,
            },
        ),
        // Kept with each operator already.
        _ => {}
    }
}

/// `rna_uiItemR`'s flags.
fn property_flags(s: &Step) -> u32 {
    let toggle = match s.arg("toggle") {
        Arg::Int(1) | Arg::Bool(true) => item::TOGGLE,
        Arg::Int(0) | Arg::Bool(false) => item::ICON_NEVER,
        _ => 0,
    };
    [
        ("expand", item::EXPAND),
        ("slider", item::SLIDER),
        ("icon_only", item::ICON_ONLY),
        ("event", item::EVENT),
        ("full_event", item::FULL_EVENT),
        ("invert_checkbox", item::CHECKBOX_INVERT),
    ]
    .iter()
    .filter(|(n, _)| s.on(n))
    .fold(if matches!(s.arg("emboss"), Arg::Bool(false)) { item::NO_BG } else { 0 }, |f, n| f | n.1)
        | toggle
}

/// The property two arguments name; a disabled text in its place if there is none.
fn property(i: &mut Items<'_, '_>, at: LayoutId, s: &Step, data: &str, name: &str) -> Option<(PointerRna, PropRef)> {
    let (ptr, prop) = (s.data(data), s.text(name).unwrap_or_default());
    match i.rna.struct_find_property(&ptr, prop) {
        Ok(Some(p)) => Some((ptr, p)),
        _ => {
            i.problem(format!("UILayout.{}(): property not found: {prop}", s.name));
            i.disabled(at, prop);
            None
        }
    }
}

/// The version of Blender this program does as (`BKE_blender_version_string`).
pub const VERSION: &str = "5.3.1";

/// One step; the layouts it makes.
#[allow(clippy::too_many_lines)]
fn one(i: &mut Items<'_, '_>, at: LayoutId, s: &Step) -> Vec<LayoutId> {
    let align = s.on("align");
    let text = s.text("text");
    let heading = s.text("heading").unwrap_or_default();
    let about = s.about.clone().unwrap_or_default();
    match s.name.as_str() {
        "set" => {
            for (name, v) in &s.args {
                set(i, at, name, v);
            }
        }
        "row" => {
            let l = i.b.row(at, align);
            return vec![i.b.with_heading(l, heading)];
        }
        "column" => {
            let l = i.b.column(at, align);
            return vec![i.b.with_heading(l, heading)];
        }
        "box" => return vec![i.b.boxed(at)],
        "split" => return vec![i.b.split(at, s.float("factor"), align)],
        "column_flow" => return vec![i.b.column_flow(at, s.int("columns"), align)],
        "grid_flow" => {
            let (even_columns, even_rows) = (s.on("even_columns"), s.on("even_rows"));
            return vec![i.b.grid_flow(at, s.on("row_major"), s.int("columns"), even_columns, even_rows, align)];
        }
        "menu_pie" => return vec![i.b.row(at, false)],
        "panel" | "panel_prop" => return templates::panel(i, at, s.text("idname").unwrap_or_default(), s.on("open")),
        "template_list" => {
            let Some((ptr, prop)) = property(i, at, s, "active_dataptr", "active_propname") else { return Vec::new() };
            let Data::Dna(list) = s.data("list").data else { return Vec::new() };
            return templates::list_box(i, at, list, Link { ptr, prop, index: WHOLE });
        }
        "list row" => {
            let active = property(i, at, s, "active_dataptr", "active_propname");
            let active = active.map(|(ptr, prop)| Link { ptr, prop, index: WHOLE });
            return templates::list_row(i, at, s.on("active"), s.int("index"), active);
        }
        "list row end" => templates::list_row_end(i, at, s.on("active")),
        "list scroll" => {
            if let Data::Dna(list) = s.data("list").data {
                templates::list_scroll(i, at, list, ["at", "rows", "len"].map(|n| s.int(n)));
            }
        }
        "list bottom" => {
            let ptr = s.data("list");
            if let Data::Dna(list) = ptr.data {
                return templates::list_bottom(i, at, list, &ptr).into_iter().collect();
            }
        }
        "list filter" => templates::list_filter(i, at, &s.data("list")),
        "list row compact" => return vec![i.b.row(at, true)],
        "list number" => {
            let active = property(i, at, s, "active_dataptr", "active_propname");
            let active = active.map(|(ptr, prop)| Link { ptr, prop, index: WHOLE });
            templates::list_number(i, at, active, s.int("items"));
        }
        "label" => {
            i.label(at, text.unwrap_or_default(), s.icon());
        }
        "label_multiline" => i.label_multiline(at, text.unwrap_or_default(), s.icon(), Align::Left),
        "separator" => {
            let kind = match s.int("type") {
                1 => Separator::Space,
                2 => Separator::Line,
                _ => Separator::Auto,
            };
            i.separator(at, s.float("factor"), kind);
        }
        "separator_spacer" => i.spacer(at),
        "progress" => i.progress(at, text.unwrap_or_default(), s.float("factor"), s.int("type") == 1),
        "prop" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            let index = if matches!(s.arg("index"), Arg::Int(_)) { s.int("index") } else { WHOLE };
            // `RNA_NO_INDEX` is -1, as ours.
            let link = Link { ptr, prop, index };
            i.property(at, &link, 0, property_flags(s), text, s.icon(), s.text("placeholder"));
        }
        "prop_enum" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            i.property_enum(at, &ptr, prop, s.text("value").unwrap_or_default(), text, s.icon());
        }
        "props_enum" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            i.property_choices(at, &ptr, prop);
        }
        "prop_menu_enum" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            i.property_menu(at, &ptr, prop, text, s.icon());
        }
        "prop_with_popover" | "prop_with_menu" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            let flags = if s.on("icon_only") { item::ICON_ONLY } else { 0 };
            let opens = match s.text("panel") {
                Some(p) => MenuOf::Panel(p.to_owned()),
                None => MenuOf::Menu(s.text("menu").unwrap_or_default().to_owned()),
            };
            i.property_with(at, &Link { ptr, prop, index: WHOLE }, flags, text, s.icon(), opens);
        }
        "prop_tabs_enum" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            let lit = s.data("data_highlight");
            let lit = match i.rna.struct_find_property(&lit, s.text("property_highlight").unwrap_or_default()) {
                Ok(Some(p)) => i.rna.boolean_get_array(&lit, p).ok(),
                _ => None,
            };
            i.tabs(at, &Link { ptr, prop, index: WHOLE }, lit.as_deref(), s.on("icon_only"));
        }
        "prop_search" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            let Some((all, among)) = property(i, at, s, "search_data", "search_property") else { return Vec::new() };
            let among = Link { ptr: all, prop: among, index: 0 };
            i.property_search(at, &ptr, prop, &among, text, s.icon(), s.on("results_are_suggestions"));
        }
        "prop_decorator" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            let index = if matches!(s.arg("index"), Arg::Int(_)) { s.int("index") } else { WHOLE };
            i.decorator(at, Some(&Link { ptr, prop, index }));
        }
        "operator" | "operator_menu_hold" => {
            let Some(operation) = s.operation.clone() else { return Vec::new() };
            let about = OperatorText { name: &about.0, description: &about.1, applies: about.2 };
            let flags = if s.on("depress") { item::DEPRESS } else { 0 }
                | if matches!(s.arg("emboss"), Arg::Bool(false)) { item::NO_BG } else { 0 };
            let b = i.operator(at, operation, about, text, s.icon(), flags);
            if s.name == "operator_menu_hold"
                && let Some(b) = i.b.block.buttons.get_mut(b)
            {
                b.has_hold_action = true;
                b.menu = MenuOf::Menu(s.text("menu").unwrap_or_default().to_owned());
            }
        }
        "operator_menu_enum" => {
            let Some(operation) = s.operation.clone() else { return Vec::new() };
            let name = s.text("property").unwrap_or_default();
            i.operator_menu(at, operation, name, text.unwrap_or(&about.0), s.icon());
        }
        "operator_enum" => i.problem("UILayout.operator_enum() waits for the operators' properties".into()),
        "menu" => {
            let opens = MenuOf::Menu(s.text("menu").unwrap_or_default().to_owned());
            i.menu(at, text.unwrap_or(&about.0), s.icon(), opens, Some(&about.1), false);
        }
        "popover" => {
            let panel = s.text("panel_type").unwrap_or_default();
            i.popover(at, panel, text.unwrap_or(&about.0), s.icon(), Some(&about.1), about.2);
        }
        "context_pointer_set" | "context_string_set" => {}
        "link" => {
            let url = OperatorValue::Text(s.text("url").unwrap_or_default().to_owned());
            let operation = Operation {
                name: "wm.url_open".into(),
                context: "INVOKE_DEFAULT".into(),
                properties: vec![("url".into(), url)],
            };
            i.link(at, text.unwrap_or_default(), s.icon(), operation);
        }
        "template_header" => templates::header(i, at),
        "template_icon" => {
            let n = i.label(at, "", s.icon());
            if let Some(b) = i.b.block.buttons.get_mut(n) {
                b.icon_scale = s.float("scale");
                b.flag |= flag::ICON_PREVIEW;
                b.kind = ButtonType::Label;
            }
        }
        // Only says which parts of a mesh can be selected, which is in edit mode.
        "template_header_3D_mode" | "template_edit_mode_selection" => {}
        "template_ID" | "template_ID_preview" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            let words = templates::IdButtons {
                new: s.text("new").map(str::to_owned),
                open: s.text("open").map(str::to_owned),
                unlink: s.text("unlink").map(str::to_owned),
                off: [s.on("new off"), s.on("open off"), s.on("unlink off")],
                live: s.on("live_icon"),
            };
            templates::id(i, at, &ptr, prop, &words, text);
        }
        "template_search" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            let words = [(s.text("new"), s.on("new off")), (s.text("unlink"), s.on("unlink off"))];
            templates::search(i, at, &ptr, prop, words, text);
        }
        // Menus of node tools from asset libraries: there are none until libraries are read.
        "template_node_operator_asset_root_items" => {}
        // Nothing is reported, no job runs, and no keys are explained: those come with the events.
        "template_reports_banner" | "template_running_jobs" => {}
        "template_input_status" => {
            i.b.row(at, true);
        }
        "template_shape_key_tree" => {
            let object = s.data("object");
            if !object.is_null() {
                tree_view::shape_keys(i, at, &object);
            }
        }
        "template_status_info" => templates::status_info(i, at, VERSION, false),
        "template_ID_tabs" => {
            let Some((ptr, prop)) = property(i, at, s, "data", "property") else { return Vec::new() };
            let type_ = match prop {
                PropRef::Rna(p) => i.rna.property_pointer_type(&ptr, p).ok().flatten(),
                PropRef::Id(_) => None,
            };
            let mut all = crate::session::all_of(i.rna, type_);
            all.sort_by_key(|p| crate::session::order_of(i.rna, p));
            templates::id_tabs(i, at, &ptr, prop, &all, s.text("new"), s.text("menu").unwrap_or_default(), 0);
        }
        name => i.problem(format!("UILayout.{name}() is not ported yet")),
    }
    Vec::new()
}
