// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/workspace.cc,
// source/blender/makesdna/DNA_workspace_types.h, DNA_windowmanager_types.h and the window
// queries of source/blender/windowmanager/intern/wm_window.cc (v5.3.1).

//! Windows, workspaces and the state the interface works on ([`Context`]: the part of `bContext`
//! and `Main` the interface needs).

use crate::list::{Id, IdList};
use crate::rct::{self, rcti};
use crate::screen::{ARegion, AreaId, AreaMap, AreaRef, GlobalAlign, RegionId, ScrArea, ScrVert, Screen, ScreenId};
use crate::space::{FrameRange, SpaceTypes};
use crate::userdef;
use dna::{UserDef, bTheme};

pub type WindowId = Id<Window>;
pub type WorkspaceId = Id<WorkSpace>;
pub type LayoutId = Id<WorkSpaceLayout>;

/// `WorkSpaceLayout`: a screen of a workspace.
#[derive(Clone, Debug)]
pub struct WorkSpaceLayout {
    pub name: String,
    pub screen: ScreenId,
}

/// `WorkSpace`.
#[derive(Clone, Debug, Default)]
pub struct WorkSpace {
    /// Where its DNA struct is among the program's data, null until it has one.
    pub address: dna::Ptr,
    pub name: String,
    pub layouts: IdList<WorkSpaceLayout>,
    /// `hook_layout_relations`: the layout each window last showed, the latest first.
    pub relations: Vec<(WindowId, LayoutId)>,
    /// Its place among the tabs.
    pub order: i32,
    pub object_mode: i32,
    /// A scene is set for the sequencer.
    pub has_sequencer_scene: bool,
}

impl WorkSpace {
    /// `BKE_workspace_active_layout_for_workspace_get` for a window that shows another workspace.
    #[must_use]
    pub fn layout_for(&self, win: WindowId) -> Option<LayoutId> {
        self.relations.iter().find(|(w, _)| *w == win).map(|(_, l)| *l)
    }

    /// `workspace_relation_ensure_updated`.
    pub fn set_layout_for(&mut self, win: WindowId, layout: LayoutId) {
        self.relations.retain(|(w, _)| *w != win);
        self.relations.insert(0, (win, layout));
    }
}

/// What the regions' polls and the editors' first views ask of the window's scene.
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneState {
    /// `Object.mode` of the active object, when there is one.
    pub object_mode: Option<i32>,
    /// `Object.type` of the active object, for the key maps' polls.
    pub object_type: Option<i16>,
    pub frames: FrameRange,
}

/// `wmWindow`.
#[derive(Clone)]
pub struct Window {
    /// Where its DNA struct is among the program's data, null until it has one.
    pub address: dna::Ptr,
    /// The window this one belongs to (a file browser's, the preferences').
    pub parent: Option<WindowId>,
    pub winid: i32,
    pub posx: i32,
    pub posy: i32,
    /// The size in the system's units; [`Window::native_pixel_size`] times it is pixels.
    pub sizex: i32,
    pub sizey: i32,
    pub native_pixel_size: f32,
    /// `GHOST_TWindowState`.
    pub windowstate: u8,
    pub view_layer_name: String,
    /// `workspace_hook`.
    pub workspace: Option<WorkspaceId>,
    pub layout: Option<LayoutId>,
    /// The top bar and the status bar.
    pub global_areas: AreaMap,
    pub scene: SceneState,
}

impl Default for Window {
    fn default() -> Self {
        Window {
            address: dna::Ptr::NULL,
            parent: None,
            winid: 1,
            posx: 0,
            posy: 0,
            sizex: 0,
            sizey: 0,
            native_pixel_size: 1.0,
            windowstate: 0,
            view_layer_name: String::new(),
            workspace: None,
            layout: None,
            global_areas: AreaMap::default(),
            scene: SceneState::default(),
        }
    }
}

