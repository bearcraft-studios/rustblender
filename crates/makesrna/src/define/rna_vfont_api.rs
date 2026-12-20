// SPDX-FileCopyrightText: 2015 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_vfont_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_vfont(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    func = brna.def_function(srna, "pack", Some("rna_VectorFont_pack"));
    brna.def_function_ui_description(func, "Pack the font into the current blend file");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    func = brna.def_function(srna, "unpack", Some("rna_VectorFont_unpack"));
    brna.def_function_ui_description(func, "Unpack the font to the samples filename");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_enum(func, "method", rna_enum_unpack_method_items, PF_USE_LOCAL, "method", "How to unpack");
}
