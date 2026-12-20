// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_animviz.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_motionpath_bake_location_items: &[EnumPropertyItem] = &[
    item(MOTIONPATH_BAKE_HEADS, "HEADS", 0, "Heads", "Calculate bone paths from heads"),
    item(0, "TAILS", 0, "Tails", "Calculate bone paths from tails"),
];

pub static rna_enum_motionpath_display_type_items: &[EnumPropertyItem] = &[
    item(MOTIONPATH_TYPE_ACFRA, "CURRENT_FRAME", 0, "Around Frame", "Display Paths of poses within a fixed number of frames around the current frame"),
    item(MOTIONPATH_TYPE_RANGE, "RANGE", 0, "In Range", "Display Paths of poses within specified range"),
];

pub static rna_enum_motionpath_range_items: &[EnumPropertyItem] = &[
    item(MOTIONPATH_RANGE_KEYS_ALL, "KEYS_ALL", 0, "All Keys", "From the first keyframe to the last"),
    item(MOTIONPATH_RANGE_KEYS_SELECTED, "KEYS_SELECTED", 0, "Selected Keys", "From the first selected keyframe to the last"),
    item(MOTIONPATH_RANGE_SCENE, "SCENE", 0, "Scene Frame Range", "The entire Scene / Preview range"),
    item(MOTIONPATH_RANGE_MANUAL, "MANUAL", 0, "Manual Range", "Manually determined frame range"),
];

pub fn rna_def_motionpath_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "motion_path", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mpath"));
    brna.def_property_ui_text(prop, "Motion Path", "Motion Path for this element");
}

fn rna_def_animviz_motionpath_vert(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MotionPathVert", None);
    brna.def_struct_sdna(srna, "bMotionPathVert");
    brna.def_struct_ui_text(srna, "Motion Path Cache Point", "Cached location on path");
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Coordinates", "");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOTIONPATH_VERT_SEL as i64);
    brna.def_property_ui_text(prop, "Select", "Path point is selected for editing");
}

fn rna_def_animviz_motion_path(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MotionPath", None);
    brna.def_struct_sdna(srna, "bMotionPath");
    brna.def_struct_ui_text(srna, "Motion Path", "Cache of the world-space positions of an element over a frame range");
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("points"), Some("length"));
    brna.def_property_struct_type(prop, "MotionPathVert");
    brna.def_property_ui_text(prop, "Motion Path Points", "Cached positions per frame");
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("start_frame"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Start Frame", "Starting frame of the stored range");
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("end_frame"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "End Frame", "End frame of the stored range");
    prop = brna.def_property(srna, "length", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Length", "Number of frames cached");
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color Pre", "Custom color for motion path before the current frame");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "color_post", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color Post", "Custom color for motion path after the current frame");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "line_thickness", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("line_thickness"));
    brna.def_property_range(prop, 1.0, 6.0);
    brna.def_property_ui_text(prop, "Line Thickness", "Line thickness for motion path");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "use_bone_head", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOTIONPATH_FLAG_BHEAD as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Use Bone Heads", "For PoseBone paths, use the bone head location when calculating this path");
    prop = brna.def_property(srna, "is_modified", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOTIONPATH_FLAG_EDIT as i64);
    brna.def_property_ui_text(prop, "Edit Path", "Path is being edited");
    prop = brna.def_property(srna, "use_custom_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOTIONPATH_FLAG_CUSTOM as i64);
    brna.def_property_ui_text(prop, "Custom Colors", "Use custom color for this motion path");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "lines", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MOTIONPATH_FLAG_LINES as i64);
    brna.def_property_ui_text(prop, "Lines", "Use straight lines between keyframe points");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
}

