// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_annotations.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_annotation_strokes_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "AnnotationStrokes");
    srna = brna.def_struct("AnnotationStrokes", None);
    brna.def_struct_sdna(srna, "bGPDframe");
    brna.def_struct_ui_text(srna, "Annotation Strokes", "Collection of annotation strokes");
    func = brna.def_function(srna, "new", Some("rna_annotation_stroke_new"));
    brna.def_function_ui_description(func, "Add a new annotation stroke");
    parm = brna.def_pointer(func, "stroke", "AnnotationStroke", "", "The newly created stroke");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_annotation_stroke_remove"));
    brna.def_function_ui_description(func, "Remove an annotation stroke");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "stroke", "AnnotationStroke", "", "The stroke to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_annotation_stroke_points_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "AnnotationStrokePoints");
    srna = brna.def_struct("AnnotationStrokePoints", None);
    brna.def_struct_sdna(srna, "bGPDstroke");
    brna.def_struct_ui_text(srna, "Annotation Stroke Points", "Collection of annotation stroke points");
    func = brna.def_function(srna, "add", Some("rna_annotation_stroke_point_add"));
    brna.def_function_ui_description(func, "Add point(s) to the stroke");
    parm = brna.def_int(func, "count", 1, 1, INT_MAX, "Count", "Number of points to add", 1, 100);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_float(func, "pressure", 1.0, 0.0, f32::MAX, "Pressure", "Pressure/radius for new points", 0.0, 10.0);
    brna.def_float(func, "strength", 1.0, 0.0, 1.0, "Strength", "Color strength/opacity for new points", 0.0, 1.0);
    func = brna.def_function(srna, "remove", Some("rna_annotation_stroke_point_remove"));
    brna.def_function_ui_description(func, "Remove a point from the stroke");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "index", 0, 0, INT_MAX, "Index", "Index of point to remove", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_annotation_stroke_point(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AnnotationStrokePoint", None);
    brna.def_struct_sdna(srna, "bGPDspoint");
    brna.def_struct_ui_text(srna, "Annotation Stroke Point", "Data point for freehand stroke curve");
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Coordinates", "");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
}

fn rna_def_annotation_stroke(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AnnotationStroke", None);
    brna.def_struct_sdna(srna, "bGPDstroke");
    brna.def_struct_ui_text(srna, "Annotation Stroke", "Freehand curve defining part of a sketch");
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("points"), Some("totpoints"));
    brna.def_property_struct_type(prop, "AnnotationStrokePoint");
    brna.def_property_ui_text(prop, "Stroke Points", "Stroke data points");
    rna_def_annotation_stroke_points_api(brna, prop);
    static stroke_display_mode_items: &[EnumPropertyItem] = &[
        item(GP_STROKE_3DSPACE, "3DSPACE", 0, "3D Space", "Stroke is in 3D space"),
        item(GP_STROKE_2DSPACE, "2DSPACE", 0, "2D Space", "Stroke is in 2D space, locked to the camera view"),
        item(GP_STROKE_2DIMAGE, "2DIMAGE", 0, "2D Image", "Stroke is in 2D image/UV space"),
    ];
    prop = brna.def_property(srna, "display_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, stroke_display_mode_items);
    brna.def_property_ui_text(prop, "Display Mode", "Coordinate space that stroke is in");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
}

fn rna_def_annotation_frame(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AnnotationFrame", None);
    brna.def_struct_sdna(srna, "bGPDframe");
    brna.def_struct_ui_text(srna, "Annotation Frame", "Collection of related sketches on a particular frame");
    prop = brna.def_property(srna, "strokes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("strokes"), None);
    brna.def_property_struct_type(prop, "AnnotationStroke");
    brna.def_property_ui_text(prop, "Strokes", "Freehand curves defining the sketch on this frame");
    rna_def_annotation_strokes_api(brna, prop);
    prop = brna.def_property(srna, "frame_number", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("framenum"));
    brna.def_property_range(prop, -1048574.0, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Frame Number", "The frame on which this sketch appears");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_FRAME_SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Frame is selected for editing in the Dope Sheet");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
}

fn rna_def_annotation_frames_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "AnnotationFrames");
    srna = brna.def_struct("AnnotationFrames", None);
    brna.def_struct_sdna(srna, "bGPDlayer");
    brna.def_struct_ui_text(srna, "Annotation Frames", "Collection of annotation frames");
    func = brna.def_function(srna, "new", Some("rna_annotation_frame_new"));
    brna.def_function_ui_description(func, "Add a new annotation frame");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "frame_number", 1, MINAFRAME, MAXFRAME, "Frame Number", "The frame on which this sketch appears", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "active", false, "Active", "");
    parm = brna.def_pointer(func, "frame", "AnnotationFrame", "", "The newly created frame");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_annotation_frame_remove"));
    brna.def_function_ui_description(func, "Remove an annotation frame");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "frame", "AnnotationFrame", "Frame", "The frame to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "copy", Some("rna_annotation_frame_copy"));
    brna.def_function_ui_description(func, "Copy an annotation frame");
    parm = brna.def_pointer(func, "source", "AnnotationFrame", "Source", "The source frame");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "copy", "AnnotationFrame", "", "The newly copied frame");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
}

