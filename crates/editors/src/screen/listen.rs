// SPDX-FileCopyrightText: 2008 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from ED_region_do_listen, ED_area_do_listen, ED_region_do_msg_notify_tag_redraw and the
// message subscriptions of ED_region_do_draw in source/blender/editors/screen/area.cc,
// area_utils.cc and the listening part of wm_event_do_notifiers (v5.3.1).

//! What is drawn again when something changed: notifiers go to every area and region, messages to the
//! regions that showed the property.
//!
//! Editors whose listeners aren't ported draw all of themselves at any notifier. Not ported: the
//! listeners of blocks and lists (`ui::block_listen`, `uiListType::listener`), which only asset lists
//! and tree views have.

use crate::outliner::space_outliner;
use crate::space_view3d::listen as space_view3d;
use crate::{asset_shelf, space_buttons};
use dna::Ptr;
use windowmanager::notifier::*;
use windowmanager::screen::{ARegion, RegionData, RegionId, ScrArea, region_type};
use windowmanager::space::{SpaceData, space_type};

/// What listeners ask of the data.
pub trait Lookup {
    /// `Scene::camera`.
    fn scene_camera(&self, scene: Ptr) -> Ptr;
    /// `Object::data`.
    fn object_data(&self, object: Ptr) -> Ptr;
    /// `V3D_RUNTIME_LOCAL_MAYBE_EMPTY` of the view a local view came from (`View3D::localvd`).
    fn local_view_maybe_empty(&self, localvd: Ptr) -> bool;
}

