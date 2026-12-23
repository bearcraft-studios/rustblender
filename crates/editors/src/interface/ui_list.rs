// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Lists in a layout (`uiList`): which items they show, how far they are scrolled, and what the wheel,
//! the scroll bar and the grip do to them.
//!
//! Ported from editors/interface/templates/interface_template_list.cc, from `handle_uilist_event`,
//! `numedit_but_SLI` and `do_but_GRIP` of editors/interface/interface_handlers.cc and from
//! `uilist_filter_items` of makesrna/intern/rna_ui.cc (v5.3.1). A list is kept with its region, as in
//! files; [`ListDyn`] is what Blender keeps only while it runs (`uiListDyn`).

use crate::context::list_items;
use blenlib::fnmatch::fnmatch_casefold;
use dna::{DnaStruct, uiList};
use rna::{DataPtr, PointerRna, PropId, Res, Rna, RnaData};
use std::borrow::Cow;

/// `UI_LIST_AUTO_SIZE_THRESHOLD`.
const AUTO_SIZE_THRESHOLD: i32 = 1;
/// `UILST_SCROLL_TO_ACTIVE_ITEM`.
pub const SCROLL_TO_ACTIVE_ITEM: i32 = 1 << 0;
/// `uiList::filter_flag`.
pub const FLT_SHOW: i32 = 1 << 0;
pub const FLT_ITEM: i32 = 1 << 30;
pub const FLT_ITEM_NEVER_SHOW: i32 = 1 << 16;
const FLT_EXCLUDE: i32 = FLT_ITEM;
/// `uiList::filter_sort_flag`.
const SORT_ALPHA: i32 = 1;
pub const SORT_LOCK: i32 = 1 << 30;
pub const SORT_REVERSE: i32 = i32::MIN;

/// `uiListDyn`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListDyn {
    /// How many rows it would need, how many it has, and has at least.
    pub height: i32,
    pub visual_height: i32,
    pub visual_height_min: i32,
    pub items_len: i32,
    pub items_shown: i32,
    pub filter_flags: Option<Vec<i32>>,
    pub neworder: Option<Vec<i32>>,
    /// What the grip's drags left (`resize`, `resize_prev`).
    pub resize_prev: i32,
}

/// `TemplateListVisualInfo`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisualInfo {
    pub visual_items: i32,
    pub start_idx: i32,
    pub end_idx: i32,
}

/// The list of a region with that name, made if there is none yet (`uilist_ensure`).
pub fn uilist_ensure(
    data: &mut dyn RnaData,
    region: DataPtr,
    full_list_id: &str,
    (sort_reverse, sort_lock): (bool, bool),
) -> Res<DataPtr> {
    let lists = data.dna::<dna::ARegion>(region)?.ui_lists;
    // `UI_MAX_NAME_STR`, without cutting a letter in two.
    let mut end = full_list_id.len().min(255);
    while !full_list_id.is_char_boundary(end) {
        end -= 1;
    }
    let id = full_list_id.get(..end).unwrap_or_default();
    let all = list_items(data, region, &lists);
    let named = |at: &&DataPtr| data.dna::<uiList>(**at).is_ok_and(|l| *dna::str_of(&l.list_id) == *id);
    if let Some(at) = all.iter().find(named) {
        return Ok(*at);
    }
    let mut new: uiList = bytemuck::Zeroable::zeroed();
    for (to, from) in new.list_id.iter_mut().zip(id.bytes()) {
        *to = from;
    }
    // It sizes itself until the grip is dragged.
    new.list_grip = -AUTO_SIZE_THRESHOLD;
    new.filter_sort_flag |= if sort_reverse { SORT_REVERSE } else { 0 } | if sort_lock { SORT_LOCK } else { 0 };
    let last = all.last().copied();
    new.prev = last.map(|l| l.addr).unwrap_or_default();
    let at = data.alloc(region, uiList::SDNA_INDEX, bytemuck::bytes_of(&new));
    match last {
        Some(l) => data.dna_mut::<uiList>(l)?.next = at.addr,
        None => data.dna_mut::<dna::ARegion>(region)?.ui_lists.first_ = at.addr,
    }
    data.dna_mut::<dna::ARegion>(region)?.ui_lists.last_ = at.addr;
    Ok(at)
}