fn rna_def_annotation_layer(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AnnotationLayer", None);
    brna.def_struct_sdna(srna, "bGPDlayer");
    brna.def_struct_ui_text(srna, "Annotation Layer", "Collection of related sketches");
    brna.def_struct_path_func(srna, Some("rna_annotation_layer_path"));
    prop = brna.def_property(srna, "info", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Info", "Layer name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_annotation_layer_info_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA | NA_RENAME, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "frames", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("frames"), None);
    brna.def_property_struct_type(prop, "AnnotationFrame");
    brna.def_property_ui_text(prop, "Frames", "Sketches for this layer on different frames");
    rna_def_annotation_frames_api(brna, prop);
    prop = brna.def_property(srna, "active_frame", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("actframe"));
    brna.def_property_ui_text(prop, "Active Frame", "Frame currently being displayed for this layer");
    brna.def_property_editable_func(prop, Some("rna_annotation_layer_active_frame_editable"));
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "annotation_opacity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Opacity", "Annotation Layer Opacity");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Color", "Color for all strokes in this layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "thickness", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("thickness"));
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Thickness", "Thickness of annotation strokes");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "use_annotation_onion_skinning", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("onion_flag"), GP_LAYER_ONIONSKIN as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Onion Skinning", "Display annotation onion skins before and after the current frame");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "annotation_onion_before_range", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("gstep"));
    brna.def_property_range(prop, -1.0, 120.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Frames Before", "Maximum number of frames to show before current frame");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "annotation_onion_after_range", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("gstep_next"));
    brna.def_property_range(prop, -1.0, 120.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Frames After", "Maximum number of frames to show after current frame");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "annotation_onion_before_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gcolor_prev"));
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Before Color", "Base color for ghosts before the active frame");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "annotation_onion_after_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gcolor_next"));
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "After Color", "Base color for ghosts after the active frame");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "annotation_onion_use_custom_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("onion_flag"), GP_LAYER_ONIONSKIN_CUSTOM_COLOR as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Custom Onion Skin Colors", "Use custom colors for onion skinning instead of the theme");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "annotation_hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_HIDE as i64);
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Hide", "Set annotation Visibility");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_LOCKED as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "Locked", "Protect layer from further editing and/or frame changes");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "lock_frame", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_FRAMELOCK as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Frame Locked", "Lock current frame displayed by layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "is_ruler", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_IS_RULER as i64);
    brna.def_property_ui_text(prop, "Ruler", "This is a special ruler layer");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Layer is selected for editing in the Dope Sheet");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA | NA_SELECTED, Some("rna_annotation_update"));
    prop = brna.def_property(srna, "show_in_front", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), GP_LAYER_NO_XRAY as i64);
    brna.def_property_ui_text(prop, "In Front", "Make the layer display in front of objects");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
}

fn rna_def_annotation_layers_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "AnnotationLayers");
    srna = brna.def_struct("AnnotationLayers", None);
    brna.def_struct_sdna(srna, "bGPdata");
    brna.def_struct_ui_text(srna, "Annotation Layers", "Collection of annotation layers");
    func = brna.def_function(srna, "new", Some("rna_annotation_layer_new"));
    brna.def_function_ui_description(func, "Add a new annotation layer");
    parm = brna.def_string(func, "name", Some("Layer"), MAX_NAME, "Name", "Name of the layer");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "set_active", true, "Set Active", "Set the newly created layer to the active layer");
    parm = brna.def_pointer(func, "layer", "AnnotationLayer", "", "The newly created layer");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_annotation_layer_remove"));
    brna.def_function_ui_description(func, "Remove a annotation layer");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "layer", "AnnotationLayer", "", "The layer to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_annotation_active_layer_index_get"), Some("rna_annotation_active_layer_index_set"), Some("rna_annotation_active_layer_index_range"));
    brna.def_property_ui_text(prop, "Active Layer Index", "Index of active annotation layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA | NA_SELECTED, None);
    prop = brna.def_property(srna, "active_note", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, Some("rna_annotation_active_layer_index_get"), Some("rna_annotation_active_layer_index_set"), Some("rna_annotation_active_layer_itemf"));
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_ui_text(prop, "Active Note", "Note/Layer to add annotation strokes to");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_annotation_update"));
}

fn rna_def_annotation_data(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Annotation", Some("ID"));
    brna.def_struct_sdna(srna, "bGPdata");
    brna.def_struct_ui_text(srna, "Annotation", "Freehand annotation sketchbook");
    brna.def_struct_ui_icon(srna, ICON_OUTLINER_DATA_GREASEPENCIL);
    prop = brna.def_property(srna, "layers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("layers"), None);
    brna.def_property_struct_type(prop, "AnnotationLayer");
    brna.def_property_ui_text(prop, "Layers", "");
    rna_def_annotation_layers_api(brna, prop);
    rna_def_animdata_common(brna, srna);
}

pub fn def_annotations(brna: &mut BlenderRna) {
    rna_def_annotation_data(brna);
    rna_def_annotation_layer(brna);
    rna_def_annotation_frame(brna);
    rna_def_annotation_stroke(brna);
    rna_def_annotation_stroke_point(brna);
}
