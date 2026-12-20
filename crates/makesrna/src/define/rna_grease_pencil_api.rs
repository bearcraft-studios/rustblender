// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_grease_pencil_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_tree_node_move_type_items: &[EnumPropertyItem] = &[
    item(-1, "DOWN", 0, "Down", ""),
    item(1, "UP", 0, "Up", ""),
];

pub fn api_grease_pencil(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "unit_test_compare", Some("rna_GreasePencil_unit_test_compare"));
    brna.def_pointer(func, "grease_pencil", "GreasePencil", "", "Grease Pencil to compare to");
    brna.def_float_factor(func, "threshold", 7.1525574e-6, 0.0, f32::MAX, "Threshold", "Comparison tolerance threshold", 0.0, f32::MAX);
    parm = brna.def_string(func, "result", Some("nothing"), 64, "Return value", "String description of result of comparison");
    brna.def_function_return(func, parm);
}

pub fn api_grease_pencil_layer_masks(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "add", Some("rna_grease_pencil_layer_mask_add"));
    brna.def_function_ui_description(func, "Add an existing layer as a mask to this layer");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "layer", "GreasePencilLayer", "", "Layer to add as a mask");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "mask", "GreasePencilLayerMask", "", "The mask entry referencing the layer");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_grease_pencil_layer_mask_remove"));
    brna.def_function_ui_description(func, "Remove a mask from the layer");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "mask", "GreasePencilLayerMask", "", "Mask to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
}

pub fn api_grease_pencil_drawing(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "add_strokes", Some("rna_GreasePencilDrawing_add_curves"));
    brna.def_function_ui_description(func, "Add new strokes with provided sizes at the end");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "sizes", 1, NO_INTS, 1, INT_MAX, "Sizes", "The number of points in each stroke", 1, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    func = brna.def_function(srna, "remove_strokes", Some("rna_GreasePencilDrawing_remove_curves"));
    brna.def_function_ui_description(func, "Remove all strokes. If indices are provided, remove only the strokes with the given indices.");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "indices", 1, NO_INTS, 0, INT_MAX, "Indices", "The indices of the strokes to remove", 0, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    func = brna.def_function(srna, "resize_strokes", Some("rna_GreasePencilDrawing_resize_curves"));
    brna.def_function_ui_description(func, "Resize all existing strokes. If indices are provided, resize only the strokes with the given indices. If the new size for a stroke is smaller, the stroke is trimmed. If the new size for a stroke is larger, the new end values are default initialized.");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "sizes", 1, NO_INTS, 1, INT_MAX, "Sizes", "The number of points in each stroke", 1, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    parm = brna.def_int_array(func, "indices", 1, NO_INTS, 0, INT_MAX, "Indices", "The indices of the stroke to resize", 0, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    func = brna.def_function(srna, "reorder_strokes", Some("rna_GreasePencilDrawing_reorder_curves"));
    brna.def_function_ui_description(func, "Reorder the strokes by the new indices.");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "new_indices", 1, NO_INTS, 0, INT_MAX, "New indices", "The new index for each of the strokes", 0, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    func = brna.def_function(srna, "set_types", Some("rna_GreasePencilDrawing_set_types"));
    brna.def_function_ui_description(func, "Set the curve type. If indices are provided, set only the types with the given curve indices.");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    brna.def_enum(func, "type", rna_enum_curves_type_items, CURVE_TYPE_CATMULL_ROM, "Type", "");
    parm = brna.def_int_array(func, "indices", 1, NO_INTS, 0, INT_MAX, "Indices", "The indices of the curves to resize", 0, INT_MAX);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    func = brna.def_function(srna, "tag_positions_changed", Some("rna_GreasePencilDrawing_tag_positions_changed"));
    brna.def_function_ui_description(func, "Indicate that the positions of points in the drawing have changed");
    func = brna.def_function(srna, "vertex_group_assign", Some("rna_GreasePencilDrawing_vertex_group_assign"));
    brna.def_function_ui_description(func, "Assign points to vertex group");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "vgroup_name", Some("Group"), MAX_NAME, "Vertex Group Name", "Name of the vertex group");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int_array(func, "indices_ptr", 1, NO_INTS, 0, 0, "Indices", "The point indices to assign the weight to", 0, 0);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    parm = brna.def_float(func, "weight", 0.0, 0.0, 1.0, "", "Vertex weight", 0.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "vertex_group_remove", Some("rna_GreasePencilDrawing_vertex_group_remove"));
    brna.def_function_ui_description(func, "Remove points from vertex group");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "vgroup_name", Some("Group"), MAX_NAME, "Vertex Group Name", "Name of the vertex group");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int_array(func, "indices_ptr", 1, NO_INTS, 0, 0, "Indices", "The point indices to remove from the vertex group", 0, 0);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    static assign_mode_items: &[EnumPropertyItem] = &[
        item(WEIGHT_REPLACE, "REPLACE", 0, "Replace", "Replace"),
        item(WEIGHT_ADD, "ADD", 0, "Add", "Add"),
        item(WEIGHT_SUBTRACT, "SUBTRACT", 0, "Subtract", "Subtract"),
    ];
    func = brna.def_function(srna, "set_vertex_weights", Some("rna_GreasePencilDrawing_set_vertex_weights"));
    brna.def_function_ui_description(func, "Set the weights of vertices in a grease pencil drawing");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "vertex_group_name", Some("Group"), MAX_NAME, "Vertex Group Name", "Name of the vertex group");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int_array(func, "indices", 1, NO_INTS, 0, 0, "Indices", "The point indices in the vertex group to modify", 0, 0);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    parm = brna.def_float_array(func, "weights", 1, NO_FLOATS, 0.0, 1.0, "Weights", "The weight for each corresponding index in the indices array", 0.0, 0.0);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    parm = brna.def_enum(func, "assign_mode", assign_mode_items, 0, "", "");
}

