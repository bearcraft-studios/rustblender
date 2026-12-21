// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Clicking in the Outliner: which lines are selected and active, what that does to the view
//! layer's objects and active collection, and opening and closing lines.
//!
//! Ported from space_outliner/outliner_select.cc, outliner_sync.cc and the open/close and highlight
//! parts of outliner_edit.cc (v5.3.1), for the View Layer display.
//!
//! What waits for other parts is pushed to `missing` (the program logs "not ported: <name>"):
//! selecting by double-click (`recurse`), the search menu of merged icons, switching scene or view
//! layer, exiting a mode when another object becomes active, activating materials, worlds,
//! modifiers and constraints, and the Properties editor following a clicked icon
//! (`outliner_set_properties_tab`).

use super::Pick;
use super::tree::{OBJECT, Store, Tree, kind, store_flag};
use crate::context::list_items;
use rna::{DataPtr, RnaData};
use windowmanager::operator::status;

/// `OL_ITEM_*`: how `outliner_item_select` treats an element.
pub mod item {
    pub const DESELECT: i16 = 0;
    pub const SELECT: i16 = 1 << 0;
    pub const SELECT_DATA: i16 = 1 << 1;
    pub const ACTIVATE: i16 = 1 << 2;
    pub const EXTEND: i16 = 1 << 3;
    pub const RECURSIVE: i16 = 1 << 4;
}

/// `eOLSetState`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SetSel {
    Normal,
    Extend,
}

const BASE_SELECTED: i16 = 1 << 0;
const BASE_SELECTABLE: i16 = 1 << 2;
const LAYER_COLLECTION_EXCLUDE: i16 = 1 << 4;
const SCE_OBJECT_MODE_LOCK: u8 = 1 << 0;
const OB_MODE_OBJECT: i32 = 0;
const OB_MODE_EDIT: i32 = 1 << 0;
/// `SO_SYNC_SELECT`.
pub const SYNC_SELECT: i16 = 1 << 5;

/// An Outliner's tree with the data it shows, for its operators.
pub struct Select<'a> {
    pub main: &'a mut dyn RnaData,
    pub tree: &'a Tree,
    pub store: &'a mut Store,
    /// `SpaceOutliner::flag & SO_SYNC_SELECT`.
    pub sync: bool,
    /// What isn't ported, for the log.
    pub missing: Vec<&'static str>,
    /// The scene's selection or active object changed (`ID_RECALC_SELECT`, `ND_OB_SELECT`).
    pub selection_changed: bool,
    /// The view layer's active collection changed (`NS_LAYER_COLLECTION | NA_ACTIVATED`).
    pub collection_changed: bool,
    /// The scene's camera changed (`ND_RENDER_OPTIONS`).
    pub camera_changed: bool,
}

