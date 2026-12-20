// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_palette.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_palettecolors(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "PaletteColors");
    srna = brna.def_struct("PaletteColors", None);
    brna.def_struct_sdna(srna, "Palette");
    brna.def_struct_ui_text(srna, "Palette Splines", "Collection of palette colors");
    func = brna.def_function(srna, "new", Some("rna_Palette_color_new"));
    brna.def_function_ui_description(func, "Add a new color to the palette");
    parm = brna.def_pointer(func, "color", "PaletteColor", "", "The newly created color");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Palette_color_remove"));
    brna.def_function_ui_description(func, "Remove a color from the palette");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "color", "PaletteColor", "", "The color to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Palette_color_clear"));
    brna.def_function_ui_description(func, "Remove all colors from the palette");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "PaletteColor");
    brna.def_property_pointer_funcs(prop, Some("rna_Palette_active_color_get"), Some("rna_Palette_active_color_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Palette Color", "");
}

fn rna_def_palettecolor(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PaletteColor", None);
    brna.def_struct_ui_text(srna, "Palette Color", "");
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color", "");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, Some("rna_PaletteColor_color_update"));
    prop = brna.def_property(srna, "strength", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_ui_text(prop, "Value", "");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
    prop = brna.def_property(srna, "weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_ui_text(prop, "Weight", "");
    brna.def_property_update(prop, NC_SCENE | ND_TOOLSETTINGS, None);
}

fn rna_def_palette(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Palette", Some("ID"));
    brna.def_struct_ui_text(srna, "Palette", "");
    brna.def_struct_ui_icon(srna, ICON_COLOR);
    prop = brna.def_property(srna, "colors", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "PaletteColor");
    rna_def_palettecolors(brna, prop);
}

pub fn def_palette(brna: &mut BlenderRna) {
    brna.define_animate_sdna(false);
    rna_def_palettecolor(brna);
    rna_def_palette(brna);
    brna.define_animate_sdna(true);
}
