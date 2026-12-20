// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_screen.cc, rna_space.cc and rna_workspace.cc
// (v5.3.1), the RNA_RUNTIME halves: what screens, areas, regions and editors are showing. What
// needs the window manager's registered types waits for it.

//! Screens, areas, regions, and which regions an editor shows.

use crate::consts::*;
use dna::{ARegion, ScrArea, SpaceLink, View3D, WorkSpace, bScreen, wmWindow};
use rna::{CollectionPropertyIterator, Data, DataPtr, Func, IterState, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

/// Every link of the list at `list`.
pub(super) fn links(r: &Rna, list: DataPtr) -> Res<Vec<DataPtr>> {
    let main = r.main()?;
    let mut out = Vec::new();
    let mut at = main.follow(list)?;
    while let Some(l) = at {
        out.push(l);
        at = main.follow(l)?;
    }
    Ok(out)
}

/// Every area of a screen, or of each window's own, with its path.
fn areas(r: &Rna, p: &PointerRna) -> Res<Vec<(String, DataPtr)>> {
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    let mut lists = Vec::new();
    if r.main()?.dna::<dna::ID>(owner)?.name.starts_with(b"WM") {
        for (i, win) in links(r, owner.offset(offset_of!(dna::wmWindowManager, windows)))?.into_iter().enumerate() {
            let list = win.offset(offset_of!(wmWindow, global_areas) + offset_of!(dna::ScrAreaMap, areabase));
            lists.push((format!("windows[{i}].global_areas"), list));
        }
    } else {
        lists.push(("areas".into(), owner.offset(offset_of!(bScreen, areabase))));
    }
    let mut out = Vec::new();
    for (path, list) in lists {
        out.extend(links(r, list)?.into_iter().enumerate().map(|(i, area)| (format!("{path}[{i}]"), area)));
    }
    Ok(out)
}

/// The editor at `space`: its area, with its path and the editor's number in it.
fn find_space(r: &Rna, p: &PointerRna, space: DataPtr) -> Res<Option<(String, DataPtr, usize)>> {
    for (path, area) in areas(r, p)? {
        let spaces = links(r, area.offset(offset_of!(ScrArea, spacedata)))?;
        if let Some(i) = spaces.iter().position(|s| *s == space) {
            return Ok(Some((path, area, i)));
        }
    }
    Ok(None)
}

/// `rna_area_from_space`: the area an editor is in, of a screen or of a window's own.
fn area_from_space(r: &Rna, p: &PointerRna) -> Res<Option<DataPtr>> {
    Ok(find_space(r, p, p.dna()?)?.map(|(_, area, _)| area))
}

/// `BKE_screen_path_to_space`.
fn path_to_space(r: &Rna, p: &PointerRna) -> Res<Option<String>> {
    Ok(find_space(r, p, p.dna()?)?.map(|(path, _, i)| format!("{path}.spaces[{i}]")))
}

/// `rna_View3DShading_path`: of a 3D view, or of the render in solid mode.
fn shading_path(r: &Rna, p: &PointerRna) -> Res<Option<String>> {
    let owner = r.id::<dna::ID>(p)?.name;
    if owner.starts_with(b"SC") {
        return Ok(Some("display.shading".into()));
    }
    if owner.starts_with(b"SR") {
        let at = p.dna()?;
        for (path, area) in areas(r, p)? {
            for (i, space) in links(r, area.offset(offset_of!(ScrArea, spacedata)))?.into_iter().enumerate() {
                let is_view3d = i32::from(r.main()?.dna::<SpaceLink>(space)?.spacetype) == SPACE_VIEW3D;
                if is_view3d && space.offset(offset_of!(View3D, shading)) == at {
                    return Ok(Some(format!("{path}.spaces[{i}].shading")));
                }
            }
        }
    }
    Ok(Some("shading".into()))
}

/// `BKE_area_find_region_type`.
fn region_of_type<'a>(r: &'a Rna, area: DataPtr, region_type: i32) -> Res<Option<&'a ARegion>> {
    for region in links(r, area.offset(offset_of!(ScrArea, regionbase)))? {
        let region: &ARegion = r.main()?.dna(region)?;
        if i32::from(region.regiontype) == region_type {
            return Ok(Some(region));
        }
    }
    Ok(None)
}

/// `rna_Space_bool_from_region_flag_get_by_type`, the other way round: regions are shown unless
/// hidden.
fn is_region_shown(r: &Rna, p: &PointerRna, region_type: i32, flag: i32) -> Res<bool> {
    let area = area_from_space(r, p)?.ok_or(RnaError::NoData)?;
    Ok(region_of_type(r, area, region_type)?.is_none_or(|g| i32::from(g.flag) & flag == 0))
}

