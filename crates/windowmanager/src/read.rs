// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the read functions of source/blender/blenkernel/intern/screen.cc and workspace.cc,
// `window_manager_blend_read_data` of source/blender/windowmanager/intern/wm.cc and
// `setup_app_data` of source/blender/blenkernel/intern/blendfile.cc (v5.3.1).

//! What a file says of its interface: its windows, workspaces, screens, areas and regions, read
//! into a [`Context`].
//!
//! Blocks of files written by other versions are read in the current DNA layout; the values
//! changed by versioning steps have to be versioned before ([`open_ui_file`] does both).

use crate::context::{Context, SceneState, Window, WorkSpace, WorkSpaceLayout, WorkspaceId};
use crate::list::IdList;
use crate::screen::{
    ARegion, AreaMap, GlobalAlign, GlobalArea, RegionData, RegionList, ScrArea, ScrEdge, ScrVert, Screen, ScreenId,
    ScreenState, VertId, area_flag, region_flag, region_type,
};
use crate::space::{AssetShelf, AssetShelfRegion, FrameRange, SpaceData, SpaceLink, SpaceTypes, space_type};
use blenloader::{BlendError, BlendFile, BlockRef, bmain, upgrade, versioning, writefile};
use bytemuck::Zeroable;
use dna::{DnaStruct, Ptr, str_of};
use std::borrow::Cow;

/// The items of a `ListBase` from its first pointer on: each item's block with its struct,
/// following `next`, which is the first member of every list item.
fn list<'a, T: DnaStruct>(file: &'a BlendFile, scope: u32, first: Ptr) -> Vec<(BlockRef<'a>, T)> {
    let mut out: Vec<(BlockRef<'a>, T)> = Vec::new();
    let mut at = first;
    while let Some(b) = blocks_of(file, scope, at) {
        let Some(item) = b.typed_first::<T>() else { break };
        if out.iter().any(|(seen, _)| seen.index == b.index) {
            log::warn!("a list of {} runs in a circle", T::NAME);
            break;
        }
        at = next_of(&item);
        out.push((b, item));
    }
    out
}

fn blocks_of(file: &BlendFile, scope: u32, ptr: Ptr) -> Option<BlockRef<'_>> {
    if ptr.is_null() { None } else { file.resolve(scope, ptr.0) }
}

fn next_of<T: DnaStruct>(item: &T) -> Ptr {
    bytemuck::bytes_of(item)
        .get(..8)
        .and_then(|b| b.try_into().ok())
        .map_or(Ptr::NULL, |b: [u8; 8]| Ptr(u64::from_le_bytes(b)))
}

/// An ID's name without its two-letter code.
fn id_name(id: &dna::ID) -> String {
    let name = str_of(&id.name);
    name.get(2..).unwrap_or_default().to_owned()
}

/// The struct every editor's data starts with.
fn space_head(bytes: &[u8]) -> Option<dna::SpaceLink> {
    bytes.get(..size_of::<dna::SpaceLink>()).map(bytemuck::pod_read_unaligned)
}

/// An editor's data of whatever kind, with its common head.
fn space_data(block: BlockRef<'_>) -> Option<(dna::SpaceLink, SpaceData)> {
    macro_rules! try_types {
        ($($ty:ident => $variant:ident),+ $(,)?) => {
            $(if let Some(v) = block.typed_first::<dna::$ty>() {
                let head = space_head(bytemuck::bytes_of(&v))?;
                return Some((head, SpaceData::$variant(Box::new(v))));
            })+
        };
    }
    try_types! {
        View3D => View3D,
        SpaceProperties => Properties,
        SpaceOutliner => Outliner,
        SpaceAction => Action,
        SpaceFile => File,
        SpaceNode => Node,
        SpaceImage => Image,
        SpaceText => Text,
        SpaceGraph => Graph,
        SpaceSeq => Seq,
        SpaceNla => Nla,
        SpaceConsole => Console,
        SpaceInfo => Info,
        SpaceUserPref => UserPref,
        SpaceClip => Clip,
        SpaceTopBar => TopBar,
        SpaceStatusBar => StatusBar,
        SpaceSpreadsheet => Spreadsheet,
        SpaceProject => Project,
        SpaceScript => Script,
    }
    // A kind of editor that is gone, or of a newer version: only its head is known.
    Some((block.typed_first::<dna::SpaceLink>()?, SpaceData::Unknown))
}

