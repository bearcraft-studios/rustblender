// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/screen.cc, BKE_screen.hh,
// source/blender/makesdna/DNA_screen_types.h and
// source/blender/editors/include/ED_screen_types.hh (v5.3.1).

//! Screens, areas and regions.
//!
//! A screen is divided by vertices and edges into areas, each showing one editor; an area is
//! divided into regions (header, tool bar, side bar, the main view...). The structs hold what the
//! DNA structs hold, with handles ([`Id`]) in place of pointers, plus the runtime state the
//! original keeps beside them.

use crate::list::{Id, IdList};
use crate::rct::{self, rcti};
use crate::space::{AssetShelfRegion, SpaceLink};
use bytemuck::Zeroable;
use dna::View2D;

pub type VertId = Id<ScrVert>;
pub type EdgeId = Id<ScrEdge>;
pub type AreaId = Id<ScrArea>;
pub type RegionId = Id<ARegion>;
pub type ScreenId = Id<Screen>;

/// The smallest width of an area, unscaled.
pub const AREAMINX: i32 = 29;
/// The space a header leaves around its widgets.
pub const HEADER_PADDING_Y: i32 = 6;
pub const HEADERY: i32 = 20 + HEADER_PADDING_Y;

/// `eRegion_Type`.
pub mod region_type {
    pub const WINDOW: i16 = 0;
    pub const HEADER: i16 = 1;
    pub const CHANNELS: i16 = 2;
    pub const TEMPORARY: i16 = 3;
    pub const UI: i16 = 4;
    pub const TOOLS: i16 = 5;
    pub const TOOL_PROPS: i16 = 6;
    pub const PREVIEW: i16 = 7;
    pub const HUD: i16 = 8;
    pub const NAV_BAR: i16 = 9;
    pub const EXECUTE: i16 = 10;
    pub const FOOTER: i16 = 11;
    pub const TOOL_HEADER: i16 = 12;
    pub const XR: i16 = 13;
    pub const ASSET_SHELF: i16 = 14;
    pub const ASSET_SHELF_HEADER: i16 = 15;
    pub const SCRUBBING: i16 = 16;
    pub const NUM: usize = 17;

    /// `RGN_TYPE_IS_HEADER_ANY`.
    #[must_use]
    pub fn is_header_any(t: i16) -> bool {
        matches!(t, HEADER | TOOL_HEADER | FOOTER | ASSET_SHELF_HEADER | SCRUBBING)
    }
}

/// `eRegion_Alignment`: where a region sits, and flags about the region before it.
pub mod align {
    pub const NONE: i16 = 0;
    pub const TOP: i16 = 1;
    pub const BOTTOM: i16 = 2;
    pub const LEFT: i16 = 3;
    pub const RIGHT: i16 = 4;
    pub const HSPLIT: i16 = 5;
    pub const VSPLIT: i16 = 6;
    pub const FLOAT: i16 = 7;
    pub const QSPLIT: i16 = 8;

    /// Shares the space of the region before it.
    pub const SPLIT_PREV: i16 = 1 << 5;
    /// Scaling this region scales the one before it.
    pub const SPLIT_SCALE_PREV: i16 = 1 << 6;
    /// Hidden whenever the region before it is.
    pub const HIDE_WITH_PREV: i16 = 1 << 7;
    /// Hands scaling over to the region before it at its limits.
    pub const STACK_ON_PREV: i16 = 1 << 8;

    /// `RGN_ALIGN_ENUM_FROM_MASK`.
    #[must_use]
    pub fn side(alignment: i16) -> i16 {
        alignment & 0xF
    }

    /// `RGN_ALIGN_FLAG_FROM_MASK`.
    #[must_use]
    pub fn flags(alignment: i16) -> i16 {
        alignment & !0xF
    }
}

/// `eRegion_Flag`.
pub mod region_flag {
    pub const HIDDEN: i16 = 1 << 0;
    pub const TOO_SMALL: i16 = 1 << 1;
    pub const DYNAMIC_SIZE: i16 = 1 << 2;
    pub const TEMP_REGIONDATA: i16 = 1 << 3;
    pub const NO_USER_RESIZE: i16 = 1 << 4;
    pub const SIZE_CLAMP_X: i16 = 1 << 5;
    pub const SIZE_CLAMP_Y: i16 = 1 << 6;
    pub const HIDDEN_BY_USER: i16 = 1 << 7;
    pub const SEARCH_FILTER_ACTIVE: i16 = 1 << 8;
    pub const SEARCH_FILTER_UPDATE: i16 = 1 << 9;
    pub const POLL_FAILED: i16 = 1 << 10;
    pub const RESIZE_RESPECT_BUTTON_SECTIONS: i16 = 1 << 11;
    pub const INDICATE_OVERFLOW: i16 = 1 << 12;
    pub const SEARCH_FILTER_SHOW: i16 = 1 << 13;
}

