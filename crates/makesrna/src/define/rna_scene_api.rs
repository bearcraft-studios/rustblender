// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_scene_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_scene(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "frame_set", Some("rna_Scene_frame_set"));
    brna.def_function_ui_description(func, "Set scene frame updating all objects and view layers immediately");
    parm = brna.def_int(func, "frame", 0, MINAFRAME, MAXFRAME, "", "Frame number to set", MINAFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_float(func, "subframe", 0.0, 0.0, 1.0, "", "Subframe time, between 0.0 and 1.0", 0.0, 1.0);
    brna.def_function_flag(func, FUNC_USE_MAIN);
    func = brna.def_function(srna, "uvedit_aspect", Some("rna_Scene_uvedit_aspect"));
    brna.def_function_ui_description(func, "Get uv aspect for current object");
    parm = brna.def_pointer(func, "object", "Object", "", "Object");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_float_vector(func, "result", 2, NO_FLOATS, 0.0, f32::MAX, "", "aspect", 0.0, f32::MAX);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "ray_cast", Some("rna_Scene_ray_cast"));
    brna.def_function_ui_description(func, "Cast a ray onto evaluated geometry in world-space");
    parm = brna.def_pointer(func, "depsgraph", "Depsgraph", "", "The current dependency graph");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_float_vector(func, "origin", 3, NO_FLOATS, -f32::MAX, f32::MAX, "", "", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float_vector(func, "direction", 3, NO_FLOATS, -f32::MAX, f32::MAX, "", "", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_float(func, "distance", BVH_RAYCAST_DIST_MAX, 0.0, BVH_RAYCAST_DIST_MAX, "", "Maximum distance", 0.0, BVH_RAYCAST_DIST_MAX);
    parm = brna.def_boolean(func, "result", false, "", "");
    brna.def_function_output(func, parm);
    parm = brna.def_float_vector(func, "location", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Location", "The hit location of this ray cast", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
    parm = brna.def_float_vector(func, "normal", 3, NO_FLOATS, -f32::MAX, f32::MAX, "Normal", "The face normal at the ray cast hit location", -10000.0, 10000.0);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
    parm = brna.def_int(func, "index", 0, 0, 0, "", "The face index, -1 when original data isn't available", 0, 0);
    brna.def_function_output(func, parm);
    parm = brna.def_pointer(func, "object", "Object", "", "The original (un-evaluated) object that was hit. Note that ``location``, ``normal``, and ``index`` correspond to the evaluated object's mesh.");
    brna.def_function_output(func, parm);
    parm = brna.def_float_matrix(func, "matrix", 4, 4, NO_FLOATS, 0.0, 0.0, "", "Matrix", 0.0, 0.0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "sequence_editor_create", Some("seq::editing_ensure"));
    brna.def_function_ui_description(func, "Ensure sequence editor is valid in this scene");
    parm = brna.def_pointer(func, "sequence_editor", "SequenceEditor", "", "Sequence editor data");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "sequence_editor_clear", Some("rna_Scene_sequencer_editing_free"));
    brna.def_function_ui_description(func, "Clear sequence editor in this scene");
}

pub fn api_scene_render(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "frame_path", Some("rna_SceneRender_get_frame_path"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Return the absolute path to the filename to be written for a given frame");
    brna.def_int(func, "frame", INT_MIN, INT_MIN, INT_MAX, "", "Frame number to use, if unset the current frame will be used", MINAFRAME, MAXFRAME);
    brna.def_boolean(func, "preview", false, "Preview", "Use preview range");
    brna.def_string_file_path(func, "view", None, FILE_MAX, "View", "The name of the view to use to replace the \"%\" chars");
    parm = brna.def_string_file_path(func, "filepath", None, FILE_MAX, "File Path", "The resulting filepath from the scenes render settings");
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
}
