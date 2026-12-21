// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Stepping through the tabs of the Properties editor (ctrl Tab, ctrl shift Tab, ctrl wheel).
//!
//! Ported from `SCREEN_OT_space_context_cycle` of editors/screen/screen_ops.cc and
//! `RNA_property_enum_step` of makesrna/intern/rna_access.cc (v5.3.1).
//!
//! Not ported: stepping the sections of the Preferences (`active_section` of `U`, which the
//! program has no RNA pointer to yet); it answers "not ported" and does nothing.

use super::Program;
use rna::{Data, PointerRna, PropId, PropRef, Rna, RnaError};
use windowmanager::event::Event;
use windowmanager::handlers::HandlerContext;
use windowmanager::operator::{Operator, OperatorType, OperatorTypes, PropDef, PropDefault, status};
use windowmanager::space::space_type as st;

/// `space_context_cycle_poll`.
fn space_context_cycle_poll(p: &Program) -> bool {
    let area = p.ctx.area.and_then(|a| p.ctx.area(p.win, a));
    area.is_some_and(|a| matches!(a.spacetype, st::PROPERTIES | st::USERPREF))
}

/// `RNA_property_enum_step` (until the rna crate has it): the value `step` items on from `from`,
/// round the items the property has for this data, separators not counted.
fn enum_step(r: &Rna<'_>, ptr: &PointerRna, prop: PropId, from: i32, step: i32) -> rna::Res<i32> {
    let items = r.enum_items(ptr, prop)?;
    let total = items.len() as i32;
    if total == 0 {
        return Ok(from);
    }
    let single_step = if step < 0 { -1 } else { 1 };
    let mut step_tot = 0;
    // `RNA_enum_from_value` answers -1 for a value that isn't there.
    let init = rna::enum_from_value(&items, from).map_or(-1, |i| i as i32);
    let mut i = init;
    loop {
        i = (i + single_step).rem_euclid(total);
        if items.get(i as usize).is_some_and(|item| !item.identifier.is_empty()) {
            step_tot += single_step;
        }
        if i == init || step_tot == step {
            break;
        }
    }
    Ok(if i == init { from } else { items.get(i as usize).map_or(from, |item| item.value) })
}

/// `space_context_cycle_invoke` with `context_cycle_prop_get`.
fn space_context_cycle_invoke(p: &mut Program, op: &mut Operator, _: &Event) -> i32 {
    let step = if op.enum_id("direction") == "PREV" { -1 } else { 1 };
    let Some(area) = p.ctx.area else { return status::CANCELLED };
    // Only the area's space is used; the pointer may be between its regions.
    let first = || p.ctx.area(p.win, area).and_then(|a| a.regionbase.ids().into_iter().next());
    let Some(region) = p.ctx.region.or_else(first) else { return status::CANCELLED };
    if p.ctx.area(p.win, area).is_some_and(|a| a.spacetype == st::USERPREF) {
        p.not_ported("screen.space_context_cycle in the Preferences (active_section)");
        return status::CANCELLED;
    }
    let place = p.place((area, region));
    let (Some(screen), Some(space)) = (place.screen, place.space) else { return status::CANCELLED };
    let done = p.scripts.s.write(|r| {
        let type_ = r.brna.struct_find("SpaceProperties").ok_or(RnaError::NoData)?;
        let ptr = r.pointer_create(Some(screen), type_, Data::Dna(space))?;
        let Some(PropRef::Rna(prop)) = r.struct_find_property(&ptr, "context")? else { return Err(RnaError::NoData) };
        let old_context = r.enum_get(&ptr, prop)?;
        let new_context = enum_step(r, &ptr, prop, old_context, step)?;
        r.enum_set(&ptr, prop, new_context)?;
        r.property_update(&ptr, prop)
    });
    if let Err(e) = done {
        p.note([(format!("screen.space_context_cycle: {e}"), 1)]);
    }
    p.pull_spaces();
    status::FINISHED
}

const SPACE_CONTEXT_CYCLE_PROPS: &[PropDef] = &[PropDef::new("direction", PropDefault::Enum("NEXT"))];