/// `uiListNameFilter`: the pattern names are looked for with, none if nothing is searched.
fn name_filter(list: &uiList) -> Option<String> {
    let raw = dna::str_of(&list.filter_byname);
    if raw.is_empty() {
        return None;
    }
    // `BLI_strncpy_ensure_pad`: a star at either end, if there isn't one.
    let before = if raw.starts_with('*') { "" } else { "*" };
    let after = if raw.ends_with('*') { "" } else { "*" };
    Some(format!("{before}{raw}{after}"))
}

impl ListDyn {
    /// `uilist_item_index_is_filtered_visible`.
    #[must_use]
    pub fn is_visible(&self, item: usize) -> bool {
        let Some(flags) = &self.filter_flags else { return true };
        flags.get(item).is_some_and(|f| f & FLT_ITEM_NEVER_SHOW == 0 && f & FLT_ITEM != 0)
    }

    /// `uilist_filter_items_default` with `uilist_filter_and_sort_items`. `name` gives an item's name and is
    /// asked only where names matter.
    pub fn filter_and_sort(&mut self, list: &uiList, len: usize, name: impl Fn(usize) -> String) {
        let exclude = list.filter_flag & FLT_EXCLUDE != 0;
        let by_name = list.filter_sort_flag & SORT_ALPHA != 0 && list.filter_sort_flag & SORT_LOCK == 0;
        let filter = name_filter(list);
        (self.filter_flags, self.neworder) = (None, None);
        (self.items_len, self.items_shown) = (len as i32, len as i32);
        if len == 0 || !(by_name || filter.is_some()) {
            return;
        }
        let names: Vec<String> = (0..len).map(name).collect();
        let shown: Vec<bool> = names
            .iter()
            .map(|n| filter.as_ref().is_none_or(|f| fnmatch_casefold(f.as_bytes(), n.as_bytes()) != exclude))
            .collect();
        if filter.is_some() {
            self.items_shown = shown.iter().filter(|s| **s).count() as i32;
            self.filter_flags = Some(shown.iter().map(|s| if *s { FLT_ITEM } else { 0 }).collect());
        }
        if by_name {
            // `StringCmp::name` is `MAX_IDPROP_NAME` long; names that are the same keep their order (`qsort`
            // of the C library doesn't say).
            let lower = |n: &String| n.bytes().take(63).map(|c| c.to_ascii_lowercase()).collect::<Vec<_>>();
            let kept = names.iter().zip(&shown).filter(|(_, s)| **s).map(|(n, _)| lower(n));
            let mut order: Vec<(Vec<u8>, usize)> = kept.enumerate().map(|(i, n)| (n, i)).collect();
            order.sort();
            let mut new = vec![0; order.len()];
            for (at, (_, from)) in order.iter().enumerate() {
                if let Some(n) = new.get_mut(*from) {
                    *n = at as i32;
                }
            }
            self.neworder = Some(new);
        }
    }