/// The editors of an area. Their structs differ, so each block's own type says what it is.
fn spaces(file: &BlendFile, scope: u32, first: Ptr, types: &SpaceTypes) -> IdList<SpaceLink> {
    let mut out = IdList::new();
    let mut seen = Vec::new();
    let mut at = first;
    while let Some(b) = blocks_of(file, scope, at) {
        if seen.contains(&b.index) {
            break;
        }
        seen.push(b.index);
        let Some((head, data)) = space_data(b) else { break };
        at = head.next;
        let spacetype = if types.space(head.spacetype).is_some() { head.spacetype } else { space_type::EMPTY };
        let mut sl = SpaceLink::new(spacetype, data);
        sl.address = Ptr(b.bhead().old);
        sl.link_flag = head.link_flag;
        sl.regionbase = regions(file, scope, head.regionbase.first_, spacetype, types);
        out.push(sl);
    }
    out
}

fn asset_shelf(file: &BlendFile, scope: u32, ptr: Ptr) -> AssetShelfRegion {
    let Some(data) = blocks_of(file, scope, ptr).and_then(|b| b.typed_first::<dna::RegionAssetShelf>()) else {
        return AssetShelfRegion::default();
    };
    let mut shelves = IdList::new();
    let mut active = None;
    for (b, shelf) in list::<dna::AssetShelf>(file, scope, data.shelves.first_) {
        let id = shelves.push(AssetShelf {
            idname: str_of(&shelf.idname).into_owned(),
            preview_size: shelf.settings.preview_size,
            show_names: shelf.settings.display_flag & 1 != 0,
            preferred_row_count: shelf.preferred_row_count,
            region_is_hidden: shelf.instance_flag & 1 != 0,
        });
        if b.bhead().old == data.active_shelf.0 {
            active = Some(id);
        }
    }
    if let Some(id) = active {
        shelves.move_to_front(id);
    }
    AssetShelfRegion { shelves, active: active.is_some() }
}

/// `direct_link_region` for a region list, without the regions this version has no type for
/// (`regions_remove_invalid`).
fn regions(file: &BlendFile, scope: u32, first: Ptr, spacetype: u8, types: &SpaceTypes) -> RegionList {
    let mut out = RegionList::new();
    for (b, r) in list::<dna::ARegion>(file, scope, first) {
        if types.region(spacetype, r.regiontype).is_none() {
            log::warn!("region type {} missing in editor type {spacetype}: removing it", r.regiontype);
            continue;
        }
        let mut region = ARegion::new(r.regiontype, r.alignment);
        region.address = Ptr(b.bhead().old);
        region.v2d = r.v2d;
        region.v2d.sms = Ptr::NULL;
        region.v2d.smooth_timer = Ptr::NULL;
        // Scroll bars are visible at first (255 in a `char`).
        region.v2d.alpha_hor = u8::MAX;
        region.v2d.alpha_vert = u8::MAX;
        region.winrct = r.winrct;
        region.winx = r.winx;
        region.winy = r.winy;
        region.category_scroll = r.category_scroll;
        region.flag = r.flag & !(region_flag::SEARCH_FILTER_ACTIVE | region_flag::POLL_FAILED);
        region.sizex = r.sizex;
        region.sizey = r.sizey;
        region.overlap = r.overlap != 0;
        region.flagfullscreen = r.flagfullscreen;
        region.panels_category_active = list::<dna::PanelCategoryStack>(file, scope, r.panels_category_active.first_)
            .iter()
            .map(|(_, c)| str_of(&c.idname).into_owned())
            .collect();
        region.panels = list::<dna::Panel>(file, scope, r.panels.first_).into_iter().map(|(_, p)| p).collect();
        if r.flag & region_flag::TEMP_REGIONDATA == 0 {
            if spacetype == space_type::VIEW3D && r.regiontype == region_type::WINDOW {
                let rv3d = blocks_of(file, scope, r.regiondata).and_then(|b| b.typed_first::<dna::RegionView3D>());
                region.data = RegionData::View3D(Box::new(rv3d.unwrap_or_else(dna::RegionView3D::zeroed)));
            } else if r.regiontype == region_type::ASSET_SHELF {
                region.data = RegionData::AssetShelf(asset_shelf(file, scope, r.regiondata));
            }
        }
        out.push(region);
    }
    out
}

