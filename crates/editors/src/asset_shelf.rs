// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/asset/intern/asset_shelf.cc; the shelf types from
// scripts/startup/bl_ui/space_view3d.py, space_image.py, space_node.py and
// scripts/addons_core/pose_library/gui.py (v5.3.1).

//! Asset shelves: the region with brushes or poses at the bottom of an editor. Its assets are not
//! shown yet; when the region exists, how high it is and which shelf is active are.

use crate::interface::view2d::{self, CommonView, flag, keepofs, keepzoom, scroll};
use crate::interface::{
    ASSET_SHELF_PREVIEW_SIZE_DEFAULT, preview_tile_size_x, preview_tile_size_y, preview_tile_size_y_no_label,
};
use windowmanager::context::PollContext;
use windowmanager::notifier::*;
use windowmanager::screen::{ARegion, RegionData, ScrArea, region_flag};
use windowmanager::space::{AssetShelf, RegionType, SpaceData, space_type};
use windowmanager::userdef::{UserDef, unit};

/// `eObjectMode`, the modes shelves belong to.
mod mode {
    pub const SCULPT: i32 = 1 << 1;
    pub const VERTEX_PAINT: i32 = 1 << 2;
    pub const WEIGHT_PAINT: i32 = 1 << 3;
    pub const TEXTURE_PAINT: i32 = 1 << 4;
    pub const POSE: i32 = 1 << 6;
    pub const PAINT_GREASE_PENCIL: i32 = 1 << 8;
    pub const SCULPT_GREASE_PENCIL: i32 = 1 << 9;
    pub const WEIGHT_GREASE_PENCIL: i32 = 1 << 10;
    pub const VERTEX_GREASE_PENCIL: i32 = 1 << 11;
    pub const SCULPT_CURVES: i32 = 1 << 12;
}

/// When a shelf is there.
enum ShelfPoll {
    /// The active object is in this mode.
    ObjectMode(i32),
    /// The image editor paints.
    ImagePaint,
    /// The node editor shows a compositor tree.
    CompositorNodes,
}

/// `AssetShelfType`.
struct ShelfType {
    idname: &'static str,
    space: u8,
    default_visible: bool,
    /// 0: the usual size.
    preview_size: i16,
    poll: ShelfPoll,
}

const fn brush(idname: &'static str, object_mode: i32, default_visible: bool) -> ShelfType {
    ShelfType {
        idname,
        space: space_type::VIEW3D,
        default_visible,
        preview_size: 0,
        poll: ShelfPoll::ObjectMode(object_mode),
    }
}

/// The shelves Blender registers, in order.
static SHELF_TYPES: &[ShelfType] = &[
    ShelfType {
        idname: "IMAGE_AST_brush_paint",
        space: space_type::IMAGE,
        default_visible: true,
        preview_size: 0,
        poll: ShelfPoll::ImagePaint,
    },
    ShelfType {
        idname: "NODE_AST_compositor",
        space: space_type::NODE,
        default_visible: true,
        preview_size: 0,
        poll: ShelfPoll::CompositorNodes,
    },
    brush("VIEW3D_AST_brush_sculpt", mode::SCULPT, true),
    brush("VIEW3D_AST_brush_sculpt_curves", mode::SCULPT_CURVES, true),
    brush("VIEW3D_AST_brush_vertex_paint", mode::VERTEX_PAINT, true),
    brush("VIEW3D_AST_brush_weight_paint", mode::WEIGHT_PAINT, true),
    brush("VIEW3D_AST_brush_texture_paint", mode::TEXTURE_PAINT, true),
    brush("VIEW3D_AST_brush_gpencil_paint", mode::PAINT_GREASE_PENCIL, true),
    brush("VIEW3D_AST_brush_gpencil_sculpt", mode::SCULPT_GREASE_PENCIL, true),
    brush("VIEW3D_AST_brush_gpencil_vertex", mode::VERTEX_GREASE_PENCIL, false),
    brush("VIEW3D_AST_brush_gpencil_weight", mode::WEIGHT_GREASE_PENCIL, false),
    ShelfType {
        idname: "VIEW3D_AST_pose_library",
        space: space_type::VIEW3D,
        default_visible: false,
        preview_size: 64,
        poll: ShelfPoll::ObjectMode(mode::POSE),
    },
];

