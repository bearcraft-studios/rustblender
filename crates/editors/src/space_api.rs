// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `ED_spacetypes_init` of source/blender/editors/space_api/spacetypes.cc, the
// `ED_spacetype_*`, `*_create`, `*_region_init` and `*_region_poll` functions of every
// source/blender/editors/space_*/space_*.cc, `ED_area_type_hud` of
// source/blender/editors/interface/regions/interface_region_hud.cc and the editors' names in
// source/blender/makesrna/intern/rna_space.cc (v5.3.1).

//! The kinds of editor and their regions. What an editor shows comes with its own port; here is
//! what its frame needs: which regions it has, where, how big, and when they show.

use crate::asset_shelf;
use crate::interface::view2d::{self, CommonView, align as v2d_align, flag, keepofs, keeptot, keepzoom, scroll};
use crate::interface::{
    COMPACT_PANEL_WIDTH, NAVIGATION_REGION_WIDTH, SIDEBAR_PANEL_WIDTH, TOOLBAR_COLUMN, TOOLBAR_MARGIN, TOOLBAR_WIDTH,
    panel_category_min_width, panel_category_tabs_is_visible,
};
use crate::screen::area::header_size;
use bytemuck::Zeroable;
use dna::View2D;
use windowmanager::context::PollContext;
use windowmanager::screen::{
    AREAMINX, ARegion, HEADERY, RegionData, RegionList, ScrArea, align, region_flag, region_type as rgn,
};
use windowmanager::space::{
    FrameRange, RegionInit, RegionPoll, RegionSnap, RegionType, SpaceCreate, SpaceData, SpaceLink, SpaceType,
    SpaceTypes, region_type_flag as rflag, space_type,
};
use windowmanager::userdef::{UserDef, uiflag, unit};

/// `MAXFRAMEF`.
const MAXFRAMEF: f32 = 1_048_574.0;
/// `seq::MAX_CHANNELS`.
const SEQ_MAX_CHANNELS: f32 = 128.0;
/// `UI_NARROW_NAVIGATION_REGION_WIDTH`.
const NARROW_NAVIGATION_REGION_WIDTH: i16 = 100;

// Region settings by name, so the table below reads like the original's.

fn region(id: i16) -> RegionType {
    RegionType::new(id)
}

trait Build {
    fn size(self, x: i32, y: i32) -> Self;
    fn flags(self, flag: u8) -> Self;
    fn init(self, f: RegionInit) -> Self;
    fn poll(self, f: RegionPoll) -> Self;
    fn snap(self, f: RegionSnap) -> Self;
    fn layout(self) -> Self;
}

impl Build for RegionType {
    fn size(mut self, x: i32, y: i32) -> Self {
        self.prefsizex = x;
        self.prefsizey = y;
        self
    }
    fn flags(mut self, flag: u8) -> Self {
        self.flag = flag;
        self
    }
    fn init(mut self, f: RegionInit) -> Self {
        self.init = Some(f);
        self
    }
    fn poll(mut self, f: RegionPoll) -> Self {
        self.poll = Some(f);
        self
    }
    fn snap(mut self, f: RegionSnap) -> Self {
        self.snap_size = Some(f);
        self
    }
    fn layout(mut self) -> Self {
        self.has_layout = true;
        self
    }
}

fn header(id: i16) -> RegionType {
    region(id).size(0, HEADERY).init(header_init)
}

fn side_bar(width: i32) -> RegionType {
    region(rgn::UI).size(width, 0).flags(rflag::USE_PANEL_CATEGORIES_SEARCH).init(panels_init)
}

fn tool_bar() -> RegionType {
    region(rgn::TOOLS).size(TOOLBAR_WIDTH as i32, 50).snap(tools_snap_size).init(panels_init)
}

fn shelf() -> RegionType {
    region(rgn::ASSET_SHELF)
        .poll(asset_shelf::regions_poll)
        .snap(asset_shelf::region_snap)
        .init(asset_shelf::region_init)
        .layout()
}

fn shelf_header() -> RegionType {
    region(rgn::ASSET_SHELF_HEADER).init(shelf_header_init).poll(asset_shelf::regions_poll)
}

/// `ED_area_type_hud`.
fn hud() -> RegionType {
    region(rgn::HUD).size(AREAMINX, HEADERY).init(hud_init).layout()
}

// Region inits.

fn size_of(r: &ARegion) -> (i32, i32) {
    (i32::from(r.winx), i32::from(r.winy))
}

fn reinit(u: &UserDef, r: &mut ARegion, kind: CommonView) {
    let (w, h) = size_of(r);
    view2d::region_reinit(u, &mut r.v2d, kind, w, h);
}

/// `ED_region_header_init`.
fn header_init(u: &UserDef, r: &mut ARegion) {
    reinit(u, r, CommonView::Header);
    r.flag |= region_flag::INDICATE_OVERFLOW;
}

/// A bar of the window whose right part is as wide as its contents.
fn bar_header_init(u: &UserDef, r: &mut ARegion) {
    if r.side() == align::RIGHT {
        r.flag |= region_flag::DYNAMIC_SIZE;
    }
    header_init(u, r);
}

/// `topbar_main_region_init`.
fn topbar_main_init(u: &UserDef, r: &mut ARegion) {
    if r.side() == align::RIGHT {
        r.flag |= region_flag::DYNAMIC_SIZE;
    }
    reinit(u, r, CommonView::Header);
}

