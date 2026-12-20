// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_render.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_bake_pass_type_items: &[EnumPropertyItem] = &[
    item(SCE_PASS_COMBINED, "COMBINED", 0, "Combined", ""),
    item(SCE_PASS_AO, "AO", 0, "Ambient Occlusion", ""),
    item(SCE_PASS_SHADOW, "SHADOW", 0, "Shadow", ""),
    item(SCE_PASS_POSITION, "POSITION", 0, "Position", ""),
    item(SCE_PASS_NORMAL, "NORMAL", 0, "Normal", ""),
    item(SCE_PASS_UV, "UV", 0, "UV", ""),
    item(SCE_PASS_ROUGHNESS as i32, "ROUGHNESS", 0, "ROUGHNESS", ""),
    item(SCE_PASS_EMIT, "EMIT", 0, "Emission", ""),
    item(SCE_PASS_ENVIRONMENT, "ENVIRONMENT", 0, "Environment", ""),
    item(SCE_PASS_DIFFUSE_COLOR, "DIFFUSE", 0, "Diffuse", ""),
    item(SCE_PASS_GLOSSY_COLOR, "GLOSSY", 0, "Glossy", ""),
    item(SCE_PASS_TRANSM_COLOR, "TRANSMISSION", 0, "Transmission", ""),
];