/// `SI_MODE_PAINT`.
const SI_MODE_PAINT: u8 = 1;

/// `type_poll_for_non_popup`.
fn type_poll(t: &ShelfType, c: &PollContext<'_>, area: &ScrArea) -> bool {
    if t.space != area.spacetype {
        return false;
    }
    match (&t.poll, area.spacedata.first().map(|sl| &sl.data)) {
        (ShelfPoll::ObjectMode(m), _) => c.object_mode == Some(*m),
        (ShelfPoll::ImagePaint, Some(SpaceData::Image(s))) => s.mode == SI_MODE_PAINT,
        (ShelfPoll::CompositorNodes, Some(SpaceData::Node(s))) => dna::str_of(&s.tree_idname) == "CompositorNodeTree",
        _ => false,
    }
}

fn poll_by_name(idname: &str, c: &PollContext<'_>, area: &ScrArea) -> bool {
    SHELF_TYPES.iter().find(|t| t.idname == idname).is_some_and(|t| type_poll(t, c, area))
}

/// `regions_poll`: a shelf exists for what is being edited.
#[must_use]
pub fn regions_poll(c: &PollContext<'_>, area: &ScrArea) -> bool {
    SHELF_TYPES.iter().any(|t| type_poll(t, c, area))
}

/// `region_on_poll_success`: picks the active shelf (`update_active_shelf`) and shows or hides
/// the region as it was left for it. Returns the region's new data and whether it is hidden,
/// when that changed.
#[must_use]
pub fn region_on_poll_success(
    c: &PollContext<'_>,
    area: &ScrArea,
    region: &ARegion,
) -> (windowmanager::space::AssetShelfRegion, i16) {
    let mut data = match &region.data {
        RegionData::AssetShelf(d) => d.clone(),
        _ => Default::default(),
    };
    let mut region_flags = region.flag;
    let set_hidden = |flags: &mut i16, hidden: bool| {
        if hidden {
            *flags |= region_flag::HIDDEN;
        } else {
            *flags &= !region_flag::HIDDEN;
        }
    };
    let active_ok = data.active_shelf().is_some_and(|s| poll_by_name(&s.idname, c, area));
    if !active_ok {
        let skip = if data.active { data.shelves.first_id() } else { None };
        let known = data
            .shelves
            .iter_ids()
            .find(|(id, s)| Some(*id) != skip && poll_by_name(&s.idname, c, area))
            .map(|(id, s)| (id, s.region_is_hidden));
        if let Some((id, hidden)) = known {
            data.shelves.move_to_front(id);
            data.active = true;
            set_hidden(&mut region_flags, hidden);
        } else if let Some(t) = SHELF_TYPES.iter().find(|t| type_poll(t, c, area)) {
            data.shelves.push_front(AssetShelf {
                idname: t.idname.to_owned(),
                preview_size: if t.preview_size != 0 {
                    t.preview_size
                } else {
                    ASSET_SHELF_PREVIEW_SIZE_DEFAULT as i16
                },
                show_names: false,
                preferred_row_count: 1,
                region_is_hidden: false,
            });
            data.active = true;
            set_hidden(&mut region_flags, !t.default_visible);
        } else {
            data.active = false;
        }
    }
    let hidden = region_flags & (region_flag::HIDDEN | region_flag::HIDDEN_BY_USER) != 0;
    if let Some(s) = data.active_shelf_mut() {
        s.region_is_hidden = hidden;
    }
    (data, region_flags)
}

fn tile_height(u: &UserDef, shelf: &AssetShelf) -> i32 {
    let size = i32::from(shelf.preview_size);
    if shelf.show_names { preview_tile_size_y(u, size) } else { preview_tile_size_y_no_label(u, size) }
}

