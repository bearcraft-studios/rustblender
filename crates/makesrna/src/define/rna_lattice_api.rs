// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_lattice_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_lattice(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "transform", Some("rna_Lattice_transform"));
    brna.def_function_ui_description(func, "Transform lattice by a matrix");
    parm = brna.def_float_matrix(func, "matrix", 4, 4, NO_FLOATS, 0.0, 0.0, "", "Matrix", 0.0, 0.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "shape_keys", false, "", "Transform Shape Keys");
    brna.def_function(srna, "update_gpu_tag", Some("rna_Lattice_update_gpu_tag"));
    func = brna.def_function(srna, "unit_test_compare", Some("rna_Lattice_unit_test_compare"));
    brna.def_pointer(func, "lattice", "Lattice", "", "Lattice to compare to");
    brna.def_float_factor(func, "threshold", 7.1525574e-6, 0.0, f32::MAX, "Threshold", "Comparison tolerance threshold", 0.0, f32::MAX);
    parm = brna.def_string(func, "result", Some("nothing"), 64, "Return value", "String description of result of comparison");
    brna.def_function_return(func, parm);
}
