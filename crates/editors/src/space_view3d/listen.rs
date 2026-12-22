// SPDX-FileCopyrightText: 2008 Blender Authors. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the listeners and message subscriptions of
// source/blender/editors/space_view3d/space_view3d.cc, with is_viewport_compositor_enabled of
// blenkernel/intern/compositor.cc and BKE_screen_view3d_sync of blenkernel/intern/screen.cc (v5.3.1).

//! What a 3D view draws again when something changed.
//!
//! Not ported: gizmos (`WM_gizmomap_tag_refresh`: there are none yet), the update of a render engine
//! that draws the view (`ED_render_view3d_update`: none does; ours reads the settings each time it
//! draws) and the headset's mirror.

use crate::screen::listen::{Lookup, Subject};
use dna::{Ptr, View3D, View3DShading};
use windowmanager::notifier::*;
use windowmanager::screen::{ARegion, RegionData, RegionId, ScrArea, region_type};
use windowmanager::space::SpaceData;

const XR_SESSION_MIRROR: i32 = 1 << 4;
const HIDE_OVERLAYS: i32 = 1 << 2;
const SHOW_VIEWER: i32 = 1 << 3;
const SHADING_SCENE_WORLD: i32 = 1 << 7;
const SHADING_SCENE_WORLD_RENDER: i32 = 1 << 13;
const SHADING_BACKGROUND_WORLD: u8 = 1;
const USE_COMPOSITOR_DISABLED: u8 = 0;
const USE_COMPOSITOR_CAMERA: u8 = 1;
/// `eDrawType`.
const OB_MATERIAL: u8 = 4;
const OB_TEXTURE: u8 = 5;
const OB_RENDER: u8 = 6;
const RV3D_CAMOB: u8 = 2;
const RV3D_GPULIGHT_UPDATE: i16 = 1 << 4;