/// `eRegion_DrawFlag`: what of a region has to be drawn again.
pub mod region_draw {
    /// All of it, its layout included.
    pub const DRAW: i16 = 1;
    /// Only the rectangle in [`super::RegionRuntime::drawrct`].
    pub const PARTIAL: i16 = 2;
    /// All of it, the layout kept.
    pub const NO_REBUILD: i16 = 4;
    /// Set while it is being drawn.
    pub const DRAWING: i16 = 8;
    /// The layout of a popup too.
    pub const REFRESH_UI: i16 = 16;
    /// Only what editors draw on top.
    pub const EDITOR_OVERLAYS: i16 = 32;
}

/// `eScrArea_Flag`.
pub mod area_flag {
    pub const HEADER_NO_PULLDOWN: i16 = 1 << 0;
    pub const REGION_SIZE_UPDATE: i16 = 1 << 3;
    pub const ACTIVE_TOOL_UPDATE: i16 = 1 << 4;
    pub const STACKED_FULLSCREEN: i16 = 1 << 7;
    pub const ACTIONZONES_UPDATE: i16 = 1 << 8;
    pub const OFFSCREEN: i16 = 1 << 9;
}

/// `eScreen_Flag`.
pub mod screen_flag {
    pub const COLLAPSE_STATUSBAR: i16 = 2;
}

/// `eScreen_State`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ScreenState {
    #[default]
    Normal,
    /// One area fills the window below the top bar.
    Maximized,
    /// One area fills the window, its bars hidden.
    Full,
}

impl ScreenState {
    #[must_use]
    pub fn from_dna(v: u8) -> ScreenState {
        match v {
            1 => ScreenState::Maximized,
            2 => ScreenState::Full,
            _ => ScreenState::Normal,
        }
    }
}

/// `ScrVert`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ScrVert {
    pub x: i16,
    pub y: i16,
    /// Used by the functions that select edges.
    pub flag: i16,
    /// Set on the vertices an operator moves.
    pub editflag: i16,
}

/// `ScrEdge`.
#[derive(Clone, Copy, Debug)]
pub struct ScrEdge {
    pub v1: VertId,
    pub v2: VertId,
}

/// `GlobalAreaAlign`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GlobalAlign {
    Top,
    Bottom,
}

/// `ScrGlobalAreaData`: what an area of the window itself (top bar, status bar) adds.
#[derive(Clone, Copy, Debug)]
pub struct GlobalArea {
    /// Heights before scaling.
    pub cur_fixed_height: i16,
    pub size_min: i16,
    pub size_max: i16,
    pub align: GlobalAlign,
    /// `GLOBAL_AREA_IS_HIDDEN`.
    pub hidden: bool,
}

/// `AZEdge`: which edge of a region an action zone is on (and where its tab goes when hidden).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AzEdge {
    /// The right edge of a region on the left.
    RightToTopleft,
    /// The left edge of a region on the right.
    LeftToTopright,
    /// The top edge of a region at the bottom.
    TopToBottomright,
    /// The bottom edge of a region at the top.
    BottomToTopleft,
}

impl AzEdge {
    /// The edge moves sideways (a left or right edge).
    #[must_use]
    pub fn is_side(self) -> bool {
        matches!(self, AzEdge::LeftToTopright | AzEdge::RightToTopleft)
    }
}

/// The kinds of action zone.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AzoneKind {
    /// A corner of the area: split, join, swap.
    Area,
    /// A region's edge: resize, or bring it back.
    Region(RegionId, AzEdge),
    /// The middle of a quad view.
    RegionQuad(RegionId),
    /// The button that leaves full screen.
    Fullscreen(RegionId),
    /// A scroll bar that shows when the pointer is near.
    Scroll { region: RegionId, horizontal: bool },
}

/// `AZone`: a place in an area that reacts to the pointer.
#[derive(Clone, Copy)]
pub struct AZone {
    pub kind: AzoneKind,
    pub x1: i16,
    pub y1: i16,
    pub x2: i16,
    pub y2: i16,
    pub rect: rcti,
    /// For fading in and out.
    pub alpha: f32,
}