impl<'a> Select<'a> {
    #[must_use]
    pub fn new(main: &'a mut dyn RnaData, tree: &'a Tree, store: &'a mut Store, sync: bool) -> Select<'a> {
        Select {
            main,
            tree,
            store,
            sync,
            missing: Vec::new(),
            selection_changed: false,
            collection_changed: false,
            camera_changed: false,
        }
    }

    fn flag(&self, element: usize) -> i16 {
        self.tree.elements.get(element).map_or(0, |e| self.store.flag(e.store))
    }

    fn set(&mut self, element: usize, flag: i16, on: bool) {
        if let Some(e) = self.tree.elements.get(element) {
            self.store.set(e.store, flag, on);
        }
    }

    fn is_object(&self, element: usize) -> bool {
        self.tree.elements.get(element).is_some_and(|e| e.kind == kind::SOME_ID && e.code == OBJECT)
    }

    // The view layer's bases (`BKE_view_layer_*`), until blenkernel works on the file's data.

    fn bases(&self) -> Vec<DataPtr> {
        let Some(layer) = self.tree.active.view_layer else { return Vec::new() };
        let Ok(vl) = self.main.dna::<dna::ViewLayer>(layer) else { return Vec::new() };
        list_items(&*self.main, layer, &vl.object_bases)
    }

    /// `BKE_view_layer_base_find`.
    fn base_find(&self, ob: DataPtr) -> Option<DataPtr> {
        self.bases().into_iter().find(|b| self.main.dna::<dna::Base>(*b).is_ok_and(|d| d.object == ob.addr))
    }

    fn base_flag(&self, base: DataPtr) -> i16 {
        self.main.dna::<dna::Base>(base).map_or(0, |b| b.flag)
    }

    /// `object::base_select`: only what can be selected is.
    fn base_select(&mut self, base: DataPtr, select: bool) {
        if let Ok(b) = self.main.dna_mut::<dna::Base>(base) {
            if !select {
                b.flag &= !BASE_SELECTED;
            } else if b.flag & BASE_SELECTABLE != 0 {
                b.flag |= BASE_SELECTED;
            }
        }
    }

    /// `BKE_view_layer_base_deselect_all`.
    fn deselect_all(&mut self) {
        for b in self.bases() {
            if let Ok(d) = self.main.dna_mut::<dna::Base>(b) {
                d.flag &= !BASE_SELECTED;
            }
        }
    }

    /// The active object (`BKE_view_layer_active_object_get`).
    fn active_object(&self) -> Option<DataPtr> {
        let layer = self.tree.active.view_layer?;
        let basact = self.main.dna::<dna::ViewLayer>(layer).ok()?.basact;
        let base = self.main.find(layer, basact).filter(|_| !basact.is_null())?;
        let ob = self.main.dna::<dna::Base>(base).ok()?.object;
        self.main.find(base, ob).filter(|_| !ob.is_null())
    }

    fn object_mode(&self, ob: Option<DataPtr>) -> i32 {
        ob.and_then(|o| self.main.dna::<dna::Object>(o).ok()).map_or(OB_MODE_OBJECT, |o| o.mode)
    }

    /// `object::base_activate_with_mode_exit_if_needed`, then `base_activate`.
    fn base_activate(&mut self, base: DataPtr) {
        let obact = self.active_object();
        if self.object_mode(obact) & OB_MODE_EDIT != 0 {
            let ob = self.main.dna::<dna::Base>(base).ok().map(|b| b.object);
            let ob = ob.and_then(|o| self.main.find(base, o));
            let same = |p: Option<DataPtr>| p.and_then(|p| self.main.dna::<dna::Object>(p).ok()).map(|o| o.r#type);
            if self.object_mode(ob) & OB_MODE_EDIT == 0 || same(ob) != same(obact) {
                self.missing.push("editmode_exit_multi_ex (an object becomes active in edit mode)");
            }
        }
        if let Some(layer) = self.tree.active.view_layer
            && let Ok(vl) = self.main.dna_mut::<dna::ViewLayer>(layer)
        {
            vl.basact = base.addr;
        }
        self.selection_changed = true;
    }

    fn mode_lock(&self) -> bool {
        let Some(scene) = self.tree.active.scene else { return false };
        let ts = self.main.dna::<dna::Scene>(scene).map(|s| s.toolsettings).ok();
        let ts = ts.filter(|t| !t.is_null()).and_then(|t| self.main.find(scene, t));
        ts.and_then(|t| self.main.dna::<dna::ToolSettings>(t).ok())
            .is_some_and(|t| t.object_flag & SCE_OBJECT_MODE_LOCK != 0)
    }

    /// `tree_element_object_activate`.
    fn object_activate(&mut self, element: usize, set: SetSel, recursive: bool) {
        let tree = self.tree;
        let Some(e) = tree.elements.get(element) else { return };
        let (ob, parent) = if self.is_object(element) {
            (e.id, None)
        } else {
            let Some(p) = tree.object_element_above(element) else { return };
            (tree.elements.get(p).and_then(|p| p.id), Some(p))
        };
        let Some(ob) = ob else { return };
        // Elements of other scenes aren't in the View Layer display.
        let mut base = self.base_find(ob);
        if self.mode_lock() && base.is_some() {
            let object_mode = self.object_mode(self.active_object());
            if object_mode != OB_MODE_OBJECT {
                // `BKE_object_is_mode_compat` and `mode_generic_exit` wait for the modes.
                self.missing.push("outliner selection with the active object in a mode (BKE_object_is_mode_compat)");
                base = None;
            }
        }
        let Some(base) = base else { return };
        if set == SetSel::Extend {
            let select = self.base_flag(base) & BASE_SELECTED == 0;
            self.base_select(base, select);
            if let Some(p) = parent {
                self.set(p, store_flag::SELECTED, select);
            }
        } else if !recursive {
            if !self.mode_lock() || self.object_mode(Some(ob)) == OB_MODE_OBJECT {
                self.deselect_all();
            }
            self.base_select(base, true);
            if let Some(p) = parent {
                self.set(p, store_flag::SELECTED, true);
            }
        }
        if recursive {
            self.missing.push("do_outliner_object_select_recursive");
        } else {
            self.base_activate(base);
        }
        self.selection_changed = true;
    }

    /// `BKE_layer_collection_activate`.
    fn layer_collection_activate(&mut self, lc: Option<DataPtr>) {
        let Some(lc) = lc else { return };
        if self.main.dna::<dna::LayerCollection>(lc).is_ok_and(|l| l.flag & LAYER_COLLECTION_EXCLUDE != 0) {
            return;
        }
        if let Some(layer) = self.tree.active.view_layer
            && let Ok(vl) = self.main.dna_mut::<dna::ViewLayer>(layer)
        {
            vl.active_collection = lc.addr;
            self.collection_changed = true;
        }
    }

    /// `tree_element_master_collection_activate`.
    fn master_collection_activate(&mut self) {
        let Some(layer) = self.tree.active.view_layer else { return };
        let first = self.main.dna::<dna::ViewLayer>(layer).map(|l| l.layer_collections.first_);
        let lc = first.ok().filter(|f| !f.is_null()).and_then(|f| self.main.find(layer, f));
        self.layer_collection_activate(lc);
    }

    /// `tree_element_camera_activate`: the object above becomes the scene's camera.
    fn camera_activate(&mut self, element: usize) {
        let ob = self.tree.object_above(element);
        if let Some(scene) = self.tree.active.scene
            && let Ok(s) = self.main.dna_mut::<dna::Scene>(scene)
        {
            s.camera = ob.map(|o| o.addr).unwrap_or_default();
            self.camera_changed = true;
        }
    }

    /// `do_outliner_item_activate_tree_element`.
    fn activate_tree_element(&mut self, element: usize, extend: bool, recursive: bool, do_activate_data: bool) {
        let tree = self.tree;
        let Some(e) = tree.elements.get(element) else { return };
        let (kind_, code) = (e.kind, e.code);
        if kind_ == kind::LAYER_COLLECTION {
            // Collections never make an object active.
        } else if do_activate_data {
            let some_id = kind_ == kind::SOME_ID;
            let set = if extend && some_id { SetSel::Extend } else { SetSel::Normal };
            self.object_activate(element, set, recursive && some_id);
        } else if recursive && !self.sync {
            self.missing.push("outliner child selection without sync (recursive)");
        }
        if kind_ == kind::SOME_ID {
            if !do_activate_data {
                return;
            }
            // `tree_element_activate`; objects were handled above.
            match &code {
                b"SC" if e.id != self.tree.active.scene => self.missing.push("WM_window_set_active_scene"),
                b"CA" => self.camera_activate(element),
                b"MA" => self.missing.push("tree_element_material_activate"),
                b"WO" => self.missing.push("tree_element_world_activate"),
                b"TX" => self.missing.push("tree_element_text_activate"),
                _ => {}
            }
        } else if do_activate_data {
            // `tree_element_type_active_set`.
            match kind_ {
                kind::LAYER_COLLECTION => self.layer_collection_activate(e.direct),
                kind::VIEW_COLLECTION_BASE => self.master_collection_activate(),
                kind::R_LAYER if e.direct != self.tree.active.view_layer => {
                    self.missing.push("WM_window_set_active_view_layer");
                }
                kind::LINKED_OB => {
                    let set = if extend { SetSel::Extend } else { SetSel::Normal };
                    self.object_activate(element, set, false);
                }
                kind::MODIFIER => self.missing.push("tree_element_modifier_activate"),
                kind::CONSTRAINT | kind::CONSTRAINT_BASE => self.missing.push("tree_element_constraint_activate"),
                _ => {}
            }
        }
    }

    /// `outliner_item_select`.
    pub fn item_select(&mut self, element: usize, select_flag: i16) {
        let activate = select_flag & item::ACTIVATE != 0;
        let extend = select_flag & item::EXTEND != 0;
        let activate_data = select_flag & item::SELECT_DATA != 0;
        let recursive = select_flag & item::RECURSIVE != 0;
        let clear = (if activate { store_flag::ACTIVE } else { 0 }) | (if extend { 0 } else { store_flag::SELECTED });
        if clear != 0 && !recursive {
            self.tree.flag_set(self.store, clear, false);
        }
        self.set(element, store_flag::SELECTED, select_flag & item::SELECT != 0);
        if activate {
            if !recursive {
                self.set(element, store_flag::ACTIVE, true);
            }
            let sync = self.sync;
            self.activate_tree_element(element, extend, recursive, activate_data || sync);
        }
    }

    /// `do_outliner_range_select_recursive`, without `recurse`.
    fn range_select_recursive(&mut self, list: &[usize], active: usize, cursor: usize, mut selecting: bool) -> bool {
        for at in list {
            let before = selecting;
            if *at == active || *at == cursor {
                selecting = !selecting;
            }
            if before || selecting {
                self.set(*at, store_flag::SELECTED, true);
            }
            if self.flag(*at) & store_flag::CLOSED == 0 {
                let children = self.tree.elements.get(*at).map(|e| e.children.clone()).unwrap_or_default();
                selecting = self.range_select_recursive(&children, active, cursor, selecting);
            }
        }
        selecting
    }

    /// `do_outliner_range_select`.
    fn range_select(&mut self, cursor: usize, extend: bool) {
        let active = (0..self.tree.elements.len()).find(|e| self.flag(*e) & store_flag::ACTIVE != 0);
        let Some(active) = active else {
            self.item_select(cursor, item::SELECT | item::ACTIVATE);
            return;
        };
        let active_selected = self.flag(active) & store_flag::SELECTED != 0;
        if !extend {
            self.tree.flag_set(self.store, store_flag::SELECTED, false);
        }
        if active == cursor {
            self.item_select(cursor, item::SELECT);
            return;
        }
        if !active_selected || !self.tree.is_visible(self.store, active) {
            self.item_select(cursor, item::SELECT | item::ACTIVATE);
            return;
        }
        let roots = self.tree.roots.clone();
        self.range_select_recursive(&roots, active, cursor, false);
    }

    /// `outliner_item_do_activate_from_cursor`: `pick` is what is under the pointer, `None` below
    /// the last line; `in_columns` and `in_mode_column` say whether the pointer is over the
    /// switches at the right or the mode column with the active object in a mode.
    pub fn activate_from_cursor(&mut self, pick: Option<Pick>, at: Places, how: Activate) -> i32 {
        if at.in_columns {
            return status::CANCELLED;
        }
        if at.in_mode_column && self.object_mode(self.active_object()) != OB_MODE_OBJECT {
            return status::CANCELLED;
        }
        let mut changed = false;
        match pick {
            None => {
                if how.deselect_all {
                    changed |= self.tree.flag_set(self.store, store_flag::SELECTED, false);
                }
            }
            Some(p)
                if self.tree.elements.get(p.row).is_some_and(|e| e.kind != kind::VIEW_COLLECTION_BASE)
                    && p.in_toggle =>
            {
                return status::CANCELLED | status::PASS_THROUGH;
            }
            Some(p) => {
                if p.merged {
                    self.missing.push("merged_element_search_menu_invoke");
                    return status::CANCELLED;
                }
                if how.recurse {
                    // `outliner_collection_get_for_recursive` and `do_outliner_select_recursive`.
                    self.missing.push("outliner.item_activate recurse (double-click)");
                    return status::CANCELLED | status::PASS_THROUGH;
                }
                if (how.extend || how.extend_range) && p.over_icon {
                    return status::CANCELLED;
                }
                if how.extend_range {
                    self.range_select(p.element, how.extend);
                } else {
                    let f = self.flag(p.element);
                    let select = !how.extend || f & store_flag::ACTIVE == 0 || f & store_flag::SELECTED == 0;
                    let select_flag = item::ACTIVATE
                        | if select { item::SELECT } else { item::DESELECT }
                        | if p.over_name_icons { item::SELECT_DATA } else { 0 }
                        | if how.extend { item::EXTEND } else { 0 };
                    self.item_select(p.element, select_flag);
                    if p.over_icon {
                        self.missing.push("outliner_set_properties_tab");
                    }
                }
                changed = true;
            }
        }
        if !changed {
            return status::CANCELLED;
        }
        self.sync_from_outliner();
        status::FINISHED
    }

    /// `ED_outliner_select_sync_from_outliner` for objects: the bases follow the lines' marks.
    pub fn sync_from_outliner(&mut self) {
        if !self.sync {
            return;
        }
        let mut selected = Vec::new();
        for (i, e) in self.tree.elements.iter().enumerate() {
            if e.kind != kind::SOME_ID || e.code != OBJECT {
                continue;
            }
            let Some(base) = e.direct.or_else(|| e.id.and_then(|o| self.base_find(o))) else { continue };
            if self.base_flag(base) & BASE_SELECTABLE == 0 {
                continue;
            }
            if self.flag(i) & store_flag::SELECTED != 0 {
                self.base_select(base, true);
                selected.push(base);
            } else if !selected.contains(&base) {
                self.base_select(base, false);
            }
        }
        // `sync_select_dirty &= ~WM_OUTLINER_SYNC_SELECT_FROM_OBJECT`.
        self.store.synced = true;
        self.selection_changed = true;
    }
}

/// Where the pointer is across the view, for [`Select::activate_from_cursor`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Places {
    pub in_columns: bool,
    pub in_mode_column: bool,
}

/// `OUTLINER_OT_item_activate`'s properties.
#[derive(Clone, Copy, Debug, Default)]
pub struct Activate {
    pub extend: bool,
    pub extend_range: bool,
    pub deselect_all: bool,
    pub recurse: bool,
}

/// `outliner_item_openclose`: opens or closes a line, with everything in it when `all`.
pub fn item_openclose(tree: &Tree, store: &mut Store, element: usize, open: bool, all: bool) {
    let Some(e) = tree.elements.get(element) else { return };
    if e.children.is_empty() || e.kind == kind::VIEW_COLLECTION_BASE {
        return;
    }
    store.set(e.store, store_flag::CLOSED, !open);
    if all {
        let mut stack = e.children.clone();
        while let Some(c) = stack.pop() {
            let Some(c) = tree.elements.get(c) else { continue };
            store.set(c.store, store_flag::CLOSED, !open);
            stack.extend(c.children.iter().copied());
        }
    }
}

/// `outliner_flag_is_any_test` over what is inside an element.
#[must_use]
pub fn any_inside(tree: &Tree, store: &Store, element: usize, flag: i16) -> bool {
    let mut stack = tree.elements.get(element).map(|e| e.children.clone()).unwrap_or_default();
    while let Some(c) = stack.pop() {
        let Some(c) = tree.elements.get(c) else { continue };
        if store.flag(c.store) & flag != 0 {
            return true;
        }
        stack.extend(c.children.iter().copied());
    }
    false
}

/// `outliner_highlight_update_invoke`'s marks: the line and the icon under the pointer light up.
/// Whether any mark changed.
pub fn highlight_update(tree: &Tree, store: &mut Store, pick: Option<Pick>) -> bool {
    let flag = |s: &Store, e: usize| tree.elements.get(e).map_or(0, |e| s.flag(e.store));
    let unchanged = pick.is_some_and(|p| {
        p.over_icon
            && flag(store, p.row) & store_flag::HIGHLIGHTED != 0
            && flag(store, p.element) & store_flag::HIGHLIGHTED_ICON != 0
    });
    if unchanged {
        return false;
    }
    let mut changed = tree.flag_set(store, store_flag::HIGHLIGHTED_ANY | store_flag::DRAG_ANY, false);
    if let Some(p) = pick {
        if let Some(e) = tree.elements.get(p.row) {
            store.set(e.store, store_flag::HIGHLIGHTED, true);
            changed = true;
        }
        if p.over_icon
            && let Some(e) = tree.elements.get(p.element)
        {
            store.set(e.store, store_flag::HIGHLIGHTED_ICON, true);
            changed = true;
        }
    }
    changed
}