fn rna_def_animviz_paths(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AnimVizMotionPaths", None);
    brna.def_struct_sdna(srna, "bAnimVizSettings");
    brna.def_struct_nested(srna, "AnimViz");
    brna.def_struct_ui_text(srna, "Motion Path Settings", "Motion Path settings for animation visualization");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("path_type"));
    brna.def_property_enum_items(prop, rna_enum_motionpath_display_type_items);
    brna.def_property_ui_text(prop, "Paths Type", "Type of range to show for Motion Paths");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "range", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("path_range"));
    brna.def_property_enum_items(prop, rna_enum_motionpath_range_items);
    brna.def_property_ui_text(prop, "Paths Range", "Type of range to calculate for Motion Paths");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "bake_location", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("path_bakeflag"));
    brna.def_property_enum_items(prop, rna_enum_motionpath_bake_location_items);
    brna.def_property_ui_text(prop, "Bake Location", "When calculating Bone Paths, use Head or Tips");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "show_frame_numbers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("path_viewflag"), MOTIONPATH_VIEW_FNUMS as i64);
    brna.def_property_ui_text(prop, "Show Frame Numbers", "Show frame numbers on Motion Paths");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "show_keyframe_highlight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("path_viewflag"), MOTIONPATH_VIEW_KFRAS as i64);
    brna.def_property_ui_text(prop, "Highlight Keyframes", "Emphasize position of keyframes on Motion Paths");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "show_keyframe_numbers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("path_viewflag"), MOTIONPATH_VIEW_KFNOS as i64);
    brna.def_property_ui_text(prop, "Show Keyframe Numbers", "Show frame numbers of Keyframes on Motion Paths");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "show_keyframe_action_all", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("path_viewflag"), MOTIONPATH_VIEW_KFACT as i64);
    brna.def_property_ui_text(prop, "All Action Keyframes", "For bone motion paths, search whole Action for keyframes instead of in group with matching name only (is slower)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "frame_step", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("path_step"));
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Frame Step", "Number of frames between paths shown (not for 'On Keyframes' Onion-skinning method)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("path_sf"));
    brna.def_property_int_funcs(prop, None, Some("rna_AnimViz_path_start_frame_set"), None);
    brna.def_property_ui_text(prop, "Start Frame", "Starting frame of range of paths to display/calculate (not for 'Around Frame' Onion-skinning method)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "frame_end", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("path_ef"));
    brna.def_property_int_funcs(prop, None, Some("rna_AnimViz_path_end_frame_set"), None);
    brna.def_property_ui_text(prop, "End Frame", "End frame of range of paths to display/calculate (not for 'Around Frame' Onion-skinning method)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "frame_before", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("path_bc"));
    brna.def_property_range(prop, 1.0, 524287.0);
    brna.def_property_ui_text(prop, "Before Current", "Number of frames to show before the current frame (only for 'Around Frame' Onion-skinning method)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "frame_after", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("path_ac"));
    brna.def_property_range(prop, 1.0, 524287.0);
    brna.def_property_ui_text(prop, "After Current", "Number of frames to show after the current frame (only for 'Around Frame' Onion-skinning method)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW_ANIMVIZ, None);
    prop = brna.def_property(srna, "has_motion_paths", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("path_bakeflag"), MOTIONPATH_BAKE_HAS_PATHS as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Motion Paths", "Are there any bone paths that will need updating (read-only)");
    prop = brna.def_property(srna, "use_camera_space_bake", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("path_bakeflag"), MOTIONPATH_BAKE_CAMERA_SPACE as i64);
    brna.def_property_ui_text(prop, "Bake to active Camera", "Motion path points will be baked into the camera space of the active camera. This means they will only look right when looking through that camera. Switching cameras using markers is not supported.");
    brna.define_lib_overridable(false);
}

pub fn rna_def_animviz_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "animation_visualization", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("avs"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Animation Visualization", "Animation data for this data-block");
}

fn rna_def_animviz(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AnimViz", None);
    brna.def_struct_sdna(srna, "bAnimVizSettings");
    brna.def_struct_ui_text(srna, "Animation Visualization", "Settings for the visualization of motion");
    prop = brna.def_property(srna, "motion_path", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_struct_type(prop, "AnimVizMotionPaths");
    brna.def_property_pointer_funcs(prop, Some("rna_AnimViz_motion_paths_get"), None, None, None);
    brna.def_property_ui_text(prop, "Motion Paths", "Motion Path settings for visualization");
}

pub fn def_animviz(brna: &mut BlenderRna) {
    rna_def_animviz(brna);
    rna_def_animviz_paths(brna);
    rna_def_animviz_motion_path(brna);
    rna_def_animviz_motionpath_vert(brna);
}