/// `ARegionQuadviewIndex`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum QuadviewIndex {
    #[default]
    None,
    BottomLeft,
    TopLeft,
    BottomRight,
    TopRight,
}

/// `ARegionRuntime`.
#[derive(Clone)]
pub struct RegionRuntime {
    /// The part to draw again when only a part changed, in window pixels.
    pub drawrct: rcti,
    /// The part other regions do not cover, relative to the region; all zero when not worked out.
    pub visible_rect: rcti,
    /// Keeps a floating region clear of scroll bars.
    pub offset_x: i32,
    pub offset_y: i32,
    pub hud_padding: bool,
    pub visible: bool,
    /// [`region_draw`] flags.
    pub do_draw: i16,
    /// What is drawn at the pointer has to be drawn again.
    pub do_draw_paintcursor: i16,
    pub quadview_index: QuadviewIndex,
    /// The panel categories found by the layout, in order.
    pub panels_category: Vec<String>,
    /// Where a header's buttons are that the pointer can do something with, in its pixels: one that
    /// lies over another region has events only there (`region_but_find_rect_over`).
    pub buttons: Vec<rcti>,
}

impl Default for RegionRuntime {
    fn default() -> Self {
        RegionRuntime {
            drawrct: rct::ZERO,
            visible_rect: rct::ZERO,
            offset_x: 0,
            offset_y: 0,
            hud_padding: false,
            visible: false,
            do_draw: 0,
            do_draw_paintcursor: 0,
            quadview_index: QuadviewIndex::None,
            panels_category: Vec::new(),
            buttons: Vec::new(),
        }
    }
}

/// `ARegion.regiondata`.
#[derive(Clone, Default)]
pub enum RegionData {
    #[default]
    None,
    View3D(Box<dna::RegionView3D>),
    AssetShelf(AssetShelfRegion),
}

/// `ARegion`.
#[derive(Clone)]
pub struct ARegion {
    /// Where its DNA struct is among the program's data, null until it has one. A copy names the one
    /// it was copied from.
    pub address: dna::Ptr,
    pub v2d: View2D,
    /// Where the region is, in window pixels, y up.
    pub winrct: rcti,
    pub winx: i16,
    pub winy: i16,
    pub category_scroll: i32,
    /// [`region_type`].
    pub regiontype: i16,
    /// [`align`].
    pub alignment: i16,
    /// [`region_flag`].
    pub flag: i16,
    /// The size asked for, before scaling (0: the type's preferred size).
    pub sizex: i16,
    pub sizey: i16,
    /// Drawn over the main region.
    pub overlap: bool,
    /// The flags to go back to after full screen.
    pub flagfullscreen: i16,
    /// The categories last chosen in the side bar, the active one first.
    pub panels_category_active: Vec<String>,
    /// The panels as saved: name, flags, order and size.
    pub panels: Vec<dna::Panel>,
    pub data: RegionData,
    pub runtime: RegionRuntime,
}

impl ARegion {
    /// `BKE_area_region_new` with its type and place.
    #[must_use]
    pub fn new(regiontype: i16, alignment: i16) -> ARegion {
        ARegion {
            address: dna::Ptr::NULL,
            v2d: View2D::zeroed(),
            winrct: rct::ZERO,
            winx: 0,
            winy: 0,
            category_scroll: 0,
            regiontype,
            alignment,
            flag: 0,
            sizex: 0,
            sizey: 0,
            overlap: false,
            flagfullscreen: 0,
            panels_category_active: Vec::new(),
            panels: Vec::new(),
            data: RegionData::None,
            runtime: RegionRuntime::default(),
        }
    }

    /// `BKE_area_region_copy`: a copy with its own runtime state.
    #[must_use]
    pub fn copy(&self) -> ARegion {
        ARegion {
            panels_category_active: Vec::new(),
            data: if self.flag & region_flag::TEMP_REGIONDATA != 0 { RegionData::None } else { self.data.clone() },
            runtime: RegionRuntime { do_draw: self.runtime.do_draw, ..Default::default() },
            ..self.clone()
        }
    }

    #[must_use]
    pub fn is(&self, flags: i16) -> bool {
        self.flag & flags != 0
    }

    /// The side it sits on, without flags.
    #[must_use]
    pub fn side(&self) -> i16 {
        align::side(self.alignment)
    }
}

pub type RegionList = IdList<ARegion>;

/// Copies a region list (`region_copylist`).
#[must_use]
pub fn copy_regions(src: &RegionList) -> RegionList {
    let mut out = RegionList::new();
    for r in src.iter() {
        out.push(r.copy());
    }
    out
}