/// `asset::shelf::header_region_init`.
fn shelf_header_init(u: &UserDef, r: &mut ARegion) {
    header_init(u, r);
    r.alignment |= align::SPLIT_SCALE_PREV;
    r.flag |= region_flag::RESIZE_RESPECT_BUTTON_SECTIONS;
}

/// `ED_region_panels_init`: the scroll bar goes to the side the region is on. The tests are on
/// bits of the side's number, as in the original.
fn panels_init(u: &UserDef, r: &mut ARegion) {
    reinit(u, r, CommonView::PanelsUi);
    if r.alignment & align::LEFT != 0 {
        r.v2d.scroll = (r.v2d.scroll & !scroll::RIGHT) | scroll::LEFT;
    } else if r.alignment & align::RIGHT != 0 {
        r.v2d.scroll = (r.v2d.scroll & !scroll::LEFT) | scroll::RIGHT;
    }
}

/// Panels that start with their scroll bar on the right.
fn panels_right_init(u: &UserDef, r: &mut ARegion) {
    r.v2d.scroll = scroll::RIGHT | scroll::VERTICAL_HIDE;
    panels_init(u, r);
}

/// Panels that say when there is more below.
fn panels_overflow_init(u: &UserDef, r: &mut ARegion) {
    panels_init(u, r);
    r.flag |= region_flag::INDICATE_OVERFLOW;
}

fn navigation_init(u: &UserDef, r: &mut ARegion) {
    r.flag |= region_flag::INDICATE_OVERFLOW;
    panels_right_init(u, r);
}

/// Panels that do not zoom.
fn panels_locked_init(u: &UserDef, r: &mut ARegion) {
    panels_init(u, r);
    r.v2d.keepzoom |= keepzoom::LOCKZOOM_X | keepzoom::LOCKZOOM_Y;
}

/// `buttons_navigation_bar_region_init`.
fn properties_tabs_init(u: &UserDef, r: &mut ARegion) {
    r.flag |= region_flag::NO_USER_RESIZE | region_flag::INDICATE_OVERFLOW;
    panels_locked_init(u, r);
}

/// `hud_region_init`.
fn hud_init(u: &UserDef, r: &mut ARegion) {
    panels_init(u, r);
    r.v2d.minzoom = 1.0;
    r.v2d.maxzoom = 1.0;
    r.flag |= region_flag::TEMP_REGIONDATA;
}

fn custom_init(u: &UserDef, r: &mut ARegion) {
    reinit(u, r, CommonView::Custom);
}

fn standard_init(u: &UserDef, r: &mut ARegion) {
    reinit(u, r, CommonView::Standard);
}

/// A channel list with a scroll bar below.
fn channels_init(u: &UserDef, r: &mut ARegion) {
    r.v2d.scroll = scroll::BOTTOM;
    reinit(u, r, CommonView::List);
}

/// `graph_channel_region_init`.
fn graph_channels_init(u: &UserDef, r: &mut ARegion) {
    let v = &mut r.v2d;
    v.scroll |= scroll::RIGHT;
    v.scroll &= !(scroll::LEFT | scroll::TOP | scroll::BOTTOM);
    v.scroll |= scroll::HORIZONTAL_HIDE | scroll::VERTICAL_HIDE;
    reinit(u, r, CommonView::List);
}

/// `sequencer_channel_region_init`.
fn sequencer_channels_init(u: &UserDef, r: &mut ARegion) {
    r.alignment = align::LEFT;
    reinit(u, r, CommonView::List);
}

/// `sequencer_scrubbing_region_init`.
fn scrubbing_init(u: &UserDef, r: &mut ARegion) {
    reinit(u, r, CommonView::Header);
    r.v2d.keepofs |= keepofs::LOCKOFS_X;
}

/// `file_main_region_init`.
fn file_main_init(u: &UserDef, r: &mut ARegion) {
    reinit(u, r, CommonView::List);
    r.flag |= region_flag::INDICATE_OVERFLOW;
    // On whole pixels, or names are blurred.
    r.v2d.cur.ymin = r.v2d.cur.ymin.trunc();
    r.v2d.cur.ymax = r.v2d.cur.ymax.trunc();
}

/// A list that may not be zoomed and starts at its top left.
fn strict_list(v: &mut View2D) {
    v.align = v2d_align::NO_NEG_X | v2d_align::NO_POS_Y;
    v.keepzoom = keepzoom::LOCKZOOM_X | keepzoom::LOCKZOOM_Y | keepzoom::LIMITZOOM | keepzoom::KEEPASPECT;
    v.keeptot = keeptot::STRICT;
    v.minzoom = 1.0;
    v.maxzoom = 1.0;
}

/// `outliner_main_region_init`.
fn outliner_main_init(u: &UserDef, r: &mut ARegion) {
    r.flag |= region_flag::INDICATE_OVERFLOW;
    let v = &mut r.v2d;
    v.scroll |= scroll::RIGHT | scroll::BOTTOM;
    v.scroll &= !(scroll::LEFT | scroll::TOP);
    v.scroll |= scroll::HORIZONTAL_HIDE | scroll::VERTICAL_HIDE;
    strict_list(v);
    reinit(u, r, CommonView::List);
}

/// `spreadsheet_main_region_init`.
fn spreadsheet_main_init(u: &UserDef, r: &mut ARegion) {
    r.v2d.scroll = scroll::RIGHT | scroll::BOTTOM | scroll::VERTICAL_HIDE | scroll::HORIZONTAL_HIDE;
    strict_list(&mut r.v2d);
    reinit(u, r, CommonView::List);
    r.flag |= region_flag::INDICATE_OVERFLOW;
}

