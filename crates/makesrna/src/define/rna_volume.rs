// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_volume.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_volume_grid_data_type_items: &[EnumPropertyItem] = &[
    item(VOLUME_GRID_BOOLEAN, "BOOLEAN", 0, "Boolean", "Boolean"),
    item(VOLUME_GRID_FLOAT, "FLOAT", 0, "Float", "Single precision float"),
    item(VOLUME_GRID_DOUBLE, "DOUBLE", 0, "Double", "Double precision"),
    item(VOLUME_GRID_INT, "INT", 0, "Integer", "32-bit integer"),
    item(VOLUME_GRID_INT64, "INT64", 0, "Integer 64-bit", "64-bit integer"),
    item(VOLUME_GRID_MASK, "MASK", 0, "Mask", "No data, boolean mask of active voxels"),
    item(VOLUME_GRID_VECTOR_FLOAT, "VECTOR_FLOAT", 0, "Vector", "3D float vector"),
    item(VOLUME_GRID_VECTOR_DOUBLE, "VECTOR_DOUBLE", 0, "Double Vector", "3D double vector"),
    item(VOLUME_GRID_VECTOR_INT, "VECTOR_INT", 0, "Integer Vector", "3D integer vector"),
    item(VOLUME_GRID_POINTS, "POINTS", 0, "Points (Unsupported)", "Points grid, currently unsupported by volume objects"),
    item(VOLUME_GRID_UNKNOWN, "UNKNOWN", 0, "Unknown", "Unsupported data type"),
];

fn rna_def_volume_grid(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VolumeGrid", None);
    brna.def_struct_sdna(srna, "DummyVolumeGridData");
    brna.def_struct_ui_text(srna, "Volume Grid", "3D volume grid");
    brna.def_struct_ui_icon(srna, ICON_VOLUME_DATA);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_VolumeGrid_name_get"), Some("rna_VolumeGrid_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Volume grid name");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_funcs(prop, Some("rna_VolumeGrid_data_type_get"), None, None);
    brna.def_property_enum_items(prop, rna_enum_volume_grid_data_type_items);
    brna.def_property_ui_text(prop, "Data Type", "Data type of voxel values");
    brna.def_property_translation_context(prop, Some("Volume"));
    prop = brna.def_property(srna, "channels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_VolumeGrid_channels_get"), None, None);
    brna.def_property_ui_text(prop, "Channels", "Number of dimensions of the grid data type");
    prop = brna.def_property(srna, "matrix_object", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_float_funcs(prop, Some("rna_VolumeGrid_matrix_object_get"), None, None);
    brna.def_property_ui_text(prop, "Matrix Object", "Transformation matrix from voxel index to object space");
    prop = brna.def_property(srna, "is_loaded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_VolumeGrid_is_loaded_get"), None);
    brna.def_property_ui_text(prop, "Is Loaded", "Grid tree is loaded in memory");
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "load", Some("rna_VolumeGrid_load"));
    brna.def_function_ui_description(func, "Load grid tree from file");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_boolean(func, "success", false, "", "True if grid tree was successfully loaded");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "unload", Some("rna_VolumeGrid_unload"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Unload grid tree and voxel data from memory, leaving only metadata");
}

fn rna_def_volume_grids(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "VolumeGrids");
    srna = brna.def_struct("VolumeGrids", None);
    brna.def_struct_sdna(srna, "Volume");
    brna.def_struct_ui_text(srna, "Volume Grids", "3D volume grids");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_VolumeGrids_active_index_get"), Some("rna_VolumeGrids_active_index_set"), Some("rna_VolumeGrids_active_index_range"));
    brna.def_property_ui_text(prop, "Active Grid Index", "Index of active volume grid");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    prop = brna.def_property(srna, "error_message", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_VolumeGrids_error_message_get"), Some("rna_VolumeGrids_error_message_length"), None);
    brna.def_property_ui_text(prop, "Error Message", "If loading grids failed, error message with details");
    prop = brna.def_property(srna, "is_loaded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_VolumeGrids_is_loaded_get"), None);
    brna.def_property_ui_text(prop, "Is Loaded", "List of grids and metadata are loaded in memory");
    prop = brna.def_property(srna, "frame", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("runtime->frame"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Frame", "Frame number that volume grids will be loaded at, based on scene time and volume parameters");
    prop = brna.def_property(srna, "frame_filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_VolumeGrids_frame_filepath_get"), Some("rna_VolumeGrids_frame_filepath_length"), None);
    brna.def_property_ui_text(prop, "Frame File Path", "Volume file used for loading the volume at the current frame. Empty if the volume has not be loaded or the frame only exists in memory.");
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "load", Some("rna_Volume_load"));
    brna.def_function_ui_description(func, "Load list of grids and metadata from file");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_boolean(func, "success", false, "", "True if grid list was successfully loaded");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "unload", Some("BKE_volume_unload"));
    brna.def_function_ui_description(func, "Unload all grid and voxel data from memory");
    func = brna.def_function(srna, "save", Some("rna_Volume_save"));
    brna.def_function_ui_description(func, "Save grids and metadata to file");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_string_file_path(func, "filepath", None, 0, "", "File path to save to");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "success", false, "", "True if grid list was successfully loaded");
    brna.def_function_return(func, parm);
}

