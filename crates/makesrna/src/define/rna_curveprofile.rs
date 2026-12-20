// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_curveprofile.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static prop_handle_type_items: &[EnumPropertyItem] = &[
    item(HD_AUTO, "AUTO", ICON_HANDLE_AUTO, "Auto Handle", ""),
    item(HD_VECT, "VECTOR", ICON_HANDLE_VECTOR, "Vector Handle", ""),
    item(HD_FREE, "FREE", ICON_HANDLE_FREE, "Free Handle", ""),
    item(HD_ALIGN, "ALIGN", ICON_HANDLE_ALIGNED, "Aligned Free Handles", ""),
];

fn rna_def_curveprofilepoint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CurveProfilePoint", None);
    brna.def_struct_ui_text(srna, "CurveProfilePoint", "Point of a path used to define a profile");
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Location", "X/Y coordinates of the path point");
    prop = brna.def_property(srna, "handle_type_1", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("h1"));
    brna.def_property_enum_items(prop, prop_handle_type_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_CurveProfilePoint_handle_type_set"), None);
    brna.def_property_ui_text(prop, "First Handle Type", "Path interpolation at this point");
    prop = brna.def_property(srna, "handle_type_2", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("h2"));
    brna.def_property_enum_items(prop, prop_handle_type_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_CurveProfilePoint_handle_type_set"), None);
    brna.def_property_ui_text(prop, "Second Handle Type", "Path interpolation at this point");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PROF_SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Selection state of the path point");
}

fn rna_def_curveprofile_points_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "CurveProfilePoints");
    srna = brna.def_struct("CurveProfilePoints", None);
    brna.def_struct_sdna(srna, "CurveProfile");
    brna.def_struct_ui_text(srna, "Profile Point", "Collection of Profile Points");
    func = brna.def_function(srna, "add", Some("BKE_curveprofile_insert"));
    brna.def_function_ui_description(func, "Add point to the profile");
    parm = brna.def_float(func, "x", 0.0, -f32::MAX, f32::MAX, "X Position", "X Position for new point", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "y", 0.0, -f32::MAX, f32::MAX, "Y Position", "Y Position for new point", -f32::MAX, f32::MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "point", "CurveProfilePoint", "", "New point");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_CurveProfile_remove_point"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Delete point from the profile");
    parm = brna.def_pointer(func, "point", "CurveProfilePoint", "", "Point to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_curveprofile(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    static rna_enum_curveprofile_preset_items: &[EnumPropertyItem] = &[
        item(PROF_PRESET_LINE, "LINE", 0, "Line", "Default"),
        item(PROF_PRESET_SUPPORTS, "SUPPORTS", 0, "Support Loops", "Loops on each side of the profile"),
        item(PROF_PRESET_CORNICE, "CORNICE", 0, "Cornice Molding", ""),
        item(PROF_PRESET_CROWN, "CROWN", 0, "Crown Molding", ""),
        item(PROF_PRESET_STEPS, "STEPS", 0, "Steps", "A number of steps defined by the segments"),
    ];
    srna = brna.def_struct("CurveProfile", None);
    brna.def_struct_ui_text(srna, "CurveProfile", "Profile Path editor used to build a profile path");
    prop = brna.def_property(srna, "preset", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("preset"));
    brna.def_property_enum_items(prop, rna_enum_curveprofile_preset_items);
    brna.def_property_translation_context(prop, Some("Mesh"));
    brna.def_property_ui_text(prop, "Preset", "");
    prop = brna.def_property(srna, "use_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PROF_USE_CLIP as i64);
    brna.def_property_ui_text(prop, "Clip", "Force the path view to fit a defined boundary");
    brna.def_property_boolean_funcs(prop, None, Some("rna_CurveProfile_clip_set"));
    prop = brna.def_property(srna, "use_sample_straight_edges", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PROF_SAMPLE_STRAIGHT_EDGES as i64);
    brna.def_property_ui_text(prop, "Sample Straight Edges", "Sample edges with vector handles");
    brna.def_property_boolean_funcs(prop, None, Some("rna_CurveProfile_sample_straight_set"));
    prop = brna.def_property(srna, "use_sample_even_lengths", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PROF_SAMPLE_EVEN_LENGTHS as i64);
    brna.def_property_ui_text(prop, "Sample Even Lengths", "Sample edges with even lengths");
    brna.def_property_boolean_funcs(prop, None, Some("rna_CurveProfile_sample_even_set"));
    func = brna.def_function(srna, "update", Some("rna_CurveProfile_update"));
    brna.def_function_ui_description(func, "Refresh internal data, remove doubles and clip points");
    func = brna.def_function(srna, "reset_view", Some("BKE_curveprofile_reset_view"));
    brna.def_function_ui_description(func, "Reset the curve profile grid to its clipping size");
    func = brna.def_function(srna, "initialize", Some("rna_CurveProfile_initialize"));
    parm = brna.def_int(func, "totsegments", 1, 1, 1000, "", "The number of segment values to initialize the segments table with", 1, 100);
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_function_ui_description(func, "Set the number of display segments and fill tables");
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("path"), Some("path_len"));
    brna.def_property_struct_type(prop, "CurveProfilePoint");
    brna.def_property_ui_text(prop, "Points", "Profile control points");
    rna_def_curveprofile_points_api(brna, prop);
    prop = brna.def_property(srna, "segments", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("segments"), Some("segments_len"));
    brna.def_property_struct_type(prop, "CurveProfilePoint");
    brna.def_property_ui_text(prop, "Segments", "Segments sampled from control points");
    func = brna.def_function(srna, "evaluate", Some("rna_CurveProfile_evaluate"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Evaluate the at the given portion of the path length");
    parm = brna.def_float(func, "length_portion", 0.0, 0.0, 1.0, "Length Portion", "Portion of the path length to travel before evaluation", 0.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_vector(func, "location", 2, NO_FLOATS, -100.0, 100.0, "Location", "The location at the given portion of the profile", -100.0, 100.0);
    brna.def_function_output(func, parm);
}

pub fn def_profile(brna: &mut BlenderRna) {
    rna_def_curveprofilepoint(brna);
    rna_def_curveprofile(brna);
}