fn rna_def_render_engine(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static render_pass_type_items: &[EnumPropertyItem] = &[
        item(SOCK_FLOAT, "VALUE", 0, "Value", ""),
        item(SOCK_VECTOR, "VECTOR", 0, "Vector", ""),
        item(SOCK_RGBA, "COLOR", 0, "Color", ""),
    ];
    srna = brna.def_struct("RenderEngine", None);
    brna.def_struct_sdna(srna, "RenderEngine");
    brna.def_struct_ui_text(srna, "Render Engine", "Render engine");
    brna.def_struct_refine_func(srna, Some("rna_RenderEngine_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_RenderEngine_register"), Some("rna_RenderEngine_unregister"), Some("rna_RenderEngine_instance"));
    func = brna.def_function(srna, "update", None);
    brna.def_function_ui_description(func, "Export scene data for render");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    brna.def_pointer(func, "data", "BlendData", "", "");
    brna.def_pointer(func, "depsgraph", "Depsgraph", "", "");
    func = brna.def_function(srna, "render", None);
    brna.def_function_ui_description(func, "Render scene into an image");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "depsgraph", "Depsgraph", "", "Evaluated dependency graph");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "render_frame_finish", None);
    brna.def_function_ui_description(func, "Perform finishing operations after all view layers in a frame were rendered");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    func = brna.def_function(srna, "draw", None);
    brna.def_function_ui_description(func, "Draw render image");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "depsgraph", "Depsgraph", "", "Evaluated dependency graph");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "bake", None);
    brna.def_function_ui_description(func, "Bake passes");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "depsgraph", "Depsgraph", "", "Evaluated dependency graph");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "object", "Object", "", "Object to bake");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "pass_type", rna_enum_bake_pass_type_items, 0, "Pass", "Pass to bake");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "pass_filter", 0, 0, INT_MAX, "Pass Filter", "Filter to combined, diffuse, glossy and transmission passes", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "width", 0, 0, INT_MAX, "Width", "Image width", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "height", 0, 0, INT_MAX, "Height", "Image height", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "view_update", None);
    brna.def_function_ui_description(func, "Update on data changes for viewport render");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "depsgraph", "Depsgraph", "", "Evaluated dependency graph");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "view_draw", None);
    brna.def_function_ui_description(func, "Draw viewport render");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "depsgraph", "Depsgraph", "", "Evaluated dependency graph");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "view_pause", None);
    brna.def_function_ui_description(func, "Pause viewport render");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "view_resume", None);
    brna.def_function_ui_description(func, "Resume viewport render");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "update_script_node", None);
    brna.def_function_ui_description(func, "Compile shader script node");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "node", "Node", "", "");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    func = brna.def_function(srna, "update_render_passes", None);
    brna.def_function_ui_description(func, "Update the render passes that will be generated");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "scene", "Scene", "", "");
    parm = brna.def_pointer(func, "renderlayer", "ViewLayer", "", "");
    func = brna.def_function(srna, "update_custom_camera", None);
    brna.def_function_ui_description(func, "Compile custom camera");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "cam", "Camera", "", "");
    func = brna.def_function(srna, "tag_redraw", Some("engine_tag_redraw"));
    brna.def_function_ui_description(func, "Request redraw for viewport rendering");
    func = brna.def_function(srna, "tag_update", Some("engine_tag_update"));
    brna.def_function_ui_description(func, "Request update call for viewport rendering");
    func = brna.def_function(srna, "begin_result", Some("RE_engine_begin_result"));
    brna.def_function_ui_description(func, "Create render result to write linear floating-point render layers and passes");
    parm = brna.def_int(func, "x", 0, 0, INT_MAX, "X", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "y", 0, 0, INT_MAX, "Y", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "w", 0, 0, INT_MAX, "Width", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "h", 0, 0, INT_MAX, "Height", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "layer", None, 0, "Layer", "Single layer to get render result for");
    brna.def_string(func, "view", None, 0, "View", "Single view to get render result for");
    parm = brna.def_pointer(func, "result", "RenderResult", "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "update_result", Some("RE_engine_update_result"));
    brna.def_function_ui_description(func, "Signal that pixels have been updated and can be redrawn in the user interface");
    parm = brna.def_pointer(func, "result", "RenderResult", "Result", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "end_result", Some("RE_engine_end_result"));
    brna.def_function_ui_description(func, "All pixels in the render result have been set and are final");
    parm = brna.def_pointer(func, "result", "RenderResult", "Result", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "cancel", false, "Cancel", "Don't mark tile as done, don't merge results unless forced");
    brna.def_boolean(func, "highlight", false, "Highlight", "Don't mark tile as done yet");
    brna.def_boolean(func, "do_merge_results", false, "Merge Results", "Merge results even if cancel=true");
    func = brna.def_function(srna, "add_pass", Some("RE_engine_add_pass"));
    brna.def_function_ui_description(func, "Add a pass to the render layer");
    parm = brna.def_string(func, "name", None, 0, "Name", "Name of the Pass, without view or channel tag");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "channels", 0, 0, INT_MAX, "Channels", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "chan_id", None, 0, "Channel IDs", "Channel names, one character per channel");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "layer", None, 0, "Layer", "Single layer to add render pass to");
    func = brna.def_function(srna, "get_result", Some("RE_engine_get_result"));
    brna.def_function_ui_description(func, "Get final result for non-pixel operations");
    parm = brna.def_pointer(func, "result", "RenderResult", "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "test_break", Some("RE_engine_test_break"));
    brna.def_function_ui_description(func, "Test if the render operation should been canceled, this is a fast call that should be used regularly for responsiveness");
    parm = brna.def_boolean(func, "do_break", false, "Break", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "pass_by_index_get", Some("RE_engine_pass_by_index_get"));
    parm = brna.def_string(func, "layer", None, 0, "Layer", "Name of render layer to get pass for");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "index", 0, 0, INT_MAX, "Index", "Index of pass to get", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "render_pass", "RenderPass", "Index", "Index of pass to get");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "active_view_get", Some("RE_engine_active_view_get"));
    parm = brna.def_string(func, "view", None, 0, "View", "Single view active");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "active_view_set", Some("RE_engine_active_view_set"));
    parm = brna.def_string(func, "view", None, 0, "View", "Single view to set as active");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "camera_shift_x", Some("RE_engine_get_camera_shift_x"));
    parm = brna.def_pointer(func, "camera", "Object", "", "Camera object");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "use_spherical_stereo", false, "Spherical Stereo", "");
    parm = brna.def_float(func, "shift_x", 0.0, 0.0, f32::MAX, "Shift X", "", 0.0, f32::MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "camera_model_matrix", Some("RE_engine_get_camera_model_matrix"));
    parm = brna.def_pointer(func, "camera", "Object", "", "Camera object");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "use_spherical_stereo", false, "Spherical Stereo", "");
    parm = brna.def_float_matrix(func, "r_model_matrix", 4, 4, NO_FLOATS, 0.0, 0.0, "Model Matrix", "Normalized camera model matrix", 0.0, 0.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "use_spherical_stereo", Some("RE_engine_get_spherical_stereo"));
    parm = brna.def_pointer(func, "camera", "Object", "", "Camera object");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "use_spherical_stereo", false, "Spherical Stereo", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "update_stats", Some("RE_engine_update_stats"));
    brna.def_function_ui_description(func, "Update and signal to redraw render status text");
    parm = brna.def_string(func, "stats", None, 0, "Stats", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "info", None, 0, "Info", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "frame_set", Some("rna_RenderEngine_engine_frame_set"));
    brna.def_function_ui_description(func, "Evaluate scene at a different frame (for motion blur)");
    parm = brna.def_int(func, "frame", 0, INT_MIN, INT_MAX, "Frame", "", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "subframe", 0.0, 0.0, 1.0, "Subframe", "", 0.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "update_progress", Some("RE_engine_update_progress"));
    brna.def_function_ui_description(func, "Update progress percentage of render");
    parm = brna.def_float(func, "progress", 0.0, 0.0, 1.0, "", "Percentage of render that's done", 0.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "update_memory_stats", Some("RE_engine_update_memory_stats"));
    brna.def_function_ui_description(func, "Update memory usage statistics");
    brna.def_float(func, "memory_used", 0.0, 0.0, f32::MAX, "", "Current memory usage in megabytes", 0.0, f32::MAX);
    brna.def_float(func, "memory_peak", 0.0, 0.0, f32::MAX, "", "Peak memory usage in megabytes", 0.0, f32::MAX);
    func = brna.def_function(srna, "report", Some("RE_engine_report"));
    brna.def_function_ui_description(func, "Report info, warning or error messages");
    parm = brna.def_enum_flag(func, "type", rna_enum_wm_report_items, 0, "Type", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "message", None, 0, "Report Message", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "error_set", Some("RE_engine_set_error_message"));
    brna.def_function_ui_description(func, "Set error message displaying after the render is finished");
    parm = brna.def_string(func, "message", None, 0, "Report Message", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "bind_display_space_shader", Some("engine_bind_display_space_shader"));
    brna.def_function_ui_description(func, "Bind GLSL fragment shader that converts linear colors to display space colors using scene color management settings");
    parm = brna.def_pointer(func, "scene", "Scene", "", "Scene whose color management is used");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "unbind_display_space_shader", Some("engine_unbind_display_space_shader"));
    brna.def_function_ui_description(func, "Unbind GLSL display space shader, must always be called after binding the shader");
    func = brna.def_function(srna, "support_display_space_shader", Some("engine_support_display_space_shader"));
    brna.def_function_ui_description(func, "Test if GLSL display space shader is supported for the combination of graphics card and scene settings");
    parm = brna.def_pointer(func, "scene", "Scene", "", "Scene whose color management is used");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "supported", false, "Supported", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "get_preview_pixel_size", Some("engine_get_preview_pixel_size"));
    brna.def_function_ui_description(func, "Get the pixel size that should be used for preview rendering");
    parm = brna.def_pointer(func, "scene", "Scene", "", "Scene whose preview settings are used");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "pixel_size", 0, 1, 8, "Pixel Size", "", 1, 8);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "free_blender_memory", Some("RE_engine_free_blender_memory"));
    brna.def_function_ui_description(func, "Free Blender side memory of render engine");
    func = brna.def_function(srna, "tile_highlight_set", Some("RE_engine_tile_highlight_set"));
    brna.def_function_ui_description(func, "Set highlighted state of the given tile");
    parm = brna.def_int(func, "x", 0, 0, INT_MAX, "X", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "y", 0, 0, INT_MAX, "Y", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "width", 0, 0, INT_MAX, "Width", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "height", 0, 0, INT_MAX, "Height", "", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "highlight", false, "Highlight", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "tile_highlight_clear_all", Some("RE_engine_tile_highlight_clear_all"));
    brna.def_function_ui_description(func, "Clear highlight from all tiles");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "is_animation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), RE_ENGINE_ANIMATION as i64);
    prop = brna.def_property(srna, "is_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), RE_ENGINE_PREVIEW as i64);
    prop = brna.def_property(srna, "camera_override", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, Some("rna_RenderEngine_camera_override_get"), None, None, None);
    brna.def_property_struct_type(prop, "Object");
    prop = brna.def_property(srna, "layer_override", PROP_BOOLEAN, PROP_LAYER_MEMBER);
    brna.def_property_boolean_sdna(prop, None, Some("layer_override"), 1);
    brna.def_property_array(prop, 20);
    prop = brna.def_property(srna, "resolution_x", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("resolution_x"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "resolution_y", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("resolution_y"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "temporary_directory", PROP_STRING, PROP_NONE);
    brna.def_function_ui_description(func, "The temp directory used by Blender");
    brna.def_property_string_funcs(prop, Some("rna_RenderEngine_tempdir_get"), Some("rna_RenderEngine_tempdir_length"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "render", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RenderSettings");
    brna.def_property_pointer_funcs(prop, Some("rna_RenderEngine_render_get"), None, None, None);
    brna.def_property_ui_text(prop, "Render Data", "");
    prop = brna.def_property(srna, "use_highlight_tiles", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), RE_ENGINE_HIGHLIGHT_TILES as i64);
    func = brna.def_function(srna, "register_pass", Some("RE_engine_register_pass"));
    brna.def_function_ui_description(func, "Register a render pass that will be part of the render with the current settings");
    parm = brna.def_pointer(func, "scene", "Scene", "", "Scene the pass is registered for");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "view_layer", "ViewLayer", "", "View layer the pass belongs to");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "channels", 1, 1, 8, "Channels", "", 1, 4);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "chanid", None, 8, "Channel IDs", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", render_pass_type_items, SOCK_FLOAT, "Type", "");
    brna.def_property_enum_native_type(parm, "eNodeSocketDatatype");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->name"));
    brna.def_property_flag(prop, PROP_REGISTER);
    prop = brna.def_property(srna, "bl_use_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_USE_PREVIEW as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use Preview Render", "Render engine supports being used for rendering previews of materials, lights and worlds");
    prop = brna.def_property(srna, "bl_use_postprocess", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("type->flag"), RE_USE_POSTPROCESS as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use Post Processing", "Apply compositing on render results");
    prop = brna.def_property(srna, "bl_use_eevee_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_USE_EEVEE_VIEWPORT as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use EEVEE Viewport", "Uses EEVEE for viewport shading in Material Preview shading mode");
    prop = brna.def_property(srna, "bl_use_custom_freestyle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_USE_CUSTOM_FREESTYLE as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use Custom Freestyle", "Handles freestyle rendering on its own, instead of delegating it to EEVEE");
    prop = brna.def_property(srna, "bl_use_image_save", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("type->flag"), RE_USE_NO_IMAGE_SAVE as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use Image Save", "Save images/movie to disk while rendering an animation. Disabling image saving is only supported when bl_use_postprocess is also disabled.");
    prop = brna.def_property(srna, "bl_use_gpu_context", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_USE_GPU_CONTEXT as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use GPU Context", "Enable OpenGL context for the render method, for engines that render using OpenGL");
    prop = brna.def_property(srna, "bl_use_shading_nodes_custom", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_USE_SHADING_NODES_CUSTOM as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use Custom Shading Nodes", "Don't expose Cycles and EEVEE shading nodes in the node editor user interface, so separate nodes can be used instead");
    prop = brna.def_property(srna, "bl_use_spherical_stereo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_USE_SPHERICAL_STEREO as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use Spherical Stereo", "Support spherical stereo camera models");
    prop = brna.def_property(srna, "bl_use_stereo_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_USE_STEREO_VIEWPORT as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use Stereo Viewport", "Support rendering stereo 3D viewport");
    prop = brna.def_property(srna, "bl_write_viewport_depth", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_WRITE_VIEWPORT_DEPTH as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Write Viewport Depth", "The render engine writes depth to the viewport framebuffer which should be used as is instead of doing an internal depth pass");
    prop = brna.def_property(srna, "bl_use_materialx", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("type->flag"), RE_USE_MATERIALX as i64);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use MaterialX", "Use MaterialX for exporting materials to Hydra");
    brna.define_verify_sdna(true);
}

fn rna_def_hydra_render_engine(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("HydraRenderEngine", Some("RenderEngine"));
    brna.def_struct_sdna(srna, "RenderEngine");
    brna.def_struct_ui_text(srna, "Hydra Render Engine", "Base class from USD Hydra based renderers");
}

fn rna_def_render_result(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("RenderResult", None);
    brna.def_struct_ui_text(srna, "Render Result", "Result of rendering, including all layers and passes");
    func = brna.def_function(srna, "load_from_file", Some("RE_result_load_from_file"));
    brna.def_function_ui_description(func, "Copies the pixels of this render result from an image file");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string_file_name(func, "filepath", None, FILE_MAX, "File Name", "Filename to load into this render tile, must be no smaller than the render result");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "stamp_data_add_field", Some("rna_RenderResult_stamp_data_add_field"));
    brna.def_function_ui_description(func, "Add engine-specific stamp data to the result");
    parm = brna.def_string(func, "field", None, 1024, "Field", "Name of the stamp field to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "value", None, 0, "Value", "Value of the stamp data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "resolution_x", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("rectx"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "resolution_y", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("recty"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "layers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "RenderLayer");
    brna.def_property_collection_funcs(prop, Some("rna_RenderResult_layers_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    prop = brna.def_property(srna, "views", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "RenderView");
    brna.def_property_collection_funcs(prop, Some("rna_RenderResult_views_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.define_verify_sdna(true);
}

fn rna_def_render_view(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("RenderView", None);
    brna.def_struct_ui_text(srna, "Render View", "");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_struct_name_property(srna, prop);
    brna.define_verify_sdna(true);
}

fn rna_def_render_passes(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "RenderPasses");
    srna = brna.def_struct("RenderPasses", None);
    brna.def_struct_sdna(srna, "RenderLayer");
    brna.def_struct_ui_text(srna, "Render Passes", "Collection of render passes");
    func = brna.def_function(srna, "find_by_name", Some("rna_RenderPass_find_by_name"));
    brna.def_function_ui_description(func, "Get the render pass for a given name and view");
    parm = brna.def_string(func, "name", Some("Combined"), 0, "Pass", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "view", None, 0, "View", "Render view to get pass from");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "render_pass", "RenderPass", "", "The matching render pass");
    brna.def_function_return(func, parm);
}

fn rna_def_render_layer(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("RenderLayer", None);
    brna.def_struct_ui_text(srna, "Render Layer", "");
    func = brna.def_function(srna, "load_from_file", Some("RE_layer_load_from_file"));
    brna.def_function_ui_description(func, "Copies the pixels of this renderlayer from an image file");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "filepath", None, 0, "File Path", "File path to load into this render tile, must be no smaller than the renderlayer");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "x", 0, 0, INT_MAX, "Offset X", "Offset the position to copy from if the image is larger than the render layer", 0, INT_MAX);
    brna.def_int(func, "y", 0, 0, INT_MAX, "Offset Y", "Offset the position to copy from if the image is larger than the render layer", 0, INT_MAX);
    brna.define_verify_sdna(false);
    rna_def_view_layer_common(brna, srna, false);
    prop = brna.def_property(srna, "passes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "RenderPass");
    brna.def_property_collection_funcs(prop, Some("rna_RenderLayer_passes_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    rna_def_render_passes(brna, prop);
    brna.define_verify_sdna(true);
}

fn rna_def_render_pass(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("RenderPass", None);
    brna.def_struct_ui_text(srna, "Render Pass", "");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "fullname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("fullname"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "channel_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("chan_id"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "channels", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("channels"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "rect", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_multi_array(prop, 2, &[]);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_RenderPass_rect_get_length"));
    brna.def_property_float_funcs(prop, Some("rna_RenderPass_rect_get"), Some("rna_RenderPass_rect_set"), None);
    prop = brna.def_property(srna, "view_id", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("view_id"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.define_verify_sdna(true);
}

pub fn def_render(brna: &mut BlenderRna) {
    rna_def_render_engine(brna);
    rna_def_hydra_render_engine(brna);
    rna_def_render_result(brna);
    rna_def_render_view(brna);
    rna_def_render_layer(brna);
    rna_def_render_pass(brna);
}
