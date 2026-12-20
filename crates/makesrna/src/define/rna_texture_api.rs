// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_texture_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_texture(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "evaluate", Some("texture_evaluate"));
    brna.def_function_ui_description(func, "Evaluate the texture at the given coordinate and returns the result");
    parm = brna.def_float_vector(func, "value", 3, NO_FLOATS, -f32::MAX, f32::MAX, "The coordinates (x,y,z) of the texture, in case of a 3D texture, the z value is the slice of the texture that is evaluated. For 2D textures such as images, the z value is ignored.", "", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_vector(func, "result", 4, NO_FLOATS, -f32::MAX, f32::MAX, "The result of the texture where (x,y,z,w) are (red, green, blue, intensity). For grayscale textures, often intensity only will be used.", "", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
}