/// `direct_link_area`.
fn area(
    file: &BlendFile,
    scope: u32,
    a: &dna::ScrArea,
    vert: &dyn Fn(Ptr) -> Option<VertId>,
    types: &SpaceTypes,
) -> Option<ScrArea> {
    let mut out = ScrArea::new(vert(a.v1)?, vert(a.v2)?, vert(a.v3)?, vert(a.v4)?, a.spacetype);
    if types.space(a.spacetype).is_none() {
        out.spacetype = space_type::EMPTY;
    }
    out.totrct = a.totrct;
    out.winx = a.winx;
    out.winy = a.winy;
    out.flag = a.flag & !(area_flag::ACTIVE_TOOL_UPDATE | area_flag::REGION_SIZE_UPDATE);
    out.quadview_ratio = a.quadview_ratio;
    out.global =
        blocks_of(file, scope, a.global).and_then(|b| b.typed_first::<dna::ScrGlobalAreaData>()).map(|g| GlobalArea {
            cur_fixed_height: g.cur_fixed_height,
            size_min: g.size_min,
            size_max: g.size_max,
            align: if g.align == 0 { GlobalAlign::Top } else { GlobalAlign::Bottom },
            hidden: g.flag & 1 != 0,
        });
    out.spacedata = spaces(file, scope, a.spacedata.first_, types);
    // The current editor's regions are the area's own, read for its type.
    out.regionbase = regions(file, scope, a.regionbase.first_, out.spacetype, types);
    Some(out)
}

/// `BKE_screen_area_map_blend_read_data`; with the addresses the areas had, to find
/// [`ScrArea::full`] later.
fn area_map(
    file: &BlendFile,
    scope: u32,
    vertbase: dna::ListBase,
    edgebase: dna::ListBase,
    areabase: dna::ListBase,
    types: &SpaceTypes,
) -> Option<(AreaMap, Vec<Ptr>)> {
    let mut map = AreaMap::default();
    let mut verts: Vec<(u64, VertId)> = Vec::new();
    for (b, v) in list::<dna::ScrVert>(file, scope, vertbase.first_) {
        let id = map.verts.push(ScrVert { x: v.vec.x, y: v.vec.y, flag: v.flag, editflag: v.editflag });
        verts.push((b.bhead().old, id));
    }
    let vert = |p: Ptr| verts.iter().find(|(old, _)| *old == p.0).map(|(_, id)| *id);
    for (_, e) in list::<dna::ScrEdge>(file, scope, edgebase.first_) {
        map.edges.push(ScrEdge { v1: vert(e.v1)?, v2: vert(e.v2)? });
    }
    let mut full = Vec::new();
    for (b, a) in list::<dna::ScrArea>(file, scope, areabase.first_) {
        let mut new = area(file, scope, &a, &vert, types)?;
        new.address = Ptr(b.bhead().old);
        map.areas.push(new);
        full.push(a.full);
    }
    Some((map, full))
}

