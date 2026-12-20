// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_sequencer_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_strip(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    static strip_cache_type_items: &[EnumPropertyItem] = &[
        item(SEQ_CACHE_STORE_RAW, "RAW", 0, "Raw", ""),
        item(SEQ_CACHE_STORE_FINAL_OUT, "COMPOSITE", 0, "Composite", ""),
    ];
    static strip_split_method_items: &[EnumPropertyItem] = &[
        item(seq::SPLIT_SOFT, "SOFT", 0, "Soft", ""),
        item(seq::SPLIT_HARD, "HARD", 0, "Hard", ""),
    ];
    func = brna.def_function(srna, "strip_elem_from_frame", Some("rna_Strip_elem_from_frame"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Return the strip element from a given frame or None");
    parm = brna.def_int(func, "frame", 0, -MAXFRAME, MAXFRAME, "Frame", "The frame to get the strip element from", -MAXFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    let prop = brna.def_pointer(func, "elem", "StripElement", "", "strip element of the current frame");
    brna.def_function_return(func, prop);
    func = brna.def_function(srna, "swap", Some("rna_Strip_swap_internal"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Swap the position of this strip with another");
    parm = brna.def_pointer(func, "other", "Strip", "Other", "Other strip to swap with");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "move_to_meta", Some("rna_Strips_move_strip_to_meta"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Move this strip into a meta Strip");
    parm = brna.def_pointer(func, "meta_sequence", "Strip", "Destination Meta Strip", "Meta to move the strip into");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "parent_meta", Some("rna_Strip_parent_meta"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Returns parent meta Strip");
    parm = brna.def_pointer(func, "sequence", "Strip", "", "Parent meta strip");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "invalidate_cache", Some("rna_Strip_invalidate_cache_rnafunc"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Invalidate cached images for strip and all dependent strips");
    parm = brna.def_enum(func, "type", strip_cache_type_items, 0, "Type", "Cache Type");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "split", Some("rna_Strip_split"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Split Strip");
    parm = brna.def_int(func, "frame", 0, INT_MIN, INT_MAX, "", "Frame where to split the strip", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "split_method", strip_split_method_items, 0, "Split Method", "The type of split operation to perform on strips");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_boolean(func, "ignore_connections", false, "", "Don't propagate split to connected strips");
    parm = brna.def_pointer(func, "sequence", "Strip", "", "Right side Strip");
    brna.def_function_return(func, parm);
}

pub fn api_strip_elements(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "StripElements");
    srna = brna.def_struct("StripElements", None);
    brna.def_struct_sdna(srna, "Strip");
    brna.def_struct_ui_text(srna, "StripElements", "Collection of StripElement");
    func = brna.def_function(srna, "append", Some("rna_StripElements_append"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Push an image from ImageStrip.directory");
    parm = brna.def_string(func, "filename", Some("File"), 0, "", "Filepath to image");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "elem", "StripElement", "", "New StripElement");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "pop", Some("rna_StripElements_pop"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Pop an image off the collection");
    parm = brna.def_int(func, "index", -1, INT_MIN, INT_MAX, "", "Index of image to remove", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn api_strip_retiming_keys(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("RetimingKeys", None);
    brna.def_struct_sdna(srna, "Strip");
    brna.def_struct_ui_text(srna, "RetimingKeys", "Collection of RetimingKey");
    let mut func: FuncId = brna.def_function(srna, "add", Some("rna_Strip_retiming_keys_add"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    brna.def_int(func, "timeline_frame", 0, -MAXFRAME, MAXFRAME, "Timeline Frame", "Where to add the retiming key in the timeline", -MAXFRAME, MAXFRAME);
    brna.def_function_ui_description(func, "Add retiming key");
    let mut parm: PropId = brna.def_pointer(func, "retiming_key", "RetimingKey", "", "New RetimingKey");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "reset", Some("rna_Strip_retiming_keys_reset"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Remove all retiming keys");
}

pub fn api_strips(brna: &mut BlenderRna, srna: StructId, metastrip: bool) {
    let mut parm: PropId;
    let mut func: FuncId;
    static strip_effect_items: &[EnumPropertyItem] = &[
        item(STRIP_TYPE_CROSS, "CROSS", 0, "Crossfade", "Fade out of one video, fading into another"),
        item(STRIP_TYPE_ADD, "ADD", 0, "Add", "Add together color channels from two videos"),
        item(STRIP_TYPE_SUB, "SUBTRACT", 0, "Subtract", "Subtract one strip's color from another"),
        item(STRIP_TYPE_ALPHAOVER, "ALPHA_OVER", 0, "Alpha Over", "Blend alpha on top of another video"),
        item(STRIP_TYPE_ALPHAUNDER, "ALPHA_UNDER", 0, "Alpha Under", "Blend alpha below another video"),
        item(STRIP_TYPE_GAMCROSS, "GAMMA_CROSS", 0, "Gamma Crossfade", "Crossfade with color correction"),
        item(STRIP_TYPE_COMPOSITOR, "COMPOSITOR", 0, "Compositor", "Compositor based effect"),
        item(STRIP_TYPE_MUL, "MULTIPLY", 0, "Multiply", "Multiply color channels from two videos"),
        item(STRIP_TYPE_WIPE, "WIPE", 0, "Wipe", "Sweep a transition line across the frame"),
        item(STRIP_TYPE_GLOW, "GLOW", 0, "Glow", "Add blur and brightness to light areas"),
        item(STRIP_TYPE_COLOR, "COLOR", 0, "Color", "Add a simple color strip"),
        item(STRIP_TYPE_SPEED, "SPEED", 0, "Speed", "Timewarp video strips, modifying playback speed"),
        item(STRIP_TYPE_MULTICAM, "MULTICAM", 0, "Multicam Selector", "Control active camera angles"),
        item(STRIP_TYPE_ADJUSTMENT, "ADJUSTMENT", 0, "Adjustment Layer", "Apply nondestructive effects"),
        item(STRIP_TYPE_GAUSSIAN_BLUR, "GAUSSIAN_BLUR", 0, "Gaussian Blur", "Soften details along axes"),
        item(STRIP_TYPE_TEXT, "TEXT", 0, "Text", "Add a simple text strip"),
        item(STRIP_TYPE_COLORMIX, "COLORMIX", 0, "Color Mix", "Combine two strips using blend modes"),
    ];
    let mut new_clip_func_name: &'static str = "rna_Strips_editing_new_clip";
    let mut new_mask_func_name: &'static str = "rna_Strips_editing_new_mask";
    let mut new_scene_func_name: &'static str = "rna_Strips_editing_new_scene";
    let mut new_image_func_name: &'static str = "rna_Strips_editing_new_image";
    let mut new_movie_func_name: &'static str = "rna_Strips_editing_new_movie";
    let mut new_sound_func_name: &'static str = "rna_Strips_editing_new_sound";
    let mut new_meta_func_name: &'static str = "rna_Strips_editing_new_meta";
    let mut new_effect_func_name: &'static str = "rna_Strips_editing_new_effect";
    let mut remove_func_name: &'static str = "rna_Strips_editing_remove";
    if metastrip {
        new_clip_func_name = "rna_Strips_meta_new_clip";
        new_mask_func_name = "rna_Strips_meta_new_mask";
        new_scene_func_name = "rna_Strips_meta_new_scene";
        new_image_func_name = "rna_Strips_meta_new_image";
        new_movie_func_name = "rna_Strips_meta_new_movie";
        new_sound_func_name = "rna_Strips_meta_new_sound";
        new_meta_func_name = "rna_Strips_meta_new_meta";
        new_effect_func_name = "rna_Strips_meta_new_effect";
        remove_func_name = "rna_Strips_meta_remove";
    }
    func = brna.def_function(srna, "new_clip", Some(new_clip_func_name));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add a new movie clip strip");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "Name for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "clip", "MovieClip", "", "Movie clip to add");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "channel", 0, 1, seq::MAX_CHANNELS, "Channel", "The channel for the new strip", 1, seq::MAX_CHANNELS);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame_start", 0, -MAXFRAME, MAXFRAME, "", "The start frame for the new strip", -MAXFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "sequence", "Strip", "", "New Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_mask", Some(new_mask_func_name));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add a new mask strip");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "Name for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "mask", "Mask", "", "Mask to add");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "channel", 0, 1, seq::MAX_CHANNELS, "Channel", "The channel for the new strip", 1, seq::MAX_CHANNELS);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame_start", 0, -MAXFRAME, MAXFRAME, "", "The start frame for the new strip", -MAXFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "sequence", "Strip", "", "New Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_scene", Some(new_scene_func_name));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add a new scene strip");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "Name for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "scene", "Scene", "", "Scene to add");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "channel", 0, 1, seq::MAX_CHANNELS, "Channel", "The channel for the new strip", 1, seq::MAX_CHANNELS);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame_start", 0, -MAXFRAME, MAXFRAME, "", "The start frame for the new strip", -MAXFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "sequence", "Strip", "", "New Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_image", Some(new_image_func_name));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add a new image strip");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "Name for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "filepath", Some("File"), 0, "", "Filepath to image");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "channel", 0, 1, seq::MAX_CHANNELS, "Channel", "The channel for the new strip", 1, seq::MAX_CHANNELS);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame_start", 0, -MAXFRAME, MAXFRAME, "", "The start frame for the new strip", -MAXFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "fit_method", rna_enum_strip_scale_method_items, SEQ_USE_ORIGINAL_SIZE, "Image Fit Method", "Mode for fitting the image to the canvas");
    parm = brna.def_pointer(func, "sequence", "Strip", "", "New Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_movie", Some(new_movie_func_name));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add a new movie strip");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "Name for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "filepath", Some("File"), 0, "", "Filepath to movie");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "channel", 0, 1, seq::MAX_CHANNELS, "Channel", "The channel for the new strip", 1, seq::MAX_CHANNELS);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame_start", 0, -MAXFRAME, MAXFRAME, "", "The start frame for the new strip", -MAXFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "fit_method", rna_enum_strip_scale_method_items, SEQ_USE_ORIGINAL_SIZE, "Image Fit Method", "Mode for fitting the image to the canvas");
    brna.def_int(func, "stream", 0, 0, SHRT_MAX, "Stream", "Stream index for multi-stream files", 0, 20);
    parm = brna.def_pointer(func, "sequence", "Strip", "", "New Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_sound", Some(new_sound_func_name));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add a new sound strip");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "Name for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "filepath", Some("File"), 0, "", "Filepath to movie");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "channel", 0, 1, seq::MAX_CHANNELS, "Channel", "The channel for the new strip", 1, seq::MAX_CHANNELS);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame_start", 0, -MAXFRAME, MAXFRAME, "", "The start frame for the new strip", -MAXFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "stream", 0, 0, SHRT_MAX, "Stream", "Stream index for multi-stream files", 0, 20);
    parm = brna.def_pointer(func, "sequence", "Strip", "", "New Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_meta", Some(new_meta_func_name));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Add a new meta strip");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "Name for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "channel", 0, 1, seq::MAX_CHANNELS, "Channel", "The channel for the new strip", 1, seq::MAX_CHANNELS);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame_start", 0, -MAXFRAME, MAXFRAME, "", "The start frame for the new strip", -MAXFRAME, MAXFRAME);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "sequence", "Strip", "", "New Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_effect", Some(new_effect_func_name));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Add a new effect strip");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "Name for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", strip_effect_items, 0, "Type", "type for the new strip");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "channel", 0, 1, seq::MAX_CHANNELS, "Channel", "The channel for the new strip", 1, seq::MAX_CHANNELS);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "frame_start", 0, INT_MIN, INT_MAX, "", "The start frame for the new strip", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "length", 0, INT_MIN, INT_MAX, "", "Length of the strip in frames, or the length of each strip if multiple are added", INT_MIN, INT_MAX);
    brna.def_pointer(func, "input1", "Strip", "", "First input strip for effect");
    brna.def_pointer(func, "input2", "Strip", "", "Second input strip for effect");
    parm = brna.def_pointer(func, "sequence", "Strip", "", "New Strip");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some(remove_func_name));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Remove a Strip");
    parm = brna.def_pointer(func, "sequence", "Strip", "", "Strip to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}