/// Something a region wants messages about, by the names of RNA.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Subject {
    /// Every property of a type (`WM_msg_subscribe_rna_anon_type`).
    Type(&'static str),
    /// A property, of any data (`WM_msg_subscribe_rna_anon_prop`).
    Prop(&'static str, &'static str),
    /// A property of the window's workspace.
    WorkSpace(&'static str),
    /// Every property of the editor.
    Space,
    /// A property after which the tools are looked at again (`WM_toolsystem_do_msg_notify_tag_refresh`).
    ToolRefresh(&'static str, &'static str),
}

/// Whether an editor's listeners are here.
fn has_listeners(spacetype: u8) -> bool {
    matches!(spacetype, space_type::OUTLINER | space_type::VIEW3D | space_type::PROPERTIES)
}

/// What `ED_region_do_listen` does for every region.
pub fn region_generic_listen(region: &mut ARegion, wmn: &Notifier) {
    match (wmn.category, wmn.data) {
        (NC_WM, ND_FILEREAD) | (NC_WINDOW, _) => region.tag_redraw(),
        (NC_UI, ND_UI_FONT) => {
            region.tag_redraw();
            region.tag_refresh_ui();
        }
        _ => {}
    }
}

/// `ED_region_do_listen`.
pub fn region_do_listen(area: &mut ScrArea, id: RegionId, wmn: &Notifier, scene: Ptr, lookup: &dyn Lookup) {
    let spacetype = area.spacetype;
    let Some(region) = area.regionbase.get_mut(id) else { return };
    region_generic_listen(region, wmn);
    match (spacetype, region.regiontype) {
        (space_type::VIEW3D, region_type::WINDOW) => space_view3d::main_region_listener(area, id, wmn, scene, lookup),
        (space_type::VIEW3D, region_type::HEADER | region_type::TOOL_HEADER) => {
            space_view3d::header_region_listener(region, wmn);
        }
        (space_type::VIEW3D, region_type::UI | region_type::TOOLS) => {
            space_view3d::buttons_region_listener(region, wmn)
        }
        (space_type::VIEW3D, region_type::ASSET_SHELF) => asset_shelf::region_listen(region, wmn),
        (space_type::VIEW3D, region_type::ASSET_SHELF_HEADER) => asset_shelf::header_region_listen(region, wmn),
        (space_type::OUTLINER, region_type::WINDOW) => {
            if let Some(SpaceData::Outliner(s)) = area.spacedata.first().map(|s| &s.data) {
                space_outliner::main_region_listener(s, region, wmn);
            }
        }
        (space_type::OUTLINER, region_type::HEADER) => space_outliner::header_region_listener(region, wmn),
        (space_type::PROPERTIES, region_type::WINDOW) => space_buttons::main_region_listener(region, wmn),
        // The others have none (`ARegionType::listener`).
        (s, _) if has_listeners(s) => {}
        _ => region.tag_redraw(),
    }
}

/// `ED_area_do_listen`.
pub fn area_do_listen(area: &mut ScrArea, wmn: &Notifier) {
    match area.spacetype {
        space_type::VIEW3D => space_view3d::area_listener(area, wmn),
        space_type::PROPERTIES => space_buttons::area_listener(area, wmn),
        _ => {}
    }
}

/// The part of `wm_event_do_notifiers` for one area: `window` has what the window shows, its screen and
/// its scene.
pub fn area_listen(area: &mut ScrArea, wmn: &Notifier, screen: Ptr, scene: Ptr, lookup: &dyn Lookup) {
    if wmn.category == NC_SPACE && !wmn.reference.is_null() {
        // About another editor. RNA has the ID there, the screen: that is for all.
        let space = area.spacedata.first().map(|s| s.address).unwrap_or_default();
        if ![space, screen, scene].contains(&wmn.reference) {
            return;
        }
    }
    area_do_listen(area, wmn);
    for id in area.regionbase.ids() {
        region_do_listen(area, id, wmn, scene, lookup);
    }
}

/// `ED_region_do_msg_notify_tag_redraw`: a header's or sidebar's settings show in the main region.
pub fn region_do_msg_notify_tag_redraw(area: &mut ScrArea, region: RegionId) {
    let Some(r) = area.regionbase.get_mut(region) else { return };
    r.tag_redraw();
    if matches!(r.regiontype, region_type::HEADER | region_type::TOOL_HEADER | region_type::UI) {
        area.tag_redraw_regiontype(region_type::WINDOW);
        area.tag_redraw_regiontype(region_type::CHANNELS);
    }
}

/// What a region subscribes to when it was drawn, besides the properties of its buttons.
#[must_use]
pub fn region_message_subscribe(area: &ScrArea, region: &ARegion, in_particle_mode: bool) -> Vec<Subject> {
    let mut out = Vec::new();
    let kind = region.regiontype;
    if matches!(kind, region_type::WINDOW | region_type::CHANNELS | region_type::UI | region_type::TOOLS) {
        out.push(Subject::Space);
    }
    let space = area.spacedata.first().map(|s| &s.data);
    out.extend(match (space, kind) {
        (Some(SpaceData::Outliner(s)), region_type::WINDOW) => space_outliner::main_region_message_subscribe(s),
        (Some(SpaceData::Properties(s)), region_type::HEADER) => space_buttons::header_region_message_subscribe(s),
        (Some(SpaceData::Properties(_)), region_type::NAV_BAR) => {
            space_buttons::navigation_bar_region_message_subscribe()
        }
        (Some(SpaceData::View3D(_)), region_type::WINDOW) => {
            let persp = if let RegionData::View3D(r) = &region.data { r.persp } else { 0 };
            space_view3d::main_region_message_subscribe(persp, in_particle_mode)
        }
        (Some(SpaceData::View3D(_)), region_type::HEADER) => vec![Subject::Type("View3DShading")],
        // `ED_area_do_mgs_subscribe_for_tool_header`, `..._for_tool_ui` (the original asks whether the
        // sidebar's tab is the tool's; here it always subscribes), the asset shelf's.
        (_, region_type::TOOL_HEADER | region_type::ASSET_SHELF) => vec![Subject::WorkSpace("tools")],
        (Some(SpaceData::View3D(_)), region_type::UI) => vec![Subject::WorkSpace("tools")],
        // `ED_region_generic_tools_region_message_subscribe`.
        (_, region_type::TOOLS) => vec![Subject::Prop("WorkSpace", "tools")],
        _ => Vec::new(),
    });
    out
}
