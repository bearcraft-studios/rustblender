// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_vfont.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn def_vfont(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("VectorFont", Some("ID"));
    brna.def_struct_ui_text(srna, "Vector Font", "Vector font for Text objects");
    brna.def_struct_sdna(srna, "VFont");
    brna.def_struct_ui_icon(srna, ICON_FILE_FONT);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("filepath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_editable_func(prop, Some("rna_VectorFont_filepath_editable"));
    brna.def_property_ui_text(prop, "File Path", "");
    brna.def_property_update(prop, NC_GEOM | ND_DATA, Some("rna_VectorFont_reload_update"));
    prop = brna.def_property(srna, "packed_file", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("packedfile"));
    brna.def_property_ui_text(prop, "Packed File", "");
    api_vfont(brna, srna);
}