/// `console_main_region_init`: the line with the cursor stays in sight.
fn console_main_init(u: &UserDef, r: &mut ARegion) {
    let ymin = r.v2d.cur.ymin;
    reinit(u, r, CommonView::Custom);
    if ymin != r.v2d.cur.ymin {
        let height = r.v2d.cur.ymax - r.v2d.cur.ymin;
        r.v2d.cur.ymin = ymin;
        r.v2d.cur.ymax = ymin + height;
    }
}

// Region polls.

fn data(area: &ScrArea) -> Option<&SpaceData> {
    area.spacedata.first().map(|sl| &sl.data)
}

/// `action_region_poll_hide_in_timeline` (`SACTCONT_TIMELINE` is 6).
fn not_in_timeline(_: &PollContext<'_>, area: &ScrArea) -> bool {
    !matches!(data(area), Some(SpaceData::Action(s)) if s.mode == 6)
}

/// `action_region_poll_hide_in_driver_mode` (`SIPO_MODE_DRIVERS` is 1).
fn not_for_drivers(_: &PollContext<'_>, area: &ScrArea) -> bool {
    !matches!(data(area), Some(SpaceData::Graph(s)) if s.mode == 1)
}

/// `SC_VIEW_CLIP` is 0, `SC_VIEW_GRAPH` 1 and `SC_VIEW_DOPESHEET` 2.
fn clip_view(area: &ScrArea, views: &[i32]) -> bool {
    matches!(data(area), Some(SpaceData::Clip(s)) if views.contains(&i32::from(s.view)))
}

fn clip_shows_clip(_: &PollContext<'_>, area: &ScrArea) -> bool {
    clip_view(area, &[0])
}

fn clip_shows_curves(_: &PollContext<'_>, area: &ScrArea) -> bool {
    clip_view(area, &[1, 2])
}

fn clip_shows_dopesheet(_: &PollContext<'_>, area: &ScrArea) -> bool {
    clip_view(area, &[2])
}

/// `FILE_BROWSE_MODE_ASSETS` is 1.
fn browses_assets(area: &ScrArea) -> bool {
    matches!(data(area), Some(SpaceData::File(s)) if s.browse_mode == 1)
}

fn file_browses_files(_: &PollContext<'_>, area: &ScrArea) -> bool {
    !browses_assets(area)
}

/// The file browser was opened to pick a file. Such an editor is never in a file.
fn file_has_operator(_: &PollContext<'_>, _: &ScrArea) -> bool {
    false
}

fn file_tool_props(_: &PollContext<'_>, area: &ScrArea) -> bool {
    browses_assets(area)
}

/// The header does not show (the preferences' and the project's buttons take its place).
fn header_not_visible(_: &PollContext<'_>, area: &ScrArea) -> bool {
    !area.regionbase.iter().find(|r| r.regiontype == rgn::HEADER).is_some_and(|r| r.runtime.visible)
}

/// `SEQ_VIEW_SEQUENCE` is 1, `SEQ_VIEW_PREVIEW` 2 and `SEQ_VIEW_SEQUENCE_PREVIEW` 3.
fn seq_view(area: &ScrArea, views: &[i32]) -> bool {
    matches!(data(area), Some(SpaceData::Seq(s)) if views.contains(&i32::from(s.view)))
}

fn seq_shows_strips(_: &PollContext<'_>, area: &ScrArea) -> bool {
    seq_view(area, &[1, 3])
}

fn seq_shows_preview(_: &PollContext<'_>, area: &ScrArea) -> bool {
    seq_view(area, &[2, 3])
}

fn seq_shows_only_strips(_: &PollContext<'_>, area: &ScrArea) -> bool {
    seq_view(area, &[1])
}

fn seq_has_scene(c: &PollContext<'_>, _: &ScrArea) -> bool {
    c.has_sequencer_scene
}

/// `SEQ_SHOW_SCRUBBING_REGION` is bit 19.
fn seq_scrubbing(c: &PollContext<'_>, area: &ScrArea) -> bool {
    c.has_sequencer_scene && matches!(data(area), Some(SpaceData::Seq(s)) if s.flag & (1 << 19) != 0)
}

// Region snap sizes.

/// `ED_region_generic_tools_region_snap_size`: one column of tools, two, or two with names.
fn tools_snap_size(_: &UserDef, _: &RegionType, r: &ARegion, size: i32, axis: i32) -> i32 {
    if axis != 0 {
        return size;
    }
    // The height's zoom: the width's would follow what is being changed.
    let aspect = view2d::aspect_y(&r.v2d);
    let (column, margin) = (TOOLBAR_COLUMN / aspect, TOOLBAR_MARGIN / aspect);
    let units = [column + margin, 2.0 * column + margin, 2.7 * column + margin];
    if size as f32 > units[2] {
        return size;
    }
    units.iter().map(|&w| w as i32).min_by_key(|w| (w - size).abs()).unwrap_or(size)
}

/// `ED_region_generic_panel_region_snap_size`: only the category tabs.
fn panel_snap_size(u: &UserDef, art: &RegionType, r: &ARegion, size: i32, axis: i32) -> i32 {
    if axis != 0 || !panel_category_tabs_is_visible(art, r) {
        return size;
    }
    (panel_category_min_width(u) / view2d::aspect_y(&r.v2d)) as i32
}

