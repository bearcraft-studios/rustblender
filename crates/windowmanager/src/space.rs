// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/DNA_space_enums.h, BKE_screen.hh (`SpaceType`,
// `ARegionType`) and the registry functions of source/blender/blenkernel/intern/screen.cc
// (v5.3.1).

//! The editors: their data in an area ([`SpaceLink`]) and what each kind of editor and region is
//! like ([`SpaceType`], [`RegionType`]), which `editors::space_api` registers.

use crate::context::PollContext;
use crate::list::IdList;
use crate::screen::{ARegion, RegionList, ScrArea, copy_regions, region_type};
use dna::UserDef;

/// `eSpace_Type`.
pub mod space_type {
    pub const EMPTY: i8 = 0;
    pub const VIEW3D: i8 = 1;
    pub const GRAPH: i8 = 2;
    pub const OUTLINER: i8 = 3;
    pub const PROPERTIES: i8 = 4;
    pub const FILE: i8 = 5;
    pub const IMAGE: i8 = 6;
    pub const INFO: i8 = 7;
    pub const SEQ: i8 = 8;
    pub const TEXT: i8 = 9;
    pub const ACTION: i8 = 12;
    pub const NLA: i8 = 13;
    pub const SCRIPT: i8 = 14;
    pub const NODE: i8 = 16;
    pub const CONSOLE: i8 = 18;
    pub const USERPREF: i8 = 19;
    pub const CLIP: i8 = 20;
    pub const TOPBAR: i8 = 21;
    pub const STATUSBAR: i8 = 22;
    pub const SPREADSHEET: i8 = 23;
    pub const PROJECT: i8 = 24;
}

/// `eSpaceLink_Flag`.
pub mod link_flag {
    /// Opened over another editor for a moment (a file browser).
    pub const TYPE_TEMPORARY: i8 = 1 << 0;
    /// The editor to go back to after a temporary one.
    pub const TYPE_WAS_ACTIVE: i8 = 1 << 1;
}

/// An editor's own settings: its DNA struct.
#[derive(Clone, Default)]
pub enum SpaceData {
    /// A kind of editor this version does not read.
    #[default]
    Unknown,
    View3D(Box<dna::View3D>),
    Graph(Box<dna::SpaceGraph>),
    Outliner(Box<dna::SpaceOutliner>),
    Properties(Box<dna::SpaceProperties>),
    File(Box<dna::SpaceFile>),
    Image(Box<dna::SpaceImage>),
    Info(Box<dna::SpaceInfo>),
    Seq(Box<dna::SpaceSeq>),
    Text(Box<dna::SpaceText>),
    Action(Box<dna::SpaceAction>),
    Nla(Box<dna::SpaceNla>),
    Script(Box<dna::SpaceScript>),
    Node(Box<dna::SpaceNode>),
    Console(Box<dna::SpaceConsole>),
    UserPref(Box<dna::SpaceUserPref>),
    Clip(Box<dna::SpaceClip>),
    TopBar(Box<dna::SpaceTopBar>),
    StatusBar(Box<dna::SpaceStatusBar>),
    Spreadsheet(Box<dna::SpaceSpreadsheet>),
    Project(Box<dna::SpaceProject>),
}

/// `SpaceLink`: an editor an area shows or showed.
#[derive(Clone)]
pub struct SpaceLink {
    /// Where its DNA struct is among the program's data, null until it has one.
    pub address: dna::Ptr,
    pub spacetype: i8,
    /// [`link_flag`].
    pub link_flag: i8,
    /// Its regions while it is not the area's current editor (empty while it is).
    pub regionbase: RegionList,
    pub data: SpaceData,
}

impl SpaceLink {
    #[must_use]
    pub fn new(spacetype: i8, data: SpaceData) -> SpaceLink {
        SpaceLink { address: dna::Ptr::NULL, spacetype, link_flag: 0, regionbase: RegionList::new(), data }
    }

    /// `SpaceType::duplicate` and `region_copylist`.
    #[must_use]
    pub fn copy(&self) -> SpaceLink {
        SpaceLink { regionbase: copy_regions(&self.regionbase), ..self.clone() }
    }
}

/// `AssetShelf`: one kind of asset shelf used in a region, with its settings.
#[derive(Clone, Debug)]
pub struct AssetShelf {
    pub idname: String,
    pub preview_size: i16,
    /// `ASSETSHELF_SHOW_NAMES`.
    pub show_names: bool,
    pub preferred_row_count: i16,
    /// `ASSETSHELF_REGION_IS_HIDDEN`.
    pub region_is_hidden: bool,
}

/// `RegionAssetShelf`.
#[derive(Clone, Debug, Default)]
pub struct AssetShelfRegion {
    pub shelves: IdList<AssetShelf>,
    /// The active shelf, always the first when there is one.
    pub active: bool,
}

