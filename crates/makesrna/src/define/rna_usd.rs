// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_usd.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_usd_hook(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("USDHook", None);
    brna.def_struct_ui_text(srna, "USD Hook", "Defines callback functions to extend USD IO");
    brna.def_struct_sdna(srna, "USDHook");
    brna.def_struct_refine_func(srna, Some("rna_USDHook_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_USDHook_register"), Some("rna_USDHook_unregister"), None);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "UI Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_flag(prop, PROP_REGISTER);
    prop = brna.def_property(srna, "bl_description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("description"));
    brna.def_property_string_maxlength(prop, RNA_DYN_DESCR_MAX);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Description", "A short description of the USD hook");
}

pub fn def_usd(brna: &mut BlenderRna) {
    rna_def_usd_hook(brna);
}
