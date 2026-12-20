// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_camera_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_camera(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "view_frame", Some("rna_camera_view_frame"));
    brna.def_function_ui_description(func, "Return 4 points for the cameras frame (before object transformation)");
    brna.def_pointer(func, "scene", "Scene", "", "Scene to use for aspect calculation, when omitted 1:1 aspect is used");
    parm = brna.def_float_vector(func, "result_1", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Result", "", -10000.0, 10000.0);
    brna.def_property_flag(parm, PROP_THICK_WRAP);
    brna.def_function_output(func, parm);
    parm = brna.def_float_vector(func, "result_2", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Result", "", -10000.0, 10000.0);
    brna.def_property_flag(parm, PROP_THICK_WRAP);
    brna.def_function_output(func, parm);
    parm = brna.def_float_vector(func, "result_3", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Result", "", -10000.0, 10000.0);
    brna.def_property_flag(parm, PROP_THICK_WRAP);
    brna.def_function_output(func, parm);
    parm = brna.def_float_vector(func, "result_4", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Result", "", -10000.0, 10000.0);
    brna.def_property_flag(parm, PROP_THICK_WRAP);
    brna.def_function_output(func, parm);
}
