// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_curve_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_curve(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "transform", Some("rna_Curve_transform"));
    brna.def_function_ui_description(func, "Transform curve by a matrix");
    parm = brna.def_float_matrix(func, "matrix", 4, 4, NO_FLOATS, 0.0, 0.0, "", "Matrix", 0.0, 0.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "shape_keys", false, "", "Transform Shape Keys");
    func = brna.def_function(srna, "validate_material_indices", Some("BKE_curve_material_index_validate"));
    brna.def_function_ui_description(func, "Validate material indices of splines or letters, return True when the curve has had invalid indices corrected (to default 0)");
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    brna.def_function(srna, "update_gpu_tag", Some("rna_Curve_update_gpu_tag"));
}

pub fn api_curve_nurb(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "calc_length", Some("rna_Nurb_calc_length"));
    brna.def_function_ui_description(func, "Calculate spline length");
    brna.def_int(func, "resolution", 0, 0, 1024, "Resolution", "Spline resolution to be used, 0 defaults to the resolution_u", 0, 64);
    parm = brna.def_float_distance(func, "length", 0.0, 0.0, f32::MAX, "Length", "Length of the polygonally approximated spline", 0.0, f32::MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "valid_message", Some("rna_Nurb_valid_message"));
    brna.def_function_ui_description(func, "Return the message");
    parm = brna.def_int(func, "direction", 0, 0, 1, "Direction", "The direction where 0-1 maps to U-V", 0, 1);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "result", Some("nothing"), 64, "Return value", "The message or an empty string when there is no error");
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_OUTPUT);
    brna.def_property_clear_flag(parm, PROP_NEVER_NULL);
}