    /// `uilist_filter_items` of rna_ui.cc: what a script's `filter_items()` answered. Lists of another length
    /// than the items don't count; the answer names them.
    pub fn filtered_by_script(&mut self, len: usize, flags: Vec<i32>, neworder: Vec<i32>) -> Vec<&'static str> {
        let mut wrong = Vec::new();
        let mut usable = |v: Vec<i32>, what| {
            if v.len() != len && !v.is_empty() {
                wrong.push(what);
            }
            (v.len() == len && len > 0).then_some(v)
        };
        let (flags, order) = (usable(flags, "filter_flags"), usable(neworder, "filter_neworder"));
        (self.items_len, self.items_shown) = (len as i32, len as i32);
        (self.filter_flags, self.neworder) = (flags, order);
        if self.filter_flags.is_some() {
            let shown: Vec<usize> = (0..len).filter(|i| self.is_visible(*i)).collect();
            self.items_shown = shown.len() as i32;
            if let Some(order) = self.neworder.take() {
                // The places among all items become places among those that are shown.
                let kept: Vec<i32> = shown.iter().filter_map(|i| order.get(*i).copied()).collect();
                let mut new = vec![0; kept.len()];
                let mut sorted: Vec<usize> = (0..kept.len()).collect();
                sorted.sort_by_key(|i| kept.get(*i).copied());
                // Of items with the same place only the first gets one.
                sorted.dedup_by_key(|i| kept.get(*i).copied());
                let fits = sorted.iter().filter(|i| kept.get(**i).is_some_and(|n| (0..len as i32).contains(n)));
                for (at, i) in fits.enumerate() {
                    if let Some(n) = new.get_mut(*i) {
                        *n = at as i32;
                    }
                }
                self.neworder = Some(new);
            }
        }
        wrong
    }

    /// `template_uilist_collect_items`: the items to show, in their order; and where the active one is among
    /// them, -1 if it isn't.
    #[must_use]
    pub fn collect(&self, list: &uiList, active: i32) -> (Vec<usize>, i32) {
        let reverse = list.filter_sort_flag & SORT_REVERSE != 0;
        let shown = usize::try_from(self.items_shown).unwrap_or(0);
        let mut out = vec![0; shown];
        let mut at_active = -1;
        let visible = (0..self.items_len.max(0) as usize).filter(|i| self.is_visible(*i));
        for (n, item) in visible.enumerate() {
            let new = self.neworder.as_ref().map_or(n, |o| o.get(n).map_or(0, |v| *v as usize));
            let new = if reverse { shown.wrapping_sub(new + 1) } else { new };
            if let Some(o) = out.get_mut(new) {
                *o = item;
            }
            if at_active < 0 && i32::try_from(item) == Ok(active) {
                at_active = new as i32;
            }
        }
        (out, at_active)
    }

    /// `uilist_prepare`: how many rows there are and which items are in them, for `len` items.
    pub fn prepare(&mut self, list: &mut uiList, len: i32, active: i32, rows: i32, maxrows: i32) -> VisualInfo {
        let use_auto_size = list.list_grip < rows - AUTO_SIZE_THRESHOLD;
        let mut rows = if rows <= 0 { 5 } else { rows };
        self.visual_height_min = rows;
        let maxrows = if maxrows < rows { rows.max(5) } else { maxrows };
        self.height = len;
        if !use_auto_size {
            rows = list.list_grip.max(rows);
        } else if rows != maxrows && len > rows {
            rows = len.min(maxrows);
        }
        if list.list_last_len != len || list.flag & SCROLL_TO_ACTIVE_ITEM != 0 {
            if active < list.list_scroll {
                list.list_scroll = active;
            } else if active >= list.list_scroll + rows {
                list.list_scroll = active - rows + 1;
            }
            list.flag &= !SCROLL_TO_ACTIVE_ITEM;
        }
        list.list_scroll = list.list_scroll.clamp(0, (len - rows).max(0));
        list.list_last_len = len;
        self.visual_height = rows;
        VisualInfo { visual_items: rows, start_idx: list.list_scroll, end_idx: (list.list_scroll + rows).min(len) }
    }

    /// The value the grip has when a drag begins (`uiListDyn::resize`).
    #[must_use]
    pub fn resize(&self, list: &uiList, unit: i32) -> i32 {
        self.resize_prev + (self.visual_height - list.list_grip) * unit
    }

    /// `uilist_resize_update`, for a grip dragged to `resize`.
    pub fn resize_update(&mut self, list: &mut uiList, resize: i32, unit: i32) {
        let diff = ((resize - self.resize_prev) as f32 / unit as f32 + 0.5).floor() as i32;
        if diff != 0 {
            list.list_grip += diff;
            self.resize_prev += diff * unit;
            list.flag |= SCROLL_TO_ACTIVE_ITEM;
        }
    }

    /// The item that becomes active a step up or down from `value` (`handle_uilist_event`), for a property
    /// that goes from `min` to `max`.
    #[must_use]
    pub fn step(&self, list: &uiList, value: i32, up: bool, [min, max]: [i32; 2]) -> i32 {
        // `uilist_get_increment`
        let inc = if up != (list.filter_sort_flag & SORT_REVERSE != 0) { -1 } else { 1 };
        let mut to = value;
        if self.neworder.is_some() || self.filter_flags.is_some() {
            let place = |n: i32| match &self.neworder {
                Some(o) => usize::try_from(n).ok().and_then(|n| o.get(n).copied()).unwrap_or(0),
                None => n,
            };
            let mut org_order = vec![0; self.items_shown.max(0) as usize];
            let (mut org, mut current) = (-1, -1);
            for i in 0..self.items_len {
                if self.is_visible(i as usize) {
                    org += 1;
                    if let Some(o) = org_order.get_mut(place(org) as usize) {
                        *o = i;
                    }
                    if i == value {
                        current = place(org);
                    }
                } else if i == value && org >= 0 {
                    current = -place(org) - 1;
                }
            }
            current = if current < 0 { -current + if inc < 0 { inc } else { inc - 1 } } else { current + inc };
            // When nothing is shown Blender reads outside its empty array, which mostly has a 0 there.
            let last = org_order.len().saturating_sub(1) as i32;
            to = org_order.get(current.clamp(0, last) as usize).copied().unwrap_or(0);
        } else {
            to += inc;
        }
        // `CLAMP`: the lower end wins.
        to.min(self.items_len - 1).max(0).min(max).max(min)
    }

    /// Shift and the wheel: a row less or more.
    pub fn step_height(&self, list: &mut uiList, up: bool) {
        if list.list_grip < self.visual_height_min - AUTO_SIZE_THRESHOLD {
            list.list_grip = self.visual_height;
        }
        list.list_grip += if up { -1 } else { 1 };
        list.flag |= SCROLL_TO_ACTIVE_ITEM;
    }
}