/// The scene's frames and the mode of the active object of a window's view layer.
fn scene_state(file: &BlendFile, scope: u32, w: &dna::wmWindow) -> SceneState {
    let Some(sc) = blocks_of(file, scope, w.scene).or_else(|| file.ids(*b"SC").next()) else {
        return SceneState::default();
    };
    let Some(scene) = sc.typed_first::<dna::Scene>() else { return SceneState::default() };
    let layers = list::<dna::ViewLayer>(file, sc.index, scene.view_layers.first_);
    let name = str_of(&w.view_layer_name).into_owned();
    let layer = layers.iter().find(|(_, l)| str_of(&l.name) == name).or_else(|| layers.first());
    let active = layer
        .and_then(|(_, l)| blocks_of(file, sc.index, l.basact))
        .and_then(|b| b.typed_first::<dna::Base>())
        .and_then(|b| blocks_of(file, sc.index, b.object))
        .and_then(|b| b.typed_first::<dna::Object>());
    SceneState {
        object_mode: active.map(|ob| ob.mode),
        object_type: active.map(|ob| ob.r#type),
        frames: FrameRange { sfra: scene.r.sfra, efra: scene.r.efra },
    }
}

impl Context {
    /// Reads the file's interface in place of the current one. `false`, and nothing changed,
    /// when the file has none that works (the caller keeps its own, as the original does with
    /// "Load UI" off).
    pub fn read_ui(&mut self, file: &BlendFile) -> bool {
        let mut screens: IdList<Screen> = IdList::new();
        let mut screen_of: Vec<(u64, ScreenId)> = Vec::new();
        let mut fulls: Vec<(ScreenId, Vec<Ptr>)> = Vec::new();
        for b in file.ids(*b"SN") {
            let Some(s) = b.typed_first::<dna::bScreen>() else { continue };
            let Some((map, full)) = area_map(file, b.index, s.vertbase, s.edgebase, s.areabase, &self.types) else {
                log::warn!("screen {}: damaged, left out", id_name(&s.id));
                continue;
            };
            let id = screens.push(Screen {
                address: Ptr(b.bhead().old),
                name: id_name(&s.id),
                map,
                flag: s.flag,
                winid: i32::from(s.winid),
                redraws_flag: s.redraws_flag,
                temp: s.temp != 0,
                state: ScreenState::from_dna(s.state),
                do_draw: true,
                do_refresh: true,
                skip_handling: false,
                active_region: None,
                fullscreen_flag: s.fullscreen_flag,
            });
            screen_of.push((b.bhead().old, id));
            fulls.push((id, full));
        }
        let screen = |p: Ptr| screen_of.iter().find(|(old, _)| *old == p.0).map(|(_, id)| *id);
        for (id, full) in fulls {
            if let Some(s) = screens.get_mut(id) {
                for (a, p) in s.map.areas.iter_mut().zip(full) {
                    a.full = screen(p);
                }
            }
        }

        let mut workspaces: IdList<WorkSpace> = IdList::new();
        let mut workspace_of: Vec<(u64, WorkspaceId)> = Vec::new();
        // The window each relation belongs to is known by its number once windows are read.
        let mut relations = Vec::new();
        for b in file.ids(*b"WS") {
            let Some(ws) = b.typed_first::<dna::WorkSpace>() else { continue };
            let mut out = WorkSpace {
                address: Ptr(b.bhead().old),
                name: id_name(&ws.id),
                order: ws.order,
                object_mode: ws.object_mode,
                has_sequencer_scene: blocks_of(file, b.index, ws.sequencer_scene).is_some(),
                ..Default::default()
            };
            let mut layout_of = Vec::new();
            for (lb, l) in list::<dna::WorkSpaceLayout>(file, b.index, ws.layouts.first_) {
                // A layout without its screen is of no use.
                let Some(screen) = screen(l.screen) else { continue };
                let id = out.layouts.push(WorkSpaceLayout { name: str_of(&l.name).into_owned(), screen });
                layout_of.push((lb.bhead().old, id));
            }
            let id = workspaces.push(out);
            for (_, r) in list::<dna::WorkSpaceDataRelation>(file, b.index, ws.hook_layout_relations.first_) {
                if let Some((_, layout)) = layout_of.iter().find(|(old, _)| *old == r.value.0) {
                    relations.push((id, r.parentid, *layout));
                }
            }
            workspace_of.push((b.bhead().old, id));
        }

        let mut windows: IdList<Window> = IdList::new();
        let mut parents = Vec::new();
        for b in file.ids(*b"WM") {
            let Some(wm) = b.typed_first::<dna::wmWindowManager>() else { continue };
            for (wb, w) in list::<dna::wmWindow>(file, b.index, wm.windows.first_) {
                let hook = blocks_of(file, b.index, w.workspace_hook)
                    .and_then(|b| b.typed_first::<dna::WorkSpaceInstanceHook>());
                let workspace = hook
                    .and_then(|h| workspace_of.iter().find(|(old, _)| *old == h.active.0).map(|(_, id)| *id))
                    .or_else(|| workspaces.first_id());
                let global = &w.global_areas;
                let global_areas =
                    area_map(file, b.index, global.vertbase, global.edgebase, global.areabase, &self.types)
                        .map(|(map, _)| map)
                        .unwrap_or_default();
                let id = windows.push(Window {
                    address: Ptr(wb.bhead().old),
                    parent: None,
                    winid: w.winid,
                    posx: i32::from(w.posx),
                    posy: i32::from(w.posy),
                    sizex: i32::from(w.sizex),
                    sizey: i32::from(w.sizey),
                    native_pixel_size: 1.0,
                    windowstate: w.windowstate,
                    view_layer_name: str_of(&w.view_layer_name).into_owned(),
                    workspace,
                    layout: None,
                    global_areas,
                    scene: scene_state(file, b.index, &w),
                });
                parents.push((wb.bhead().old, id, w.parent));
            }
        }
        for &(_, id, parent) in &parents {
            let parent = parents.iter().find(|(old, ..)| *old == parent.0).map(|(_, id, _)| *id);
            if let Some(w) = windows.get_mut(id) {
                w.parent = parent;
            }
        }
        let by_number: Vec<_> = windows.iter_ids().map(|(id, w)| (w.winid, id)).collect();
        for (ws, number, layout) in relations {
            if let (Some((_, win)), Some(ws)) = (by_number.iter().find(|(n, _)| *n == number), workspaces.get_mut(ws)) {
                ws.relations.push((*win, layout));
            }
        }
        for (id, w) in windows.iter_ids_mut() {
            let ws = w.workspace.and_then(|ws| workspaces.get(ws));
            w.layout = ws.and_then(|ws| ws.layout_for(id).or_else(|| ws.layouts.first_id()));
        }
        // Files from before workspaces, and damaged ones, have no window that shows a screen.
        if !windows.iter().any(|w| w.layout.is_some()) {
            return false;
        }
        self.windows = windows;
        self.workspaces = workspaces;
        self.screens = screens;
        self.window = self.windows.first_id();
        self.area = None;
        self.region = None;
        true
    }
}

/// Opens a file for [`Context::read_ui`]: one written by an older version is brought to the
/// current one in memory with the versioning steps that are ported, as the original does on
/// reading. The second value says whether it was.
pub fn open_ui_file(file: BlendFile) -> Result<(BlendFile, bool), BlendError> {
    let version = (file.header.version, file.subversion());
    if version >= (upgrade::FILE_VERSION, i32::from(upgrade::FILE_SUBVERSION)) {
        return Ok((file, false));
    }
    let (blocks, _) = upgrade::upgraded_blocks(&file)?;
    let mut main = bmain::Main::new(version.0, version.1, blocks);
    versioning::read_legacy_data(&mut main);
    versioning::do_versions(&mut main);
    let pieces: Vec<Cow<'_, [u8]>> = writefile::write_blocks(&upgrade::current_header(), main.into_blocks());
    let mut bytes = Vec::with_capacity(pieces.iter().map(|p| p.len()).sum());
    for p in &pieces {
        bytes.extend_from_slice(p);
    }
    Ok((BlendFile::from_bytes(bytes)?, true))
}
