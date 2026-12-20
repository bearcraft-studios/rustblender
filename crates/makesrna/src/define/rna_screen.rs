// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_screen.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_region_type_items: &[EnumPropertyItem] = &[
    item(RGN_TYPE_WINDOW, "WINDOW", 0, "Window", ""),
    item(RGN_TYPE_HEADER, "HEADER", 0, "Header", ""),
    item(RGN_TYPE_CHANNELS, "CHANNELS", 0, "Channels", ""),
    item(RGN_TYPE_TEMPORARY, "TEMPORARY", 0, "Temporary", ""),
    item(RGN_TYPE_UI, "UI", 0, "Sidebar", ""),
    item(RGN_TYPE_TOOLS, "TOOLS", 0, "Tools", ""),
    item(RGN_TYPE_TOOL_PROPS, "TOOL_PROPS", 0, "Tool Properties", ""),
    item(RGN_TYPE_ASSET_SHELF, "ASSET_SHELF", 0, "Asset Shelf", ""),
    item(RGN_TYPE_ASSET_SHELF_HEADER, "ASSET_SHELF_HEADER", 0, "Asset Shelf Header", ""),
    item(RGN_TYPE_PREVIEW, "PREVIEW", 0, "Preview", ""),
    item(RGN_TYPE_HUD, "HUD", 0, "Floating Region", ""),
    item(RGN_TYPE_NAV_BAR, "NAVIGATION_BAR", 0, "Navigation Bar", ""),
    item(RGN_TYPE_EXECUTE, "EXECUTE", 0, "Execute Buttons", ""),
    item(RGN_TYPE_FOOTER, "FOOTER", 0, "Footer", ""),
    item(RGN_TYPE_TOOL_HEADER, "TOOL_HEADER", 0, "Tool Header", ""),
    item(RGN_TYPE_XR, "XR", 0, "XR", ""),
    item(RGN_TYPE_SCRUBBING, "SCRUBBING", 0, "Scrubbing", ""),
];

pub static rna_enum_region_panel_category_items: &[EnumPropertyItem] = &[
    item(-1, "UNSUPPORTED", 0, "Not Supported", "This region does not support panel categories"),
];

fn rna_def_area_spaces(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "AreaSpaces");
    srna = brna.def_struct("AreaSpaces", None);
    brna.def_struct_sdna(srna, "ScrArea");
    brna.def_struct_ui_text(srna, "Area Spaces", "Collection of spaces");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("spacedata.first_"));
    brna.def_property_struct_type(prop, "Space");
    brna.def_property_ui_text(prop, "Active Space", "Space currently being displayed in this area");
}

fn rna_def_area_api(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_function(srna, "tag_redraw", Some("ED_area_tag_redraw"));
    func = brna.def_function(srna, "header_text_set", Some("ED_area_status_text"));
    brna.def_function_ui_description(func, "Set the header status text");
    parm = brna.def_string(func, "text", None, 0, "Text", "New string for the header, None clears the text");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_clear_flag(parm, PROP_NEVER_NULL);
}

