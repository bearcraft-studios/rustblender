// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_text.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_text_line(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TextLine", None);
    brna.def_struct_ui_text(srna, "Text Line", "Line of text in a Text data-block");
    prop = brna.def_property(srna, "body", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_TextLine_body_get"), Some("rna_TextLine_body_length"), Some("rna_TextLine_body_set"));
    brna.def_property_ui_text(prop, "Line", "Text in the line");
    brna.def_property_update(prop, NC_TEXT | NA_EDITED, None);
    brna.def_property_translation_context(prop, Some("Text"));
}

fn rna_def_text(brna: &mut BlenderRna) {
    static indentation_items: &[EnumPropertyItem] = &[
        item(0, "TABS", 0, "Tabs", "Indent using tabs"),
        item(TXT_TABSTOSPACES, "SPACES", 0, "Spaces", "Indent using spaces"),
    ];
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Text", Some("ID"));
    brna.def_struct_ui_text(srna, "Text", "Text data-block referencing an external or packed text file");
    brna.def_struct_ui_icon(srna, ICON_TEXT);
    brna.def_struct_clear_flag(srna, STRUCT_ID_REFCOUNT);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_Text_filepath_get"), Some("rna_Text_filepath_length"), Some("rna_Text_filepath_set"));
    brna.def_property_ui_text(prop, "File Path", "Filename of the text file");
    prop = brna.def_property(srna, "is_dirty", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), TXT_ISDIRTY as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Dirty", "Text file has been edited since last save");
    prop = brna.def_property(srna, "is_modified", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Text_modified_get"), None);
    brna.def_property_translation_context(prop, Some("Text"));
    brna.def_property_ui_text(prop, "Modified", "Text file on disk is different than the one in memory");
    prop = brna.def_property(srna, "is_in_memory", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), TXT_ISMEM as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Memory", "Text file is in memory, without a corresponding file on disk");
    prop = brna.def_property(srna, "use_module", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), TXT_ISSCRIPT as i64);
    brna.def_property_ui_text(prop, "Register", "Run this text as a Python script on loading");
    prop = brna.def_property(srna, "indentation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flags"));
    brna.def_property_enum_items(prop, indentation_items);
    brna.def_property_translation_context(prop, Some("Text"));
    brna.def_property_ui_text(prop, "Indentation", "Use tabs or spaces for indentation");
    prop = brna.def_property(srna, "lines", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "TextLine");
    brna.def_property_ui_text(prop, "Lines", "Lines of text");
    brna.def_property_translation_context(prop, Some("Text"));
    prop = brna.def_property(srna, "current_line", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("curl"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "TextLine");
    brna.def_property_ui_text(prop, "Current Line", "Current line, and start line of selection if one exists");
    prop = brna.def_property(srna, "current_character", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Current Character", "Index of current character in current line, and also start index of character in selection if one exists");
    brna.def_property_int_funcs(prop, Some("rna_Text_current_character_get"), Some("rna_Text_current_character_set"), None);
    brna.def_property_update(prop, NC_TEXT | ND_CURSOR, None);
    prop = brna.def_property(srna, "current_line_index", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_Text_current_line_index_get"), Some("rna_Text_current_line_index_set"), None);
    brna.def_property_ui_text(prop, "Current Line Index", "Index of current TextLine in TextLine collection");
    brna.def_property_update(prop, NC_TEXT | ND_CURSOR, None);
    prop = brna.def_property(srna, "select_end_line", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("sell"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "TextLine");
    brna.def_property_ui_text(prop, "Selection End Line", "End line of selection");
    prop = brna.def_property(srna, "select_end_line_index", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_Text_select_end_line_index_get"), Some("rna_Text_select_end_line_index_set"), None);
    brna.def_property_ui_text(prop, "Select End Line Index", "Index of last TextLine in selection");
    brna.def_property_update(prop, NC_TEXT | ND_CURSOR, None);
    prop = brna.def_property(srna, "select_end_character", PROP_INT, PROP_UNSIGNED);
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Selection End Character", "Index of character after end of selection in the selection end line");
    brna.def_property_int_funcs(prop, Some("rna_Text_select_end_character_get"), Some("rna_Text_select_end_character_set"), None);
    brna.def_property_update(prop, NC_TEXT | ND_CURSOR, None);
    api_text(brna, srna);
}

pub fn def_text(brna: &mut BlenderRna) {
    rna_def_text_line(brna);
    rna_def_text(brna);
}