fn default_tile_height(u: &UserDef) -> i32 {
    preview_tile_size_x(u, ASSET_SHELF_PREVIEW_SIZE_DEFAULT)
}

fn active_shelf(region: &ARegion) -> Option<&AssetShelf> {
    match &region.data {
        RegionData::AssetShelf(d) => d.active_shelf(),
        _ => None,
    }
}

/// `main_region_padding_y`: half the space between buttons (`uiStyle.buttonspacey`, 2 in the
/// default style, scaled).
fn padding_y(u: &UserDef) -> i32 {
    (2.0 * u.scale_factor) as i32 / 2
}

/// `region_prefsizey`: one row.
#[must_use]
pub fn region_prefsizey(u: &UserDef) -> i32 {
    default_tile_height(u) + 2 * padding_y(u)
}

/// `header_region_size`.
#[must_use]
pub fn header_region_size(u: &UserDef) -> i32 {
    unit(u) + (u.pixelsize * 2.0) as i32 * 2
}

/// `region_init`.
pub fn region_init(u: &UserDef, region: &mut ARegion) {
    let page = active_shelf(region).map_or_else(|| default_tile_height(u), |s| tile_height(u, s));
    let v2d = &mut region.v2d;
    view2d::region_reinit(u, v2d, CommonView::PanelsUi, i32::from(region.winx), i32::from(region.winy));
    v2d.scroll = scroll::RIGHT | scroll::VERTICAL_HIDE;
    v2d.keepzoom |= keepzoom::LOCKZOOM_X | keepzoom::LOCKZOOM_Y;
    v2d.keepofs |= keepofs::KEEPOFS_Y;
    v2d.flag |= flag::SNAP_TO_PAGESIZE_Y;
    v2d.page_size_y = page as f32;
    view2d::offset_y_snap_to_closest_page(u, v2d);
}

/// `region_snap`: whole rows.
#[must_use]
pub fn region_snap(u: &UserDef, _: &RegionType, region: &ARegion, size: i32, axis: i32) -> i32 {
    if axis != 1 {
        return size;
    }
    // `current_tile_draw_height`.
    let height = active_shelf(region).map_or_else(|| default_tile_height(u), |s| tile_height(u, s));
    // The region may not have been set up yet when its edge is pulled.
    let aspect = view2d::aspect_y(&region.v2d);
    let aspect = if aspect.abs() <= f32::EPSILON { 1.0 } else { aspect };
    let tile = (height as f32 / aspect) as i32;
    let rows = row_count(u, (size as f32 * u.scale_factor) as i32, tile);
    ((rows * tile + 2 * padding_y(u)) as f32 / u.scale_factor) as i32
}

/// `calculate_row_count_from_tile_draw_height`.
fn row_count(u: &UserDef, region_height: i32, tile: i32) -> i32 {
    (region_height - 2 * padding_y(u)).checked_div(tile).unwrap_or(1).max(1)
}

/// `asset_shelf::region_listen`: what the lists of assets hear (`AssetList::listen`), then the region.
pub fn region_listen(region: &mut ARegion, wmn: &Notifier) {
    let of_list = match wmn.category {
        NC_ID => wmn.action == NA_RENAME,
        NC_ASSET => {
            matches!(wmn.data, ND_ASSET_LIST | ND_ASSET_LIST_READING | ND_ASSET_LIST_PREVIEW)
                || matches!(wmn.action, NA_ADDED | NA_REMOVED | NA_EDITED | NA_DOWNLOAD_FINISHED)
        }
        _ => false,
    };
    if of_list {
        region.tag_redraw_no_rebuild();
    } else {
        header_region_listen(region, wmn);
    }
}

/// `asset_shelf::header_region_listen`.
pub fn header_region_listen(region: &mut ARegion, wmn: &Notifier) {
    // Which shelf there is depends on the mode.
    if matches!((wmn.category, wmn.data), (NC_SPACE, ND_REGIONS_ASSET_SHELF) | (NC_SCENE, ND_MODE) | (NC_ASSET, _)) {
        region.tag_redraw();
    }
}
