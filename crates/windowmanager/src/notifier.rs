// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the notifiers of source/blender/windowmanager/WM_types.hh (v5.3.1).

//! Notifiers: what changed, told to every area and region, whose listeners say what is drawn again.

use dna::Ptr;

pub const NOTE_CATEGORY: u32 = 0xFF00_0000;
pub const NC_WM: u32 = 1 << 24;
pub const NC_WINDOW: u32 = 2 << 24;
pub const NC_WORKSPACE: u32 = 3 << 24;
pub const NC_SCREEN: u32 = 4 << 24;
pub const NC_SCENE: u32 = 5 << 24;
pub const NC_OBJECT: u32 = 6 << 24;
pub const NC_MATERIAL: u32 = 7 << 24;
pub const NC_TEXTURE: u32 = 8 << 24;
pub const NC_LAMP: u32 = 9 << 24;
pub const NC_GROUP: u32 = 10 << 24;
pub const NC_IMAGE: u32 = 11 << 24;
pub const NC_BRUSH: u32 = 12 << 24;
pub const NC_TEXT: u32 = 13 << 24;
pub const NC_WORLD: u32 = 14 << 24;
pub const NC_ANIMATION: u32 = 15 << 24;
pub const NC_SPACE: u32 = 16 << 24;
pub const NC_GEOM: u32 = 17 << 24;
pub const NC_NODE: u32 = 18 << 24;
pub const NC_ID: u32 = 19 << 24;
pub const NC_PAINTCURVE: u32 = 20 << 24;
pub const NC_MOVIECLIP: u32 = 21 << 24;
pub const NC_MASK: u32 = 22 << 24;
pub const NC_GPENCIL: u32 = 23 << 24;
pub const NC_LINESTYLE: u32 = 24 << 24;
pub const NC_CAMERA: u32 = 25 << 24;
pub const NC_LIGHTPROBE: u32 = 26 << 24;
pub const NC_ASSET: u32 = 27 << 24;
pub const NC_VIEWER_PATH: u32 = 28 << 24;
pub const NC_UI: u32 = 29 << 24;
pub const NOTE_DATA: u32 = 0x00FF_0000;
pub const ND_FILEREAD: u32 = 1 << 16;
pub const ND_FILESAVE: u32 = 2 << 16;
pub const ND_DATACHANGED: u32 = 3 << 16;
pub const ND_HISTORY: u32 = 4 << 16;
pub const ND_JOB: u32 = 5 << 16;
pub const ND_UNDO: u32 = 6 << 16;
pub const ND_XR_DATA_CHANGED: u32 = 7 << 16;
pub const ND_LIB_OVERRIDE_CHANGED: u32 = 8 << 16;
pub const ND_PROJECT_CHANGED: u32 = 9 << 16;
pub const ND_LAYOUTBROWSE: u32 = 1 << 16;
pub const ND_LAYOUTDELETE: u32 = 2 << 16;
pub const ND_ANIMPLAY: u32 = 4 << 16;
pub const ND_GPENCIL: u32 = 5 << 16;
pub const ND_LAYOUTSET: u32 = 6 << 16;
pub const ND_SKETCH: u32 = 7 << 16;
pub const ND_WORKSPACE_SET: u32 = 8 << 16;
pub const ND_WORKSPACE_DELETE: u32 = 9 << 16;
pub const ND_ANIMATION_PLAYBACK: u32 = 10 << 16;
pub const ND_SCENEBROWSE: u32 = 1 << 16;
pub const ND_MARKERS: u32 = 2 << 16;
pub const ND_FRAME: u32 = 3 << 16;
pub const ND_RENDER_OPTIONS: u32 = 4 << 16;
pub const ND_NODES: u32 = 5 << 16;
pub const ND_SEQUENCER: u32 = 6 << 16;
pub const ND_OB_ACTIVE: u32 = 7 << 16;
pub const ND_OB_SELECT: u32 = 8 << 16;
pub const ND_OB_VISIBLE: u32 = 9 << 16;
pub const ND_OB_RENDER: u32 = 10 << 16;
pub const ND_MODE: u32 = 11 << 16;
pub const ND_RENDER_RESULT: u32 = 12 << 16;
pub const ND_COMPO_RESULT: u32 = 13 << 16;
pub const ND_KEYINGSET: u32 = 14 << 16;
pub const ND_TOOLSETTINGS: u32 = 15 << 16;
pub const ND_LAYER: u32 = 16 << 16;
pub const ND_FRAME_RANGE: u32 = 17 << 16;
pub const ND_WORLD: u32 = 92 << 16;
pub const ND_LAYER_CONTENT: u32 = 101 << 16;
pub const ND_TRANSFORM: u32 = 18 << 16;
pub const ND_OB_SHADING: u32 = 19 << 16;
pub const ND_POSE: u32 = 20 << 16;
pub const ND_BONE_ACTIVE: u32 = 21 << 16;
pub const ND_BONE_SELECT: u32 = 22 << 16;
pub const ND_ARMATURE_STRUCTURE: u32 = ND_BONE_SELECT;
pub const ND_DRAW: u32 = 23 << 16;
pub const ND_MODIFIER: u32 = 24 << 16;
pub const ND_KEYS: u32 = 25 << 16;
pub const ND_CONSTRAINT: u32 = 26 << 16;
pub const ND_PARTICLE: u32 = 27 << 16;
pub const ND_POINTCACHE: u32 = 28 << 16;
pub const ND_PARENT: u32 = 29 << 16;
pub const ND_LOD: u32 = 30 << 16;
pub const ND_DRAW_RENDER_VIEWPORT: u32 = 31 << 16;
pub const ND_SHADERFX: u32 = 32 << 16;
pub const ND_DRAW_ANIMVIZ: u32 = 33 << 16;
pub const ND_BONE_COLLECTION: u32 = 34 << 16;
pub const ND_SEQUENCER_PREFETCH: u32 = 35 << 16;
pub const ND_SHADING: u32 = 30 << 16;
pub const ND_SHADING_DRAW: u32 = 31 << 16;
pub const ND_SHADING_LINKS: u32 = 32 << 16;
pub const ND_SHADING_PREVIEW: u32 = 33 << 16;
pub const ND_LIGHTING: u32 = 40 << 16;
pub const ND_LIGHTING_DRAW: u32 = 41 << 16;
pub const ND_WORLD_DRAW: u32 = 45 << 16;
pub const ND_CURSOR: u32 = 50 << 16;
pub const ND_DISPLAY: u32 = 51 << 16;
pub const ND_KEYFRAME: u32 = 70 << 16;
pub const ND_KEYFRAME_PROP: u32 = 71 << 16;
pub const ND_ANIMCHAN: u32 = 72 << 16;
pub const ND_NLA: u32 = 73 << 16;
pub const ND_NLA_ACTCHANGE: u32 = 74 << 16;
pub const ND_FCURVES_ORDER: u32 = 75 << 16;
pub const ND_NLA_ORDER: u32 = 76 << 16;
pub const ND_KEYFRAME_AUTO: u32 = 77 << 16;
pub const ND_GPENCIL_EDITMODE: u32 = 85 << 16;
pub const ND_SELECT: u32 = 90 << 16;
pub const ND_DATA: u32 = 91 << 16;
pub const ND_VERTEX_GROUP: u32 = 92 << 16;
pub const ND_NODE_ASSET_DATA: u32 = 1 << 16;
pub const ND_NODE_GIZMO: u32 = 2 << 16;
pub const ND_SPACE_CONSOLE: u32 = 1 << 16;
pub const ND_SPACE_INFO_REPORT: u32 = 2 << 16;
pub const ND_SPACE_INFO: u32 = 3 << 16;
pub const ND_SPACE_IMAGE: u32 = 4 << 16;
pub const ND_SPACE_FILE_PARAMS: u32 = 5 << 16;
pub const ND_SPACE_FILE_LIST: u32 = 6 << 16;
pub const ND_SPACE_ASSET_PARAMS: u32 = 7 << 16;
pub const ND_SPACE_NODE: u32 = 8 << 16;
pub const ND_SPACE_OUTLINER: u32 = 9 << 16;
pub const ND_SPACE_VIEW3D: u32 = 10 << 16;
pub const ND_SPACE_PROPERTIES: u32 = 11 << 16;
pub const ND_SPACE_TEXT: u32 = 12 << 16;
pub const ND_SPACE_TIME: u32 = 13 << 16;
pub const ND_SPACE_GRAPH: u32 = 14 << 16;
pub const ND_SPACE_DOPESHEET: u32 = 15 << 16;
pub const ND_SPACE_NLA: u32 = 16 << 16;
pub const ND_SPACE_SEQUENCER: u32 = 17 << 16;
pub const ND_SPACE_NODE_VIEW: u32 = 18 << 16;
pub const ND_SPACE_CHANGED: u32 = 19 << 16;
pub const ND_SPACE_CLIP: u32 = 20 << 16;
pub const ND_SPACE_FILE_PREVIEW: u32 = 21 << 16;
pub const ND_SPACE_SPREADSHEET: u32 = 22 << 16;
pub const ND_REGIONS_ASSET_SHELF: u32 = 23 << 16;
pub const ND_ASSET_LIST: u32 = 1 << 16;
pub const ND_ASSET_LIST_PREVIEW: u32 = 2 << 16;
pub const ND_ASSET_LIST_READING: u32 = 3 << 16;
pub const ND_ASSET_CATALOGS: u32 = 4 << 16;
pub const ND_UI_FONT: u32 = 1 << 16;
pub const ND_UI_LANG: u32 = 2 << 16;
pub const NOTE_SUBTYPE: u32 = 0x0000_FF00;
pub const NS_MODE_OBJECT: u32 = 1 << 8;
pub const NS_EDITMODE_MESH: u32 = 2 << 8;
pub const NS_EDITMODE_CURVE: u32 = 3 << 8;
pub const NS_EDITMODE_SURFACE: u32 = 4 << 8;
pub const NS_EDITMODE_TEXT: u32 = 5 << 8;
pub const NS_EDITMODE_MBALL: u32 = 6 << 8;
pub const NS_EDITMODE_LATTICE: u32 = 7 << 8;
pub const NS_EDITMODE_ARMATURE: u32 = 8 << 8;
pub const NS_MODE_POSE: u32 = 9 << 8;
pub const NS_MODE_PARTICLE: u32 = 10 << 8;
pub const NS_EDITMODE_CURVES: u32 = 11 << 8;
pub const NS_EDITMODE_GREASE_PENCIL: u32 = 12 << 8;
pub const NS_EDITMODE_POINTCLOUD: u32 = 13 << 8;
pub const NS_VIEW3D_GPU: u32 = 16 << 8;
pub const NS_VIEW3D_SHADING: u32 = 17 << 8;
pub const NS_LAYER_COLLECTION: u32 = 24 << 8;
pub const NOTE_ACTION: u32 = 0x0000_00FF;
pub const NA_EDITED: u32 = 1;
pub const NA_EVALUATED: u32 = 2;
pub const NA_ADDED: u32 = 3;
pub const NA_REMOVED: u32 = 4;
pub const NA_RENAME: u32 = 5;
pub const NA_SELECTED: u32 = 6;
pub const NA_ACTIVATED: u32 = 7;
pub const NA_PAINTING: u32 = 8;
pub const NA_JOB_FINISHED: u32 = 9;
pub const NA_DOWNLOAD_FINISHED: u32 = 10;

/// `wmNotifier`, for all windows.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Notifier {
    pub category: u32,
    pub data: u32,
    pub subtype: u32,
    pub action: u32,
    /// The data it is about; null: any.
    pub reference: Ptr,
}

impl Notifier {
    /// `WM_event_add_notifier_ex`.
    #[must_use]
    pub fn new(type_: u32, reference: Ptr) -> Notifier {
        Notifier {
            category: type_ & NOTE_CATEGORY,
            data: type_ & NOTE_DATA,
            subtype: type_ & NOTE_SUBTYPE,
            action: type_ & NOTE_ACTION,
            reference,
        }
    }
}
