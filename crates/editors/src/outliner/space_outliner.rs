// SPDX-FileCopyrightText: 2008 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/space_outliner/space_outliner.cc and
// outliner_requires_rebuild_on_select_or_active_change of outliner_tree.cc (v5.3.1).

//! What the Outliner draws again when something changed.

use crate::screen::listen::Subject;
use dna::SpaceOutliner;
use windowmanager::notifier::*;
use windowmanager::screen::ARegion;

/// `eSpaceOutliner_Mode`.
mod mode {
    pub const SCENES: i16 = 0;
    pub const LIBRARIES: i16 = 7;
    pub const DATA_API: i16 = 11;
    pub const ID_ORPHANS: i16 = 14;
    pub const VIEW_LAYER: i16 = 15;
    pub const OVERRIDES_LIBRARY: i16 = 16;
}
/// `SO_LIB_OVERRIDE_VIEW_PROPERTIES`.
const LIB_OVERRIDE_VIEW_PROPERTIES: i16 = 0;
/// `eSpaceOutliner_StateFilter`: `SO_FILTER_OB_SELECTED` and `SO_FILTER_OB_ACTIVE`.
const FILTER_OB_SELECTED: u8 = 3;
const FILTER_OB_ACTIVE: u8 = 4;

/// `outliner_requires_rebuild_on_select_or_active_change`: only two displays filter their
/// objects (`SUPPORT_FILTER_OUTLINER`).
fn requires_rebuild_on_select_or_active_change(space: &SpaceOutliner) -> bool {
    matches!(space.outlinevis, mode::VIEW_LAYER | mode::OVERRIDES_LIBRARY)
        && matches!(space.filter_state, FILTER_OB_SELECTED | FILTER_OB_ACTIVE)
}

/// `outliner_main_region_listener`.
pub fn main_region_listener(space: &SpaceOutliner, region: &mut ARegion, wmn: &Notifier) {
    let vis = space.outlinevis;
    match wmn.category {
        NC_WINDOW => {
            if matches!(wmn.action, NA_ADDED | NA_REMOVED) && vis == mode::DATA_API {
                region.tag_redraw();
            }
        }
        NC_WM => {
            if wmn.data == ND_LIB_OVERRIDE_CHANGED {
                region.tag_redraw();
            }
        }
        NC_SCENE => {
            match wmn.data {
                ND_OB_ACTIVE | ND_OB_SELECT => {
                    if requires_rebuild_on_select_or_active_change(space) {
                        region.tag_redraw();
                    } else {
                        region.tag_redraw_no_rebuild();
                    }
                }
                // Making the tree again is slow and isn't done while scrubbing.
                ND_FRAME => region.tag_redraw_no_rebuild(),
                ND_OB_VISIBLE | ND_OB_RENDER | ND_MODE | ND_KEYINGSET | ND_RENDER_OPTIONS | ND_SEQUENCER
                | ND_LAYER_CONTENT | ND_WORLD | ND_SCENEBROWSE => region.tag_redraw(),
                ND_LAYER => {
                    // Not made again when only the active collection changes.
                    if wmn.subtype == NS_LAYER_COLLECTION && wmn.action == NA_ACTIVATED {
                        region.tag_redraw_no_rebuild();
                    } else {
                        region.tag_redraw();
                    }
                }
                _ => {}
            }
            if wmn.action == NA_EDITED {
                region.tag_redraw_no_rebuild();
            }
        }
        NC_OBJECT => match wmn.data {
            ND_TRANSFORM | ND_POSE => {
                // Shown by the properties of library overrides alone.
                if vis == mode::OVERRIDES_LIBRARY && space.lib_override_view_mode == LIB_OVERRIDE_VIEW_PROPERTIES {
                    region.tag_redraw_no_rebuild();
                }
            }
            _ => region.tag_redraw(),
        },
        NC_GROUP => region.tag_redraw(),
        // The icons of lights.
        NC_LAMP => {
            if wmn.data == ND_LIGHTING_DRAW {
                region.tag_redraw();
            }
        }
        NC_SPACE => {
            if wmn.data == ND_SPACE_OUTLINER {
                region.tag_redraw();
            }
        }
        NC_ID => {
            if matches!(wmn.action, NA_RENAME | NA_ADDED | NA_REMOVED) {
                region.tag_redraw();
            }
        }
        NC_ASSET => {
            if matches!(wmn.action, NA_ADDED | NA_REMOVED) {
                region.tag_redraw_no_rebuild();
            }
        }
        NC_MATERIAL => {
            if wmn.data == ND_SHADING_LINKS {
                region.tag_redraw_no_rebuild();
            }
        }
        NC_GEOM => {
            if wmn.data == ND_VERTEX_GROUP || wmn.data == ND_DATA && wmn.action == NA_RENAME {
                region.tag_redraw();
            }
        }
        NC_ANIMATION => match wmn.data {
            ND_NLA_ACTCHANGE | ND_NLA_ORDER => region.tag_redraw(),
            ND_KEYFRAME if vis != mode::ID_ORPHANS => {
                if vis == mode::DATA_API || matches!(wmn.action, NA_ADDED | NA_REMOVED) {
                    region.tag_redraw();
                } else if vis != mode::LIBRARIES {
                    region.tag_redraw_no_rebuild();
                }
            }
            ND_ANIMCHAN if matches!(wmn.action, NA_SELECTED | NA_RENAME) => region.tag_redraw(),
            ND_NLA if matches!(wmn.action, NA_ADDED | NA_REMOVED) => region.tag_redraw(),
            _ => {}
        },
        NC_GPENCIL => {
            if matches!(wmn.action, NA_EDITED | NA_SELECTED | NA_RENAME) {
                region.tag_redraw();
            }
        }
        NC_SCREEN => {
            if matches!(wmn.data, ND_LAYOUTDELETE | ND_LAYER) {
                region.tag_redraw();
            }
        }
        NC_MASK | NC_PAINTCURVE => {
            if wmn.action == NA_ADDED {
                region.tag_redraw();
            }
        }
        NC_TEXT => {
            if matches!(wmn.action, NA_ADDED | NA_REMOVED) {
                region.tag_redraw();
            }
        }
        NC_NODE | NC_IMAGE => {
            if matches!(wmn.action, NA_ADDED | NA_REMOVED) && matches!(vis, mode::LIBRARIES | mode::DATA_API) {
                region.tag_redraw();
            }
        }
        NC_BRUSH if wmn.action == NA_SELECTED && vis == mode::DATA_API => region.tag_redraw(),
        _ => {}
    }
}

/// `outliner_main_region_message_subscribe`.
#[must_use]
pub fn main_region_message_subscribe(space: &SpaceOutliner) -> Vec<Subject> {
    if matches!(space.outlinevis, mode::VIEW_LAYER | mode::SCENES | mode::OVERRIDES_LIBRARY) {
        vec![Subject::Prop("Window", "view_layer")]
    } else {
        Vec::new()
    }
}

/// `outliner_header_region_listener`.
pub fn header_region_listener(region: &mut ARegion, wmn: &Notifier) {
    match (wmn.category, wmn.data) {
        (NC_SCENE, ND_KEYINGSET) | (NC_SPACE, ND_SPACE_OUTLINER) => region.tag_redraw(),
        // For add-ons that show the active collection.
        (NC_SCENE, ND_LAYER) if wmn.subtype == NS_LAYER_COLLECTION && wmn.action == NA_ACTIVATED => region.tag_redraw(),
        _ => {}
    }
}