/// `ScrArea`.
#[derive(Clone)]
pub struct ScrArea {
    /// Where its DNA struct is among the program's data, null until it has one.
    pub address: dna::Ptr,
    /// Bottom left, top left, top right, bottom right.
    pub v1: VertId,
    pub v2: VertId,
    pub v3: VertId,
    pub v4: VertId,
    /// On a screen made to show this area alone: the screen it came from.
    pub full: Option<ScreenId>,
    pub totrct: rcti,
    /// [`crate::space::space_type`].
    pub spacetype: u8,
    pub winx: i16,
    pub winy: i16,
    pub do_refresh: bool,
    /// [`area_flag`].
    pub flag: i16,
    pub region_active_win: i16,
    pub global: Option<GlobalArea>,
    pub quadview_ratio: [f32; 2],
    /// The editors shown here before, the current one first.
    pub spacedata: IdList<SpaceLink>,
    /// The current editor's regions.
    pub regionbase: RegionList,
    pub actionzones: Vec<AZone>,
}

impl ScrArea {
    #[must_use]
    pub fn new(v1: VertId, v2: VertId, v3: VertId, v4: VertId, spacetype: u8) -> ScrArea {
        ScrArea {
            address: dna::Ptr::NULL,
            v1,
            v2,
            v3,
            v4,
            full: None,
            totrct: rct::ZERO,
            spacetype,
            winx: 0,
            winy: 0,
            do_refresh: false,
            flag: 0,
            region_active_win: -1,
            global: None,
            quadview_ratio: [0.0; 2],
            spacedata: IdList::new(),
            regionbase: RegionList::new(),
            actionzones: Vec::new(),
        }
    }

    /// `ED_area_is_global`.
    #[must_use]
    pub fn is_global(&self) -> bool {
        self.global.is_some()
    }

    /// A bar of the window that is hidden now.
    #[must_use]
    pub fn is_hidden_global(&self) -> bool {
        self.global.is_some_and(|g| g.hidden)
    }

    /// `BKE_area_find_region_type`.
    #[must_use]
    pub fn region_of_type(&self, regiontype: i16) -> Option<RegionId> {
        self.regionbase.iter_ids().find(|(_, r)| r.regiontype == regiontype).map(|(id, _)| id)
    }

    /// `BKE_area_copy`: takes over another area's editors and regions.
    pub fn copy_from(&mut self, src: &ScrArea) {
        self.spacetype = src.spacetype;
        self.address = src.address;
        self.full = None;
        self.flag = (self.flag & !area_flag::HEADER_NO_PULLDOWN) | (src.flag & area_flag::HEADER_NO_PULLDOWN);
        self.spacedata = IdList::new();
        for sl in src.spacedata.iter() {
            self.spacedata.push(sl.copy());
        }
        self.regionbase = copy_regions(&src.regionbase);
    }

    /// `ED_area_data_swap`.
    pub fn swap_data(&mut self, other: &mut ScrArea) {
        std::mem::swap(&mut self.spacetype, &mut other.spacetype);
        std::mem::swap(&mut self.spacedata, &mut other.spacedata);
        std::mem::swap(&mut self.regionbase, &mut other.regionbase);
    }
}

/// `ScrAreaMap`: the vertices, edges and areas of a screen, or of a window's own bars.
#[derive(Clone, Default)]
pub struct AreaMap {
    pub verts: IdList<ScrVert>,
    pub edges: IdList<ScrEdge>,
    pub areas: IdList<ScrArea>,
}

impl AreaMap {
    /// A vertex' place (0, 0 for one that is gone, which no area can have).
    #[must_use]
    pub fn vec(&self, v: VertId) -> [i32; 2] {
        self.verts.get(v).map_or([0, 0], |v| [i32::from(v.x), i32::from(v.y)])
    }

    /// An edge's ends.
    #[must_use]
    pub fn edge_vecs(&self, e: EdgeId) -> Option<([i32; 2], [i32; 2])> {
        let e = self.edges.get(e)?;
        Some((self.vec(e.v1), self.vec(e.v2)))
    }

    /// `BKE_screen_find_edge`.
    #[must_use]
    pub fn find_edge(&self, v1: VertId, v2: VertId) -> Option<EdgeId> {
        self.edges.iter_ids().find(|(_, e)| (e.v1 == v1 && e.v2 == v2) || (e.v1 == v2 && e.v2 == v1)).map(|(id, _)| id)
    }