// New editors.

/// A list of new regions in the order they are laid out.
#[derive(Default)]
struct Regions(RegionList);

impl Regions {
    fn add(mut self, regiontype: i16, alignment: i16, flags: i16) -> Self {
        let mut r = ARegion::new(regiontype, alignment);
        r.flag = flags;
        self.0.push(r);
        self
    }

    /// The header, at the side the preferences say.
    fn header(self, u: &UserDef) -> Self {
        self.add(rgn::HEADER, header_side(u), 0)
    }

    /// Hidden until the user asks for it.
    fn tool_header(self, u: &UserDef) -> Self {
        self.add(rgn::TOOL_HEADER, header_side(u), region_flag::HIDDEN | region_flag::HIDDEN_BY_USER)
    }

    fn footer(self, u: &UserDef, flags: i16) -> Self {
        let side = if header_side(u) == align::TOP { align::BOTTOM } else { align::TOP };
        self.add(rgn::FOOTER, side, flags)
    }

    fn shelf(self) -> Self {
        self.add(rgn::ASSET_SHELF, align::BOTTOM, region_flag::HIDDEN).add(
            rgn::ASSET_SHELF_HEADER,
            align::BOTTOM | align::HIDE_WITH_PREV,
            0,
        )
    }

    /// Changes the view of the region added last.
    fn view(mut self, f: impl FnOnce(&mut View2D)) -> Self {
        if let Some(n) = self.0.len().checked_sub(1)
            && let Some(r) = self.0.at_mut(n)
        {
            f(&mut r.v2d);
        }
        self
    }

    fn data(mut self, data: RegionData) -> Self {
        if let Some(n) = self.0.len().checked_sub(1)
            && let Some(r) = self.0.at_mut(n)
        {
            r.data = data;
        }
        self
    }

    fn window(self) -> Self {
        self.add(rgn::WINDOW, align::NONE, 0)
    }

    fn link(self, spacetype: i8, data: SpaceData) -> SpaceLink {
        SpaceLink { regionbase: self.0, ..SpaceLink::new(spacetype, data) }
    }
}

fn header_side(u: &UserDef) -> i16 {
    if u.uiflag & uiflag::HEADER_BOTTOM != 0 { align::BOTTOM } else { align::TOP }
}

/// The settings of new editors are the DNA members' defaults, which `crates/dna` does not carry
/// yet; until it does they are zero except for what is set here.
macro_rules! space {
    ($ty:ident { $($member:ident: $value:expr),* $(,)? }) => {{
        #[allow(unused_mut)]
        let mut s = Box::new(dna::$ty::zeroed());
        $(s.$member = $value;)*
        s
    }};
}

fn view3d_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let mut rv3d = Box::new(dna::RegionView3D::zeroed());
    rv3d.viewquat = [1.0, 0.0, 0.0, 0.0];
    // `RV3D_PERSP`.
    rv3d.persp = 1;
    rv3d.dist = 10.0;
    Regions::default()
        .header(u)
        .tool_header(u)
        .shelf()
        .add(rgn::TOOLS, align::LEFT, region_flag::HIDDEN)
        .add(rgn::UI, align::RIGHT, region_flag::HIDDEN)
        .window()
        .data(RegionData::View3D(rv3d))
        .link(space_type::VIEW3D, SpaceData::View3D(space!(View3D { spacetype: space_type::VIEW3D })))
}

fn image_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceImage { spacetype: space_type::IMAGE, zoom: 1.0, lock: 1 });
    Regions::default()
        .header(u)
        .shelf()
        .tool_header(u)
        .add(rgn::UI, align::RIGHT, region_flag::HIDDEN)
        .add(rgn::TOOLS, align::LEFT, region_flag::HIDDEN)
        .window()
        .link(space_type::IMAGE, SpaceData::Image(s))
}

fn node_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let w = unit(u) as f32;
    let mut s = space!(SpaceNode { spacetype: space_type::NODE, zoom: 1.0 });
    // The first kind of tree that is registered.
    dna::set_str(&mut s.tree_idname, "ShaderNodeTree");
    Regions::default()
        .header(u)
        .shelf()
        .add(rgn::UI, align::RIGHT, 0)
        .add(rgn::TOOLS, align::LEFT, region_flag::HIDDEN)
        .window()
        .view(|v| {
            v.tot = dna::rctf { xmin: -12.8 * w, ymin: -12.8 * w, xmax: 38.4 * w, ymax: 38.4 * w };
            v.cur = v.tot;
            v.min = [1.0; 2];
            v.max = [32000.0; 2];
            v.minzoom = 0.05;
            v.maxzoom = 2.31;
            v.scroll = scroll::RIGHT | scroll::BOTTOM;
            v.keepzoom = keepzoom::LIMITZOOM | keepzoom::KEEPASPECT;
            v.keeptot = keeptot::FREE;
        })
        .link(space_type::NODE, SpaceData::Node(s))
}

/// The main view of the dope sheet and the NLA editor: time across, channels down.
fn time_view(v: &mut View2D, area: &ScrArea, frames: FrameRange, max_y: f32) {
    v.tot = dna::rctf {
        xmin: (frames.sfra - 10) as f32,
        ymin: f32::from(-area.winy) / 3.0,
        xmax: (frames.efra + 10) as f32,
        ymax: 0.0,
    };
    v.cur = v.tot;
    v.min = [0.0; 2];
    v.max = [MAXFRAMEF, max_y];
    v.minzoom = 0.01;
    v.maxzoom = 50.0;
    v.scroll = scroll::BOTTOM | scroll::HORIZONTAL_HANDLES | scroll::RIGHT;
    v.keepzoom = keepzoom::LOCKZOOM_Y;
    v.keepofs = keepofs::KEEPOFS_Y;
    v.align = v2d_align::NO_POS_Y;
    v.flag = flag::VIEWSYNC_AREA_VERTICAL;
}