impl Window {
    /// `WM_window_native_pixel_size`.
    #[must_use]
    pub fn pixel_size(&self) -> [i32; 2] {
        let f = self.native_pixel_size;
        [(f * self.sizex as f32) as i32, (f * self.sizey as f32) as i32]
    }

    /// `WM_window_rect_calc`: the whole window, without a title bar of our own.
    #[must_use]
    pub fn rect(&self) -> rcti {
        let [w, h] = self.pixel_size();
        rct::init(0, w, 0, h)
    }

    /// `WM_window_screen_rect_calc`: the window without its bars.
    #[must_use]
    pub fn screen_rect(&self, u: &UserDef) -> rcti {
        let mut r = self.rect();
        for area in self.global_areas.areas.iter() {
            let Some(global) = area.global else { continue };
            if global.hidden {
                continue;
            }
            let height = global_size_y(u, global.cur_fixed_height) - 1;
            match global.align {
                GlobalAlign::Top => r.ymax -= height,
                GlobalAlign::Bottom => r.ymin += height,
            }
        }
        r
    }
}

/// `round_fl_to_int`.
#[must_use]
pub fn round_fl_to_int(a: f32) -> i32 {
    (a + 0.5).floor() as i32
}

/// `ED_area_global_size_y` and its like: a bar's height in pixels.
#[must_use]
pub fn global_size_y(u: &UserDef, height: i16) -> i32 {
    round_fl_to_int(f32::from(height) * u.scale_factor)
}

/// What a region's poll may ask (`RegionPollParams`' context).
#[derive(Clone, Copy)]
pub struct PollContext<'a> {
    pub user: &'a UserDef,
    /// `CTX_data_sequencer_scene` is set.
    pub has_sequencer_scene: bool,
    /// The active object's mode, when there is an active object.
    pub object_mode: Option<i32>,
}

/// The interface's data and what it is working on.
#[derive(Clone)]
pub struct Context {
    pub user: UserDef,
    pub theme: Box<bTheme>,
    pub types: SpaceTypes,
    pub windows: IdList<Window>,
    pub workspaces: IdList<WorkSpace>,
    pub screens: IdList<Screen>,
    /// `CTX_wm_window`, `CTX_wm_area`, `CTX_wm_region`.
    pub window: Option<WindowId>,
    pub area: Option<AreaRef>,
    pub region: Option<RegionId>,
    /// `wmWindowManagerRuntime::timers`.
    pub timers: crate::timer::Timers,
}

impl Context {
    /// No windows yet. The caller registers the editors and gives the theme.
    #[must_use]
    pub fn new(types: SpaceTypes, theme: Box<bTheme>) -> Context {
        Context {
            user: userdef::factory(),
            theme,
            types,
            windows: IdList::new(),
            workspaces: IdList::new(),
            screens: IdList::new(),
            window: None,
            area: None,
            region: None,
            timers: crate::timer::Timers::default(),
        }
    }

    /// `WM_window_get_active_screen`.
    #[must_use]
    pub fn active_screen_id(&self, win: WindowId) -> Option<ScreenId> {
        let win = self.windows.get(win)?;
        let ws = self.workspaces.get(win.workspace?)?;
        Some(ws.layouts.get(win.layout?)?.screen)
    }

    #[must_use]
    pub fn active_screen(&self, win: WindowId) -> Option<&Screen> {
        self.screens.get(self.active_screen_id(win)?)
    }

    pub fn active_screen_mut(&mut self, win: WindowId) -> Option<&mut Screen> {
        let id = self.active_screen_id(win)?;
        self.screens.get_mut(id)
    }

    /// The window and its active screen, both to change.
    pub fn window_and_screen(&mut self, win: WindowId) -> Option<(&mut Window, &mut Screen)> {
        let screen = self.active_screen_id(win)?;
        Some((self.windows.get_mut(win)?, self.screens.get_mut(screen)?))
    }

