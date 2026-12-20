// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_text_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_text(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "clear", Some("rna_Text_clear"));
    brna.def_function_ui_description(func, "clear the text block");
    func = brna.def_function(srna, "write", Some("rna_Text_write"));
    brna.def_function_ui_description(func, "write text at the cursor location and advance to the end of the text block");
    parm = brna.def_string(func, "text", Some("Text"), 0, "", "New text for this data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "from_string", Some("rna_Text_from_string"));
    brna.def_function_ui_description(func, "Replace text with this string.");
    parm = brna.def_string(func, "text", Some("Text"), 0, "", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "as_string", Some("rna_Text_as_string"));
    brna.def_function_ui_description(func, "Return the text as a string");
    parm = brna.def_string(func, "text", Some("Text"), 0, "", "");
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_OUTPUT);
    func = brna.def_function(srna, "is_syntax_highlight_supported", Some("ED_text_is_syntax_highlight_supported"));
    let prop = brna.def_boolean(func, "is_syntax_highlight_supported", false, "", "");
    brna.def_function_return(func, prop);
    brna.def_function_ui_description(func, "Returns True if the editor supports syntax highlighting for the current text data-block");
    func = brna.def_function(srna, "select_set", Some("rna_Text_select_set"));
    brna.def_function_ui_description(func, "Set selection range by line and character index");
    parm = brna.def_int(func, "line_start", 0, INT_MIN, INT_MAX, "Start Line", "", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "char_start", 0, INT_MIN, INT_MAX, "Start Character", "", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "line_end", 0, INT_MIN, INT_MAX, "End Line", "", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "char_end", 0, INT_MIN, INT_MAX, "End Character", "", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "cursor_set", Some("rna_Text_cursor_set"));
    brna.def_function_ui_description(func, "Set cursor by line and (optionally) character index");
    parm = brna.def_int(func, "line", 0, 0, INT_MAX, "Line", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "character", 0, 0, INT_MAX, "Character", "", 0, INT_MAX);
    brna.def_boolean(func, "select", false, "", "Select when moving the cursor");
}