/// A channel list that scrolls with the main view.
fn channel_view(v: &mut View2D) {
    v.scroll = scroll::BOTTOM;
    v.flag = flag::VIEWSYNC_AREA_VERTICAL;
}

/// Always the dope sheet: the timeline is the same editor in another mode.
fn action_create(u: &UserDef, area: &ScrArea, frames: FrameRange) -> SpaceLink {
    Regions::default()
        .header(u)
        .footer(u, 0)
        .add(rgn::CHANNELS, align::LEFT, 0)
        .view(channel_view)
        .add(rgn::UI, align::RIGHT, 0)
        .window()
        .view(|v| {
            time_view(v, area, frames, f32::MAX);
            v.scroll |= scroll::VERTICAL_HIDE;
        })
        .link(space_type::ACTION, SpaceData::Action(space!(SpaceAction { spacetype: space_type::ACTION })))
}

fn nla_create(u: &UserDef, area: &ScrArea, frames: FrameRange) -> SpaceLink {
    Regions::default()
        .header(u)
        .footer(u, region_flag::HIDDEN)
        .add(rgn::CHANNELS, align::LEFT, 0)
        .view(channel_view)
        .add(rgn::UI, align::RIGHT, 0)
        .window()
        .view(|v| time_view(v, area, frames, 10000.0))
        .link(space_type::NLA, SpaceData::Nla(space!(SpaceNla { spacetype: space_type::NLA })))
}

fn graph_create(u: &UserDef, _: &ScrArea, frames: FrameRange) -> SpaceLink {
    Regions::default()
        .header(u)
        .footer(u, region_flag::HIDDEN)
        .add(rgn::CHANNELS, align::LEFT, 0)
        .view(|v| v.scroll = scroll::RIGHT | scroll::BOTTOM)
        .add(rgn::UI, align::RIGHT, 0)
        .window()
        .view(|v| {
            v.tot = dna::rctf { xmin: 0.0, ymin: frames.sfra as f32 - 10.0, xmax: frames.efra as f32, ymax: 10.0 };
            v.cur = v.tot;
            v.min = [f32::MIN_POSITIVE; 2];
            v.max = [MAXFRAMEF, f32::MAX];
            v.scroll = scroll::BOTTOM | scroll::HORIZONTAL_HANDLES | scroll::RIGHT | scroll::VERTICAL_HANDLES;
            v.keeptot = keeptot::FREE;
        })
        .link(space_type::GRAPH, SpaceData::Graph(space!(SpaceGraph { spacetype: space_type::GRAPH })))
}

fn sequencer_create(u: &UserDef, _: &ScrArea, frames: FrameRange) -> SpaceLink {
    let s = space!(SpaceSeq { spacetype: space_type::SEQ, view: 1 });
    Regions::default()
        .header(u)
        .tool_header(u)
        .footer(u, 0)
        .add(rgn::SCRUBBING, align::BOTTOM | align::STACK_ON_PREV | align::HIDE_WITH_PREV, 0)
        .add(rgn::UI, align::RIGHT, region_flag::HIDDEN)
        .add(rgn::TOOLS, align::LEFT, 0)
        .add(rgn::CHANNELS, align::LEFT, 0)
        .view(|v| v.flag |= flag::VIEWSYNC_AREA_VERTICAL)
        .add(rgn::PREVIEW, align::TOP, 0)
        .view(|v| {
            v.keepzoom = keepzoom::KEEPASPECT | keepzoom::KEEPZOOM | keepzoom::LIMITZOOM;
            v.minzoom = 0.001;
            v.maxzoom = 1000.0;
            v.tot = dna::rctf { xmin: -960.0, ymin: -540.0, xmax: 960.0, ymax: 540.0 };
            v.max = [12000.0; 2];
            v.cur = v.tot;
        })
        .window()
        .view(|v| {
            v.tot = dna::rctf { xmin: 0.0, ymin: 0.0, xmax: frames.efra as f32, ymax: 8.5 };
            v.cur = v.tot;
            v.min = [10.0, 1.0];
            v.max = [MAXFRAMEF, SEQ_MAX_CHANNELS];
            v.minzoom = 0.01;
            v.maxzoom = 100.0;
            v.scroll = scroll::BOTTOM | scroll::HORIZONTAL_HANDLES | scroll::RIGHT | scroll::VERTICAL_HANDLES;
            v.keepzoom = keepzoom::KEEPZOOM;
            v.keepofs = keepofs::KEEPOFS_X | keepofs::KEEPOFS_Y;
            v.flag = flag::VIEWSYNC_AREA_VERTICAL | flag::ZOOM_IGNORE_KEEPOFS;
            v.align = v2d_align::NO_NEG_Y;
        })
        .link(space_type::SEQ, SpaceData::Seq(s))
}

fn clip_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    Regions::default()
        .header(u)
        .add(rgn::TOOLS, align::LEFT, 0)
        .add(rgn::UI, align::RIGHT, 0)
        .add(rgn::CHANNELS, align::LEFT, 0)
        .view(channel_view)
        .add(rgn::PREVIEW, align::NONE, 0)
        .window()
        .link(space_type::CLIP, SpaceData::Clip(space!(SpaceClip { spacetype: space_type::CLIP })))
}

