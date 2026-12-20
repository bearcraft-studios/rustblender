// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_packedfile.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_unpack_method_items: &[EnumPropertyItem] = &[
    item(PF_REMOVE, "REMOVE", 0, "Remove Pack", ""),
    item(PF_USE_LOCAL, "USE_LOCAL", 0, "Use Local File", ""),
    item(PF_WRITE_LOCAL, "WRITE_LOCAL", 0, "Write Local File (overwrite existing)", ""),
    item(PF_USE_ORIGINAL, "USE_ORIGINAL", 0, "Use Original File", ""),
    item(PF_WRITE_ORIGINAL, "WRITE_ORIGINAL", 0, "Write Original File (overwrite existing)", ""),
];

pub fn def_packedfile(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PackedFile", None);
    brna.def_struct_ui_text(srna, "Packed File", "External file packed into the .blend file");
    prop = brna.def_property(srna, "size", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Size", "Size of packed file in bytes");
    prop = brna.def_property(srna, "data", PROP_STRING, PROP_BYTESTRING);
    brna.def_property_string_funcs(prop, Some("rna_PackedImage_data_get"), Some("rna_PackedImage_data_len"), None);
    brna.def_property_ui_text(prop, "Data", "Raw data (bytes, exact content of the embedded file)");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}
