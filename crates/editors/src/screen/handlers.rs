// SPDX-FileCopyrightText: 2008 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Ported from `source/blender/editors/screen/area.cc` (`ed_default_handlers` and the part of
//! `ED_area_init` that gives areas and regions their handlers), the region types' `keymapflag`
//! and the handlers each space's `*_region_init` and `*_init` add (`space_*.cc`,
//! `asset_shelf.cc`'s `region_init`, `ED_region_panels_init`, `interface_region_hud.cc`), and the
//! key maps' own polls (`wmKeyMap::poll`, set by each editor's `ED_keymap_*`).

use windowmanager::handlers::{
    EventHandler, Handlers, KeymapPoll, add_dropbox_handler, add_keymap_handler, add_keymap_handler_poll,
    add_ui_handler,
};
use windowmanager::screen::region_type as rgn;
use windowmanager::space::space_type as st;

/// `ED_KEYMAP_*`, a region type's `keymapflag`.
pub mod keymap_flag {
    pub const UI: u32 = 1 << 1;
    pub const GIZMO: u32 = 1 << 2;
    pub const TOOL: u32 = 1 << 3;
    pub const VIEW2D: u32 = 1 << 4;
    pub const ANIMATION: u32 = 1 << 6;
    pub const FRAMES: u32 = 1 << 7;
    pub const HEADER: u32 = 1 << 8;
    pub const FOOTER: u32 = 1 << 9;
    pub const GPENCIL: u32 = 1 << 10;
    pub const NAVBAR: u32 = 1 << 11;
    pub const ASSET_SHELF: u32 = 1 << 12;
}
use keymap_flag::*;

/// `ed_default_handlers`: the handlers a region (or, with `region` false, an area) gets by its
/// type's flags.
pub fn default_handlers(handlers: &mut Handlers, flag: u32, region: bool) {
    if flag & UI != 0 {
        add_keymap_handler(handlers, "User Interface");
        add_dropbox_handler(handlers, "User Interface");
        // `ui::region_handlers_add`.
        add_ui_handler(handlers);
    }
    if flag & GIZMO != 0 && region {
        // `WM_gizmomap_add_handlers`.
        handlers.push(EventHandler::Gizmo);
    }
    if flag & VIEW2D != 0 {
        add_keymap_handler(handlers, "View2D");
    }
    if flag & ANIMATION != 0 {
        add_keymap_handler_poll(handlers, "Markers", Some(KeymapPoll::Marker));
        add_keymap_handler_poll(handlers, "Time Scrub", Some(KeymapPoll::TimeScrub));
        add_keymap_handler(handlers, "Animation");
    }
    if flag & TOOL != 0 && region {
        handlers.push(EventHandler::Tool { gizmos: flag & GIZMO != 0 });
    }
    if flag & FRAMES != 0 {
        add_keymap_handler(handlers, "Frames");
    }
    if flag & (HEADER | FOOTER) != 0 {
        add_keymap_handler(handlers, "Region Context Menu");
    }
    if flag & NAVBAR != 0 && region {
        add_keymap_handler(handlers, "Region Context Menu");
    }
    if flag & ASSET_SHELF != 0 && region {
        add_keymap_handler(handlers, "Asset Shelf");
    }
    // Kept last because of the left and right mouse buttons.
    if flag & GPENCIL != 0 {
        add_keymap_handler(handlers, "Grease Pencil");
    }
}

