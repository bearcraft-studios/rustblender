// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_curves_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_curves(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "add_curves", Some("rna_Curves_add_curves"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "sizes", 1, NO_INTS, 0, INT_MAX, "Sizes", "The number of points in each curve", 1, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    func = brna.def_function(srna, "remove_curves", Some("rna_Curves_remove_curves"));
    brna.def_function_ui_description(func, "Remove all curves. If indices are provided, remove only the curves with the given indices.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "indices", 1, NO_INTS, 0, INT_MAX, "Indices", "The indices of the curves to remove", 0, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    func = brna.def_function(srna, "resize_curves", Some("rna_Curves_resize_curves"));
    brna.def_function_ui_description(func, "Resize all existing curves. If indices are provided, resize only the curves with the given indices. If the new size for a curve is smaller, the curve is trimmed. If the new size for a curve is larger, the new end values are default initialized.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "sizes", 1, NO_INTS, 1, INT_MAX, "Sizes", "The number of points in each curve", 1, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    parm = brna.def_int_array(func, "indices", 1, NO_INTS, 0, INT_MAX, "Indices", "The indices of the curves to resize", 0, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    func = brna.def_function(srna, "reorder_curves", Some("rna_Curves_reorder_curves"));
    brna.def_function_ui_description(func, "Reorder the curves by the new indices.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int_array(func, "new_indices", 1, NO_INTS, 0, INT_MAX, "New indices", "The new index for each of the curves", 0, 10000);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    func = brna.def_function(srna, "set_types", Some("rna_Curves_set_types"));
    brna.def_function_ui_description(func, "Set the curve type. If indices are provided, set only the types with the given curve indices.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_enum(func, "type", rna_enum_curves_type_items, CURVE_TYPE_CATMULL_ROM, "Type", "");
    parm = brna.def_int_array(func, "indices", 1, NO_INTS, 0, INT_MAX, "Indices", "The indices of the curves to resize", 0, INT_MAX);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    func = brna.def_function(srna, "unit_test_compare", Some("rna_Curves_unit_test_compare"));
    brna.def_pointer(func, "curves", "Curves", "", "Curves to compare to");
    brna.def_float_factor(func, "threshold", 7.1525574e-6, 0.0, f32::MAX, "Threshold", "Comparison tolerance threshold", 0.0, f32::MAX);
    parm = brna.def_string(func, "result", Some("nothing"), 64, "Return value", "String description of result of comparison");
    brna.def_function_return(func, parm);
}
