// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_animation_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_keyingset(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    func = brna.def_function(srna, "refresh", Some("rna_KeyingSet_context_refresh"));
    brna.def_function_ui_description(func, "Refresh Keying Set to ensure that it is valid for the current context (call before each use of one)");
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
}

pub fn api_animdata(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "nla_tweak_strip_time_to_scene", Some("rna_AnimData_nla_tweak_strip_time_to_scene"));
    brna.def_function_ui_description(func, "Convert a time value from the local time of the tweaked strip to scene time, exactly as done by built-in key editing tools. Returns the input time unchanged if not tweaking.");
    parm = brna.def_float(func, "frame", 0.0, MINAFRAME as f32, MAXFRAME as f32, "", "Input time", MINAFRAME as f32, MAXFRAME as f32);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "invert", false, "Invert", "Convert scene time to action time");
    parm = brna.def_float(func, "result", 0.0, MINAFRAME as f32, MAXFRAME as f32, "", "Converted time", MINAFRAME as f32, MAXFRAME as f32);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "fix_paths_rename_all", Some("rna_id_animdata_fix_paths_rename_all"));
    brna.def_string(func, "prefix", None, MAX_IDPROP_NAME, "Prefix", "Name prefix");
    brna.def_string(func, "old_name", None, MAX_IDPROP_NAME, "Old Name", "Old name");
    brna.def_string(func, "new_name", None, MAX_IDPROP_NAME, "New Name", "New name");
    brna.def_function_ui_description(func, "Rename the property paths in the animation system, since properties are animated via string paths, it's needed to keep them valid after properties has been renamed");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_SELF_ID);
}