/// A handler a type's `init` adds.
#[derive(Clone, Copy, Debug)]
enum Own {
    Keymap(&'static str),
    V2dMask(&'static str),
    Poll(&'static str, KeymapPoll),
    Dropbox(&'static str),
}

use KeymapPoll as Poll;

/// A region type's `keymapflag` and the handlers its `init` adds, by space and region type (the
/// region's `init` named after each).
#[rustfmt::skip]
fn region_type_handlers(spacetype: u8, regionid: i16) -> (u32, &'static [Own]) {
    match (spacetype, regionid) {
        (st::ACTION, rgn::WINDOW) => (GIZMO | VIEW2D | ANIMATION | FRAMES, &[Own::Poll("Dopesheet", Poll::V2dMaskNoMarker), Own::Keymap("Dopesheet Generic")]), // action_main_region_init
        (st::ACTION, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // action_header_region_init
        (st::ACTION, rgn::FOOTER) => (UI | VIEW2D | FOOTER | FRAMES, &[]), // action_header_region_init
        (st::ACTION, rgn::CHANNELS) => (UI | VIEW2D | FRAMES, &[Own::V2dMask("Animation Channels"), Own::Keymap("Dopesheet Generic")]), // action_channel_region_init
        (st::ACTION, rgn::UI) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Dopesheet Generic")]), // action_buttons_area_init
        (st::PROPERTIES, rgn::WINDOW) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Property Editor")]), // buttons_main_region_init
        (st::PROPERTIES, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // buttons_header_region_init
        (st::PROPERTIES, rgn::NAV_BAR) => (UI | FRAMES | NAVBAR, &[Own::Keymap("View2D Buttons List")]), // buttons_navigation_bar_region_init
        (st::CLIP, rgn::WINDOW) => (GIZMO | FRAMES | UI | GPENCIL, &[Own::V2dMask("Mask Editing"), Own::V2dMask("Clip"), Own::V2dMask("Clip Editor")]), // clip_main_region_init
        (st::CLIP, rgn::PREVIEW) => (FRAMES | UI | VIEW2D, &[Own::V2dMask("Clip"), Own::Poll("Clip Time Scrub", Poll::TimeScrub), Own::V2dMask("Clip Graph Editor"), Own::V2dMask("Clip Dopesheet Editor")]), // clip_preview_region_init
        (st::CLIP, rgn::UI) => (FRAMES | UI, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Clip")]), // clip_properties_region_init
        (st::CLIP, rgn::TOOLS) => (FRAMES | UI, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Clip")]), // clip_tools_region_init
        (st::CLIP, rgn::HEADER) => (FRAMES | UI | VIEW2D | HEADER, &[]), // clip_header_region_init
        (st::CLIP, rgn::CHANNELS) => (FRAMES | UI, &[Own::V2dMask("Clip Dopesheet Editor")]), // clip_channels_region_init
        (st::CONSOLE, rgn::WINDOW) => (UI | VIEW2D, &[Own::V2dMask("Console"), Own::Keymap("View2D Buttons List"), Own::Dropbox("Console")]), // console_main_region_init
        (st::CONSOLE, rgn::HEADER) => (UI | VIEW2D | HEADER, &[]), // console_header_region_init
        (st::FILE, rgn::WINDOW) => (UI | VIEW2D, &[Own::V2dMask("File Browser"), Own::V2dMask("File Browser Main"), Own::V2dMask("Asset Browser Main")]), // file_main_region_init
        (st::FILE, rgn::HEADER) => (UI | VIEW2D | HEADER, &[Own::V2dMask("File Browser")]), // file_header_region_init
        (st::FILE, rgn::UI) => (UI, &[Own::Keymap("View2D Buttons List"), Own::V2dMask("File Browser"), Own::V2dMask("File Browser Buttons")]), // file_region_init
        (st::FILE, rgn::EXECUTE) => (UI, &[Own::Keymap("View2D Buttons List"), Own::V2dMask("File Browser")]), // file_execution_region_init
        (st::FILE, rgn::TOOLS) => (UI, &[Own::Keymap("View2D Buttons List"), Own::V2dMask("File Browser")]), // file_tools_region_init
        (st::FILE, rgn::TOOL_PROPS) => (UI, &[Own::Keymap("View2D Buttons List"), Own::V2dMask("File Browser")]), // file_tools_region_init
        (st::GRAPH, rgn::WINDOW) => (VIEW2D | ANIMATION | FRAMES, &[Own::Poll("Graph Editor", Poll::V2dMaskNoMarker), Own::Keymap("Graph Editor Generic")]), // graph_main_region_init
        (st::GRAPH, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // graph_header_region_init
        (st::GRAPH, rgn::FOOTER) => (UI | VIEW2D | FOOTER | FRAMES, &[]), // graph_header_region_init
        (st::GRAPH, rgn::CHANNELS) => (UI | VIEW2D | FRAMES, &[Own::V2dMask("Animation Channels"), Own::Keymap("Graph Editor Generic")]), // graph_channel_region_init
        (st::GRAPH, rgn::UI) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::V2dMask("Graph Editor Generic")]), // graph_buttons_region_init
        (st::IMAGE, rgn::WINDOW) => (GIZMO | TOOL | FRAMES | GPENCIL, &[Own::V2dMask("Mask Editing"), Own::Keymap("Paint Curve"), Own::V2dMask("Image Paint"), Own::Keymap("UV Editor"), Own::Keymap("Image Generic"), Own::V2dMask("Image")]), // image_main_region_init
        (st::IMAGE, rgn::UI) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Image Generic")]), // image_buttons_region_init
        (st::IMAGE, rgn::TOOLS) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Image Generic")]), // image_tools_region_init
        (st::IMAGE, rgn::TOOL_HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // image_header_region_init
        (st::IMAGE, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // image_header_region_init
        (st::IMAGE, rgn::ASSET_SHELF) => (UI | ASSET_SHELF | FRAMES, &[Own::Keymap("Image Generic"), Own::Keymap("View2D Buttons List")]), // image_asset_shelf_region_init
        (st::IMAGE, rgn::ASSET_SHELF_HEADER) => (UI | ASSET_SHELF | VIEW2D | FOOTER, &[]), // header_region_init
        (st::INFO, rgn::WINDOW) => (UI | VIEW2D | FRAMES, &[Own::Keymap("Info")]), // info_main_region_init
        (st::INFO, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // info_header_region_init
        (st::NLA, rgn::WINDOW) => (VIEW2D | ANIMATION | FRAMES, &[Own::V2dMask("NLA Editor"), Own::Keymap("NLA Generic")]), // nla_main_region_init
        (st::NLA, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // nla_header_region_init
        (st::NLA, rgn::FOOTER) => (UI | VIEW2D | FOOTER | FRAMES, &[]), // nla_header_region_init
        (st::NLA, rgn::CHANNELS) => (UI | VIEW2D | FRAMES, &[Own::Poll("NLA Tracks", Poll::V2dMaskNoMarker), Own::V2dMask("Animation Channels"), Own::V2dMask("NLA Generic")]), // nla_track_region_init
        (st::NLA, rgn::UI) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::V2dMask("NLA Generic")]), // nla_buttons_region_init
        (st::NODE, rgn::WINDOW) => (UI | GIZMO | TOOL | VIEW2D | FRAMES | GPENCIL, &[Own::Keymap("Node Generic"), Own::V2dMask("Node Editor"), Own::Dropbox("Node Editor")]), // node_main_region_init
        (st::NODE, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // node_header_region_init
        (st::NODE, rgn::ASSET_SHELF) => (UI | ASSET_SHELF | FRAMES, &[Own::Keymap("Node Generic"), Own::Keymap("View2D Buttons List")]), // node_asset_shelf_region_init
        (st::NODE, rgn::ASSET_SHELF_HEADER) => (UI | ASSET_SHELF | VIEW2D | FOOTER, &[]), // header_region_init
        (st::NODE, rgn::UI) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Node Generic")]), // node_buttons_region_init
        (st::NODE, rgn::TOOLS) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Node Generic")]), // node_toolbar_region_init
        (st::OUTLINER, rgn::WINDOW) => (UI | VIEW2D, &[Own::V2dMask("Outliner"), Own::Dropbox("Outliner")]), // outliner_main_region_init
        (st::OUTLINER, rgn::HEADER) => (UI | VIEW2D | HEADER, &[]), // outliner_header_region_init
        (st::PROJECT, rgn::WINDOW) => (UI, &[Own::Keymap("View2D Buttons List")]), // project_main_region_init
        (st::PROJECT, rgn::HEADER) => (UI | VIEW2D | HEADER, &[]), // project_header_region_init
        (st::PROJECT, rgn::UI) => (UI | NAVBAR, &[Own::Keymap("View2D Buttons List")]), // project_navigation_region_init
        (st::PROJECT, rgn::EXECUTE) => (UI, &[Own::Keymap("View2D Buttons List")]), // project_execute_region_init
        (st::SCRIPT, rgn::WINDOW) => (VIEW2D | UI | FRAMES, &[Own::V2dMask("Script")]), // script_main_region_init
        (st::SCRIPT, rgn::HEADER) => (UI | VIEW2D | HEADER, &[]), // script_header_region_init
        (st::SEQ, rgn::WINDOW) => (TOOL | GIZMO | VIEW2D | FRAMES | ANIMATION, &[Own::V2dMask("Video Sequence Editor"), Own::Poll("Sequencer", Poll::V2dMaskNoMarker), Own::Dropbox("Sequencer")]), // sequencer_main_region_init
        (st::SEQ, rgn::PREVIEW) => (TOOL | GIZMO | GPENCIL, &[Own::V2dMask("Preview"), Own::V2dMask("Video Sequence Editor"), Own::V2dMask("View2D"), Own::V2dMask("Frames"), Own::Dropbox("Sequencer")]), // sequencer_preview_region_init
        (st::SEQ, rgn::UI) => (UI | FRAMES, &[Own::V2dMask("Video Sequence Editor"), Own::Keymap("View2D Buttons List")]), // sequencer_buttons_region_init
        (st::SEQ, rgn::TOOLS) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::V2dMask("Video Sequence Editor")]), // sequencer_tools_region_init
        (st::SEQ, rgn::CHANNELS) => (UI, &[Own::V2dMask("Sequencer Channels")]), // sequencer_channel_region_init
        (st::SEQ, rgn::TOOL_HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // sequencer_header_region_init
        (st::SEQ, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[]), // sequencer_header_region_init
        (st::SEQ, rgn::FOOTER) => (UI | VIEW2D | FOOTER | FRAMES, &[]), // sequencer_header_region_init
        (st::SEQ, rgn::SCRUBBING) => (UI | VIEW2D | FOOTER | FRAMES | ANIMATION, &[]), // sequencer_scrubbing_region_init
        (st::SPREADSHEET, rgn::WINDOW) => (UI | VIEW2D | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Spreadsheet Generic")]), // spreadsheet_main_region_init
        (st::SPREADSHEET, rgn::HEADER) => (UI | VIEW2D | HEADER | FRAMES, &[]), // spreadsheet_header_region_init
        (st::SPREADSHEET, rgn::FOOTER) => (UI | VIEW2D | HEADER | FRAMES, &[]), // spreadsheet_footer_region_init
        (st::SPREADSHEET, rgn::UI) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("Spreadsheet Generic")]), // spreadsheet_sidebar_init
        (st::SPREADSHEET, rgn::TOOLS) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List")]), // ED_region_panels_init
        (st::STATUSBAR, rgn::HEADER) => (UI | VIEW2D | HEADER, &[]), // statusbar_header_region_init
        (st::TEXT, rgn::WINDOW) => (0, &[Own::V2dMask("Text Generic"), Own::V2dMask("Text"), Own::Dropbox("Text")]), // text_main_region_init
        (st::TEXT, rgn::UI) => (UI, &[Own::Keymap("View2D Buttons List"), Own::V2dMask("Text Generic")]), // text_properties_region_init
        (st::TEXT, rgn::HEADER) => (UI | VIEW2D | HEADER, &[]), // text_header_region_init
        (st::TEXT, rgn::FOOTER) => (UI | VIEW2D | FOOTER, &[]), // text_header_region_init
        (st::TOPBAR, rgn::WINDOW) => (UI | VIEW2D | HEADER, &[Own::Keymap("View2D Buttons List")]), // topbar_main_region_init
        (st::TOPBAR, rgn::HEADER) => (UI | VIEW2D | HEADER, &[]), // topbar_header_region_init
        (st::USERPREF, rgn::WINDOW) => (UI, &[Own::Keymap("Preferences"), Own::Keymap("View2D Buttons List")]), // userpref_main_region_init
        (st::USERPREF, rgn::HEADER) => (UI | VIEW2D | HEADER, &[]), // userpref_header_region_init
        (st::USERPREF, rgn::UI) => (UI | NAVBAR, &[Own::Keymap("Preferences_nav"), Own::Keymap("View2D Buttons List")]), // userpref_navigation_region_init
        (st::USERPREF, rgn::EXECUTE) => (UI, &[Own::Keymap("View2D Buttons List")]), // userpref_execute_region_init
        (st::VIEW3D, rgn::WINDOW) => (GIZMO | TOOL | GPENCIL, &[Own::Keymap("Paint Face Mask (Weight, Vertex, Texture)"), Own::Keymap("Paint Vertex Selection (Weight, Vertex)"), Own::Keymap("Paint Curve"), Own::Keymap("Weight Paint"), Own::Keymap("Vertex Paint"), Own::Keymap("Grease Pencil Weight Paint"), Own::Keymap("Pose"), Own::Keymap("Object Mode"), Own::Keymap("Curve"), Own::Keymap("Curves"), Own::Keymap("Image Paint"), Own::Keymap("Sculpt"), Own::Keymap("Mesh"), Own::Keymap("Armature"), Own::Keymap("Metaball"), Own::Keymap("Lattice"), Own::Keymap("Particle"), Own::Keymap("Point Cloud"), Own::Keymap("Sculpt Curves"), Own::Keymap("Grease Pencil Selection"), Own::Keymap("Grease Pencil Edit Mode"), Own::Keymap("Grease Pencil Draw Mode"), Own::Keymap("Grease Pencil Sculpt Mode"), Own::Keymap("Grease Pencil Vertex Paint"), Own::Keymap("Grease Pencil Brush Stroke"), Own::Keymap("Grease Pencil Fill Tool"), Own::Keymap("Font"), Own::Keymap("Object Non-modal"), Own::Keymap("Frames"), Own::Keymap("3D View Generic"), Own::Keymap("3D View"), Own::Dropbox("View3D")]), // view3d_main_region_init
        (st::VIEW3D, rgn::UI) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("3D View Generic")]), // view3d_buttons_region_init
        (st::VIEW3D, rgn::TOOLS) => (UI | FRAMES, &[Own::Keymap("View2D Buttons List"), Own::Keymap("3D View Generic")]), // view3d_tools_region_init
        (st::VIEW3D, rgn::TOOL_HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[Own::Keymap("3D View Generic")]), // view3d_header_region_init
        (st::VIEW3D, rgn::HEADER) => (UI | VIEW2D | FRAMES | HEADER, &[Own::Keymap("3D View Generic")]), // view3d_header_region_init
        (st::VIEW3D, rgn::ASSET_SHELF) => (UI | ASSET_SHELF | FRAMES, &[Own::Keymap("3D View Generic"), Own::Keymap("View2D Buttons List")]), // view3d_asset_shelf_region_init
        (st::VIEW3D, rgn::ASSET_SHELF_HEADER) => (UI | ASSET_SHELF | VIEW2D | FOOTER, &[]), // header_region_init
        (st::VIEW3D, rgn::XR) => (0, &[]), // None
        (_, rgn::HUD) => (UI | VIEW2D, &[Own::Keymap("View2D Buttons List")]), // hud_region_init
        _ => (0, &[]),
    }
}

fn add_own(handlers: &mut Handlers, own: &[Own]) {
    for o in own {
        match *o {
            Own::Keymap(k) => add_keymap_handler(handlers, k),
            Own::V2dMask(k) => add_keymap_handler_poll(handlers, k, Some(KeymapPoll::V2dMask)),
            Own::Poll(k, p) => add_keymap_handler_poll(handlers, k, Some(p)),
            Own::Dropbox(d) => add_dropbox_handler(handlers, d),
        }
    }
}

/// A visible region's handlers as `ED_area_init` gives them: `ed_default_handlers` by its type's
/// flags, then its type's `init`.
#[must_use]
pub fn region_handlers(spacetype: u8, regionid: i16) -> Handlers {
    let (flag, own) = region_type_handlers(spacetype, regionid);
    let mut handlers = Handlers::new();
    default_handlers(&mut handlers, flag, true);
    add_own(&mut handlers, own);
    handlers
}

/// An area's handlers as `ED_area_init` gives them: no space type has area flags, so only those
/// its type's `init` adds (`clip_init`, `image_init`).
#[must_use]
pub fn area_handlers(spacetype: u8) -> Handlers {
    let mut handlers = Handlers::new();
    default_handlers(&mut handlers, 0, false);
    match spacetype {
        st::CLIP => add_own(&mut handlers, &[Own::Dropbox("Clip")]),
        st::IMAGE => add_own(&mut handlers, &[Own::Dropbox("Image")]),
        _ => {}
    }
    handlers
}

/// What a key map's poll asks of the context: the active object's type and mode
/// (`CTX_data_mode_enum`'s inputs).
#[derive(Clone, Copy, Debug, Default)]
pub struct ModeState {
    /// `Object::type`, or `None` without an active object.
    pub object_type: Option<i16>,
    /// `Object::mode` (`eObjectMode`).
    pub mode: i32,
}

/// `eObjectMode`.
pub mod object_mode {
    pub const OBJECT: i32 = 0;
    pub const EDIT: i32 = 1 << 0;
    pub const SCULPT: i32 = 1 << 1;
    pub const VERTEX_PAINT: i32 = 1 << 2;
    pub const WEIGHT_PAINT: i32 = 1 << 3;
    pub const TEXTURE_PAINT: i32 = 1 << 4;
    pub const PARTICLE_EDIT: i32 = 1 << 5;
    pub const POSE: i32 = 1 << 6;
    pub const PAINT_GREASE_PENCIL: i32 = 1 << 7;
    pub const EDIT_GPENCIL_LEGACY: i32 = 1 << 8;
    pub const SCULPT_GREASE_PENCIL: i32 = 1 << 9;
    pub const WEIGHT_GREASE_PENCIL: i32 = 1 << 10;
    pub const VERTEX_GREASE_PENCIL: i32 = 1 << 11;
    pub const SCULPT_CURVES: i32 = 1 << 12;
}

/// `ObjectType` values the polls ask for.
pub mod ob_type {
    pub const MESH: i16 = 1;
    pub const CURVES_LEGACY: i16 = 2;
    pub const SURF: i16 = 3;
    pub const FONT: i16 = 4;
    pub const MBALL: i16 = 5;
    pub const LATTICE: i16 = 22;
    pub const ARMATURE: i16 = 25;
    pub const CURVES: i16 = 27;
    pub const POINTCLOUD: i16 = 28;
    pub const GREASE_PENCIL: i16 = 30;
}

/// `WM_keymap_poll`'s `keymap->poll` for the key maps that have one, by the active object's type
/// and mode. Polls that look further than that are approximated by mode and named in the
/// comments; key maps without a poll always pass.
#[must_use]
pub fn keymap_poll(name: &str, m: ModeState) -> bool {
    use object_mode as om;
    let in_mode = |types: &[i16], mode: i32| m.object_type.is_some_and(|t| types.contains(&t)) && m.mode & mode != 0;
    let edit = |types: &[i16]| in_mode(types, om::EDIT);
    match name {
        // `object_mode_poll`: no active object, or one in object mode.
        "Object Mode" => m.object_type.is_none() || m.mode == om::OBJECT,
        "Mesh" => edit(&[ob_type::MESH]),
        "Curve" => edit(&[ob_type::CURVES_LEGACY, ob_type::SURF]),
        "Font" => edit(&[ob_type::FONT]),
        "Metaball" => edit(&[ob_type::MBALL]),
        "Lattice" => edit(&[ob_type::LATTICE]),
        "Armature" => edit(&[ob_type::ARMATURE]),
        "Curves" => edit(&[ob_type::CURVES]),
        "Point Cloud" => edit(&[ob_type::POINTCLOUD]),
        "Pose" => in_mode(&[ob_type::ARMATURE], om::POSE),
        "Sculpt" => in_mode(&[ob_type::MESH], om::SCULPT),
        "Vertex Paint" => in_mode(&[ob_type::MESH], om::VERTEX_PAINT),
        "Weight Paint" => in_mode(&[ob_type::MESH], om::WEIGHT_PAINT),
        // `image_texture_paint_poll` also takes the Image editor's paint mode: not ported.
        "Image Paint" => in_mode(&[ob_type::MESH], om::TEXTURE_PAINT),
        "Particle" => in_mode(&[ob_type::MESH], om::PARTICLE_EDIT),
        "Sculpt Curves" => in_mode(&[ob_type::CURVES], om::SCULPT_CURVES),
        // `facemask_paint_poll` and `vert_paint_poll` ask the mesh's selection flags too: the
        // modes are a seam until the mesh's `editflag` is read.
        "Paint Face Mask (Weight, Vertex, Texture)" | "Paint Vertex Selection (Weight, Vertex)" => {
            in_mode(&[ob_type::MESH], om::WEIGHT_PAINT | om::VERTEX_PAINT | om::TEXTURE_PAINT)
        }
        // `paint_curve_poll` needs the brush's stroke method: a seam, false until brushes are.
        "Paint Curve" => false,
        "Grease Pencil Selection" | "Grease Pencil Edit Mode" => edit(&[ob_type::GREASE_PENCIL]),
        "Grease Pencil Draw Mode" | "Grease Pencil Brush Stroke" | "Grease Pencil Fill Tool" => {
            in_mode(&[ob_type::GREASE_PENCIL], om::PAINT_GREASE_PENCIL)
        }
        "Grease Pencil Sculpt Mode" => in_mode(&[ob_type::GREASE_PENCIL], om::SCULPT_GREASE_PENCIL),
        "Grease Pencil Weight Paint" => in_mode(&[ob_type::GREASE_PENCIL], om::WEIGHT_GREASE_PENCIL),
        "Grease Pencil Vertex Paint" => in_mode(&[ob_type::GREASE_PENCIL], om::VERTEX_GREASE_PENCIL),
        // `ED_maskedit_poll`, `ED_space_clip_tracking_poll`, `ED_operator_uvedit`: editors not
        // ported, so their maps are off.
        "Mask Editing" | "Clip Editor" | "UV Editor" => false,
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(h: &Handlers) -> Vec<String> {
        h.iter().map(|h| format!("{h:?}")).collect()
    }

    /// The 3D view's main region as `view3d_main_region_init` sets it up after
    /// `ed_default_handlers(GIZMO | TOOL | GPENCIL)`.
    #[test]
    fn view3d_main_region_order() {
        let h = names(&region_handlers(st::VIEW3D, rgn::WINDOW));
        assert_eq!(h.first().map(String::as_str), Some("Dropbox(\"View3D\")"));
        let at = |n: &str| h.iter().position(|x| x.contains(&format!("\"{n}\"")));
        assert_eq!(h.get(1).map(String::as_str), Some("Gizmo"));
        assert_eq!(h.get(2).map(String::as_str), Some("Tool(gizmos: true)"));
        assert_eq!(h.get(3).map(String::as_str), Some("Keymap(\"Grease Pencil\", None)"));
        assert!(at("Object Mode") < at("Mesh"));
        assert!(at("Pose") < at("Object Mode"));
        assert!(at("Object Non-modal") < at("Frames"));
        assert!(at("Frames") < at("3D View Generic"));
        assert_eq!(h.last().map(String::as_str), Some("Keymap(\"3D View\", None)"));
        assert_eq!(h.len(), 4 + 31);
    }

    /// Side bars: the interface first, then their panels' and the space's maps.
    #[test]
    fn side_bar_and_header() {
        let h = names(&region_handlers(st::VIEW3D, rgn::UI));
        let want =
            ["Ui", "Dropbox(\"User Interface\")", "Keymap(\"User Interface\", None)", "Keymap(\"Frames\", None)"];
        assert_eq!(h.get(..4), Some(&want.map(String::from)[..]));
        assert_eq!(
            h.get(4..).map(<[String]>::to_vec),
            Some(vec![
                "Keymap(\"View2D Buttons List\", None)".to_owned(),
                "Keymap(\"3D View Generic\", None)".to_owned()
            ])
        );
        let p = names(&region_handlers(st::PROPERTIES, rgn::WINDOW));
        assert_eq!(p.last().map(String::as_str), Some("Keymap(\"Property Editor\", None)"));
        let o = names(&region_handlers(st::OUTLINER, rgn::WINDOW));
        assert!(o.contains(&"Keymap(\"Outliner\", Some(V2dMask))".to_owned()));
        assert!(o.contains(&"Keymap(\"View2D\", None)".to_owned()));
        assert!(names(&area_handlers(st::VIEW3D)).is_empty());
    }

    #[test]
    fn mode_polls() {
        let object = ModeState { object_type: Some(ob_type::MESH), mode: object_mode::OBJECT };
        let edit = ModeState { object_type: Some(ob_type::MESH), mode: object_mode::EDIT };
        assert!(keymap_poll("Object Mode", object) && !keymap_poll("Mesh", object));
        assert!(!keymap_poll("Object Mode", edit) && keymap_poll("Mesh", edit));
        assert!(keymap_poll("3D View", edit) && keymap_poll("Object Mode", ModeState::default()));
    }
}