fn text_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceText { spacetype: space_type::TEXT, tabnumber: 4 });
    Regions::default()
        .header(u)
        .footer(u, 0)
        .add(rgn::UI, align::RIGHT, region_flag::HIDDEN)
        .window()
        .link(space_type::TEXT, SpaceData::Text(s))
}

/// The view of the console and the info log: text from the bottom left.
fn log_view(v: &mut View2D) {
    v.scroll |= scroll::RIGHT | scroll::VERTICAL_HIDE;
    v.align |= v2d_align::NO_NEG_X | v2d_align::NO_NEG_Y;
    v.keepofs |= keepofs::LOCKOFS_X;
    v.keepzoom = keepzoom::LOCKZOOM_X | keepzoom::LOCKZOOM_Y | keepzoom::LIMITZOOM | keepzoom::KEEPASPECT;
    v.keeptot = keeptot::BOUNDS;
    v.minzoom = 1.0;
    v.maxzoom = 1.0;
}

fn console_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceConsole { spacetype: space_type::CONSOLE, line_height: 14 });
    Regions::default().header(u).window().view(log_view).link(space_type::CONSOLE, SpaceData::Console(s))
}

fn info_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceInfo { spacetype: space_type::INFO });
    Regions::default().header(u).window().view(log_view).link(space_type::INFO, SpaceData::Info(s))
}

fn outliner_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceOutliner { spacetype: space_type::OUTLINER });
    Regions::default().header(u).window().link(space_type::OUTLINER, SpaceData::Outliner(s))
}

fn properties_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceProperties { spacetype: space_type::PROPERTIES });
    Regions::default()
        .header(u)
        .add(rgn::NAV_BAR, align::LEFT, 0)
        .window()
        .link(space_type::PROPERTIES, SpaceData::Properties(s))
}

fn file_create(_: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let sized = region_flag::DYNAMIC_SIZE | region_flag::NO_USER_RESIZE;
    let s = space!(SpaceFile { spacetype: space_type::FILE });
    Regions::default()
        .add(rgn::HEADER, align::TOP, 0)
        .add(rgn::TOOLS, align::LEFT, 0)
        .add(rgn::UI, align::TOP, sized)
        .add(rgn::EXECUTE, align::BOTTOM, sized)
        .add(rgn::TOOL_PROPS, align::RIGHT, region_flag::HIDDEN)
        .window()
        .view(|v| {
            v.scroll = scroll::RIGHT | scroll::BOTTOM;
            strict_list(v);
        })
        .link(space_type::FILE, SpaceData::File(s))
}

fn userpref_create(u: &UserDef, area: &ScrArea, _: FrameRange) -> SpaceLink {
    let sized = region_flag::DYNAMIC_SIZE | region_flag::NO_USER_RESIZE;
    let mut regions = Regions::default().add(rgn::HEADER, align::BOTTOM, 0).add(rgn::UI, align::LEFT, 0);
    // Smaller when opened in an area like the properties editor's.
    let wide = 3.0 * NAVIGATION_REGION_WIDTH as f32 * u.scale_factor;
    if area.winx != 0
        && f32::from(area.winx) < wide
        && let Some(r) = regions.0.at_mut(1)
    {
        r.sizex = NARROW_NAVIGATION_REGION_WIDTH;
    }
    let s = space!(SpaceUserPref { spacetype: space_type::USERPREF });
    regions
        .add(rgn::EXECUTE, align::BOTTOM | align::SPLIT_PREV, sized)
        .window()
        .link(space_type::USERPREF, SpaceData::UserPref(s))
}

fn project_create(_: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let sized = region_flag::DYNAMIC_SIZE | region_flag::NO_USER_RESIZE;
    let s = space!(SpaceProject { spacetype: space_type::PROJECT });
    Regions::default()
        .add(rgn::HEADER, align::BOTTOM, 0)
        .add(rgn::UI, align::LEFT, 0)
        .add(rgn::EXECUTE, align::BOTTOM | align::SPLIT_PREV, sized)
        .window()
        .link(space_type::PROJECT, SpaceData::Project(s))
}

fn spreadsheet_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceSpreadsheet { spacetype: space_type::SPREADSHEET });
    Regions::default()
        .header(u)
        .footer(u, 0)
        .add(rgn::TOOLS, align::LEFT, 0)
        .add(rgn::UI, align::RIGHT, region_flag::HIDDEN)
        .window()
        .link(space_type::SPREADSHEET, SpaceData::Spreadsheet(s))
}

fn script_create(u: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceScript { spacetype: space_type::SCRIPT });
    Regions::default().header(u).window().link(space_type::SCRIPT, SpaceData::Script(s))
}

fn topbar_create(_: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceTopBar { spacetype: space_type::TOPBAR });
    Regions::default()
        .add(rgn::HEADER, align::TOP, 0)
        .add(rgn::HEADER, align::RIGHT | align::SPLIT_PREV, 0)
        .window()
        .link(space_type::TOPBAR, SpaceData::TopBar(s))
}

fn statusbar_create(_: &UserDef, _: &ScrArea, _: FrameRange) -> SpaceLink {
    let s = space!(SpaceStatusBar { spacetype: space_type::STATUSBAR });
    Regions::default().add(rgn::HEADER, align::NONE, 0).link(space_type::STATUSBAR, SpaceData::StatusBar(s))
}