/// `numedit_but_SLI` for a scroll bar that stands: where the list is scrolled to when the pointer, pressed at
/// `start` with the value `from`, is at `now`. The bar is `size` high and goes to `max` with `visual` rows in it.
#[must_use]
pub fn scrolled(start: i32, now: i32, from: f64, size: f32, max: f32, visual: f32) -> i32 {
    let range = -size * max / (max + visual);
    let start_f = if max == 0.0 { 0.0 } else { from as f32 / max };
    let f = ((now - start) as f32 / range + start_f).clamp(0.0, 1.0);
    // `round_fl_to_int`
    ((f * max + 0.5).floor() as i32).clamp(0, max as i32)
}

/// The names of a collection's items.
pub fn item_name(r: &Rna<'_>, item: &PointerRna) -> String {
    r.struct_name(item).ok().flatten().unwrap_or_default()
}

/// The property of the active item of a list's box.
pub fn active_range(r: &Rna<'_>, ptr: &PointerRna, prop: PropId) -> Res<[i32; 2]> {
    let range = r.int_range(ptr, prop)?;
    Ok([range.min, range.max])
}

/// `WM_uilisttype_list_id_get`: the list's name without its type's.
#[must_use]
pub fn list_id<'a>(list: &'a uiList, idname: &str) -> Cow<'a, str> {
    let whole = dna::str_of(&list.list_id);
    match whole.get(idname.len() + 1..) {
        Some(id) => Cow::Owned(id.to_owned()),
        None => whole,
    }
}

/// Reads a list.
pub fn read(data: &dyn RnaData, at: DataPtr) -> Res<uiList> {
    data.dna::<uiList>(at).copied()
}

/// Writes what the list itself keeps back.
pub fn write(data: &mut dyn RnaData, at: DataPtr, list: &uiList) -> Res<()> {
    *data.dna_mut::<uiList>(at)? = *list;
    Ok(())
}
