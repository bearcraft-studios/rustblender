// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_wm_gizmo_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_gizmo(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "draw_preset_box", Some("rna_gizmo_draw_preset_box"));
    brna.def_function_ui_description(func, "Draw a box");
    parm = brna.def_property(func, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The matrix to transform");
    brna.def_int(func, "select_id", -1, -1, INT_MAX, "ID to use when gizmo is selectable. Use -1 when not selecting.", "", -1, INT_MAX);
    func = brna.def_function(srna, "draw_preset_arrow", Some("rna_gizmo_draw_preset_arrow"));
    brna.def_function_ui_description(func, "Draw a box");
    parm = brna.def_property(func, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The matrix to transform");
    brna.def_enum(func, "axis", rna_enum_object_axis_items, 2, "", "Arrow Orientation");
    brna.def_int(func, "select_id", -1, -1, INT_MAX, "ID to use when gizmo is selectable. Use -1 when not selecting.", "", -1, INT_MAX);
    func = brna.def_function(srna, "draw_preset_circle", Some("rna_gizmo_draw_preset_circle"));
    brna.def_function_ui_description(func, "Draw a box");
    parm = brna.def_property(func, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "The matrix to transform");
    brna.def_enum(func, "axis", rna_enum_object_axis_items, 2, "", "Arrow Orientation");
    brna.def_int(func, "select_id", -1, -1, INT_MAX, "ID to use when gizmo is selectable. Use -1 when not selecting.", "", -1, INT_MAX);
    func = brna.def_function(srna, "target_set_prop", Some("rna_gizmo_target_set_prop"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "");
    parm = brna.def_string(func, "target", None, 0, "", "Target property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take property");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "index", -1, -1, INT_MAX, "", "", -1, INT_MAX);
    func = brna.def_function(srna, "target_set_operator", Some("rna_gizmo_target_set_operator"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Operator to run when activating the gizmo (overrides property targets)");
    parm = brna.def_string(func, "operator", None, 0, "", "Target operator");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "index", 0, 0, 255, "Part index", "", 0, 255);
    parm = brna.def_pointer(func, "properties", "OperatorProperties", "", "Operator properties to fill in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "target_is_valid", Some("rna_gizmo_target_is_valid"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "property", None, 0, "", "Property identifier");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_ui_description(func, "");
    parm = brna.def_boolean(func, "result", false, "", "");
    brna.def_function_return(func, parm);
}

pub fn api_gizmogroup(brna: &mut BlenderRna, _: StructId) {
}