pub fn api_grease_pencil_frames(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "new", Some("rna_Frames_frame_new"));
    brna.def_function_ui_description(func, "Add a new Grease Pencil frame");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_int(func, "frame_number", 1, MINAFRAME, MAXFRAME, "Frame Number", "The frame on which the drawing appears", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "frame", "GreasePencilFrame", "", "The newly created frame");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Frames_frame_remove"));
    brna.def_function_ui_description(func, "Remove a Grease Pencil frame");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_int(func, "frame_number", 1, MINAFRAME, MAXFRAME, "Frame Number", "The frame number of the frame to remove", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "copy", Some("rna_Frames_frame_copy"));
    brna.def_function_ui_description(func, "Copy a Grease Pencil frame");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_int(func, "from_frame_number", 1, MINAFRAME, MAXFRAME, "Source Frame Number", "The frame number of the source frame", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_frame_number", 2, MINAFRAME, MAXFRAME, "Frame Number of Copy", "The frame number to copy the frame to", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "instance_drawing", false, "Instance Drawing", "Let the copied frame use the same drawing as the source");
    parm = brna.def_pointer(func, "copy", "GreasePencilFrame", "", "The newly copied frame");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "move", Some("rna_Frames_frame_move"));
    brna.def_function_ui_description(func, "Move a Grease Pencil frame");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_int(func, "from_frame_number", 1, MINAFRAME, MAXFRAME, "Source Frame Number", "The frame number of the source frame", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_frame_number", 2, MINAFRAME, MAXFRAME, "Target Frame Number", "The frame number to move the frame to", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "moved", "GreasePencilFrame", "", "The moved frame");
    brna.def_function_return(func, parm);
}

pub fn api_grease_pencil_layer(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "get_frame_at", Some("rna_GreasePencilLayer_get_frame_at"));
    brna.def_function_ui_description(func, "Get the frame at given frame number");
    parm = brna.def_int(func, "frame_number", 1, MINAFRAME, MAXFRAME, "Frame Number", "", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "frame", "GreasePencilFrame", "Frame", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "current_frame", Some("rna_GreasePencilLayer_current_frame"));
    brna.def_function_ui_description(func, "The Grease Pencil frame at the current scene time on this layer");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "frame", "GreasePencilFrame", "", "");
    brna.def_function_return(func, parm);
}