    /// `WM_window_is_main_top_level`: a window with a top bar and a status bar.
    #[must_use]
    pub fn is_main_top_level(&self, win: WindowId) -> bool {
        let parentless = self.windows.get(win).is_some_and(|w| w.parent.is_none());
        parentless && !self.active_screen(win).is_some_and(|s| s.temp)
    }

    /// The areas of a window in the order the original goes through them
    /// (`ED_screen_areas_iter`): its visible bars, then the screen's areas.
    #[must_use]
    pub fn area_refs(&self, win: WindowId) -> Vec<AreaRef> {
        let Some(w) = self.windows.get(win) else { return Vec::new() };
        let mut out: Vec<AreaRef> = w
            .global_areas
            .areas
            .iter_ids()
            .filter(|(_, a)| !a.is_hidden_global())
            .map(|(id, _)| AreaRef::Global(id))
            .collect();
        if let Some(s) = self.active_screen(win) {
            out.extend(s.map.areas.iter_ids().map(|(id, _)| AreaRef::Screen(id)));
        }
        out
    }

    #[must_use]
    pub fn area_map(&self, win: WindowId, area: AreaRef) -> Option<&AreaMap> {
        Some(match area {
            AreaRef::Global(_) => &self.windows.get(win)?.global_areas,
            AreaRef::Screen(_) => &self.active_screen(win)?.map,
        })
    }

    #[must_use]
    pub fn area(&self, win: WindowId, area: AreaRef) -> Option<&ScrArea> {
        let (AreaRef::Global(id) | AreaRef::Screen(id)) = area;
        self.area_map(win, area)?.areas.get(id)
    }

    pub fn area_mut(&mut self, win: WindowId, area: AreaRef) -> Option<&mut ScrArea> {
        match area {
            AreaRef::Global(id) => self.windows.get_mut(win)?.global_areas.areas.get_mut(id),
            AreaRef::Screen(id) => self.active_screen_mut(win)?.map.areas.get_mut(id),
        }
    }

    #[must_use]
    pub fn region(&self, win: WindowId, area: AreaRef, region: RegionId) -> Option<&ARegion> {
        self.area(win, area)?.regionbase.get(region)
    }

    pub fn region_mut(&mut self, win: WindowId, area: AreaRef, region: RegionId) -> Option<&mut ARegion> {
        self.area_mut(win, area)?.regionbase.get_mut(region)
    }

    /// A screen's area by its place in the list.
    #[must_use]
    pub fn screen_area_at(&self, win: WindowId, n: usize) -> Option<AreaId> {
        self.active_screen(win)?.map.areas.id_at(n)
    }

    /// Every vertex of a window, its bars' included (`ED_screen_verts_iter`).
    pub fn each_vert(&mut self, win: WindowId, mut f: impl FnMut(&mut ScrVert)) {
        if let Some((w, s)) = self.window_and_screen(win) {
            w.global_areas.verts.iter_mut().for_each(&mut f);
            s.map.verts.iter_mut().for_each(&mut f);
        }
    }

    /// What the polls of a window's regions may ask.
    #[must_use]
    pub fn poll_context(&self, win: WindowId) -> PollContext<'_> {
        let w = self.windows.get(win);
        let ws = w.and_then(|w| w.workspace).and_then(|ws| self.workspaces.get(ws));
        PollContext {
            user: &self.user,
            has_sequencer_scene: ws.is_some_and(|ws| ws.has_sequencer_scene),
            object_mode: w.and_then(|w| w.scene.object_mode),
        }
    }

    /// The workspaces in the order of their tabs (`BKE_id_ordered_list`).
    #[must_use]
    pub fn workspace_tabs(&self) -> Vec<WorkspaceId> {
        let mut tabs: Vec<(i32, WorkspaceId)> = self.workspaces.iter_ids().map(|(id, w)| (w.order, id)).collect();
        tabs.sort_by_key(|(order, _)| *order);
        tabs.into_iter().map(|(_, id)| id).collect()
    }
}