fn rna_def_area(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Area", None);
    brna.def_struct_ui_text(srna, "Area", "Area in a subdivided screen, containing an editor");
    brna.def_struct_path_func(srna, Some("BKE_screen_path_to_area"));
    brna.def_struct_sdna(srna, "ScrArea");
    prop = brna.def_property(srna, "spaces", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("spacedata"), None);
    brna.def_property_struct_type(prop, "Space");
    brna.def_property_ui_text(prop, "Spaces", "Spaces contained in this area, the first being the active space (NOTE: Useful for example to restore a previously used 3D view space in a certain area to get the old view orientation)");
    rna_def_area_spaces(brna, prop);
    prop = brna.def_property(srna, "regions", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("regionbase"), None);
    brna.def_property_struct_type(prop, "Region");
    brna.def_property_ui_text(prop, "Regions", "Regions this area is subdivided in");
    prop = brna.def_property(srna, "show_menus", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), HEADER_NO_PULLDOWN as i64);
    brna.def_property_ui_text(prop, "Show Menus", "Show menus in the header");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("spacetype"));
    brna.def_property_enum_items(prop, rna_enum_space_type_items);
    brna.def_property_enum_default(prop, SPACE_VIEW3D);
    brna.def_property_enum_funcs(prop, Some("rna_Area_type_get"), Some("rna_Area_type_set"), None);
    brna.def_property_ui_text(prop, "Editor Type", "Current editor type for this area");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Area_type_update"));
    prop = brna.def_property(srna, "ui_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_NULL_items);
    brna.def_property_enum_default(prop, SPACE_VIEW3D << 16);
    brna.def_property_enum_funcs(prop, Some("rna_Area_ui_type_get"), Some("rna_Area_ui_type_set"), Some("rna_Area_ui_type_itemf"));
    brna.def_property_ui_text(prop, "Editor Type", "Current editor type for this area");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Area_ui_type_update"));
    prop = brna.def_property(srna, "x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("totrct.xmin"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "X Position", "The window relative vertical location of the area");
    prop = brna.def_property(srna, "y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("totrct.ymin"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Y Position", "The window relative horizontal location of the area");
    prop = brna.def_property(srna, "width", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("winx"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Width", "Area width");
    prop = brna.def_property(srna, "height", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("winy"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Height", "Area height");
    rna_def_area_api(brna, srna);
}

fn rna_def_view2d_api(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    static view_default: &[f32] = &[0.0, 0.0];
    static region_default: &[i32] = &[0, 0];
    func = brna.def_function(srna, "region_to_view", Some("rna_View2D_region_to_view"));
    brna.def_function_ui_description(func, "Transform region coordinates to 2D view");
    parm = brna.def_float(func, "x", 0.0, -f32::MAX, f32::MAX, "x", "Region x coordinate", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "y", 0.0, -f32::MAX, f32::MAX, "y", "Region y coordinate", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_array(func, "result", 2, view_default, -f32::MAX, f32::MAX, "Result", "View coordinates", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "view_to_region", Some("rna_View2D_view_to_region"));
    brna.def_function_ui_description(func, "Transform 2D view coordinates to region");
    parm = brna.def_float(func, "x", 0.0, -f32::MAX, f32::MAX, "x", "2D View x coordinate", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "y", 0.0, -f32::MAX, f32::MAX, "y", "2D View y coordinate", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "clip", true, "Clip", "Clip coordinates to the visible region");
    parm = brna.def_int_array(func, "result", 2, region_default, INT_MIN, INT_MAX, "Result", "Region coordinates", -10000, 10000);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
}

fn rna_def_view2d(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("View2D", None);
    brna.def_struct_ui_text(srna, "View2D", "Scroll and zoom for a 2D region");
    brna.def_struct_sdna(srna, "View2D");
    rna_def_view2d_api(brna, srna);
}

fn rna_def_region_api(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    brna.def_function(srna, "tag_redraw", Some("ED_region_tag_redraw"));
    func = brna.def_function(srna, "tag_refresh_ui", Some("rna_Region_tag_refresh_ui"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
}

fn rna_def_region(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static alignment_types: &[EnumPropertyItem] = &[
        item(RGN_ALIGN_NONE, "NONE", 0, "None", "Don't use any fixed alignment, fill available space"),
        item(RGN_ALIGN_TOP, "TOP", 0, "Top", ""),
        item(RGN_ALIGN_BOTTOM, "BOTTOM", 0, "Bottom", ""),
        item(RGN_ALIGN_LEFT, "LEFT", 0, "Left", ""),
        item(RGN_ALIGN_RIGHT, "RIGHT", 0, "Right", ""),
        item(RGN_ALIGN_HSPLIT, "HORIZONTAL_SPLIT", 0, "Horizontal Split", ""),
        item(RGN_ALIGN_VSPLIT, "VERTICAL_SPLIT", 0, "Vertical Split", ""),
        item(RGN_ALIGN_FLOAT, "FLOAT", 0, "Float", "Region floats on screen, does not use any fixed alignment"),
        item(RGN_ALIGN_QSPLIT, "QUAD_SPLIT", 0, "Quad Split", "Region is split horizontally and vertically"),
    ];
    srna = brna.def_struct("Region", None);
    brna.def_struct_ui_text(srna, "Region", "Region in a subdivided screen area");
    brna.def_struct_sdna(srna, "ARegion");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("regiontype"));
    brna.def_property_enum_items(prop, rna_enum_region_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Region Type", "Type of this region");
    prop = brna.def_property(srna, "x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("winrct.xmin"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "X Position", "The window relative vertical location of the region");
    prop = brna.def_property(srna, "y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("winrct.ymin"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Y Position", "The window relative horizontal location of the region");
    prop = brna.def_property(srna, "width", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("winx"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Width", "Region width");
    prop = brna.def_property(srna, "height", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("winy"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Height", "Region height");
    prop = brna.def_property(srna, "view2d", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("v2d"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "View2D", "2D view of the region");
    prop = brna.def_property(srna, "alignment", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, alignment_types);
    brna.def_property_enum_funcs(prop, Some("rna_Region_alignment_get"), None, None);
    brna.def_property_ui_text(prop, "Alignment", "Alignment of the region within the area");
    prop = brna.def_property(srna, "data", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Region Data", "Region specific data (the type depends on the region type)");
    brna.def_property_struct_type(prop, "AnyType");
    brna.def_property_pointer_funcs(prop, Some("rna_Region_data_get"), None, None, None);
    prop = brna.def_property(srna, "active_panel_category", PROP_ENUM, PROP_NONE);
    brna.def_property_editable_func(prop, Some("rna_Region_active_panel_category_editable_get"));
    brna.def_property_enum_items(prop, rna_enum_region_panel_category_items);
    brna.def_property_enum_funcs(prop, Some("rna_Region_active_panel_category_get"), Some("rna_Region_active_panel_category_set"), Some("rna_Region_active_panel_category_itemf"));
    brna.def_property_ui_text(prop, "Active Panel Category", "The current active panel category, may be Null if the region does not support this feature (NOTE: these categories are generated at runtime, so list may be empty at initialization, before any drawing took place)");
    prop = brna.def_property(srna, "search_filter", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_Region_search_filter_get"), Some("rna_Region_search_filter_length"), Some("rna_Region_search_filter_set"));
    brna.def_property_editable_func(prop, Some("rna_Region_search_filter_editable"));
    brna.def_property_ui_text(prop, "Display Filter", "Live search filtering string");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_Region_search_filter_update"));
    rna_def_region_api(brna, srna);
}

fn rna_def_screen(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("Screen", Some("ID"));
    brna.def_struct_sdna(srna, "bScreen");
    brna.def_struct_ui_text(srna, "Screen", "Screen data-block, defining the layout of areas in a window");
    brna.def_struct_ui_icon(srna, ICON_WORKSPACE);
    prop = brna.def_property(srna, "areas", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("areabase"), None);
    brna.def_property_struct_type(prop, "Area");
    brna.def_property_ui_text(prop, "Areas", "Areas the screen is subdivided into");
    prop = brna.def_property(srna, "is_animation_playing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Screen_is_animation_playing_get"), None);
    brna.def_property_ui_text(prop, "Animation Playing", "Animation playback is active");
    prop = brna.def_property(srna, "is_scrubbing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Screen_is_scrubbing_get"), None);
    brna.def_property_ui_text(prop, "User is Scrubbing", "True when the user is scrubbing through time");
    prop = brna.def_property(srna, "is_temporary", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_sdna(prop, None, Some("temp"), 1);
    brna.def_property_ui_text(prop, "Temporary", "");
    prop = brna.def_property(srna, "show_fullscreen", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Screen_fullscreen_get"), None);
    brna.def_property_ui_text(prop, "Maximize", "An area is maximized, filling this screen");
    prop = brna.def_property(srna, "show_statusbar", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SCREEN_COLLAPSE_STATUSBAR as i64);
    brna.def_property_ui_text(prop, "Show Status Bar", "Show status bar");
    brna.def_property_update(prop, 0, Some("rna_Screen_bar_update"));
    func = brna.def_function(srna, "statusbar_info", Some("rna_Screen_statusbar_info_get"));
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "statusbar_info", None, 0, "Status Bar Info", "");
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "use_play_top_left_3d_editor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_REGION as i64);
    brna.def_property_ui_text(prop, "Top-Left 3D Editor", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_play_3d_editors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_ALL_3D_WIN as i64);
    brna.def_property_ui_text(prop, "All 3D Viewports", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_follow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), -32768);
    brna.def_property_ui_text(prop, "Follow", "Follow current frame in editors");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_play_animation_editors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_ALL_ANIM_WIN as i64);
    brna.def_property_ui_text(prop, "Animation Editors", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_play_properties_editors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_ALL_BUTS_WIN as i64);
    brna.def_property_ui_text(prop, "Property Editors", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_play_image_editors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_ALL_IMAGE_WIN as i64);
    brna.def_property_ui_text(prop, "Image Editors", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_play_sequence_editors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_SEQ as i64);
    brna.def_property_ui_text(prop, "Sequencer Editors", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_play_node_editors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_NODES as i64);
    brna.def_property_ui_text(prop, "Node Editors", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_play_clip_editors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_CLIPS as i64);
    brna.def_property_ui_text(prop, "Clip Editors", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
    prop = brna.def_property(srna, "use_play_spreadsheet_editors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("redraws_flag"), TIME_SPREADSHEETS as i64);
    brna.def_property_ui_text(prop, "Spreadsheet Editors", "");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TIME, Some("rna_Screen_redraw_update"));
}

pub fn def_screen(brna: &mut BlenderRna) {
    rna_def_screen(brna);
    rna_def_area(brna);
    rna_def_region(brna);
    rna_def_view2d(brna);
}