/// The screen's operators ported so far that aren't the window's own.
pub fn register(ots: &mut OperatorTypes<Program>) {
    let mut ot = OperatorType::new("screen.space_context_cycle", "Cycle Space Context");
    ot.poll = Some(space_context_cycle_poll);
    ot.invoke = Some(space_context_cycle_invoke);
    ot.props = SPACE_CONTEXT_CYCLE_PROPS;
    ots.append(ot);
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::super::outliner_ops::tests::{lay_out, open};
    use super::*;
    use serde_json::Value;
    use std::path::Path;
    use windowmanager::AreaRef;
    use windowmanager::event_types::{
        EVT_LEFTCTRLKEY, EVT_LEFTSHIFTKEY, EVT_TABKEY, KM_NOTHING, KM_PRESS, KM_RELEASE, MOUSEMOVE,
    };

    /// The tab the first Properties editor of the window shows, and the middle of that editor.
    fn properties(p: &mut Program) -> Option<(String, [i32; 2])> {
        let area = p.ctx.area_refs(p.win).into_iter().find(|&a| {
            matches!(a, AreaRef::Screen(_)) && p.ctx.area(p.win, a).is_some_and(|a| a.spacetype == st::PROPERTIES)
        })?;
        let a = p.ctx.area(p.win, area)?;
        let rect = a.totrct;
        let region = a.regionbase.ids().into_iter().next()?;
        let place = p.place((area, region));
        let (screen, space) = (place.screen?, place.space?);
        let tab = p.scripts.s.read(|r| {
            let type_ = r.brna.struct_find("SpaceProperties").ok_or(RnaError::NoData)?;
            let ptr = r.pointer_create(Some(screen), type_, Data::Dna(space))?;
            let Some(PropRef::Rna(prop)) = r.struct_find_property(&ptr, "context")? else {
                return Err(RnaError::NoData);
            };
            let value = r.enum_get(&ptr, prop)?;
            let items = r.enum_items(&ptr, prop)?;
            Ok(rna::enum_from_value(&items, value).and_then(|i| items.get(i)).map(|i| i.identifier.to_string()))
        });
        Some((tab.ok().flatten().unwrap_or_default(), [(rect.xmin + rect.xmax) / 2, (rect.ymin + rect.ymax) / 2]))
    }

    /// The tabs of the Properties editor stepped through as Blender steps them
    /// (`tools/space_context_cycle_reference.py`), by the key map's ctrl Tab and ctrl shift Tab.
    #[test]
    fn space_context_cycle_matches_blender() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let text = std::fs::read_to_string(root.join("tests/data/space_context_cycle.json")).unwrap();
        let want: Value = serde_json::from_str(&text).unwrap();
        let (mut checks, mut differ) = (0, Vec::new());
        for f in want["files"].as_array().unwrap() {
            let name = f["file"].as_str().unwrap();
            let mut p = open(&root.join(name));
            lay_out(&mut p);
            let (first, xy) = properties(&mut p).unwrap();
            checks += 1;
            if first != f["first"].as_str().unwrap() {
                differ.push(format!("{name} before: {first}, Blender {}", f["first"]));
            }
            for (n, step) in f["steps"].as_array().unwrap().iter().enumerate() {
                let prev = step["direction"].as_str().unwrap() == "PREV";
                let time = n as u64 * 1000;
                p.event(MOUSEMOVE, KM_NOTHING, xy, "", time);
                p.event(EVT_LEFTCTRLKEY, KM_PRESS, xy, "", time);
                if prev {
                    p.event(EVT_LEFTSHIFTKEY, KM_PRESS, xy, "", time);
                }
                let action = p.event(EVT_TABKEY, KM_PRESS, xy, "", time);
                p.event(EVT_TABKEY, KM_RELEASE, xy, "", time + 1);
                if prev {
                    p.event(EVT_LEFTSHIFTKEY, KM_RELEASE, xy, "", time + 1);
                }
                p.event(EVT_LEFTCTRLKEY, KM_RELEASE, xy, "", time + 1);
                lay_out(&mut p);
                let (tab, _) = properties(&mut p).unwrap();
                checks += 1;
                if tab != step["context"].as_str().unwrap() {
                    differ.push(format!(
                        "{name} step {n} ({}): {tab}, Blender {} (Tab: {action}, problems {:?}, not ported {:?})",
                        step["direction"], step["context"], p.problems, p.not_ported
                    ));
                }
            }
        }
        println!("space context cycle: {checks} checks, {} differ", differ.len());
        for d in &differ {
            println!("  {d}");
        }
        assert!(differ.is_empty(), "{} of {checks} differ", differ.len());
    }
}