fn is_viewport_compositor_enabled(shading: &View3DShading, persp: u8) -> bool {
    shading.use_compositor != USE_COMPOSITOR_DISABLED
        && matches!(shading.r#type, OB_MATERIAL | OB_TEXTURE | OB_RENDER)
        && (shading.use_compositor != USE_COMPOSITOR_CAMERA || persp == RV3D_CAMOB)
}

/// `V3D_USES_SCENE_WORLD`.
fn uses_scene_world(shading: &View3DShading) -> bool {
    let flag = i32::from(shading.flag);
    shading.r#type == OB_MATERIAL && flag & SHADING_SCENE_WORLD != 0
        || shading.r#type == OB_RENDER && flag & SHADING_SCENE_WORLD_RENDER != 0
}

/// `BKE_screen_view3d_sync`. The original also takes the views in `v3d->regionbase` out of the camera
/// when there is none: that list has the regions only while the editor isn't shown.
fn view3d_sync(v3d: &mut View3D, scene: Ptr, lookup: &dyn Lookup) {
    if v3d.scenelock != 0 && v3d.localvd.is_null() {
        v3d.camera = lookup.scene_camera(scene);
    }
}

/// `BKE_screen_view3d_scene_sync` for one area.
pub fn area_scene_sync(area: &mut ScrArea, scene: Ptr, lookup: &dyn Lookup) {
    if let Some(v3d) = view3d(area) {
        view3d_sync(v3d, scene, lookup);
    }
}

fn view3d(area: &mut ScrArea) -> Option<&mut View3D> {
    match area.spacedata.first_mut().map(|s| &mut s.data) {
        Some(SpaceData::View3D(v)) => Some(v),
        _ => None,
    }
}

/// `view3d_main_region_listener`, for the region at `region` of the area.
pub fn main_region_listener(area: &mut ScrArea, region: RegionId, wmn: &Notifier, scene: Ptr, lookup: &dyn Lookup) {
    let Some(v3d) = view3d(area) else { return };
    if wmn.category == NC_SCENE && wmn.data == ND_LAYER && !wmn.reference.is_null() {
        view3d_sync(v3d, wmn.reference, lookup);
    }
    let (flag, flag2, camera, shading) = (i32::from(v3d.flag), v3d.flag2, v3d.camera, v3d.shading);
    let maybe_empty = !v3d.localvd.is_null() && lookup.local_view_maybe_empty(v3d.localvd);
    let Some(r) = area.regionbase.get_mut(region) else { return };
    let persp = if let RegionData::View3D(rv3d) = &r.data { rv3d.persp } else { 0 };
    let edited = wmn.action == NA_EDITED;
    // A view through a camera whose render settings changed.
    let through = |of: Ptr| !camera.is_null() && of == wmn.reference && persp == RV3D_CAMOB;
    let mut refresh = false;
    let redraw = match wmn.category {
        NC_WM => wmn.data == ND_XR_DATA_CHANGED && flag & XR_SESSION_MIRROR != 0,
        NC_ANIMATION => match wmn.data {
            ND_KEYFRAME_PROP | ND_NLA_ACTCHANGE => true,
            ND_NLA | ND_KEYFRAME => matches!(wmn.action, NA_EDITED | NA_ADDED | NA_REMOVED),
            ND_ANIMCHAN => matches!(wmn.action, NA_EDITED | NA_ADDED | NA_REMOVED | NA_SELECTED),
            _ => false,
        },
        NC_SCENE => {
            let shown = match wmn.data {
                ND_SCENEBROWSE | ND_LAYER_CONTENT => {
                    refresh = maybe_empty;
                    true
                }
                ND_LAYER | ND_OB_ACTIVE | ND_OB_SELECT | ND_FRAME | ND_TRANSFORM | ND_OB_VISIBLE
                | ND_RENDER_OPTIONS | ND_MARKERS | ND_MODE => true,
                ND_DRAW_RENDER_VIEWPORT => through(scene),
                ND_COMPO_RESULT => is_viewport_compositor_enabled(&shading, persp),
                // `ND_WORLD` is the area's.
                _ => false,
            };
            shown || edited
        }
        NC_OBJECT => {
            wmn.action == NA_ADDED
                || matches!(
                    wmn.data,
                    ND_BONE_ACTIVE
                        | ND_BONE_SELECT
                        | ND_BONE_COLLECTION
                        | ND_TRANSFORM
                        | ND_POSE
                        | ND_DRAW
                        | ND_MODIFIER
                        | ND_SHADERFX
                        | ND_CONSTRAINT
                        | ND_KEYS
                        | ND_PARTICLE
                        | ND_POINTCACHE
                        | ND_LOD
                        | ND_DRAW_ANIMVIZ
                )
        }
        NC_GEOM => edited || matches!(wmn.data, ND_SELECT | ND_DATA | ND_VERTEX_GROUP),
        NC_CAMERA => wmn.data == ND_DRAW_RENDER_VIEWPORT && through(lookup.object_data(camera)),
        NC_BRUSH => {
            if edited {
                r.tag_redraw_cursor();
            }
            wmn.action == NA_SELECTED
        }
        NC_MATERIAL => matches!(wmn.data, ND_SHADING | ND_NODES | ND_SHADING_DRAW | ND_SHADING_LINKS),
        NC_GROUP | NC_NODE | NC_IMAGE | NC_TEXTURE | NC_WORKSPACE => true,
        // `ND_WORLD_DRAW` is the area's.
        NC_WORLD => wmn.data == ND_WORLD,
        NC_LAMP => matches!(wmn.data, ND_LIGHTING | ND_LIGHTING_DRAW),
        NC_LIGHTPROBE => {
            refresh = true;
            false
        }
        NC_MOVIECLIP => wmn.data == ND_DISPLAY || edited,
        NC_SPACE => {
            let of_view = wmn.data == ND_SPACE_VIEW3D;
            if of_view
                && wmn.subtype == NS_VIEW3D_GPU
                && let RegionData::View3D(rv3d) = &mut r.data
            {
                rv3d.rflag |= RV3D_GPULIGHT_UPDATE;
            }
            of_view
        }
        NC_ID => {
            refresh = matches!(wmn.action, NA_EDITED | NA_REMOVED) && maybe_empty;
            matches!(wmn.action, NA_RENAME | NA_EDITED | NA_ADDED | NA_REMOVED)
        }
        NC_SCREEN => {
            edited
                || matches!(
                    wmn.data,
                    ND_ANIMPLAY | ND_SKETCH | ND_LAYOUTBROWSE | ND_LAYOUTDELETE | ND_LAYOUTSET | ND_LAYER
                )
        }
        NC_GPENCIL => wmn.data == ND_DATA || matches!(wmn.action, NA_EDITED | NA_SELECTED),
        NC_VIEWER_PATH => flag2 & SHOW_VIEWER != 0,
        _ => false,
    };
    if redraw {
        r.tag_redraw();
    }
    if refresh {
        area.tag_refresh();
    }
}

/// `view3d_main_region_message_subscribe`. Whole types: many of their properties show in the view.
#[must_use]
pub fn main_region_message_subscribe(persp: u8, in_particle_mode: bool) -> Vec<Subject> {
    let types = [
        "Window",
        "AreaLight",
        "Camera",
        "Light",
        "Speaker",
        "SunLight",
        "Object",
        "UnitSettings",
        "View3DCursor",
        "View3DOverlay",
        "View3DShading",
        "World",
        "SceneEEVEE",
        "SceneDisplay",
        "ObjectDisplay",
    ];
    let render = ["engine", "resolution_x", "resolution_y", "pixel_aspect_x", "pixel_aspect_y"];
    let mut out: Vec<Subject> = types.map(Subject::Type).into();
    out.extend(render.map(|p| Subject::Prop("RenderSettings", p)));
    if persp == RV3D_CAMOB {
        out.push(Subject::Prop("RenderSettings", "use_border"));
    }
    if in_particle_mode {
        out.push(Subject::Type("ParticleEdit"));
    }
    out.push(Subject::ToolRefresh("Object", "mode"));
    out.push(Subject::ToolRefresh("LayerObjects", "active"));
    out
}

/// `view3d_header_region_listener`, of the tool header too.
pub fn header_region_listener(region: &mut ARegion, wmn: &Notifier) {
    let redraw = match wmn.category {
        NC_SCENE => matches!(
            wmn.data,
            ND_FRAME
                | ND_OB_ACTIVE
                | ND_OB_SELECT
                | ND_OB_VISIBLE
                | ND_MODE
                | ND_LAYER
                | ND_TOOLSETTINGS
                | ND_LAYER_CONTENT
                | ND_RENDER_OPTIONS
        ),
        NC_SPACE => matches!(wmn.data, ND_SPACE_VIEW3D | ND_SPACE_ASSET_PARAMS),
        NC_ASSET => {
            matches!(wmn.data, ND_ASSET_CATALOGS | ND_ASSET_LIST | ND_ASSET_LIST_READING)
                || matches!(wmn.action, NA_ADDED | NA_REMOVED)
        }
        NC_NODE => wmn.data == ND_NODE_ASSET_DATA,
        // Any bit in common, not the number itself.
        NC_GPENCIL => wmn.data & ND_GPENCIL_EDITMODE != 0 || wmn.action == NA_EDITED,
        NC_BRUSH => true,
        NC_GEOM => matches!(wmn.data, ND_VERTEX_GROUP | ND_DATA),
        // The canvas picker.
        NC_MATERIAL => matches!(wmn.data, ND_SHADING_LINKS | ND_NODES),
        _ => false,
    };
    if redraw {
        region.tag_redraw();
    }
}

/// `view3d_buttons_region_listener`, of the toolbar too.
pub fn buttons_region_listener(region: &mut ARegion, wmn: &Notifier) {
    let edited = wmn.action == NA_EDITED;
    let redraw = match wmn.category {
        NC_ANIMATION => match wmn.data {
            ND_KEYFRAME_PROP | ND_NLA_ACTCHANGE => true,
            ND_NLA | ND_KEYFRAME => matches!(wmn.action, NA_EDITED | NA_ADDED | NA_REMOVED),
            _ => false,
        },
        NC_SCENE => {
            edited
                || matches!(
                    wmn.data,
                    ND_FRAME
                        | ND_OB_ACTIVE
                        | ND_OB_SELECT
                        | ND_OB_VISIBLE
                        | ND_MODE
                        | ND_LAYER
                        | ND_LAYER_CONTENT
                        | ND_TOOLSETTINGS
                        | ND_TRANSFORM
                )
        }
        NC_OBJECT => matches!(
            wmn.data,
            ND_BONE_ACTIVE
                | ND_BONE_SELECT
                | ND_BONE_COLLECTION
                | ND_TRANSFORM
                | ND_POSE
                | ND_DRAW
                | ND_KEYS
                | ND_MODIFIER
                | ND_SHADERFX
        ),
        NC_GEOM => edited || matches!(wmn.data, ND_DATA | ND_VERTEX_GROUP | ND_SELECT),
        // The textures of brushes.
        NC_TEXTURE | NC_MATERIAL => true,
        NC_BRUSH => matches!(wmn.action, NA_EDITED | NA_SELECTED),
        NC_SPACE => wmn.data == ND_SPACE_VIEW3D,
        NC_ID => wmn.action == NA_RENAME,
        NC_GPENCIL => wmn.data & (ND_DATA | ND_GPENCIL_EDITMODE) != 0 || edited,
        NC_IMAGE => edited,
        NC_WM => wmn.data == ND_XR_DATA_CHANGED,
        _ => false,
    };
    if redraw {
        region.tag_redraw();
    }
}

/// `space_view3d_listener`.
pub fn area_listener(area: &mut ScrArea, wmn: &Notifier) {
    let Some(v3d) = view3d(area) else { return };
    let redraw = match (wmn.category, wmn.data) {
        (NC_SCENE, ND_WORLD) => v3d.flag2 & HIDE_OVERLAYS != 0 || uses_scene_world(&v3d.shading),
        (NC_WORLD, ND_WORLD_DRAW | ND_WORLD) => v3d.shading.background_type == SHADING_BACKGROUND_WORLD,
        (NC_MATERIAL, ND_NODES) => v3d.shading.r#type == OB_TEXTURE,
        _ => false,
    };
    if redraw {
        area.tag_redraw_regiontype(region_type::WINDOW);
    }
}