/// `V2D_SCROLL_WIDTH` as the original has it when it registers the editors: at scale 1, whatever
/// the interface's scale is later (found by asking Blender, see `tests/blender_screens.rs`).
const SCROLL_WIDTH: i32 = 11;
/// `UI_UNIT_X`, the same way.
const UNIT_X: i32 = 20;

/// `ED_spacetypes_init`: every kind of editor.
#[must_use]
pub fn space_types() -> SpaceTypes {
    let panels = |id: i16| region(id).init(panels_init);
    let window = |init: RegionInit| region(rgn::WINDOW).init(init);
    let list: Vec<(i8, &'static str, SpaceCreate, Vec<RegionType>)> = vec![
        (
            space_type::FILE,
            "File Browser",
            file_create,
            vec![
                window(file_main_init),
                header(rgn::HEADER),
                region(rgn::UI)
                    .flags(rflag::HIDE_SINGLE_PANEL_CATEGORIES)
                    .poll(file_browses_files)
                    .init(panels_locked_init),
                region(rgn::EXECUTE).poll(file_has_operator).init(panels_locked_init),
                region(rgn::TOOLS).size(240, 60).init(panels_right_init),
                region(rgn::TOOL_PROPS).size(240, 60).poll(file_tool_props).init(panels_right_init),
            ],
        ),
        (
            space_type::VIEW3D,
            "3D Viewport",
            view3d_create,
            vec![
                region(rgn::WINDOW),
                side_bar(SIDEBAR_PANEL_WIDTH).init(panels_overflow_init).snap(panel_snap_size).layout(),
                tool_bar().init(panels_overflow_init),
                header(rgn::TOOL_HEADER),
                header(rgn::HEADER),
                shelf(),
                shelf_header(),
                hud(),
                region(rgn::XR),
            ],
        ),
        (
            space_type::GRAPH,
            "Graph Editor",
            graph_create,
            vec![
                window(custom_init),
                header(rgn::HEADER),
                header(rgn::FOOTER).poll(not_for_drivers),
                region(rgn::CHANNELS).size(200 + SCROLL_WIDTH, 0).init(graph_channels_init),
                side_bar(SIDEBAR_PANEL_WIDTH),
                hud(),
            ],
        ),
        (space_type::OUTLINER, "Outliner", outliner_create, vec![window(outliner_main_init), header(rgn::HEADER)]),
        (
            space_type::PROPERTIES,
            "Properties",
            properties_create,
            vec![
                window(panels_overflow_init).layout(),
                header(rgn::HEADER),
                region(rgn::NAV_BAR).size(AREAMINX, 0).init(properties_tabs_init),
            ],
        ),
        (
            space_type::IMAGE,
            "UV/Image Editor",
            image_create,
            vec![
                region(rgn::WINDOW),
                side_bar(SIDEBAR_PANEL_WIDTH).init(panels_right_init).snap(panel_snap_size).layout(),
                tool_bar().init(panels_right_init),
                header(rgn::TOOL_HEADER),
                header(rgn::HEADER),
                shelf(),
                shelf_header(),
                hud(),
            ],
        ),
        (space_type::INFO, "Info", info_create, vec![window(custom_init), header(rgn::HEADER)]),
        (
            space_type::SEQ,
            "Video Sequencer",
            sequencer_create,
            vec![
                window(custom_init).poll(seq_shows_strips).layout(),
                region(rgn::PREVIEW).poll(seq_shows_preview).init(custom_init).layout(),
                side_bar((SIDEBAR_PANEL_WIDTH as f32 * 1.3) as i32).snap(panel_snap_size),
                tool_bar().init(panels_right_init),
                region(rgn::CHANNELS)
                    .size(COMPACT_PANEL_WIDTH, 0)
                    .poll(seq_shows_only_strips)
                    .init(sequencer_channels_init),
                header(rgn::TOOL_HEADER),
                header(rgn::HEADER),
                header(rgn::FOOTER).poll(seq_has_scene),
                region(rgn::SCRUBBING)
                    .size(0, (0.9 * HEADERY as f32) as i32)
                    .init(scrubbing_init)
                    .poll(seq_scrubbing)
                    .layout(),
                hud(),
            ],
        ),
        (
            space_type::TEXT,
            "Text Editor",
            text_create,
            vec![
                window(standard_init),
                side_bar(COMPACT_PANEL_WIDTH).init(panels_right_init).snap(panel_snap_size),
                header(rgn::HEADER),
                header(rgn::FOOTER),
            ],
        ),
        (
            space_type::ACTION,
            "Dope Sheet",
            action_create,
            vec![
                window(custom_init),
                header(rgn::HEADER),
                header(rgn::FOOTER).poll(not_in_timeline),
                region(rgn::CHANNELS).size(200, 0).init(channels_init),
                side_bar(SIDEBAR_PANEL_WIDTH).poll(not_in_timeline),
                hud(),
            ],
        ),
        (
            space_type::NLA,
            "Nonlinear Animation",
            nla_create,
            vec![
                window(custom_init),
                header(rgn::HEADER),
                header(rgn::FOOTER),
                region(rgn::CHANNELS).size(200, 0).init(channels_init),
                side_bar(SIDEBAR_PANEL_WIDTH),
                hud(),
            ],
        ),
        (space_type::SCRIPT, "Script", script_create, vec![window(standard_init), header(rgn::HEADER)]),
        (
            space_type::NODE,
            "Node Editor",
            node_create,
            vec![
                window(custom_init),
                header(rgn::HEADER),
                shelf(),
                shelf_header(),
                side_bar(SIDEBAR_PANEL_WIDTH).snap(panel_snap_size),
                tool_bar(),
            ],
        ),
        (space_type::CONSOLE, "Python Console", console_create, vec![window(console_main_init), header(rgn::HEADER)]),
        (
            space_type::USERPREF,
            "Preferences",
            userpref_create,
            vec![
                window(panels_right_init).layout(),
                header(rgn::HEADER),
                region(rgn::UI)
                    .flags(rflag::HIDE_SINGLE_PANEL_CATEGORIES)
                    .size(NAVIGATION_REGION_WIDTH, 0)
                    .init(navigation_init),
                region(rgn::EXECUTE).size(0, HEADERY).poll(header_not_visible).init(panels_locked_init).layout(),
            ],
        ),
        (
            space_type::PROJECT,
            "Project",
            project_create,
            vec![
                window(panels_right_init).flags(rflag::USE_PANEL_CATEGORIES).layout(),
                header(rgn::HEADER),
                region(rgn::UI)
                    .flags(rflag::HIDE_SINGLE_PANEL_CATEGORIES)
                    .size(NAVIGATION_REGION_WIDTH, 0)
                    .init(panels_right_init),
                region(rgn::EXECUTE).size(0, HEADERY).poll(header_not_visible).init(panels_locked_init).layout(),
            ],
        ),
        (
            space_type::CLIP,
            "Movie Clip Editor",
            clip_create,
            vec![
                region(rgn::WINDOW).poll(clip_shows_clip),
                region(rgn::PREVIEW).size(0, 240).poll(clip_shows_curves).init(custom_init),
                side_bar(SIDEBAR_PANEL_WIDTH).poll(clip_shows_clip).snap(panel_snap_size),
                panels(rgn::TOOLS)
                    .size(SIDEBAR_PANEL_WIDTH, 0)
                    .flags(rflag::USE_PANEL_CATEGORY_TABS)
                    .poll(clip_shows_clip),
                header(rgn::HEADER),
                region(rgn::CHANNELS).size(COMPACT_PANEL_WIDTH, 0).poll(clip_shows_dopesheet).init(channels_init),
                hud(),
            ],
        ),
        (
            space_type::TOPBAR,
            "Top Bar",
            topbar_create,
            vec![
                window(topbar_main_init).size(UNIT_X * 5, 0).layout(),
                region(rgn::HEADER).size(UNIT_X * 5, HEADERY).init(bar_header_init).layout(),
            ],
        ),
        (
            space_type::STATUSBAR,
            "Status Bar",
            statusbar_create,
            vec![region(rgn::HEADER).size(UNIT_X * 5, (0.8 * HEADERY as f32) as i32).init(bar_header_init).layout()],
        ),
        (
            space_type::SPREADSHEET,
            "Spreadsheet",
            spreadsheet_create,
            vec![
                window(spreadsheet_main_init),
                header(rgn::HEADER),
                header(rgn::FOOTER),
                side_bar(SIDEBAR_PANEL_WIDTH).layout(),
                panels(rgn::TOOLS).size(150 + SCROLL_WIDTH, 0),
            ],
        ),
    ];
    let mut types = SpaceTypes::default();
    for (spaceid, name, create, regiontypes) in list {
        types.register(SpaceType { spaceid, name, create, regiontypes });
    }
    types
}