    /// Replaces the vertices in `merged` (old, new) everywhere and removes them.
    pub fn replace_verts(&mut self, merged: &[(VertId, VertId)]) {
        let new = |v: &mut VertId| {
            if let Some((_, to)) = merged.iter().find(|(from, _)| from == v) {
                *v = *to;
            }
        };
        for e in self.edges.iter_mut() {
            new(&mut e.v1);
            new(&mut e.v2);
        }
        for a in self.areas.iter_mut() {
            for v in [&mut a.v1, &mut a.v2, &mut a.v3, &mut a.v4] {
                new(v);
            }
        }
        self.verts.retain(|id, _| !merged.iter().any(|(from, _)| *from == id));
    }

    /// `BKE_screen_remove_double_scrverts`.
    pub fn remove_double_verts(&mut self) {
        let list: Vec<(VertId, i16, i16)> = self.verts.iter_ids().map(|(id, v)| (id, v.x, v.y)).collect();
        let mut merged: Vec<(VertId, VertId)> = Vec::new();
        for (i, &(keep, x, y)) in list.iter().enumerate() {
            if merged.iter().any(|(from, _)| *from == keep) {
                continue;
            }
            for &(v, vx, vy) in list.iter().skip(i + 1) {
                if (vx, vy) == (x, y) && !merged.iter().any(|(from, _)| *from == v) {
                    merged.push((v, keep));
                }
            }
        }
        self.replace_verts(&merged);
    }

    /// `BKE_screen_remove_double_scredges`.
    pub fn remove_double_edges(&mut self) {
        let mut seen: Vec<(VertId, VertId)> = Vec::new();
        self.edges.retain(|_, e| {
            let double = seen.iter().any(|&(a, b)| (a, b) == (e.v1, e.v2) || (a, b) == (e.v2, e.v1));
            if !double {
                seen.push((e.v1, e.v2));
            }
            !double
        });
    }

    /// `BKE_screen_remove_unused_scredges`: only the edges of areas stay.
    pub fn remove_unused_edges(&mut self) {
        let mut used = Vec::new();
        for a in self.areas.iter() {
            for (v, w) in [(a.v1, a.v2), (a.v2, a.v3), (a.v3, a.v4), (a.v4, a.v1)] {
                match self.find_edge(v, w) {
                    Some(e) => used.push(e),
                    None => log::warn!("an area's edge does not exist"),
                }
            }
        }
        self.edges.retain(|id, _| used.contains(&id));
    }

    /// `BKE_screen_remove_unused_scrverts`: only the vertices of edges stay, and, as in the
    /// original, ones still marked from an earlier selection (until the next time).
    pub fn remove_unused_verts(&mut self) {
        let used: Vec<VertId> = self.edges.iter().flat_map(|e| [e.v1, e.v2]).collect();
        self.verts.retain(|id, v| {
            let keep = v.flag != 0 || used.contains(&id);
            v.flag = 0;
            keep
        });
    }

    /// `BKE_screen_area_map_find_area_xy`; `spacetype` `None` is any.
    #[must_use]
    pub fn find_area_xy(&self, spacetype: Option<u8>, xy: [i32; 2]) -> Option<AreaId> {
        self.areas
            .iter_ids()
            .find(|(_, a)| spacetype.is_none_or(|t| t == a.spacetype) && rct::isect_pt(&a.totrct, xy))
            .map(|(id, _)| id)
    }
}

/// Which area of a window: one of its own bars or one of its screen's.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum AreaRef {
    Global(AreaId),
    Screen(AreaId),
}

/// `bScreen`.
#[derive(Clone, Default)]
pub struct Screen {
    /// Where its DNA struct is among the program's data, null until it has one.
    pub address: dna::Ptr,
    pub name: String,
    pub map: AreaMap,
    /// [`screen_flag`].
    pub flag: i16,
    /// The window showing it (0: none).
    pub winid: i32,
    pub redraws_flag: i16,
    /// Made for a window like the preferences: not saved.
    pub temp: bool,
    pub state: ScreenState,
    /// The edges have to be drawn again.
    pub do_draw: bool,
    /// The layout has to be worked out again.
    pub do_refresh: bool,
    /// Wait a moment after leaving full screen: the areas' places are old.
    pub skip_handling: bool,
    /// The region under the pointer.
    pub active_region: Option<(AreaRef, RegionId)>,
    /// What to show again after full screen (`eScreen_Fullscreen_Flag`).
    pub fullscreen_flag: i16,
}