/// `rna_Space_view2d_sync_get`.
fn view2d_sync(r: &Rna, p: &PointerRna) -> Res<bool> {
    let Some(area) = area_from_space(r, p)? else { return Ok(false) };
    let spacetype = i32::from(r.main()?.dna::<ScrArea>(area)?.spacetype);
    let type_ = if spacetype == SPACE_CLIP { RGN_TYPE_PREVIEW } else { RGN_TYPE_WINDOW };
    let region = region_of_type(r, area, type_)?;
    Ok(region.is_some_and(|g| i32::from(g.v2d.flag) & V2D_VIEWSYNC_SCREEN_TIME != 0))
}

fn area_type(r: &Rna, p: &PointerRna) -> Res<i32> {
    let a: &ScrArea = r.dna(p)?;
    let pending = i32::from(a.butspacetype);
    Ok(if pending == SPACE_EMPTY { i32::from(a.spacetype) } else { pending })
}

/// `rna_Region_data_get`: the 3D view of a main region of a 3D view editor. The original asks the
/// region's registered type; here the area it is in tells.
fn region_data(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    let region: &ARegion = r.dna(p)?;
    let at = p.dna()?;
    let Some(data) = r.main()?.follow(at.offset(offset_of!(ARegion, regiondata)))? else {
        return Ok(PointerRna::default());
    };
    if i32::from(region.regiontype) != RGN_TYPE_WINDOW {
        return Ok(PointerRna::default());
    }
    let owner = p.owner_id.ok_or(RnaError::NoData)?;
    for area in links(r, owner.offset(offset_of!(bScreen, areabase)))? {
        let is_view3d = i32::from(r.main()?.dna::<ScrArea>(area)?.spacetype) == SPACE_VIEW3D;
        let mut lists = vec![area.offset(offset_of!(ScrArea, regionbase))];
        // Regions of the editors the area showed before are kept with them.
        lists.extend(
            links(r, area.offset(offset_of!(ScrArea, spacedata)))?
                .iter()
                .skip(1)
                .map(|s| s.offset(offset_of!(SpaceLink, regionbase))),
        );
        for (i, list) in lists.into_iter().enumerate() {
            if links(r, list)?.contains(&at) {
                return if i == 0 && is_view3d {
                    r.pointer_create(p.owner_id, super::of_name(r, "RegionView3D")?, Data::Dna(data))
                } else {
                    Ok(PointerRna::default())
                };
            }
        }
    }
    Ok(PointerRna::default())
}

/// The regions of a 3D view: those of its area while the area shows it, or the ones it keeps.
fn view3d_regions(r: &Rna, p: &PointerRna) -> Res<Option<Vec<DataPtr>>> {
    let Some(area) = area_from_space(r, p)? else { return Ok(None) };
    let view = p.dna()?;
    let shown = links(r, area.offset(offset_of!(ScrArea, spacedata)))?.first() == Some(&view);
    let list = if shown {
        area.offset(offset_of!(ScrArea, regionbase))
    } else {
        view.offset(offset_of!(SpaceLink, regionbase))
    };
    links(r, list).map(Some)
}

/// `rna_SpaceView3D_region_3d_get`: the last region is the main one.
fn region_3d(r: &Rna, p: &PointerRna) -> Res<PointerRna> {
    match view3d_regions(r, p)?.unwrap_or_default().last() {
        Some(region) => super::pointed(r, p, region.offset(offset_of!(ARegion, regiondata)), "RegionView3D"),
        None => Ok(PointerRna::default()),
    }
}

/// `rna_SpaceView3D_region_quadviews_begin`: the last four regions when the view is split in four.
fn quadviews(r: &Rna, iter: &mut CollectionPropertyIterator, p: &PointerRna) -> Res<()> {
    let regions = view3d_regions(r, p)?.unwrap_or_default();
    let mut link = None;
    if let [.., first, _, _, last] = regions.as_slice()
        && i32::from(r.main()?.dna::<ARegion>(*last)?.alignment) == RGN_ALIGN_QSPLIT
    {
        link = Some(*first);
    }
    iter.internal = IterState::ListBase { link, flag: 0, skip: None };
    iter.valid = link.is_some();
    Ok(())
}

fn screen_fullscreen(r: &Rna, p: &PointerRna) -> Res<bool> {
    let state = i32::from(r.dna::<bScreen>(p)?.state);
    Ok(state == crate::consts::SCREENMAXIMIZED || state == crate::consts::SCREENFULL)
}

macro_rules! regions_shown {
    ($($name:literal: $region:ident, $flag:ident;)*) => {
        &[$(($name, Func::BoolGet(|r, p| is_region_shown(r, p, $region, $flag)))),*]
    };
}