/// `sequencer_refresh`: the preview's place follows what the editor shows. `true` when the area
/// has to be laid out again.
pub fn sequencer_refresh(u: &UserDef, area: &mut ScrArea) -> bool {
    let view = match data(area) {
        Some(SpaceData::Seq(s)) => i32::from(s.view),
        _ => return false,
    };
    let (Some(preview), Some(main)) = (area.region_of_type(rgn::PREVIEW), area.region_of_type(rgn::WINDOW)) else {
        return false;
    };
    let height = (i32::from(area.winy) - header_size(u)) as f32 / u.scale_factor;
    let main_sizey = area.regionbase.get(main).map_or(0, |r| r.sizey);
    let Some(p) = area.regionbase.get_mut(preview) else { return false };
    let fresh = p.v2d.flag & flag::IS_INIT == 0;
    let mut changed = false;
    let mut new_main = main_sizey;
    match view {
        2 => {
            if fresh {
                p.v2d.cur = p.v2d.tot;
            }
            if p.alignment != align::NONE {
                p.alignment = align::NONE;
                changed = true;
            }
        }
        3 => {
            // A hidden preview keeps its height, so switching back and forth finds it again.
            if fresh {
                p.v2d.cur = p.v2d.tot;
                new_main = (height - f32::from(p.sizey)) as i16;
                p.sizey = (height - f32::from(new_main)) as i16;
                changed = true;
            }
            if p.alignment != align::TOP {
                p.alignment = align::TOP;
                changed = true;
            }
            if p.sizey < 10 || new_main < 10 || f32::from(p.sizey) + f32::from(new_main) > height {
                p.sizey = (height * 0.4).round() as i16;
                new_main = (height - f32::from(p.sizey)) as i16;
                changed = true;
            }
        }
        _ => {}
    }
    if let Some(r) = area.regionbase.get_mut(main) {
        r.sizey = new_main;
    }
    changed
}