fn rna_def_volume_display(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VolumeDisplay", None);
    brna.def_struct_ui_text(srna, "Volume Display", "Volume object display settings for 3D viewport");
    brna.def_struct_sdna(srna, "VolumeDisplay");
    brna.def_struct_path_func(srna, Some("rna_VolumeDisplay_path"));
    prop = brna.def_property(srna, "density", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1e-05, FLT_MAX);
    brna.def_property_ui_range(prop, 0.1, 100.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Density", "Thickness of volume display in the viewport");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    static wireframe_type_items: &[EnumPropertyItem] = &[
        item(VOLUME_WIREFRAME_NONE, "NONE", 0, "None", "Don't display volume in wireframe mode"),
        item(VOLUME_WIREFRAME_BOUNDS, "BOUNDS", 0, "Bounds", "Display single bounding box for the entire grid"),
        item(VOLUME_WIREFRAME_BOXES, "BOXES", 0, "Boxes", "Display bounding boxes for nodes in the volume tree"),
        item(VOLUME_WIREFRAME_POINTS, "POINTS", 0, "Points", "Display points for nodes in the volume tree"),
    ];
    static wireframe_detail_items: &[EnumPropertyItem] = &[
        item(VOLUME_WIREFRAME_COARSE, "COARSE", 0, "Coarse", "Display one box or point for each intermediate tree node"),
        item(VOLUME_WIREFRAME_FINE, "FINE", 0, "Fine", "Display box for each leaf node containing 8×8 voxels"),
    ];
    static interpolation_method_items: &[EnumPropertyItem] = &[
        item(VOLUME_DISPLAY_INTERP_LINEAR, "LINEAR", 0, "Linear", "Good smoothness and speed"),
        item(VOLUME_DISPLAY_INTERP_CUBIC, "CUBIC", 0, "Cubic", "Smoothed high quality interpolation, but slower"),
        item(VOLUME_DISPLAY_INTERP_CLOSEST, "CLOSEST", 0, "Closest", "No interpolation"),
    ];
    static axis_slice_position_items: &[EnumPropertyItem] = &[
        item(VOLUME_SLICE_AXIS_AUTO, "AUTO", 0, "Auto", "Adjust slice direction according to the view direction"),
        item(VOLUME_SLICE_AXIS_X, "X", 0, "X", "Slice along the X axis"),
        item(VOLUME_SLICE_AXIS_Y, "Y", 0, "Y", "Slice along the Y axis"),
        item(VOLUME_SLICE_AXIS_Z, "Z", 0, "Z", "Slice along the Z axis"),
    ];
    prop = brna.def_property(srna, "wireframe_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, wireframe_type_items);
    brna.def_property_ui_text(prop, "Wireframe", "Type of wireframe display");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    prop = brna.def_property(srna, "wireframe_detail", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, wireframe_detail_items);
    brna.def_property_ui_text(prop, "Wireframe Detail", "Amount of detail for wireframe display");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    prop = brna.def_property(srna, "interpolation_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, interpolation_method_items);
    brna.def_property_ui_text(prop, "Interpolation", "Interpolation method to use for volumes in solid mode");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    prop = brna.def_property(srna, "use_slice", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("axis_slice_method"), VOLUME_AXIS_SLICE_SINGLE as i64);
    brna.def_property_ui_text(prop, "Slice", "Perform a single slice of the domain object");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    prop = brna.def_property(srna, "slice_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, axis_slice_position_items);
    brna.def_property_ui_text(prop, "Axis", "");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    prop = brna.def_property(srna, "slice_depth", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Position", "Position of the slice");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
}

fn rna_def_volume_render(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VolumeRender", None);
    brna.def_struct_ui_text(srna, "Volume Render", "Volume object render settings");
    brna.def_struct_sdna(srna, "VolumeRender");
    brna.def_struct_path_func(srna, Some("rna_VolumeRender_path"));
    static precision_items: &[EnumPropertyItem] = &[
        item(VOLUME_PRECISION_FULL, "FULL", 0, "Full", "Use 32-bit floating-point numbers for all data"),
        item(VOLUME_PRECISION_HALF, "HALF", 0, "Half", "Use 16-bit floating-point numbers for all data"),
        item(VOLUME_PRECISION_VARIABLE, "VARIABLE", 0, "Variable", "Use variable bit quantization"),
    ];
    prop = brna.def_property(srna, "precision", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, precision_items);
    brna.def_property_ui_text(prop, "Precision", "Specify volume data precision. Lower values reduce memory consumption at the cost of detail.");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    static space_items: &[EnumPropertyItem] = &[
        item(VOLUME_SPACE_OBJECT, "OBJECT", 0, "Object", "Keep volume opacity and detail the same regardless of object scale"),
        item(VOLUME_SPACE_WORLD, "WORLD", 0, "World", "Specify volume step size and density in world space"),
    ];
    prop = brna.def_property(srna, "space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, space_items);
    brna.def_property_ui_text(prop, "Space", "Specify volume density and step size in object or world space");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    prop = brna.def_property(srna, "step_size", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Step Size", "Distance between volume samples. Lower values render more detail at the cost of performance. If set to zero, the step size is automatically determined based on voxel size.");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
    prop = brna.def_property(srna, "clipping", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("clipping"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Clipping", "Value under which voxels are considered empty space to optimize rendering");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_display"));
}

fn rna_def_volume(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Volume", Some("ID"));
    brna.def_struct_ui_text(srna, "Volume", "Volume data-block for 3D volume grids");
    brna.def_struct_ui_icon(srna, ICON_VOLUME_DATA);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "File Path", "Volume file used by this Volume data-block");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_filepath"));
    prop = brna.def_property(srna, "packed_file", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("packedfile"));
    brna.def_property_ui_text(prop, "Packed File", "");
    prop = brna.def_property(srna, "is_sequence", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Sequence", "Whether the cache is separated in a series of files");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_is_sequence"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Start Frame", "Global starting frame of the sequence, assuming first has a #1");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_filepath"));
    prop = brna.def_property(srna, "frame_duration", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Frames", "Number of frames of the sequence to use");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_filepath"));
    prop = brna.def_property(srna, "frame_offset", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Offset", "Offset the number of the frame to use in the animation");
    brna.def_property_update(prop, 0, Some("rna_Volume_update_filepath"));
    static sequence_mode_items: &[EnumPropertyItem] = &[
        item(VOLUME_SEQUENCE_CLIP, "CLIP", 0, "Clip", "Hide frames outside the specified frame range"),
        item(VOLUME_SEQUENCE_EXTEND, "EXTEND", 0, "Extend", "Repeat the start frame before, and the end frame after the frame range"),
        item(VOLUME_SEQUENCE_REPEAT, "REPEAT", 0, "Repeat", "Cycle the frames in the sequence"),
        item(VOLUME_SEQUENCE_PING_PONG, "PING_PONG", 0, "Ping-Pong", "Repeat the frames, reversing the playback direction every other cycle"),
    ];
    prop = brna.def_property(srna, "sequence_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, sequence_mode_items);
    brna.def_property_ui_text(prop, "Sequence Mode", "Sequence playback mode");
    brna.def_property_translation_context(prop, Some("Volume"));
    brna.def_property_update(prop, 0, Some("rna_Volume_update_filepath"));
    prop = brna.def_property(srna, "grids", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "VolumeGrid");
    brna.def_property_ui_text(prop, "Grids", "3D volume grids");
    brna.def_property_collection_funcs(prop, Some("rna_Volume_grids_begin"), Some("rna_Volume_grids_next"), Some("rna_Volume_grids_end"), Some("rna_Volume_grids_get"), Some("rna_Volume_grids_length"), None, None, None);
    rna_def_volume_grids(brna, prop);
    prop = brna.def_property(srna, "materials", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("mat"), Some("totcol"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_ui_text(prop, "Materials", "");
    brna.def_property_srna(prop, "IDMaterials");
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, None, Some("rna_IDMaterials_assign_int"));
    prop = brna.def_property(srna, "display", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("display"));
    brna.def_property_struct_type(prop, "VolumeDisplay");
    brna.def_property_ui_text(prop, "Display", "Volume display settings for 3D viewport");
    prop = brna.def_property(srna, "render", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("render"));
    brna.def_property_struct_type(prop, "VolumeRender");
    brna.def_property_ui_text(prop, "Render", "Volume render settings for 3D viewport");
    prop = brna.def_property(srna, "velocity_grid", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("velocity_grid"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_Volume_velocity_grid_set"));
    brna.def_property_ui_text(prop, "Velocity Grid", "Name of the velocity field, or the base name if the velocity is split into multiple grids");
    prop = brna.def_property(srna, "velocity_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("velocity_unit"));
    brna.def_property_enum_items(prop, rna_enum_velocity_unit_items);
    brna.def_property_ui_text(prop, "Velocity Unit", "Define how the velocity vectors are interpreted with regard to time, 'frame' means the delta time is 1 frame, 'second' means the delta time is 1 / FPS");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "velocity_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("velocity_scale"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Velocity Scale", "Factor to control the amount of motion blur");
    prop = brna.def_property(srna, "velocity_x_grid", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("runtime->velocity_x_grid"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Velocity X Grid", "Name of the grid for the X axis component of the velocity field if it was split into multiple grids");
    prop = brna.def_property(srna, "velocity_y_grid", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("runtime->velocity_y_grid"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Velocity Y Grid", "Name of the grid for the Y axis component of the velocity field if it was split into multiple grids");
    prop = brna.def_property(srna, "velocity_z_grid", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("runtime->velocity_z_grid"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Velocity Z Grid", "Name of the grid for the Z axis component of the velocity field if it was split into multiple grids");
    rna_def_animdata_common(brna, srna);
}

pub fn def_volume(brna: &mut BlenderRna) {
    rna_def_volume_grid(brna);
    rna_def_volume_display(brna);
    rna_def_volume_render(brna);
    rna_def_volume(brna);
}
