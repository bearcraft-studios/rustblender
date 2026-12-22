// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Functions of types that work on the interface instead of the data.
//!
//! Ported from makesrna/intern/rna_workspace.cc, rna_workspace_api.cc and rna_screen.cc (v5.3.1).

use crate::object::{Array, pointer};
use crate::session::Session;
use dna::{View2D, WorkSpace, bToolRef};
use editors::context::list_items;
use editors::interface::view2d;
use python::{Interp, Kwargs, Res, Value, object};
use rna::{Data, PointerRna, PropertyKind, UpdateEvent};
use std::rc::Rc;

/// `SPACE_VIEW3D` and so on, as a tool has them.
mod space {
    pub const VIEW3D: i16 = 1;
    pub const IMAGE: i16 = 6;
    pub const SEQ: i16 = 8;
    pub const NODE: i16 = 16;
}

/// Calls a function of a type if it is one of these.
pub fn call(
    s: &Rc<Session>,
    py: &mut Interp,
    ptr: &PointerRna,
    name: &str,
    args: &[Value],
    kwargs: Kwargs<'_>,
) -> Res<Option<Value>> {
    let arg = |n: usize, word: &str| {
        args.get(n).cloned().or_else(|| kwargs.iter().find(|k| *k.0 == *word).map(|k| k.1.clone()))
    };
    let of = s.type_name(ptr);
    Ok(Some(match (of.as_str(), name) {
        ("wmTools", "from_space_view3d_mode") => tool(s, ptr, space::VIEW3D, ("Context", "mode"), arg(0, "mode")),
        ("wmTools", "from_space_image_mode") => {
            tool(s, ptr, space::IMAGE, ("SpaceImageEditor", "mode"), arg(0, "mode"))
        }
        ("wmTools", "from_space_sequencer") => {
            tool(s, ptr, space::SEQ, ("SpaceSequenceEditor", "view_type"), arg(0, "mode"))
        }
        ("wmTools", "from_space_node") => tool(s, ptr, space::NODE, ("", ""), None),
        // The tool's running side is brought up to date where tools run.
        ("WorkSpaceTool", "refresh_from_context") => Value::None,
        ("View2D", "region_to_view") => {
            let at = |v: Option<Value>| v.and_then(|v| v.as_float()).unwrap_or(0.0) as f32;
            let (x, y) = (at(arg(0, "x")), at(arg(1, "y")));
            let Some(v) = view(s, ptr) else { return py.error("RuntimeError", "the region has no view") };
            let place = [view2d::region_to_view_x(&v, x), view2d::region_to_view_y(&v, y)];
            object(Array::new(place.map(|v| Value::Float(f64::from(v))).to_vec()))
        }
        ("View2D", "view_to_region") => {
            let at = |v: Option<Value>| v.and_then(|v| v.as_float()).unwrap_or(0.0) as f32;
            let (x, y) = (at(arg(0, "x")), at(arg(1, "y")));
            let Some(v) = view(s, ptr) else { return py.error("RuntimeError", "the region has no view") };
            let place = [view2d::view_to_region_x(&v, x), view2d::view_to_region_y(&v, y)];
            object(Array::new(place.map(|v| Value::Int(v as i64)).to_vec()))
        }
        ("Area" | "Region", "tag_redraw") => {
            if let Data::Dna(at) = ptr.data {
                s.send(UpdateEvent::TagRedraw { at });
            }
            Value::None
        }
        _ => return Ok(None),
    }))
}

fn view(s: &Rc<Session>, ptr: &PointerRna) -> Option<View2D> {
    let Data::Dna(at) = ptr.data else { return None };
    s.read(|r| Ok(*r.main()?.dna::<View2D>(at)?)).ok()
}

/// `WM_toolsystem_ref_find`: the tool in use in an editor and mode. `property` is one whose items
/// say what a mode's name stands for.
fn tool(s: &Rc<Session>, ptr: &PointerRna, space: i16, property: (&str, &str), mode: Option<Value>) -> Value {
    let Data::Dna(at) = ptr.data else { return Value::None };
    let wanted = mode.as_ref().and_then(Value::as_str);
    let value = wanted.and_then(|w| {
        let prop = s.brna.struct_find_property(s.brna.struct_find(property.0)?, property.1)?;
        let PropertyKind::Enum(k) = &s.brna.prop(prop).kind else { return None };
        let items = k.items();
        items.get(rna::enum_from_identifier(items, w)?).map(|i| i.value)
    });
    let mode = value.unwrap_or(0);
    let found = s.read(|r| {
        let main = r.main()?;
        let tools = main.dna::<WorkSpace>(at)?.tools;
        let is = |t: &rna::DataPtr| main.dna::<bToolRef>(*t).is_ok_and(|t| t.space_type == space && t.mode == mode);
        let Some(t) = list_items(main, at, &tools).into_iter().find(is) else { return Ok(PointerRna::default()) };
        let Some(kind) = r.brna.struct_find("WorkSpaceTool") else { return Ok(PointerRna::default()) };
        r.pointer_create(ptr.owner_id, kind, Data::Dna(t))
    });
    match found {
        Ok(p) => pointer(s, p),
        Err(e) => {
            s.problem(e.to_string());
            Value::None
        }
    }
}