impl AssetShelfRegion {
    #[must_use]
    pub fn active_shelf(&self) -> Option<&AssetShelf> {
        if self.active { self.shelves.first() } else { None }
    }

    pub fn active_shelf_mut(&mut self) -> Option<&mut AssetShelf> {
        if self.active { self.shelves.first_mut() } else { None }
    }
}

/// `ARegionTypeFlag`.
pub mod region_type_flag {
    pub const USE_PANEL_CATEGORIES: u8 = 1 << 0;
    pub const USE_PANEL_CATEGORY_TABS: u8 = 1 << 1;
    pub const HIDE_SINGLE_PANEL_CATEGORIES: u8 = 1 << 2;
    pub const USE_PANEL_CATEGORIES_SEARCH: u8 = 1 << 3;
}

/// `ARegionType::init`: called whenever the region's size may have changed.
pub type RegionInit = fn(&UserDef, &mut ARegion);
/// `ARegionType::poll`: whether the region exists for what is being edited.
pub type RegionPoll = fn(&PollContext<'_>, &ScrArea) -> bool;
/// `ARegionType::snap_size`: the size a dragged edge prefers (unscaled; axis 0 is x).
pub type RegionSnap = fn(&UserDef, &RegionType, &ARegion, i32, i32) -> i32;

/// `ARegionType`.
#[derive(Clone)]
pub struct RegionType {
    pub regionid: i16,
    /// The size a region gets when it has none of its own, unscaled. Changes while running: a
    /// side bar the user resized sets the size of new ones.
    pub prefsizex: i32,
    pub prefsizey: i32,
    /// [`region_type_flag`].
    pub flag: u8,
    pub init: Option<RegionInit>,
    pub poll: Option<RegionPoll>,
    pub snap_size: Option<RegionSnap>,
    /// Its layout is worked out before it is drawn (`ARegionType::layout`), so its size may
    /// follow its contents.
    pub has_layout: bool,
}

impl RegionType {
    #[must_use]
    pub fn new(regionid: i16) -> RegionType {
        RegionType {
            regionid,
            prefsizex: 0,
            prefsizey: 0,
            flag: 0,
            init: None,
            poll: None,
            snap_size: None,
            has_layout: false,
        }
    }

    /// `BKE_regiontype_uses_categories`.
    #[must_use]
    pub fn uses_categories(&self) -> bool {
        self.uses_category_tabs() || self.flag & region_type_flag::USE_PANEL_CATEGORIES != 0
    }

    /// `BKE_regiontype_uses_category_tabs`: side bars always do.
    #[must_use]
    pub fn uses_category_tabs(&self) -> bool {
        self.regionid == region_type::UI || self.flag & region_type_flag::USE_PANEL_CATEGORY_TABS != 0
    }
}

/// `SpaceType::create`: a new editor with its regions in [`SpaceLink::regionbase`].
pub type SpaceCreate = fn(&UserDef, &ScrArea, FrameRange) -> SpaceLink;

/// The scene's first and last frame, which some editors start their view from.
#[derive(Clone, Copy, Debug)]
pub struct FrameRange {
    pub sfra: i32,
    pub efra: i32,
}

impl Default for FrameRange {
    fn default() -> Self {
        FrameRange { sfra: 1, efra: 250 }
    }
}

/// `SpaceType`.
#[derive(Clone)]
pub struct SpaceType {
    pub spaceid: i8,
    /// The name of the kind of editor in the interface.
    pub name: &'static str,
    pub create: SpaceCreate,
    pub regiontypes: Vec<RegionType>,
}

/// The registered kinds of editor (`BKE_spacetype_register`).
#[derive(Clone, Default)]
pub struct SpaceTypes {
    types: Vec<SpaceType>,
}

impl SpaceTypes {
    /// `BKE_spacetype_register`: a type with the same id is replaced.
    pub fn register(&mut self, st: SpaceType) {
        self.types.retain(|t| t.spaceid != st.spaceid);
        self.types.push(st);
    }

    /// `BKE_spacetype_from_id`.
    #[must_use]
    pub fn space(&self, spaceid: i8) -> Option<&SpaceType> {
        self.types.iter().find(|t| t.spaceid == spaceid)
    }

    /// `BKE_regiontype_from_id`.
    #[must_use]
    pub fn region(&self, spaceid: i8, regionid: i16) -> Option<&RegionType> {
        self.space(spaceid)?.regiontypes.iter().find(|t| t.regionid == regionid)
    }

    pub fn region_mut(&mut self, spaceid: i8, regionid: i16) -> Option<&mut RegionType> {
        self.types.iter_mut().find(|t| t.spaceid == spaceid)?.regiontypes.iter_mut().find(|t| t.regionid == regionid)
    }

    pub fn iter(&self) -> impl Iterator<Item = &SpaceType> {
        self.types.iter()
    }
}