pub fn api_grease_pencil_layers(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "new", Some("rna_GreasePencil_layer_new"));
    brna.def_function_ui_description(func, "Add a new Grease Pencil layer");
    parm = brna.def_string(func, "name", Some("GreasePencilLayer"), MAX_NAME, "Name", "Name of the layer");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "set_active", true, "Set Active", "Set the newly created layer as the active layer");
    parm = brna.def_pointer(func, "layer_group", "GreasePencilLayerGroup", "", "The layer group the new layer will be created in (use None for the main stack)");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    parm = brna.def_pointer(func, "layer", "GreasePencilLayer", "", "The newly created layer");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_GreasePencil_layer_remove"));
    brna.def_function_ui_description(func, "Remove a Grease Pencil layer");
    parm = brna.def_pointer(func, "layer", "GreasePencilLayer", "", "The layer to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "move", Some("rna_GreasePencil_layer_move"));
    brna.def_function_ui_description(func, "Move a Grease Pencil layer in the layer group or main stack");
    parm = brna.def_pointer(func, "layer", "GreasePencilLayer", "", "The layer to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    parm = brna.def_enum(func, "type", rna_enum_tree_node_move_type_items, 1, "", "Direction of movement");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "move_top", Some("rna_GreasePencil_layer_move_top"));
    brna.def_function_ui_description(func, "Move a Grease Pencil layer to the top of the layer group or main stack");
    parm = brna.def_pointer(func, "layer", "GreasePencilLayer", "", "The layer to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "move_bottom", Some("rna_GreasePencil_layer_move_bottom"));
    brna.def_function_ui_description(func, "Move a Grease Pencil layer to the bottom of the layer group or main stack");
    parm = brna.def_pointer(func, "layer", "GreasePencilLayer", "", "The layer to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "move_to_layer_group", Some("rna_GreasePencil_layer_move_to_layer_group"));
    brna.def_function_ui_description(func, "Move a Grease Pencil layer into a layer group");
    parm = brna.def_pointer(func, "layer", "GreasePencilLayer", "", "The layer to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    parm = brna.def_pointer(func, "layer_group", "GreasePencilLayerGroup", "", "The layer group the layer will be moved into (use None for the main stack)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

pub fn api_grease_pencil_layer_groups(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "new", Some("rna_GreasePencil_layer_group_new"));
    brna.def_function_ui_description(func, "Add a new Grease Pencil layer group");
    parm = brna.def_string(func, "name", Some("GreasePencilLayerGroup"), MAX_NAME, "Name", "Name of the layer group");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "parent_group", "GreasePencilLayerGroup", "", "The parent layer group the new group will be created in (use None for the main stack)");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    parm = brna.def_pointer(func, "layer_group", "GreasePencilLayerGroup", "", "The newly created layer group");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_GreasePencil_layer_group_remove"));
    brna.def_function_ui_description(func, "Remove a new Grease Pencil layer group");
    parm = brna.def_pointer(func, "layer_group", "GreasePencilLayerGroup", "", "The layer group to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    parm = brna.def_boolean(func, "keep_children", false, "", "Keep the children nodes of the group and only delete the group itself");
    func = brna.def_function(srna, "move", Some("rna_GreasePencil_layer_group_move"));
    brna.def_function_ui_description(func, "Move a layer group in the parent layer group or main stack");
    parm = brna.def_pointer(func, "layer_group", "GreasePencilLayerGroup", "", "The layer group to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    parm = brna.def_enum(func, "type", rna_enum_tree_node_move_type_items, 1, "", "Direction of movement");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "move_top", Some("rna_GreasePencil_layer_group_move_top"));
    brna.def_function_ui_description(func, "Move a layer group to the top of the parent layer group or main stack");
    parm = brna.def_pointer(func, "layer_group", "GreasePencilLayerGroup", "", "The layer group to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "move_bottom", Some("rna_GreasePencil_layer_group_move_bottom"));
    brna.def_function_ui_description(func, "Move a layer group to the bottom of the parent layer group or main stack");
    parm = brna.def_pointer(func, "layer_group", "GreasePencilLayerGroup", "", "The layer group to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "move_to_layer_group", Some("rna_GreasePencil_layer_group_move_to_layer_group"));
    brna.def_function_ui_description(func, "Move a layer group into a parent layer group");
    parm = brna.def_pointer(func, "layer_group", "GreasePencilLayerGroup", "", "The layer group to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    parm = brna.def_pointer(func, "parent_group", "GreasePencilLayerGroup", "", "The parent layer group the layer group will be moved into (use None for the main stack)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}