static REGIONS: &[(&str, Func)] = regions_shown![
    "rna_Space_show_region_header_get": RGN_TYPE_HEADER, RGN_FLAG_HIDDEN;
    "rna_Space_show_region_footer_get": RGN_TYPE_FOOTER, RGN_FLAG_HIDDEN;
    "rna_Space_show_region_tool_header_get": RGN_TYPE_TOOL_HEADER, RGN_FLAG_HIDDEN;
    "rna_Space_show_region_toolbar_get": RGN_TYPE_TOOLS, RGN_FLAG_HIDDEN;
    "rna_Space_show_region_tool_props_get": RGN_TYPE_TOOL_PROPS, RGN_FLAG_HIDDEN;
    "rna_Space_show_region_channels_get": RGN_TYPE_CHANNELS, RGN_FLAG_HIDDEN;
    "rna_Space_show_region_ui_get": RGN_TYPE_UI, RGN_FLAG_HIDDEN;
    "rna_Space_show_region_hud_get": RGN_TYPE_HUD, RGN_FLAG_HIDDEN_BY_USER;
    "rna_Space_show_region_asset_shelf_get": RGN_TYPE_ASSET_SHELF, RGN_FLAG_HIDDEN;
];

static FUNCS: &[(&str, Func)] = &[
    ("rna_Region_alignment_get", Func::EnumGet(|r, p| Ok(i32::from(r.dna::<ARegion>(p)?.alignment) & ((1 << 4) - 1)))),
    ("rna_Region_data_get", Func::PointerGet(region_data)),
    ("rna_Area_type_get", Func::EnumGet(area_type)),
    ("rna_Space_view2d_sync_get", Func::BoolGet(view2d_sync)),
    ("rna_Screen_is_scrubbing_get", Func::BoolGet(|r, p| Ok(r.dna::<bScreen>(p)?.scrubbing != 0))),
    ("rna_Screen_fullscreen_get", Func::BoolGet(screen_fullscreen)),
    // What is typed to search and which tab of a sidebar is open are made with the window
    // (`ARegion::runtime`, `SpaceProperties::runtime`): data alone has none.
    ("rna_Region_search_filter_get", Func::StringGet(|_, _| Ok(Vec::new()))),
    ("rna_SpaceProperties_search_filter_get", Func::StringGet(|_, _| Ok(Vec::new()))),
    // The panel categories of a region are made when it draws (`ARegion::runtime->panels_category`):
    // without a window there are none, as in Blender run without a window.
    (
        "rna_Region_active_panel_category_editable_get",
        Func::Editable(|_, _| Ok((0, Some("This region does not support panel categories")))),
    ),
    ("rna_Region_active_panel_category_get", Func::EnumGet(|_, _| Ok(-1))),
    (
        "rna_Region_active_panel_category_itemf",
        Func::EnumItems(|_, _, _| {
            const NONE: &[rna::EnumPropertyItem] =
                &[rna::item(-1, "UNSUPPORTED", 0, "Not Supported", "This region does not support panel categories")];
            Ok(std::borrow::Cow::Borrowed(NONE))
        }),
    ),
    // So are the tools (`bToolRef::runtime`).
    ("rna_WorkSpaceTool_use_brushes_get", Func::BoolGet(|_, _| Ok(false))),
    ("rna_WorkSpaceTool_has_datablock_get", Func::BoolGet(|_, _| Ok(false))),
    ("rna_WorkSpaceTool_index_get", Func::IntGet(|_, _| Ok(0))),
    ("rna_WorkSpaceTool_brush_type_get", Func::EnumGet(|_, _| Ok(-1))),
    ("rna_WorkSpaceTool_widget_get", Func::StringGet(|_, _| Ok(Vec::new()))),
    // A volume's grids are read from its file when asked for, which waits for OpenVDB.
    ("rna_Volume_grids_length", Func::CollectionLength(|_, _| Ok(0))),
    ("rna_VolumeGrids_active_index_get", Func::IntGet(|_, _| Ok(0))),
    ("BKE_screen_path_to_space", Func::StructPath(path_to_space)),
    (
        "BKE_screen_path_to_area",
        Func::StructPath(|r, p| {
            let at = p.dna()?;
            Ok(areas(r, p)?.into_iter().find(|(_, area)| *area == at).map(|(path, _)| path))
        }),
    ),
    ("rna_View3DShading_path", Func::StructPath(shading_path)),
    (
        "rna_SpaceView3D_region_quadviews_get",
        Func::CollectionGet(|r, iter| {
            let region = r.iterator_get(iter, false)?.ok_or(RnaError::NoData)?;
            super::pointed(r, &iter.parent, region.offset(offset_of!(ARegion, regiondata)), "RegionView3D")
        }),
    ),
    ("rna_SpaceView3D_region_3d_get", Func::PointerGet(region_3d)),
    ("rna_SpaceView3D_region_quadviews_begin", Func::CollectionBegin(quadviews)),
    (
        "rna_workspace_screens_item_get",
        Func::CollectionGet(|r, iter| {
            let layout = r.iterator_get(iter, false)?.ok_or(RnaError::NoData)?;
            super::pointed_id(r, layout.offset(offset_of!(dna::WorkSpaceLayout, screen)))
        }),
    ),
    (
        "rna_workspace_screens_begin",
        Func::CollectionBegin(|r, iter, p| {
            let list: Option<DataPtr> = p.owner_id.map(|o| o.offset(offset_of!(WorkSpace, layouts)));
            r.iterator_listbase_begin(iter, list, None)
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
    r.add(REGIONS);
}
