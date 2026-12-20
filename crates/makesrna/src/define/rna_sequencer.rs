// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_sequencer.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_strip_modifier_type_items: &[EnumPropertyItem] = &[
    item(eSeqModifierType_BrightContrast, "BRIGHT_CONTRAST", ICON_MOD_BRIGHTNESS_CONTRAST, "Brightness/Contrast", ""),
    item(eSeqModifierType_ColorBalance, "COLOR_BALANCE", ICON_MOD_COLOR_BALANCE, "Color Balance", ""),
    item(eSeqModifierType_Compositor, "COMPOSITOR", ICON_NODE_COMPOSITING, "Compositor", ""),
    item(eSeqModifierType_Curves, "CURVES", ICON_MOD_CURVES, "Curves", ""),
    item(eSeqModifierType_HueCorrect, "HUE_CORRECT", ICON_MOD_HUE_CORRECT, "Hue Correct", ""),
    item(eSeqModifierType_Mask, "MASK", ICON_MOD_MASK, "Mask", ""),
    item(eSeqModifierType_Tonemap, "TONEMAP", ICON_MOD_TONEMAP, "Tone Map", ""),
    item(eSeqModifierType_WhiteBalance, "WHITE_BALANCE", ICON_MOD_WHITE_BALANCE, "White Balance", ""),
    item(eSeqModifierType_SoundEqualizer, "SOUND_EQUALIZER", ICON_NONE, "Sound Equalizer", ""),
    item(eSeqModifierType_Pitch, "PITCH", ICON_NONE, "Pitch", ""),
    item(eSeqModifierType_Echo, "ECHO", ICON_NONE, "Echo", ""),
];

pub static rna_enum_strip_video_modifier_type_items: &[EnumPropertyItem] = &[
    item(eSeqModifierType_BrightContrast, "BRIGHT_CONTRAST", ICON_MOD_BRIGHTNESS_CONTRAST, "Brightness/Contrast", ""),
    item(eSeqModifierType_ColorBalance, "COLOR_BALANCE", ICON_MOD_COLOR_BALANCE, "Color Balance", ""),
    item(eSeqModifierType_Compositor, "COMPOSITOR", ICON_NODE_COMPOSITING, "Compositor", ""),
    item(eSeqModifierType_Curves, "CURVES", ICON_MOD_CURVES, "Curves", ""),
    item(eSeqModifierType_HueCorrect, "HUE_CORRECT", ICON_MOD_HUE_CORRECT, "Hue Correct", ""),
    item(eSeqModifierType_Mask, "MASK", ICON_MOD_MASK, "Mask", ""),
    item(eSeqModifierType_Tonemap, "TONEMAP", ICON_MOD_TONEMAP, "Tone Map", ""),
    item(eSeqModifierType_WhiteBalance, "WHITE_BALANCE", ICON_MOD_WHITE_BALANCE, "White Balance", ""),
];

pub static rna_enum_strip_sound_modifier_type_items: &[EnumPropertyItem] = &[
    item(eSeqModifierType_SoundEqualizer, "SOUND_EQUALIZER", ICON_NONE, "Sound Equalizer", ""),
    item(eSeqModifierType_Pitch, "PITCH", ICON_NONE, "Pitch", ""),
    item(eSeqModifierType_Echo, "ECHO", ICON_NONE, "Echo", ""),
];

pub static rna_enum_strip_color_items: &[EnumPropertyItem] = &[
    item(STRIP_COLOR_NONE, "NONE", ICON_X, "None", "Assign no color tag to the collection"),
    item(STRIP_COLOR_01, "COLOR_01", ICON_STRIP_COLOR_01, "Color 01", ""),
    item(STRIP_COLOR_02, "COLOR_02", ICON_STRIP_COLOR_02, "Color 02", ""),
    item(STRIP_COLOR_03, "COLOR_03", ICON_STRIP_COLOR_03, "Color 03", ""),
    item(STRIP_COLOR_04, "COLOR_04", ICON_STRIP_COLOR_04, "Color 04", ""),
    item(STRIP_COLOR_05, "COLOR_05", ICON_STRIP_COLOR_05, "Color 05", ""),
    item(STRIP_COLOR_06, "COLOR_06", ICON_STRIP_COLOR_06, "Color 06", ""),
    item(STRIP_COLOR_07, "COLOR_07", ICON_STRIP_COLOR_07, "Color 07", ""),
    item(STRIP_COLOR_08, "COLOR_08", ICON_STRIP_COLOR_08, "Color 08", ""),
    item(STRIP_COLOR_09, "COLOR_09", ICON_STRIP_COLOR_09, "Color 09", ""),
];

pub static rna_enum_strip_scale_method_items: &[EnumPropertyItem] = &[
    item(SEQ_SCALE_TO_FIT, "FIT", 0, "Scale to Fit", "Fits the image bounds inside the canvas, avoiding crops while maintaining aspect ratio"),
    item(SEQ_SCALE_TO_FILL, "FILL", 0, "Scale to Fill", "Fills the canvas edge-to-edge, cropping if needed, while maintaining aspect ratio"),
    item(SEQ_STRETCH_TO_FILL, "STRETCH", 0, "Stretch to Fill", "Stretches image bounds to the canvas without preserving aspect ratio"),
    item(SEQ_USE_ORIGINAL_SIZE, "ORIGINAL", 0, "Use Original Size", "Display image at its original size"),
];

pub static rna_enum_strip_overlap_mode_items: &[EnumPropertyItem] = &[
    item(SEQ_OVERLAP_RIPPLE, "RIPPLE", ICON_SEQ_OVERLAP_RIPPLE, "Ripple", "Push the strips that are in the way further along the timeline, keeping the spacing between them intact"),
    item(SEQ_OVERLAP_OVERWRITE, "OVERWRITE", ICON_SEQ_OVERLAP_OVERWRITE, "Overwrite", "Replace the covered part of the strips that are in the way, trimming or splitting them"),
    item(SEQ_OVERLAP_SHUFFLE, "SHUFFLE", ICON_SEQ_OVERLAP_SHUFFLE, "Shuffle", "Move the transformed strips to the nearest free space, leaving every other strip where it is"),
];

pub static rna_enum_pitch_mode_items: &[EnumPropertyItem] = &[
    item(ePitchMode::PITCH_MODE_SEMITONES, "SEMITONES", 0, "Semitones", "Shift pitch using semitones and cents"),
    item(ePitchMode::PITCH_MODE_RATIO, "RATIO", 0, "Ratio", "Shift pitch using a direct ratio"),
];

pub static rna_enum_pitch_quality_items: &[EnumPropertyItem] = &[
    item(ePitchQuality::PITCH_QUALITY_HIGH, "HIGH", 0, "High", "Prioritize high-quality pitch processing"),
    item(ePitchQuality::PITCH_QUALITY_FAST, "FAST", 0, "Fast", "Prioritize speed over audio quality"),
    item(ePitchQuality::PITCH_QUALITY_CONSISTENT, "CONSISTENT", 0, "Consistent", "Prioritize consistency for dynamic pitch changes"),
];

fn rna_def_strip_element(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("StripElement", None);
    brna.def_struct_ui_text(srna, "Strip Element", "Sequence strip data for a single frame");
    brna.def_struct_sdna(srna, "StripElem");
    prop = brna.def_property(srna, "filename", PROP_STRING, PROP_FILENAME);
    brna.def_property_string_sdna(prop, None, Some("filename"));
    brna.def_property_ui_text(prop, "Filename", "Name of the source file");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripElement_update"));
    prop = brna.def_property(srna, "orig_width", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("orig_width"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Orig Width", "Original image width");
    prop = brna.def_property(srna, "orig_height", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("orig_height"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Orig Height", "Original image height");
    prop = brna.def_property(srna, "orig_fps", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("orig_fps"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Orig FPS", "Original frames per second");
}

fn rna_def_retiming_key(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("RetimingKey", None);
    brna.def_struct_ui_text(srna, "Retiming Key", "Key mapped to particular frame that can be moved to change playback speed");
    brna.def_struct_sdna(srna, "SeqRetimingKey");
    brna.def_struct_path_func(srna, Some("rna_Strip_retiming_key_path"));
    prop = brna.def_property(srna, "timeline_frame", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_Strip_retiming_key_frame_get"), Some("rna_Strip_retiming_key_frame_set"), None);
    brna.def_property_ui_text(prop, "Timeline Frame", "Position of retiming key in timeline");
    let mut func: FuncId = brna.def_function(srna, "remove", Some("rna_Strip_retiming_key_remove"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Remove retiming key");
}

fn rna_def_strip_crop(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("StripCrop", None);
    brna.def_struct_ui_text(srna, "Strip Crop", "Cropping parameters for a sequence strip");
    brna.def_struct_sdna(srna, "StripCrop");
    prop = brna.def_property(srna, "max_y", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("top"));
    brna.def_property_ui_text(prop, "Top", "Number of pixels to crop from the top");
    brna.def_property_ui_range(prop, 0.0, 4096.0, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripCrop_update"));
    prop = brna.def_property(srna, "min_y", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("bottom"));
    brna.def_property_ui_text(prop, "Bottom", "Number of pixels to crop from the bottom");
    brna.def_property_ui_range(prop, 0.0, 4096.0, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripCrop_update"));
    prop = brna.def_property(srna, "min_x", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("left"));
    brna.def_property_ui_text(prop, "Left", "Number of pixels to crop from the left side");
    brna.def_property_ui_range(prop, 0.0, 4096.0, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripCrop_update"));
    prop = brna.def_property(srna, "max_x", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("right"));
    brna.def_property_ui_text(prop, "Right", "Number of pixels to crop from the right side");
    brna.def_property_ui_range(prop, 0.0, 4096.0, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripCrop_update"));
    brna.def_struct_path_func(srna, Some("rna_StripCrop_path"));
}

pub(crate) static transform_filter_items: &[EnumPropertyItem] = &[
    item(SEQ_TRANSFORM_FILTER_AUTO, "AUTO", 0, "Auto", "Automatically choose filter based on scaling factor"),
    item(SEQ_TRANSFORM_FILTER_NEAREST, "NEAREST", 0, "Nearest", "Use nearest sample"),
    item(SEQ_TRANSFORM_FILTER_BILINEAR, "BILINEAR", 0, "Bilinear", "Interpolate between 2×2 samples"),
    item(SEQ_TRANSFORM_FILTER_CUBIC_MITCHELL, "CUBIC_MITCHELL", 0, "Cubic Mitchell", "Cubic Mitchell filter on 4×4 samples"),
    item(SEQ_TRANSFORM_FILTER_CUBIC_BSPLINE, "CUBIC_BSPLINE", 0, "Cubic B-Spline", "Cubic B-Spline filter (blurry but no ringing) on 4×4 samples"),
    item(SEQ_TRANSFORM_FILTER_BOX, "BOX", 0, "Box", "Averages source image samples that fall under destination pixel"),
];

fn rna_def_strip_transform(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("StripTransform", None);
    brna.def_struct_ui_text(srna, "Strip Transform", "Transform parameters for a sequence strip");
    brna.def_struct_sdna(srna, "StripTransform");
    prop = brna.def_property(srna, "scale_x", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("scale_x"));
    brna.def_property_ui_text(prop, "Scale X", "Scale along X axis");
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 3.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripTransform_update"));
    prop = brna.def_property(srna, "scale_y", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("scale_y"));
    brna.def_property_ui_text(prop, "Scale Y", "Scale along Y axis");
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 3.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripTransform_update"));
    prop = brna.def_property(srna, "offset_x", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_float_sdna(prop, None, Some("xofs"));
    brna.def_property_ui_text(prop, "Translate X", "Move along X axis");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, 3);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripTransform_update"));
    prop = brna.def_property(srna, "offset_y", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_float_sdna(prop, None, Some("yofs"));
    brna.def_property_ui_text(prop, "Translate Y", "Move along Y axis");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, 3);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripTransform_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_ui_text(prop, "Rotation", "Rotate around image center");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripTransform_update"));
    prop = brna.def_property(srna, "origin", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("origin"));
    brna.def_property_ui_text(prop, "Origin", "Origin of image for transformation");
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 3);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripTransform_update"));
    prop = brna.def_property(srna, "filter", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("filter"));
    brna.def_property_enum_items(prop, transform_filter_items);
    brna.def_property_enum_default(prop, SEQ_TRANSFORM_FILTER_AUTO);
    brna.def_property_ui_text(prop, "Filter", "Type of filter to use for image transformation");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripTransform_update"));
    brna.def_struct_path_func(srna, Some("rna_StripTransform_path"));
}

fn rna_def_strip_proxy(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("StripProxy", None);
    brna.def_struct_ui_text(srna, "Strip Proxy", "Proxy parameters for a sequence strip");
    brna.def_struct_sdna(srna, "StripProxy");
    prop = brna.def_property(srna, "directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("dirpath"));
    brna.def_property_ui_text(prop, "Directory", "Location to store the proxy files");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripProxy_update"));
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "Path", "Location of custom proxy file");
    brna.def_property_translation_context(prop, Some("File browser"));
    brna.def_property_string_funcs(prop, Some("rna_Strip_proxy_filepath_get"), Some("rna_Strip_proxy_filepath_length"), Some("rna_Strip_proxy_filepath_set"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripProxy_update"));
    prop = brna.def_property(srna, "use_overwrite", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("build_flags"), SEQ_PROXY_SKIP_EXISTING as i64);
    brna.def_property_ui_text(prop, "Overwrite", "Overwrite existing proxy files when building");
    prop = brna.def_property(srna, "build_25", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flags"), SEQ_PROXY_IMAGE_SIZE_25 as i64);
    brna.def_property_ui_text(prop, "25%", "Build 25% proxy resolution");
    prop = brna.def_property(srna, "build_50", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flags"), SEQ_PROXY_IMAGE_SIZE_50 as i64);
    brna.def_property_ui_text(prop, "50%", "Build 50% proxy resolution");
    prop = brna.def_property(srna, "build_75", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flags"), SEQ_PROXY_IMAGE_SIZE_75 as i64);
    brna.def_property_ui_text(prop, "75%", "Build 75% proxy resolution");
    prop = brna.def_property(srna, "build_100", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flags"), SEQ_PROXY_IMAGE_SIZE_100 as i64);
    brna.def_property_ui_text(prop, "100%", "Build 100% proxy resolution");
    prop = brna.def_property(srna, "quality", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("quality"));
    brna.def_property_ui_text(prop, "Quality", "Quality of proxies to build");
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, -1);
    prop = brna.def_property(srna, "use_proxy_custom_directory", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("storage"), SEQ_STORAGE_PROXY_CUSTOM_DIR as i64);
    brna.def_property_ui_text(prop, "Proxy Custom Directory", "Use a custom directory to store data");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "use_proxy_custom_file", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("storage"), SEQ_STORAGE_PROXY_CUSTOM_FILE as i64);
    brna.def_property_ui_text(prop, "Proxy Custom File", "Use a custom file to read proxy data from");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
}

fn rna_def_color_balance(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static method_items: &[EnumPropertyItem] = &[
        item(SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN, "LIFT_GAMMA_GAIN", 0, "Lift/Gamma/Gain", ""),
        item(SEQ_COLOR_BALANCE_METHOD_SLOPEOFFSETPOWER, "OFFSET_POWER_SLOPE", 0, "Offset/Power/Slope (ASC-CDL)", "ASC-CDL standard color correction"),
    ];
    srna = brna.def_struct("StripColorBalanceData", None);
    brna.def_struct_ui_text(srna, "Strip Color Balance Data", "Color balance parameters for a sequence strip and its modifiers");
    brna.def_struct_sdna(srna, "StripColorBalance");
    prop = brna.def_property(srna, "correction_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("method"));
    brna.def_property_enum_items(prop, method_items);
    brna.def_property_ui_text(prop, "Correction Method", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "lift", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Lift", "Color balance lift (shadows)");
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "gamma", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Gamma", "Color balance gamma (midtones)");
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "gain", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Gain", "Color balance gain (highlights)");
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "slope", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Slope", "Correction for highlights");
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Offset", "Correction for entire tonal range");
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "power", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Power", "Correction for midtones");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_ui_range(prop, 0.0, 2.0, 0.1, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "invert_lift", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_COLOR_BALANCE_INVERSE_LIFT as i64);
    brna.def_property_ui_text(prop, "Inverse Lift", "Invert the lift color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "invert_gamma", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_COLOR_BALANCE_INVERSE_GAMMA as i64);
    brna.def_property_ui_text(prop, "Inverse Gamma", "Invert the gamma color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "invert_gain", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_COLOR_BALANCE_INVERSE_GAIN as i64);
    brna.def_property_ui_text(prop, "Inverse Gain", "Invert the gain color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "invert_slope", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_COLOR_BALANCE_INVERSE_SLOPE as i64);
    brna.def_property_ui_text(prop, "Inverse Slope", "Invert the slope color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "invert_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_COLOR_BALANCE_INVERSE_OFFSET as i64);
    brna.def_property_ui_text(prop, "Inverse Offset", "Invert the offset color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    prop = brna.def_property(srna, "invert_power", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_COLOR_BALANCE_INVERSE_POWER as i64);
    brna.def_property_ui_text(prop, "Inverse Power", "Invert the power color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripColorBalance_update"));
    brna.def_struct_path_func(srna, Some("rna_StripColorBalance_path"));
}

fn rna_def_strip_color_balance(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("StripColorBalance", Some("StripColorBalanceData"));
    brna.def_struct_ui_text(srna, "Strip Color Balance", "Color balance parameters for a sequence strip");
    brna.def_struct_sdna(srna, "StripColorBalance");
}

pub(crate) static blend_mode_items: &[EnumPropertyItem] = &[
    item(STRIP_BLEND_REPLACE, "REPLACE", 0, "Replace", ""),
    item(STRIP_BLEND_CROSS, "CROSS", 0, "Cross", ""),
    item_opt(0, "", 0, None, None),
    item(STRIP_BLEND_DARKEN, "DARKEN", 0, "Darken", ""),
    item(STRIP_BLEND_MUL, "MULTIPLY", 0, "Multiply", ""),
    item(STRIP_BLEND_COLOR_BURN, "BURN", 0, "Color Burn", ""),
    item(STRIP_BLEND_LINEAR_BURN, "LINEAR_BURN", 0, "Linear Burn", ""),
    item_opt(0, "", 0, None, None),
    item(STRIP_BLEND_LIGHTEN, "LIGHTEN", 0, "Lighten", ""),
    item(STRIP_BLEND_SCREEN, "SCREEN", 0, "Screen", ""),
    item(STRIP_BLEND_DODGE, "DODGE", 0, "Color Dodge", ""),
    item(STRIP_BLEND_ADD, "ADD", 0, "Add", ""),
    item_opt(0, "", 0, None, None),
    item(STRIP_BLEND_OVERLAY, "OVERLAY", 0, "Overlay", ""),
    item(STRIP_BLEND_SOFT_LIGHT, "SOFT_LIGHT", 0, "Soft Light", ""),
    item(STRIP_BLEND_HARD_LIGHT, "HARD_LIGHT", 0, "Hard Light", ""),
    item(STRIP_BLEND_VIVID_LIGHT, "VIVID_LIGHT", 0, "Vivid Light", ""),
    item(STRIP_BLEND_LIN_LIGHT, "LINEAR_LIGHT", 0, "Linear Light", ""),
    item(STRIP_BLEND_PIN_LIGHT, "PIN_LIGHT", 0, "Pin Light", ""),
    item_opt(0, "", 0, None, None),
    item(STRIP_BLEND_DIFFERENCE, "DIFFERENCE", 0, "Difference", ""),
    item(STRIP_BLEND_EXCLUSION, "EXCLUSION", 0, "Exclusion", ""),
    item(STRIP_BLEND_SUB, "SUBTRACT", 0, "Subtract", ""),
    item_opt(0, "", 0, None, None),
    item(STRIP_BLEND_HUE, "HUE", 0, "Hue", ""),
    item(STRIP_BLEND_SATURATION, "SATURATION", 0, "Saturation", ""),
    item(STRIP_BLEND_BLEND_COLOR, "COLOR", 0, "Color", ""),
    item(STRIP_BLEND_VALUE, "VALUE", 0, "Value", ""),
    item_opt(0, "", 0, None, None),
    item(STRIP_BLEND_ALPHAOVER, "ALPHA_OVER", 0, "Alpha Over", ""),
    item(STRIP_BLEND_ALPHAUNDER, "ALPHA_UNDER", 0, "Alpha Under", ""),
    item(STRIP_BLEND_GAMCROSS, "GAMMA_CROSS", 0, "Gamma Cross", ""),
];

fn rna_def_strip_modifiers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "StripModifiers");
    srna = brna.def_struct("StripModifiers", None);
    brna.def_struct_sdna(srna, "Strip");
    brna.def_struct_ui_text(srna, "Strip Modifiers", "Collection of strip modifiers");
    func = brna.def_function(srna, "new", Some("rna_Strip_modifier_new"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new modifier");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "New name for the modifier");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_strip_modifier_type_items, eSeqModifierType_ColorBalance, "", "Modifier type to add");
    brna.def_property_translation_context(parm, Some("Sequence"));
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "modifier", "StripModifier", "", "Newly created modifier");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Strip_modifier_remove"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an existing modifier from the strip");
    parm = brna.def_pointer(func, "modifier", "StripModifier", "", "Modifier to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Strip_modifier_clear"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Remove all modifiers from the strip");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "StripModifier");
    brna.def_property_pointer_funcs(prop, Some("rna_Strip_active_modifier_get"), Some("rna_Strip_active_modifier_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Active Modifier", "The active strip modifier in the list");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
}

fn rna_def_strip(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static strip_type_items: &[EnumPropertyItem] = &[
        item(STRIP_TYPE_IMAGE, "IMAGE", 0, "Image", ""),
        item(STRIP_TYPE_META, "META", 0, "Meta", ""),
        item(STRIP_TYPE_SCENE, "SCENE", 0, "Scene", ""),
        item(STRIP_TYPE_MOVIE, "MOVIE", 0, "Movie", ""),
        item(STRIP_TYPE_MOVIECLIP, "MOVIECLIP", 0, "Clip", ""),
        item(STRIP_TYPE_MASK, "MASK", 0, "Mask", ""),
        item(STRIP_TYPE_SOUND, "SOUND", 0, "Sound", ""),
        item(STRIP_TYPE_CROSS, "CROSS", 0, "Crossfade", ""),
        item(STRIP_TYPE_ADD, "ADD", 0, "Add", ""),
        item(STRIP_TYPE_SUB, "SUBTRACT", 0, "Subtract", ""),
        item(STRIP_TYPE_ALPHAOVER, "ALPHA_OVER", 0, "Alpha Over", ""),
        item(STRIP_TYPE_ALPHAUNDER, "ALPHA_UNDER", 0, "Alpha Under", ""),
        item(STRIP_TYPE_GAMCROSS, "GAMMA_CROSS", 0, "Gamma Crossfade", ""),
        item(STRIP_TYPE_COMPOSITOR, "COMPOSITOR", 0, "Compositor", ""),
        item(STRIP_TYPE_MUL, "MULTIPLY", 0, "Multiply", ""),
        item(STRIP_TYPE_WIPE, "WIPE", 0, "Wipe", ""),
        item(STRIP_TYPE_GLOW, "GLOW", 0, "Glow", ""),
        item(STRIP_TYPE_COLOR, "COLOR", 0, "Color", ""),
        item(STRIP_TYPE_SPEED, "SPEED", 0, "Speed", ""),
        item(STRIP_TYPE_MULTICAM, "MULTICAM", 0, "Multicam Selector", ""),
        item(STRIP_TYPE_ADJUSTMENT, "ADJUSTMENT", 0, "Adjustment Layer", ""),
        item(STRIP_TYPE_GAUSSIAN_BLUR, "GAUSSIAN_BLUR", 0, "Gaussian Blur", ""),
        item(STRIP_TYPE_TEXT, "TEXT", 0, "Text", ""),
        item(STRIP_TYPE_COLORMIX, "COLORMIX", 0, "Color Mix", ""),
    ];
    srna = brna.def_struct("Strip", None);
    brna.def_struct_ui_text(srna, "Strip", "A single container for content in the Video Sequence Editor");
    brna.def_struct_refine_func(srna, Some("rna_Strip_refine"));
    brna.def_struct_path_func(srna, Some("rna_Strip_path"));
    brna.def_struct_ui_icon(srna, ICON_SEQ_STRIP);
    brna.def_struct_idprops_func(srna, Some("rna_Strip_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_Strip_system_idprops"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_Strip_name_get"), Some("rna_Strip_name_length"), Some("rna_Strip_name_set"));
    brna.def_property_string_maxlength(prop, 64 - 2);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, strip_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_translation_context(prop, Some("Sequence"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Whether the strip is selected");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER | NA_SELECTED, None);
    prop = brna.def_property(srna, "select_left_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_LEFTSEL as i64);
    brna.def_property_ui_text(prop, "Left Handle Selected", "Whether the left handle is selected");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER | NA_SELECTED, None);
    prop = brna.def_property(srna, "select_right_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_RIGHTSEL as i64);
    brna.def_property_ui_text(prop, "Right Handle Selected", "Whether the right handle is selected");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER | NA_SELECTED, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_MUTE as i64);
    brna.def_property_ui_icon(prop, ICON_CHECKBOX_HLT, -1);
    brna.def_property_ui_text(prop, "Mute", "Disable strip so that it does not contribute any output");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_mute_update"));
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_LOCK as i64);
    brna.def_property_boolean_funcs(prop, Some("rna_Strip_lock_get"), None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "Lock", "Lock strip so that it cannot be transformed");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "frame_final_duration", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Length", "The length of the contents of this strip after the handles are applied");
    brna.def_property_int_funcs(prop, Some("rna_Strip_duration_get"), Some("rna_Strip_duration_set"), Some("rna_Strip_duration_range"));
    brna.def_property_int_default_func(prop, Some("rna_Strip_duration_default"));
    brna.def_property_editable_func(prop, Some("rna_Strip_time_editable"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    brna.def_property_deprecated(prop, "Replaced by '.duration'.", 501, 600);
    prop = brna.def_property(srna, "duration", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Strip Duration", "Length of the strip in frames from left handle to right handle");
    brna.def_property_int_funcs(prop, Some("rna_Strip_duration_get"), Some("rna_Strip_duration_set"), Some("rna_Strip_duration_range"));
    brna.def_property_int_default_func(prop, Some("rna_Strip_duration_default"));
    brna.def_property_editable_func(prop, Some("rna_Strip_time_editable"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "frame_duration", PROP_INT, PROP_TIME);
    brna.def_property_int_funcs(prop, Some("rna_Strip_content_duration_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Length", "The length of the contents of this strip before the handles are applied");
    brna.def_property_deprecated(prop, "Replaced by '.content_duration'.", 501, 600);
    prop = brna.def_property(srna, "content_duration", PROP_INT, PROP_TIME);
    brna.def_property_int_funcs(prop, Some("rna_Strip_content_duration_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Content Duration", "Length of the underlying strip source in frames, excluding handles");
    prop = brna.def_property(srna, "frame_start", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("start"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Start Frame", "X position where the strip begins");
    brna.def_property_ui_range(prop, MINAFRAME as f64, MAXFRAME as f64, 100.0, 0);
    brna.def_property_float_funcs(prop, None, Some("rna_Strip_content_start_set"), None);
    brna.def_property_editable_func(prop, Some("rna_Strip_time_editable"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    brna.def_property_deprecated(prop, "Replaced by '.content_start'.", 501, 600);
    prop = brna.def_property(srna, "content_start", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("start"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Content Start", "Timeline frame where underlying strip source begins");
    brna.def_property_ui_range(prop, MINAFRAME as f64, MAXFRAME as f64, 100.0, 0);
    brna.def_property_float_funcs(prop, None, Some("rna_Strip_content_start_set"), None);
    brna.def_property_editable_func(prop, Some("rna_Strip_time_editable"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "content_end", PROP_INT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Content End", "Timeline frame where underlying strip source ends");
    brna.def_property_ui_range(prop, MINAFRAME as f64, MAXFRAME as f64, 100.0, 0);
    brna.def_property_int_funcs(prop, Some("rna_Strip_content_end_get"), None, None);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "frame_final_start", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("startdisp"));
    brna.def_property_int_funcs(prop, Some("rna_Strip_left_handle_get"), Some("rna_Strip_left_handle_set"), None);
    brna.def_property_int_default_func(prop, Some("rna_Strip_left_handle_default"));
    brna.def_property_editable_func(prop, Some("rna_Strip_time_editable"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Start Frame", "Start frame displayed in the sequence editor after offsets are applied, setting this is equivalent to moving the handle, not the actual start frame");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    brna.def_property_deprecated(prop, "Replaced by '.left_handle'.", 501, 600);
    prop = brna.def_property(srna, "left_handle", PROP_INT, PROP_TIME);
    brna.def_property_int_funcs(prop, Some("rna_Strip_left_handle_get"), Some("rna_Strip_left_handle_set"), Some("rna_Strip_left_handle_range"));
    brna.def_property_int_default_func(prop, Some("rna_Strip_left_handle_default"));
    brna.def_property_editable_func(prop, Some("rna_Strip_time_editable"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Left Handle", "Timeline frame of the left handle and the start frame of the strip");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "frame_final_end", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("enddisp"));
    brna.def_property_int_funcs(prop, Some("rna_Strip_right_handle_get"), Some("rna_Strip_right_handle_set"), Some("rna_Strip_right_handle_range"));
    brna.def_property_int_default_func(prop, Some("rna_Strip_right_handle_default"));
    brna.def_property_editable_func(prop, Some("rna_Strip_time_editable"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "End Frame", "End frame displayed in the sequence editor after offsets are applied");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    brna.def_property_deprecated(prop, "Replaced by '.right_handle'.", 501, 600);
    prop = brna.def_property(srna, "right_handle", PROP_INT, PROP_TIME);
    brna.def_property_int_funcs(prop, Some("rna_Strip_right_handle_get"), Some("rna_Strip_right_handle_set"), Some("rna_Strip_right_handle_range"));
    brna.def_property_int_default_func(prop, Some("rna_Strip_right_handle_default"));
    brna.def_property_editable_func(prop, Some("rna_Strip_time_editable"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "End Frame", "Timeline frame of the right handle, which is the first frame where the strip no longer contributes to the output");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "frame_offset_start", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("startofs"));
    brna.def_property_ui_text(prop, "Start Offset", "Offset from the start of the strip in frames");
    brna.def_property_float_funcs(prop, None, Some("rna_Strip_left_handle_offset_set"), Some("rna_Strip_left_handle_offset_range"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_frame_change_update"));
    brna.def_property_deprecated(prop, "Replaced by '.left_handle_offset'.", 501, 600);
    prop = brna.def_property(srna, "left_handle_offset", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("startofs"));
    brna.def_property_ui_text(prop, "Left Handle Offset", "Rightward frame offset of the left handle from the start of the strip content");
    brna.def_property_float_funcs(prop, None, Some("rna_Strip_left_handle_offset_set"), Some("rna_Strip_left_handle_offset_range"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_frame_change_update"));
    prop = brna.def_property(srna, "frame_offset_end", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("endofs"));
    brna.def_property_ui_text(prop, "End Offset", "Offset from the end of the strip in frames");
    brna.def_property_float_funcs(prop, None, Some("rna_Strip_right_handle_offset_set"), Some("rna_Strip_right_handle_offset_range"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_frame_change_update"));
    brna.def_property_deprecated(prop, "Replaced by '.right_handle_offset'.", 501, 600);
    prop = brna.def_property(srna, "right_handle_offset", PROP_FLOAT, PROP_TIME);
    brna.def_property_float_sdna(prop, None, Some("endofs"));
    brna.def_property_ui_text(prop, "Right Handle Offset", "Leftward frame offset of the right handle from the end of the strip content");
    brna.def_property_float_funcs(prop, None, Some("rna_Strip_right_handle_offset_set"), Some("rna_Strip_right_handle_offset_range"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_frame_change_update"));
    prop = brna.def_property(srna, "channel", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("channel"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 1.0, seq::MAX_CHANNELS as f64);
    brna.def_property_ui_text(prop, "Channel", "Vertical position of the strip");
    brna.def_property_int_funcs(prop, None, Some("rna_Strip_channel_set"), None);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "blend_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("blend_mode"));
    brna.def_property_enum_items(prop, blend_mode_items);
    brna.def_property_enum_default(prop, STRIP_TYPE_ALPHAOVER);
    brna.def_property_ui_text(prop, "Blending Mode", "Method for controlling how the strip combines with other strips");
    brna.def_property_translation_context(prop, Some("Color"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "blend_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Blend Opacity", "Percentage of how much the strip's colors affect other strips");
    brna.def_property_float_funcs(prop, Some("rna_Strip_opacity_get"), Some("rna_Strip_opacity_set"), None);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "effect_fader", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 3);
    brna.def_property_float_sdna(prop, None, Some("effect_fader"));
    brna.def_property_ui_text(prop, "Effect Fader Position", "Custom fade value");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "use_default_fade", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_USE_EFFECT_DEFAULT_FADE as i64);
    brna.def_property_ui_text(prop, "Use Default Fade", "Fade effect using the built-in default (usually makes the transition as long as the effect strip)");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "color_tag", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("color_tag"));
    brna.def_property_enum_funcs(prop, Some("rna_Strip_color_tag_get"), Some("rna_Strip_color_tag_set"), None);
    brna.def_property_enum_items(prop, rna_enum_strip_color_items);
    brna.def_property_ui_text(prop, "Strip Color", "Color tag for a strip");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "modifiers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "StripModifier");
    brna.def_property_ui_text(prop, "Modifiers", "Modifiers affecting this strip");
    rna_def_strip_modifiers(brna, prop);
    prop = brna.def_property(srna, "show_retiming_keys", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_editable_func(prop, Some("rna_Strip_retimable"));
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_SHOW_RETIMING as i64);
    brna.def_property_ui_text(prop, "Show Retiming Keys", "Show retiming keys, so they can be moved");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "connections", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("connections"), None);
    brna.def_property_struct_type(prop, "Strip");
    brna.def_property_collection_funcs(prop, None, None, None, Some("rna_Strip_connections_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Connected Strips", "Other strips currently connected to this strip");
    api_strip(brna, srna);
}

fn rna_def_channel(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SequenceTimelineChannel", None);
    brna.def_struct_sdna(srna, "SeqTimelineChannel");
    brna.def_struct_path_func(srna, Some("rna_SeqTimelineChannel_path"));
    brna.def_struct_ui_text(srna, "Channel", "");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, 64);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, None, None, Some("rna_SequenceTimelineChannel_name_set"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "number", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_SequenceTimelineChannel_number_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Number", "Channel number");
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_CHANNEL_LOCK as i64);
    brna.def_property_ui_text(prop, "Lock channel", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_CHANNEL_MUTE as i64);
    brna.def_property_ui_text(prop, "Mute channel", "");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_SequenceTimelineChannel_mute_update"));
}

fn rna_def_strips_top_level(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("StripsTopLevel", None);
    brna.def_struct_sdna(srna, "Editing");
    brna.def_struct_ui_text(srna, "Strips", "Collection of Strips");
    api_strips(brna, srna, false);
}

fn rna_def_editor(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    let mut prop: PropId;
    static editing_storage_items: &[EnumPropertyItem] = &[
        item(0, "PER_STRIP", 0, "Per Strip", "Store proxies using per strip settings"),
        item(SEQ_EDIT_PROXY_DIR_STORAGE, "PROJECT", 0, "Project", "Store proxies using project directory"),
    ];
    srna = brna.def_struct("SequenceEditor", None);
    brna.def_struct_ui_text(srna, "Sequence Editor", "Sequence editing data for a Scene data-block");
    brna.def_struct_path_func(srna, Some("rna_SequenceEditor_path"));
    brna.def_struct_ui_icon(srna, ICON_SEQUENCE);
    brna.def_struct_sdna(srna, "Editing");
    rna_def_strips_top_level(brna);
    prop = brna.def_property(srna, "strips", PROP_COLLECTION, PROP_NONE);
    brna.def_property_srna(prop, "StripsTopLevel");
    brna.def_property_collection_sdna(prop, None, Some("seqbase"), None);
    brna.def_property_struct_type(prop, "Strip");
    brna.def_property_ui_text(prop, "Strips", "Top-level strips only");
    prop = brna.def_property(srna, "strips_all", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("seqbase"), None);
    brna.def_property_struct_type(prop, "Strip");
    brna.def_property_ui_text(prop, "All Strips", "All strips, recursively including those inside metastrips");
    brna.def_property_collection_funcs(prop, Some("rna_SequenceEditor_strips_all_begin"), Some("rna_SequenceEditor_strips_all_next"), Some("rna_SequenceEditor_strips_all_end"), Some("rna_SequenceEditor_strips_all_get"), None, None, Some("rna_SequenceEditor_strips_all_lookup_string"), None);
    prop = brna.def_property(srna, "meta_stack", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("metastack"), None);
    brna.def_property_struct_type(prop, "Strip");
    brna.def_property_ui_text(prop, "Meta Stack", "Meta strip stack, last is currently edited meta strip");
    brna.def_property_collection_funcs(prop, None, None, None, Some("rna_SequenceEditor_meta_stack_get"), None, None, None, None);
    prop = brna.def_property(srna, "channels", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("channels"), None);
    brna.def_property_struct_type(prop, "SequenceTimelineChannel");
    brna.def_property_ui_text(prop, "Channels", "");
    prop = brna.def_property(srna, "active_strip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("act_strip"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Strip", "Sequencer's active strip");
    prop = brna.def_property(srna, "selected_retiming_keys", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Retiming Key Selection Status", "");
    brna.def_property_boolean_funcs(prop, Some("rna_SequenceEditor_selected_retiming_key_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "show_overlay_frame", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay_frame_flag"), SEQ_EDIT_OVERLAY_FRAME_SHOW as i64);
    brna.def_property_ui_text(prop, "Show Overlay", "Partial overlay on top of the sequencer with a frame offset");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "use_overlay_frame_lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("overlay_frame_flag"), SEQ_EDIT_OVERLAY_FRAME_ABS as i64);
    brna.def_property_ui_text(prop, "Overlay Lock", "");
    brna.def_property_boolean_funcs(prop, None, Some("rna_SequenceEditor_overlay_lock_set"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "show_missing_media", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("show_missing_media_flag"), SEQ_EDIT_SHOW_MISSING_MEDIA as i64);
    brna.def_property_ui_text(prop, "Show Missing Media", "Render missing images/movies with a solid magenta color");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_update_cache"));
    prop = brna.def_property(srna, "overlay_frame", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Overlay Offset", "Number of frames to offset");
    brna.def_property_int_funcs(prop, Some("rna_SequenceEditor_overlay_frame_get"), Some("rna_SequenceEditor_overlay_frame_set"), None);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, None);
    prop = brna.def_property(srna, "proxy_storage", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, editing_storage_items);
    brna.def_property_ui_text(prop, "Proxy Storage", "How to store proxies for this project");
    brna.def_property_translation_context(prop, Some("Sequence"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_update_cache"));
    prop = brna.def_property(srna, "proxy_dir", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("proxy_dir"));
    brna.def_property_ui_text(prop, "Proxy Directory", "");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_update_cache"));
    prop = brna.def_property(srna, "use_cache_raw", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_flag"), SEQ_CACHE_STORE_RAW as i64);
    brna.def_property_ui_text(prop, "Cache Raw", "Cache raw images read from disk, for faster tweaking of strip parameters at the cost of memory usage");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_cache_settings_changed"));
    prop = brna.def_property(srna, "use_cache_final", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_flag"), SEQ_CACHE_STORE_FINAL_OUT as i64);
    brna.def_property_ui_text(prop, "Cache Final", "Cache final image for each frame");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_SEQUENCER, Some("rna_SequenceEditor_cache_settings_changed"));
    prop = brna.def_property(srna, "use_prefetch", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cache_flag"), SEQ_CACHE_PREFETCH_ENABLE as i64);
    brna.def_property_ui_text(prop, "Prefetch Frames", "Render frames ahead of current frame in the background for faster playback");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "cache_raw_size", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_SequenceEditor_get_cache_raw_size"), None, None);
    brna.def_property_ui_text(prop, "Raw Cache Size", "Size of raw source images cache in megabytes");
    prop = brna.def_property(srna, "cache_final_size", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_SequenceEditor_get_cache_final_size"), None, None);
    brna.def_property_ui_text(prop, "Final Cache Size", "Size of final rendered images cache in megabytes");
    func = brna.def_function(srna, "display_stack", Some("rna_SequenceEditor_display_stack"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Display strips stack");
    parm = brna.def_pointer(func, "meta_sequence", "Strip", "Meta Strip", "Meta to display its stack");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_filter_video(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    static alpha_mode_items: &[EnumPropertyItem] = &[
        item(SEQ_ALPHA_STRAIGHT, "STRAIGHT", 0, "Straight", "RGB channels in transparent pixels are unaffected by the alpha channel"),
        item(SEQ_ALPHA_PREMUL, "PREMUL", 0, "Premultiplied", "RGB channels in transparent pixels are multiplied by the alpha channel"),
    ];
    prop = brna.def_property(srna, "use_deinterlace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_DEINTERLACE as i64);
    brna.def_property_ui_text(prop, "Deinterlace", "Remove fields from video movies");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_reopen_files_update"));
    prop = brna.def_property(srna, "alpha_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, alpha_mode_items);
    brna.def_property_ui_text(prop, "Alpha Mode", "Representation of alpha information in the RGBA pixels");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_flip_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_FLIPX as i64);
    brna.def_property_ui_text(prop, "Flip X", "Flip on the X axis");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_flip_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_FLIPY as i64);
    brna.def_property_ui_text(prop, "Flip Y", "Flip on the Y axis");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_float", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_MAKE_FLOAT as i64);
    brna.def_property_ui_text(prop, "Convert Float", "Convert input to float data");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_reverse_frames", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_REVERSE_FRAMES as i64);
    brna.def_property_ui_text(prop, "Reverse Frames", "Reverse frame order");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "color_multiply", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("mul"));
    brna.def_property_range(prop, 0.0, 20.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Multiply Colors", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "multiply_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_MULTIPLY_ALPHA as i64);
    brna.def_property_ui_text(prop, "Multiply Alpha", "Multiply alpha along with color channels");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "color_saturation", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("sat"));
    brna.def_property_range(prop, 0.0, 20.0);
    brna.def_property_ui_range(prop, 0.0, 2.0, 3.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Saturation", "Adjust the intensity of the input's color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "strobe", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 30.0);
    brna.def_property_ui_text(prop, "Strobe", "Only display every nth frame");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "transform", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("data->transform"));
    brna.def_property_ui_text(prop, "Transform", "");
    prop = brna.def_property(srna, "crop", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("data->crop"));
    brna.def_property_ui_text(prop, "Crop", "");
}

fn rna_def_proxy(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "use_proxy", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_USE_PROXY as i64);
    brna.def_property_ui_text(prop, "Use Proxy", "Use a preview proxy for this strip");
    brna.def_property_boolean_funcs(prop, None, Some("rna_Strip_use_proxy_set"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "proxy", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("data->proxy"));
    brna.def_property_ui_text(prop, "Proxy", "");
}

fn rna_def_input(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "animation_offset_start", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("anim_startofs"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, None, Some("rna_Strip_content_trim_start_set"), Some("rna_Strip_content_trim_start_range"));
    brna.def_property_ui_text(prop, "Animation Start Offset", "Animation start offset (trim start)");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    brna.def_property_deprecated(prop, "Replaced by '.content_trim_start'.", 501, 600);
    prop = brna.def_property(srna, "content_trim_start", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("anim_startofs"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, None, Some("rna_Strip_content_trim_start_set"), Some("rna_Strip_content_trim_start_range"));
    brna.def_property_ui_text(prop, "Content Trim Start", "Number of frames to ignore from the start of the underlying source. The source content is trimmed, and previous frames are turned into holds");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    prop = brna.def_property(srna, "animation_offset_end", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("anim_endofs"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, None, Some("rna_Strip_content_trim_end_set"), Some("rna_Strip_content_trim_end_range"));
    brna.def_property_ui_text(prop, "Animation End Offset", "Animation end offset (trim end)");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
    brna.def_property_deprecated(prop, "Replaced by '.content_trim_end'.", 501, 600);
    prop = brna.def_property(srna, "content_trim_end", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("anim_endofs"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, None, Some("rna_Strip_content_trim_end_set"), Some("rna_Strip_content_trim_end_range"));
    brna.def_property_ui_text(prop, "Content Trim End", "Number of frames to ignore from the end of the underlying source. The source content is trimmed, and future frames are turned into holds");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_preprocessed_update"));
}

fn rna_def_effect_inputs(brna: &mut BlenderRna, srna: StructId, count: i32) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "input_count", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_Strip_input_count_get"), None, None);
    if count >= 1 {
        prop = brna.def_property(srna, "input_1", PROP_POINTER, PROP_NONE);
        brna.def_property_pointer_sdna(prop, None, Some("input1"));
        brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
        brna.def_property_pointer_funcs(prop, None, Some("rna_Strip_input_1_set"), None, None);
        brna.def_property_ui_text(prop, "Input 1", "First input for the effect strip");
    }
    if count >= 2 {
        prop = brna.def_property(srna, "input_2", PROP_POINTER, PROP_NONE);
        brna.def_property_pointer_sdna(prop, None, Some("input2"));
        brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
        brna.def_property_pointer_funcs(prop, None, Some("rna_Strip_input_2_set"), None, None);
        brna.def_property_ui_text(prop, "Input 2", "Second input for the effect strip");
    }
}

fn rna_def_color_management(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "colorspace_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("data->colorspace_settings"));
    brna.def_property_struct_type(prop, "ColorManagedInputColorspaceSettings");
    brna.def_property_ui_text(prop, "Color Space Settings", "Input color space settings");
}

fn rna_def_movie_types(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "fps", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "FPS", "Frames per second");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_Strip_fps_get"), None, None);
}

fn rna_def_retiming_keys(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId = brna.def_property(srna, "retiming_keys", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("retiming_keys"), None);
    brna.def_property_struct_type(prop, "RetimingKey");
    brna.def_property_ui_text(prop, "Retiming Keys", "");
    brna.def_property_collection_funcs(prop, Some("rna_Strip_retiming_keys_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Strip_retiming_keys_length"), None, None, None);
    brna.def_property_srna(prop, "RetimingKeys");
}

fn rna_def_image(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ImageStrip", Some("Strip"));
    brna.def_struct_ui_text(srna, "Image Strip", "Sequence strip to load one or more images");
    brna.def_struct_sdna(srna, "Strip");
    prop = brna.def_property(srna, "directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("data->dirpath"));
    brna.def_property_ui_text(prop, "Directory", "");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "elements", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("data->stripdata"), None);
    brna.def_property_struct_type(prop, "StripElement");
    brna.def_property_ui_text(prop, "Elements", "");
    brna.def_property_collection_funcs(prop, Some("rna_Strip_elements_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Strip_elements_length"), None, None, None);
    api_strip_elements(brna, prop);
    rna_def_retiming_keys(brna, srna);
    prop = brna.def_property(srna, "use_multiview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_USE_VIEWS as i64);
    brna.def_property_ui_text(prop, "Use Multi-View", "Use Multiple Views (when available)");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_views_format_update"));
    prop = brna.def_property(srna, "views_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("views_format"));
    brna.def_property_enum_items(prop, rna_enum_views_format_items);
    brna.def_property_ui_text(prop, "Views Format", "Mode to load image views");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Strip_views_format_update"));
    prop = brna.def_property(srna, "stereo_3d_format", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("stereo3d_format"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "Stereo3dFormat");
    brna.def_property_ui_text(prop, "Stereo 3D Format", "Settings for stereo 3D");
    rna_def_filter_video(brna, srna);
    rna_def_proxy(brna, srna);
    rna_def_input(brna, srna);
    rna_def_color_management(brna, srna);
}

fn rna_def_strips_meta(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("StripsMeta", None);
    brna.def_struct_sdna(srna, "Strip");
    brna.def_struct_ui_text(srna, "Strips", "Collection of Strips");
    api_strips(brna, srna, true);
}

fn rna_def_audio_options(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "volume", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("volume"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Volume", "Playback volume of the sound");
    brna.def_property_translation_context(prop, Some("Sound"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_audio_update"));
}

fn rna_def_meta(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    srna = brna.def_struct("MetaStrip", Some("Strip"));
    brna.def_struct_ui_text(srna, "Meta Strip", "Sequence strip to group other strips as a single sequence strip");
    brna.def_struct_sdna(srna, "Strip");
    rna_def_strips_meta(brna);
    prop = brna.def_property(srna, "strips", PROP_COLLECTION, PROP_NONE);
    brna.def_property_srna(prop, "StripsMeta");
    brna.def_property_collection_sdna(prop, None, Some("seqbase"), None);
    brna.def_property_struct_type(prop, "Strip");
    brna.def_property_ui_text(prop, "Strips", "Strips nested in meta strip");
    prop = brna.def_property(srna, "channels", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("channels"), None);
    brna.def_property_struct_type(prop, "SequenceTimelineChannel");
    brna.def_property_ui_text(prop, "Channels", "");
    func = brna.def_function(srna, "separate", Some("rna_Strip_separate"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Separate meta");
    rna_def_audio_options(brna, srna);
    rna_def_filter_video(brna, srna);
    rna_def_proxy(brna, srna);
    rna_def_input(brna, srna);
}

fn rna_def_scene(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static scene_input_items: &[EnumPropertyItem] = &[
        item(0, "CAMERA", ICON_VIEW3D, "Camera", "Use the Scene's 3D camera as input"),
        item(SEQ_SCENE_STRIPS, "SEQUENCER", ICON_SEQUENCE, "Sequencer", "Use the Scene's Sequencer timeline as input"),
    ];
    srna = brna.def_struct("SceneStrip", Some("Strip"));
    brna.def_struct_ui_text(srna, "Scene Strip", "Sequence strip using the rendered image of a scene");
    brna.def_struct_sdna(srna, "Strip");
    prop = brna.def_property(srna, "scene", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK | PROP_CONTEXT_UPDATE);
    brna.def_property_pointer_funcs(prop, None, Some("rna_SceneStrip_scene_set"), None, None);
    brna.def_property_ui_text(prop, "Scene", "Scene that this strip uses");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_scene_sync_update"));
    prop = brna.def_property(srna, "scene_camera", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Camera_object_poll"));
    brna.def_property_ui_text(prop, "Camera Override", "Override the scene's active camera");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_scene_sync_update"));
    prop = brna.def_property(srna, "view_layer", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ViewLayer");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_pointer_funcs(prop, Some("rna_SceneStrip_view_layer_get"), Some("rna_SceneStrip_view_layer_set"), None, Some("rna_SceneStrip_view_layer_poll"));
    brna.def_property_ui_text(prop, "View Layer", "View Layer of the scene to render (uses the default if unset)");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_scene_sync_update"));
    prop = brna.def_property(srna, "scene_input", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, scene_input_items);
    brna.def_property_ui_text(prop, "Input", "Input type to use for the Scene strip");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_use_strip"));
    prop = brna.def_property(srna, "use_annotations", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SEQ_SCENE_NO_ANNOTATION as i64);
    brna.def_property_ui_text(prop, "Use Annotations", "Show Annotations in OpenGL previews");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    rna_def_retiming_keys(brna, srna);
    rna_def_audio_options(brna, srna);
    rna_def_filter_video(brna, srna);
    rna_def_proxy(brna, srna);
    rna_def_input(brna, srna);
    rna_def_movie_types(brna, srna);
}

fn rna_def_movie(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("MovieStrip", Some("Strip"));
    brna.def_struct_ui_text(srna, "Movie Strip", "Sequence strip to load a video");
    brna.def_struct_sdna(srna, "Strip");
    prop = brna.def_property(srna, "stream_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("streamindex"));
    brna.def_property_range(prop, 0.0, 20.0);
    brna.def_property_ui_text(prop, "Stream Index", "For files with several movie streams, use the stream with the given index");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_reopen_files_update"));
    prop = brna.def_property(srna, "elements", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("data->stripdata"), None);
    brna.def_property_struct_type(prop, "StripElement");
    brna.def_property_ui_text(prop, "Elements", "");
    brna.def_property_collection_funcs(prop, Some("rna_Strip_elements_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Strip_elements_length"), None, None, None);
    rna_def_retiming_keys(brna, srna);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "File", "");
    brna.def_property_string_funcs(prop, Some("rna_Strip_filepath_get"), Some("rna_Strip_filepath_length"), Some("rna_Strip_filepath_set"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_filepath_update"));
    func = brna.def_function(srna, "reload_if_needed", Some("rna_MovieStrip_reload_if_needed"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    parm = brna.def_boolean(func, "can_produce_frames", false, "Can Produce Frames", "True if the strip can produce frames, False otherwise");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "metadata", Some("rna_MovieStrip_metadata_get"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Retrieve metadata of the movie file");
    parm = brna.def_pointer(func, "metadata", "IDPropertyWrapPtr", "", "Dict-like object containing the metadata");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "use_multiview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_USE_VIEWS as i64);
    brna.def_property_ui_text(prop, "Use Multi-View", "Use Multiple Views (when available)");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_views_format_update"));
    prop = brna.def_property(srna, "views_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("views_format"));
    brna.def_property_enum_items(prop, rna_enum_views_format_items);
    brna.def_property_ui_text(prop, "Views Format", "Mode to load movie views");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Strip_views_format_update"));
    prop = brna.def_property(srna, "stereo_3d_format", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("stereo3d_format"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "Stereo3dFormat");
    brna.def_property_ui_text(prop, "Stereo 3D Format", "Settings for stereo 3D");
    rna_def_filter_video(brna, srna);
    rna_def_proxy(brna, srna);
    rna_def_input(brna, srna);
    rna_def_color_management(brna, srna);
    rna_def_movie_types(brna, srna);
}

fn rna_def_movieclip(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MovieClipStrip", Some("Strip"));
    brna.def_struct_ui_text(srna, "MovieClip Strip", "Sequence strip to load a video from the clip editor");
    brna.def_struct_sdna(srna, "Strip");
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Movie Clip", "Movie clip that this strip uses");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "undistort", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("clip_flag"), SEQ_MOVIECLIP_RENDER_UNDISTORTED as i64);
    brna.def_property_ui_text(prop, "Undistort Clip", "Use the undistorted version of the clip");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "stabilize2d", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("clip_flag"), SEQ_MOVIECLIP_RENDER_STABILIZED as i64);
    brna.def_property_ui_text(prop, "Stabilize 2D Clip", "Use the 2D stabilized version of the clip");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    rna_def_filter_video(brna, srna);
    rna_def_input(brna, srna);
    rna_def_movie_types(brna, srna);
}

fn rna_def_mask(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MaskStrip", Some("Strip"));
    brna.def_struct_ui_text(srna, "Mask Strip", "Sequence strip to load a video from a mask");
    brna.def_struct_sdna(srna, "Strip");
    prop = brna.def_property(srna, "mask", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mask", "Mask that this strip uses");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    rna_def_filter_video(brna, srna);
    rna_def_input(brna, srna);
}

fn rna_def_sound(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SoundStrip", Some("Strip"));
    brna.def_struct_ui_text(srna, "Sound Strip", "Sequence strip defining a sound to be played over a period of time");
    brna.def_struct_sdna(srna, "Strip");
    prop = brna.def_property(srna, "sound", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Sound");
    brna.def_property_ui_text(prop, "Sound", "Sound data-block used by this strip");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_sound_update"));
    rna_def_audio_options(brna, srna);
    prop = brna.def_property(srna, "pan", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("pan"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -2.0, 2.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Pan", "Playback panning of the sound (only for Mono sources)");
    brna.def_property_translation_context(prop, Some("Sound"));
    brna.def_property_float_funcs(prop, None, None, Some("rna_Strip_pan_range"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_audio_update"));
    prop = brna.def_property(srna, "sound_offset", PROP_FLOAT, PROP_TIME_ABSOLUTE);
    brna.def_property_float_sdna(prop, None, Some("sound_offset"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Sound Offset", "Subframe offset of the sound source start expressed in seconds");
    brna.def_property_translation_context(prop, Some("Sound"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_audio_update"));
    prop = brna.def_property(srna, "show_waveform", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_AUDIO_DRAW_WAVEFORM as i64);
    brna.def_property_ui_text(prop, "Display Waveform", "Display the audio waveform inside the strip");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "pitch_correction", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_AUDIO_PITCH_CORRECTION);
    brna.def_property_ui_text(prop, "Preserve Pitch", "Maintain the original pitch of the audio when changing playback speed");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_sound_update"));
    rna_def_retiming_keys(brna, srna);
    rna_def_input(brna, srna);
}

fn rna_def_effect(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("EffectStrip", Some("Strip"));
    brna.def_struct_ui_text(srna, "Effect Strip", "Sequence strip applying an effect on the images created by other strips");
    brna.def_struct_sdna(srna, "Strip");
    rna_def_filter_video(brna, srna);
    rna_def_proxy(brna, srna);
}

fn rna_def_multicam(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "multicam_source", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("multicam_source"));
    brna.def_property_range(prop, 0.0, 127.0);
    brna.def_property_ui_text(prop, "Multicam Source Channel", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    rna_def_input(brna, srna);
}

fn rna_def_wipe(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    static wipe_type_items: &[EnumPropertyItem] = &[
        item(SEQ_WIPE_SINGLE, "SINGLE", 0, "Single", ""),
        item(SEQ_WIPE_DOUBLE, "DOUBLE", 0, "Double", ""),
        item(SEQ_WIPE_IRIS, "IRIS", 0, "Iris", ""),
        item(SEQ_WIPE_CLOCK, "CLOCK", 0, "Clock", ""),
    ];
    static wipe_direction_items: &[EnumPropertyItem] = &[
        item(0, "OUT", 0, "Out", ""),
        item(1, "IN", 0, "In", ""),
    ];
    brna.def_struct_sdna_from(srna, "WipeVars", Some("effectdata"));
    prop = brna.def_property(srna, "blur_width", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("edgeWidth"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Blur Width", "Width of the blur for the transition, in percentage relative to the image size");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, -1.5707964, 1.5707964);
    brna.def_property_ui_text(prop, "Angle", "Angle of the transition");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("forward"));
    brna.def_property_enum_items(prop, wipe_direction_items);
    brna.def_property_ui_text(prop, "Direction", "Whether to fade in or out");
    brna.def_property_translation_context(prop, Some("Sequence"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "transition_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("wipetype"));
    brna.def_property_enum_items(prop, wipe_type_items);
    brna.def_property_translation_context(prop, Some("Sequence"));
    brna.def_property_ui_text(prop, "Transition Type", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
}

fn rna_def_glow(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "GlowVars", Some("effectdata"));
    prop = brna.def_property(srna, "threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fMini"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Threshold", "Minimum intensity to trigger a glow");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "clamp", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fClamp"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Clamp", "Brightness limit of intensity");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "boost_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("fBoost"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Boost Factor", "Brightness multiplier");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "blur_radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("dDist"));
    brna.def_property_range(prop, 0.5, 20.0);
    brna.def_property_ui_text(prop, "Blur Distance", "Radius of glow effect");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "quality", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("dQuality"));
    brna.def_property_range(prop, 1.0, 5.0);
    brna.def_property_ui_text(prop, "Quality", "Accuracy of the blur effect");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_only_boost", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("bNoComp"), 0);
    brna.def_property_ui_text(prop, "Only Boost", "Show the glow buffer only");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
}

fn rna_def_compositor_effect_nodes_properties(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("SequencerCompositorEffectProperties", None);
    brna.def_struct_ui_text(srna, "Sequencer Compositor Effect Properties", "");
    brna.def_struct_refine_func(srna, Some("rna_SequencerCompositorEffectProperties_refine"));
    brna.def_struct_system_idprops_func(srna, Some("rna_SequencerCompositorEffect_idprops"));
    brna.def_struct_path_func(srna, Some("rna_SequencerCompositorEffectProperties_path"));
    srna = brna.def_struct("SequencerCompositorEffectPropertiesEmpty", None);
    brna.def_struct_ui_text(srna, "Sequencer Compositor Effect Empty Properties", "");
    brna.def_struct_system_idprops_func(srna, Some("rna_SequencerCompositorEffect_idprops"));
    brna.def_struct_path_func(srna, Some("rna_SequencerCompositorEffectProperties_path"));
}

fn rna_def_compositor_effect(brna: &mut BlenderRna, srna: StructId) {
    brna.def_struct_sdna_from(srna, "CompositorEffectVars", Some("effectdata"));
    let mut prop: PropId = brna.def_property(srna, "node_group", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Node Group", "Node group that controls what this effect does");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Compositor_node_group_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_CompositorEffect_node_group_update"));
    prop = brna.def_property(srna, "properties", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SequencerCompositorEffectProperties");
    brna.def_property_ui_text(prop, "Properties", "");
    brna.def_property_pointer_funcs(prop, Some("rna_SequencerCompositorEffectProperties_get"), None, None, None);
}

fn rna_def_solid_color(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "SolidColorVars", Some("effectdata"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("col"));
    brna.def_property_ui_text(prop, "Color", "Effect Strip color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "width", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("width"));
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_int_default_func(prop, Some("rna_ColorStrip_width_default"));
    brna.def_property_ui_text(prop, "Width", "Width of the color strip in pixels");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "height", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("height"));
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_int_default_func(prop, Some("rna_ColorStrip_height_default"));
    brna.def_property_ui_text(prop, "Height", "Height of the color strip in pixels");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
}

fn rna_def_speed_control(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "SpeedControlVars", Some("effectdata"));
    static speed_control_items: &[EnumPropertyItem] = &[
        item(SEQ_SPEED_STRETCH, "STRETCH", 0, "Stretch", "Adjust input playback speed, so its duration fits strip length"),
        item(SEQ_SPEED_MULTIPLY, "MULTIPLY", 0, "Multiply", "Multiply with the speed factor"),
        item(SEQ_SPEED_FRAME_NUMBER, "FRAME_NUMBER", 0, "Frame Number", "Frame number of the input strip"),
        item(SEQ_SPEED_LENGTH, "LENGTH", 0, "Length", "Percentage of the input strip length"),
    ];
    prop = brna.def_property(srna, "speed_control", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("speed_control_type"));
    brna.def_property_enum_items(prop, speed_control_items);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Speed Control", "Speed control method");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "speed_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("speed_fader"));
    brna.def_property_ui_text(prop, "Multiply Factor", "Multiply the current speed of the strip with this number or remap current frame to this frame");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "speed_frame_number", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("speed_fader_frame_number"));
    brna.def_property_ui_text(prop, "Frame Number", "Frame number of input strip");
    brna.def_property_ui_range(prop, 0.0, MAXFRAME as f64, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "speed_length", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_float_sdna(prop, None, Some("speed_fader_length"));
    brna.def_property_ui_text(prop, "Length", "Percentage of input strip length");
    brna.def_property_ui_range(prop, 0.0, 100.0, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_frame_interpolate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SEQ_SPEED_USE_INTERPOLATION as i64);
    brna.def_property_ui_text(prop, "Frame Interpolation", "Do crossfade blending between current and next frame");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
}

fn rna_def_gaussian_blur(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "GaussianBlurVars", Some("effectdata"));
    prop = brna.def_property(srna, "size_x", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Size X", "Size of the blur along X axis");
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "size_y", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Size Y", "Size of the blur along Y axis");
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
}

fn rna_def_text(brna: &mut BlenderRna, srna: StructId) {
    static text_alignment_x_items: &[EnumPropertyItem] = &[
        item(SEQ_TEXT_ALIGN_X_LEFT, "LEFT", ICON_ALIGN_LEFT, "Left", ""),
        item(SEQ_TEXT_ALIGN_X_CENTER, "CENTER", ICON_ALIGN_CENTER, "Center", ""),
        item(SEQ_TEXT_ALIGN_X_RIGHT, "RIGHT", ICON_ALIGN_RIGHT, "Right", ""),
    ];
    static text_anchor_x_items: &[EnumPropertyItem] = &[
        item(SEQ_TEXT_ANCHOR_X_LEFT, "LEFT", ICON_ANCHOR_LEFT, "Left", ""),
        item(SEQ_TEXT_ANCHOR_X_CENTER, "CENTER", ICON_ANCHOR_CENTER, "Center", ""),
        item(SEQ_TEXT_ANCHOR_X_RIGHT, "RIGHT", ICON_ANCHOR_RIGHT, "Right", ""),
    ];
    static text_anchor_y_items: &[EnumPropertyItem] = &[
        item(SEQ_TEXT_ANCHOR_Y_TOP, "TOP", ICON_ANCHOR_TOP, "Top", ""),
        item(SEQ_TEXT_ANCHOR_Y_CENTER, "CENTER", ICON_ANCHOR_CENTER, "Center", ""),
        item(SEQ_TEXT_ANCHOR_Y_BOTTOM, "BOTTOM", ICON_ANCHOR_BOTTOM, "Bottom", ""),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "TextVars", Some("effectdata"));
    prop = brna.def_property(srna, "font", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("text_font"));
    brna.def_property_ui_icon(prop, ICON_FILE_FONT, 0);
    brna.def_property_ui_text(prop, "Font", "Font of the text. Falls back to the UI font by default.");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, None, Some("rna_Strip_text_font_set"), None, None);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "font_size", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("text_size"));
    brna.def_property_ui_text(prop, "Size", "Size of the text");
    brna.def_property_range(prop, 0.0, 2000.0);
    brna.def_property_ui_range(prop, 0.0, 2000.0, 10.0, 1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "space_line", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("space_line"));
    brna.def_property_ui_text(prop, "Line Spacing", "Distance between lines of text in proportion to text size");
    brna.def_property_range(prop, 0.0, 50.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, 1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "abs_space_line", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("abs_space_line"));
    brna.def_property_ui_text(prop, "Absolute Line Spacing", "Distance between lines of text in pixels");
    brna.def_property_subtype(prop, PROP_PIXEL);
    brna.def_property_range(prop, 0.0, 5000.0);
    brna.def_property_ui_range(prop, 0.0, 500.0, 50.0, 1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_absolute_line_spacing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING as i64);
    brna.def_property_ui_text(prop, "Absolute Line Spacing", "Define spacing using pixel values instead of relative scaling based on font size");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_ui_text(prop, "Color", "Text color");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "shadow_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("shadow_color"));
    brna.def_property_ui_text(prop, "Shadow Color", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "shadow_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("shadow_angle"));
    brna.def_property_range(prop, 0.0, 6.283185307179586);
    brna.def_property_ui_text(prop, "Shadow Angle", "");
    brna.def_property_float_default(prop, 1.134464);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "shadow_offset", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("shadow_offset"));
    brna.def_property_ui_text(prop, "Shadow Offset", "");
    brna.def_property_float_default(prop, 0.04);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "shadow_blur", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("shadow_blur"));
    brna.def_property_ui_text(prop, "Shadow Blur", "");
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "outline_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("outline_color"));
    brna.def_property_ui_text(prop, "Outline Color", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "outline_width", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("outline_width"));
    brna.def_property_ui_text(prop, "Outline Width", "");
    brna.def_property_float_default(prop, 0.05);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "box_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("box_color"));
    brna.def_property_ui_text(prop, "Box Color", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("loc"));
    brna.def_property_ui_text(prop, "Location", "Location of the text");
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "wrap_width", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("wrap_width"));
    brna.def_property_ui_text(prop, "Wrap Width", "Word wrap width as factor, zero disables");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "box_margin", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("box_margin"));
    brna.def_property_ui_text(prop, "Box Margin", "Box margin as factor of image width");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, -1);
    brna.def_property_float_default(prop, 0.01);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "box_roundness", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("box_roundness"));
    brna.def_property_ui_text(prop, "Box Roundness", "Box corner radius as a factor of box height");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "alignment_x", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("align"));
    brna.def_property_enum_items(prop, text_alignment_x_items);
    brna.def_property_ui_text(prop, "Align X", "Horizontal text alignment");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "anchor_x", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("anchor_x"));
    brna.def_property_enum_items(prop, text_anchor_x_items);
    brna.def_property_ui_text(prop, "Anchor X", "Horizontal position of the text box relative to Location");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "anchor_y", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("anchor_y"));
    brna.def_property_enum_items(prop, text_anchor_y_items);
    brna.def_property_ui_text(prop, "Anchor Y", "Vertical position of the text box relative to Location");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "text", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("text_ptr"));
    brna.def_property_string_funcs(prop, Some("rna_Strip_text_get"), Some("rna_Strip_text_length"), Some("rna_Strip_text_set"));
    brna.def_property_ui_text(prop, "Text", "Text that will be displayed");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_TEXT_SHADOW as i64);
    brna.def_property_ui_text(prop, "Shadow", "Display shadow behind text");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_outline", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_TEXT_OUTLINE as i64);
    brna.def_property_ui_text(prop, "Outline", "Display outline around text");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_box", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_TEXT_BOX as i64);
    brna.def_property_ui_text(prop, "Box", "Display colored box behind text");
    brna.def_property_translation_context(prop, Some("Sequence"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_bold", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_TEXT_BOLD as i64);
    brna.def_property_ui_text(prop, "Bold", "Display text as bold");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "use_italic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SEQ_TEXT_ITALIC as i64);
    brna.def_property_ui_text(prop, "Italic", "Display text as italic");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "textbox_state", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "TextboxState");
    brna.def_property_ui_text(prop, "UI Textbox State", "Textbox state in the UI");
}

fn rna_def_color_mix(brna: &mut BlenderRna, srna: StructId) {
    static blend_color_items: &[EnumPropertyItem] = &[
        item(STRIP_BLEND_DARKEN, "DARKEN", 0, "Darken", ""),
        item(STRIP_BLEND_MUL, "MULTIPLY", 0, "Multiply", ""),
        item(STRIP_BLEND_COLOR_BURN, "BURN", 0, "Color Burn", ""),
        item(STRIP_BLEND_LINEAR_BURN, "LINEAR_BURN", 0, "Linear Burn", ""),
        item_opt(0, "", 0, None, None),
        item(STRIP_BLEND_LIGHTEN, "LIGHTEN", 0, "Lighten", ""),
        item(STRIP_BLEND_SCREEN, "SCREEN", 0, "Screen", ""),
        item(STRIP_BLEND_DODGE, "DODGE", 0, "Color Dodge", ""),
        item(STRIP_BLEND_ADD, "ADD", 0, "Add", ""),
        item_opt(0, "", 0, None, None),
        item(STRIP_BLEND_OVERLAY, "OVERLAY", 0, "Overlay", ""),
        item(STRIP_BLEND_SOFT_LIGHT, "SOFT_LIGHT", 0, "Soft Light", ""),
        item(STRIP_BLEND_HARD_LIGHT, "HARD_LIGHT", 0, "Hard Light", ""),
        item(STRIP_BLEND_VIVID_LIGHT, "VIVID_LIGHT", 0, "Vivid Light", ""),
        item(STRIP_BLEND_LIN_LIGHT, "LINEAR_LIGHT", 0, "Linear Light", ""),
        item(STRIP_BLEND_PIN_LIGHT, "PIN_LIGHT", 0, "Pin Light", ""),
        item_opt(0, "", 0, None, None),
        item(STRIP_BLEND_DIFFERENCE, "DIFFERENCE", 0, "Difference", ""),
        item(STRIP_BLEND_EXCLUSION, "EXCLUSION", 0, "Exclusion", ""),
        item(STRIP_BLEND_SUB, "SUBTRACT", 0, "Subtract", ""),
        item_opt(0, "", 0, None, None),
        item(STRIP_BLEND_HUE, "HUE", 0, "Hue", ""),
        item(STRIP_BLEND_SATURATION, "SATURATION", 0, "Saturation", ""),
        item(STRIP_BLEND_BLEND_COLOR, "COLOR", 0, "Color", ""),
        item(STRIP_BLEND_VALUE, "VALUE", 0, "Value", ""),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "ColorMixVars", Some("effectdata"));
    prop = brna.def_property(srna, "blend_effect", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("blend_effect"));
    brna.def_property_enum_items(prop, blend_color_items);
    brna.def_property_ui_text(prop, "Blending Mode", "Method for controlling how the strip combines with other strips");
    brna.def_property_translation_context(prop, Some("Color"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
    prop = brna.def_property(srna, "factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Blend Factor", "Percentage of how much the strip's colors affect other strips");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_Strip_invalidate_raw_update"));
}

pub(crate) static def_effects: &[EffectInfo] = &[
    EffectInfo { struct_name: "AddStrip", ui_name: "Add Strip", ui_desc: "Add Strip", func: None, inputs: 2 },
    EffectInfo { struct_name: "AdjustmentStrip", ui_name: "Adjustment Layer Strip", ui_desc: "Sequence strip to perform filter adjustments to layers below", func: Some(rna_def_input), inputs: 0 },
    EffectInfo { struct_name: "AlphaOverStrip", ui_name: "Alpha Over Strip", ui_desc: "Alpha Over Strip", func: None, inputs: 2 },
    EffectInfo { struct_name: "AlphaUnderStrip", ui_name: "Alpha Under Strip", ui_desc: "Alpha Under Strip", func: None, inputs: 2 },
    EffectInfo { struct_name: "ColorStrip", ui_name: "Color Strip", ui_desc: "Sequence strip creating an image filled with a single color", func: Some(rna_def_solid_color), inputs: 0 },
    EffectInfo { struct_name: "CrossStrip", ui_name: "Crossfade Strip", ui_desc: "Crossfade Strip", func: None, inputs: 2 },
    EffectInfo { struct_name: "GammaCrossStrip", ui_name: "Gamma Crossfade Strip", ui_desc: "Gamma Crossfade Strip", func: None, inputs: 2 },
    EffectInfo { struct_name: "CompositorStrip", ui_name: "Compositor Strip", ui_desc: "Compositor Strip", func: Some(rna_def_compositor_effect), inputs: 2 },
    EffectInfo { struct_name: "GlowStrip", ui_name: "Glow Strip", ui_desc: "Sequence strip creating a glow effect", func: Some(rna_def_glow), inputs: 1 },
    EffectInfo { struct_name: "MulticamStrip", ui_name: "Multicam Select Strip", ui_desc: "Sequence strip to perform multicam editing", func: Some(rna_def_multicam), inputs: 0 },
    EffectInfo { struct_name: "MultiplyStrip", ui_name: "Multiply Strip", ui_desc: "Multiply Strip", func: None, inputs: 2 },
    EffectInfo { struct_name: "SpeedControlStrip", ui_name: "SpeedControl Strip", ui_desc: "Sequence strip to control the speed of other strips", func: Some(rna_def_speed_control), inputs: 1 },
    EffectInfo { struct_name: "SubtractStrip", ui_name: "Subtract Strip", ui_desc: "Subtract Strip", func: None, inputs: 2 },
    EffectInfo { struct_name: "WipeStrip", ui_name: "Wipe Strip", ui_desc: "Sequence strip creating a wipe transition", func: Some(rna_def_wipe), inputs: 2 },
    EffectInfo { struct_name: "GaussianBlurStrip", ui_name: "Gaussian Blur Strip", ui_desc: "Sequence strip creating a gaussian blur", func: Some(rna_def_gaussian_blur), inputs: 1 },
    EffectInfo { struct_name: "TextStrip", ui_name: "Text Strip", ui_desc: "Sequence strip creating text", func: Some(rna_def_text), inputs: 0 },
    EffectInfo { struct_name: "ColorMixStrip", ui_name: "Color Mix Strip", ui_desc: "Color Mix Strip", func: Some(rna_def_color_mix), inputs: 2 },
];

fn rna_def_modifier_panel_open_prop(brna: &mut BlenderRna, srna: StructId, identifier: &'static str, id: i32) {
    let mut prop: PropId;
    prop = brna.def_property(srna, identifier, PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier.layout_panel_open_flag"), 1 << id);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
}

fn rna_def_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static mask_input_type_items: &[EnumPropertyItem] = &[
        item(STRIP_MASK_INPUT_STRIP, "STRIP", 0, "Strip", "Use sequencer strip as mask input"),
        item(STRIP_MASK_INPUT_ID, "ID", 0, "Mask", "Use mask ID as mask input"),
    ];
    static mask_time_items: &[EnumPropertyItem] = &[
        item(STRIP_MASK_TIME_RELATIVE, "RELATIVE", 0, "Relative", "Mask animation is offset to start of strip"),
        item(STRIP_MASK_TIME_ABSOLUTE, "ABSOLUTE", 0, "Absolute", "Mask animation is in sync with scene frame"),
    ];
    srna = brna.def_struct("StripModifier", None);
    brna.def_struct_sdna(srna, "StripModifierData");
    brna.def_struct_ui_text(srna, "Strip Modifier", "Modifier for sequence strip");
    brna.def_struct_refine_func(srna, Some("rna_StripModifier_refine"));
    brna.def_struct_path_func(srna, Some("rna_StripModifier_path"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_StripModifier_name_set"));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_strip_modifier_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_translation_context(prop, Some("Sequence"));
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), STRIP_MODIFIER_FLAG_MUTE as i64);
    brna.def_property_ui_text(prop, "Mute", "Mute this modifier");
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "enable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), STRIP_MODIFIER_FLAG_MUTE as i64);
    brna.def_property_ui_text(prop, "Render", "Use modifier during render");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_RENDER_ON, 1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "show_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), STRIP_MODIFIER_FLAG_SHOW_PREVIEW as i64);
    brna.def_property_ui_text(prop, "Preview", "Display modifier in preview");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_ON, 1);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("layout_panel_open_flag"), UI_PANEL_DATA_EXPAND_ROOT as i64);
    brna.def_property_ui_text(prop, "Expanded", "Mute expanded settings for the modifier");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, None);
    prop = brna.def_property(srna, "input_mask_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mask_input_type"));
    brna.def_property_enum_items(prop, mask_input_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of input data used for mask");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "mask_time", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mask_time"));
    brna.def_property_enum_items(prop, mask_time_items);
    brna.def_property_ui_text(prop, "Mask Time", "Time to use for the Mask animation");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "input_mask_strip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mask_strip"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_StripModifier_strip_set"), None, Some("rna_StripModifier_otherStrip_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mask Strip", "Strip used as mask input for the modifier");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "input_mask_id", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("mask_id"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mask", "Mask ID used as mask input for the modifier");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "is_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), STRIP_MODIFIER_FLAG_ACTIVE as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_StripModifier_is_active_set"));
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Is Active", "This modifier is active");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
}

fn rna_def_colorbalance_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ColorBalanceModifier", Some("StripModifier"));
    brna.def_struct_ui_icon(srna, ICON_MOD_COLOR_BALANCE);
    brna.def_struct_sdna(srna, "ColorBalanceModifierData");
    brna.def_struct_ui_text(srna, "ColorBalanceModifier", "Color balance modifier for sequence strip");
    prop = brna.def_property(srna, "color_balance", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "StripColorBalanceData");
    prop = brna.def_property(srna, "color_multiply", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("color_multiply"));
    brna.def_property_range(prop, 0.0, 20.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Multiply Colors", "Multiply the intensity of each pixel");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    rna_def_modifier_panel_open_prop(brna, srna, "open_mask_input_panel", 1);
}

fn rna_def_whitebalance_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WhiteBalanceModifier", Some("StripModifier"));
    brna.def_struct_sdna(srna, "WhiteBalanceModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_WHITE_BALANCE);
    brna.def_struct_ui_text(srna, "WhiteBalanceModifier", "White balance modifier for sequence strip");
    prop = brna.def_property(srna, "white_value", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_sdna(prop, None, Some("white_value"));
    brna.def_property_ui_text(prop, "White Value", "This color defines white in the strip");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    rna_def_modifier_panel_open_prop(brna, srna, "open_mask_input_panel", 1);
}

fn rna_def_curves_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CurvesModifier", Some("StripModifier"));
    brna.def_struct_sdna(srna, "CurvesModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_CURVES);
    brna.def_struct_ui_text(srna, "CurvesModifier", "RGB curves modifier for sequence strip");
    prop = brna.def_property(srna, "curve_mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_mapping"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve Mapping", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    rna_def_modifier_panel_open_prop(brna, srna, "open_mask_input_panel", 1);
}

fn rna_def_hue_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("HueCorrectModifier", Some("StripModifier"));
    brna.def_struct_sdna(srna, "HueCorrectModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_HUE_CORRECT);
    brna.def_struct_ui_text(srna, "HueCorrectModifier", "Hue correction modifier for sequence strip");
    prop = brna.def_property(srna, "curve_mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_mapping"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve Mapping", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    rna_def_modifier_panel_open_prop(brna, srna, "open_mask_input_panel", 1);
}

fn rna_def_mask_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("MaskStripModifier", Some("StripModifier"));
    brna.def_struct_ui_icon(srna, ICON_MOD_MASK);
    brna.def_struct_ui_text(srna, "Mask Modifier", "Mask modifier for sequence strip");
}

fn rna_def_brightcontrast_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BrightContrastModifier", Some("StripModifier"));
    brna.def_struct_ui_icon(srna, ICON_MOD_BRIGHTNESS_CONTRAST);
    brna.def_struct_sdna(srna, "BrightContrastModifierData");
    brna.def_struct_ui_text(srna, "BrightContrastModifier", "Bright/contrast modifier data for sequence strip");
    prop = brna.def_property(srna, "bright", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("bright"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Brightness", "Adjust the luminosity of the colors");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "contrast", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("contrast"));
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_text(prop, "Contrast", "Adjust the difference in luminosity between pixels");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    rna_def_modifier_panel_open_prop(brna, srna, "open_mask_input_panel", 1);
}

fn rna_def_tonemap_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static type_items: &[EnumPropertyItem] = &[
        item(SEQ_TONEMAP_RD_PHOTORECEPTOR, "RD_PHOTORECEPTOR", 0, "R/D Photoreceptor", ""),
        item(SEQ_TONEMAP_RH_SIMPLE, "RH_SIMPLE", 0, "Rh Simple", ""),
    ];
    srna = brna.def_struct("SequencerTonemapModifierData", Some("StripModifier"));
    brna.def_struct_sdna(srna, "SequencerTonemapModifierData");
    brna.def_struct_ui_icon(srna, ICON_MOD_TONEMAP);
    brna.def_struct_ui_text(srna, "SequencerTonemapModifierData", "Tone mapping modifier");
    prop = brna.def_property(srna, "tonemap_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, type_items);
    brna.def_property_ui_text(prop, "Tonemap Type", "Tone mapping algorithm");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "key", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Key", "The value the average luminance is mapped to");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, 10.0);
    brna.def_property_ui_text(prop, "Offset", "Normally always 1, but can be used as an extra control to alter the brightness curve");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "gamma", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, 3.0);
    brna.def_property_ui_text(prop, "Gamma", "If not used, set to 1");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, -8.0, 8.0);
    brna.def_property_ui_text(prop, "Intensity", "If less than zero, darkens image; otherwise, makes it brighter");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "contrast", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Contrast", "Set to 0 to use estimate from input image");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "adaptation", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Adaptation", "If 0, global; if 1, based on pixel intensity");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    prop = brna.def_property(srna, "correction", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Color Correction", "If 0, same for all channels; if 1, each independent");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    rna_def_modifier_panel_open_prop(brna, srna, "open_mask_input_panel", 1);
}

fn rna_def_compositor_modifier_nodes_properties(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("SequencerCompositorModifierProperties", None);
    brna.def_struct_ui_text(srna, "Sequencer Compositor Modifier Properties", "");
    brna.def_struct_refine_func(srna, Some("rna_SequencerCompositorModifierProperties_refine"));
    brna.def_struct_system_idprops_func(srna, Some("rna_SequencerCompositorModifier_idprops"));
    brna.def_struct_path_func(srna, Some("rna_SequencerCompositorModifierProperties_path"));
    srna = brna.def_struct("SequencerCompositorModifierPropertiesEmpty", None);
    brna.def_struct_ui_text(srna, "Sequencer Compositor Modifier Empty Properties", "");
    brna.def_struct_system_idprops_func(srna, Some("rna_SequencerCompositorModifier_idprops"));
    brna.def_struct_path_func(srna, Some("rna_SequencerCompositorModifierProperties_path"));
}

fn rna_def_compositor_modifier(brna: &mut BlenderRna) {
    let mut prop: PropId;
    rna_def_compositor_modifier_nodes_properties(brna);
    let mut srna: StructId = brna.def_struct("SequencerCompositorModifierData", Some("StripModifier"));
    brna.def_struct_sdna(srna, "SequencerCompositorModifierData");
    brna.def_struct_ui_icon(srna, ICON_NODE_COMPOSITING);
    brna.def_struct_ui_text(srna, "SequencerCompositorModifierData", "Compositor Modifier");
    prop = brna.def_property(srna, "node_group", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Node Group", "Node group that controls what this modifier does");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Compositor_node_group_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_CompositorModifier_node_group_update"));
    prop = brna.def_property(srna, "show_group_selector", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SEQ_COMP_MOD_HIDE_DATABLOCK_SELECTOR as i64);
    brna.def_property_ui_text(prop, "Show Node Group", "");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
    rna_def_modifier_panel_open_prop(brna, srna, "open_mask_input_panel", 1);
    prop = brna.def_property(srna, "properties", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SequencerCompositorModifierProperties");
    brna.def_property_ui_text(prop, "Properties", "");
    brna.def_property_pointer_funcs(prop, Some("rna_SequencerCompositorModifierProperties_get"), None, None, None);
}

fn rna_def_modifiers(brna: &mut BlenderRna) {
    rna_def_modifier(brna);
    rna_def_colorbalance_modifier(brna);
    rna_def_curves_modifier(brna);
    rna_def_hue_modifier(brna);
    rna_def_mask_modifier(brna);
    rna_def_brightcontrast_modifier(brna);
    rna_def_whitebalance_modifier(brna);
    rna_def_tonemap_modifier(brna);
    rna_def_compositor_modifier(brna);
}

fn rna_def_graphical_sound_equalizer(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("EQCurveMappingData", None);
    brna.def_struct_sdna(srna, "EQCurveMappingData");
    brna.def_struct_ui_text(srna, "EQCurveMappingData", "EQCurveMappingData");
    prop = brna.def_property(srna, "curve_mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("curve_mapping"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve Mapping", "");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_EQCurveMapping_update"));
}

fn rna_def_sound_equalizer_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("SoundEqualizerModifier", Some("StripModifier"));
    brna.def_struct_sdna(srna, "SoundEqualizerModifierData");
    brna.def_struct_ui_text(srna, "SoundEqualizerModifier", "Equalize audio");
    prop = brna.def_property(srna, "graphics", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "EQCurveMappingData");
    brna.def_property_ui_text(prop, "Graphical definition equalization", "Graphical definition equalization");
    func = brna.def_function(srna, "new_graphic", Some("rna_Strip_SoundEqualizer_Curve_add"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Add a new EQ band");
    parm = brna.def_float(func, "min_freq", SOUND_EQUALIZER_DEFAULT_MIN_FREQ as f32, 0.0, SOUND_EQUALIZER_DEFAULT_MAX_FREQ as f32, "Minimum Frequency", "Minimum Frequency", 0.0, SOUND_EQUALIZER_DEFAULT_MAX_FREQ as f32);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "max_freq", SOUND_EQUALIZER_DEFAULT_MAX_FREQ as f32, 0.0, SOUND_EQUALIZER_DEFAULT_MAX_FREQ as f32, "Maximum Frequency", "Maximum Frequency", 0.0, SOUND_EQUALIZER_DEFAULT_MAX_FREQ as f32);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "graphic_eqs", "EQCurveMappingData", "", "Newly created graphical Equalizer definition");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "clear_soundeqs", Some("rna_Strip_SoundEqualizer_Curve_clear"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Remove all graphical equalizers from the Equalizer modifier");
    rna_def_graphical_sound_equalizer(brna);
}

fn rna_def_pitch_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PitchModifier", Some("StripModifier"));
    brna.def_struct_sdna(srna, "PitchModifierData");
    brna.def_struct_ui_text(srna, "PitchModifier", "Shift Audio Pitch");
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_pitch_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Mode of the pitch shift");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_Pitch_mode_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "semitones", PROP_INT, PROP_FACTOR);
    brna.def_property_int_sdna(prop, None, Some("semitones"));
    brna.def_property_range(prop, -12.0, 12.0);
    brna.def_property_ui_text(prop, "Semitones", "Number of semitones to shift the pitch.");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_Pitch_semitones_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "cents", PROP_INT, PROP_FACTOR);
    brna.def_property_int_sdna(prop, None, Some("cents"));
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_text(prop, "Cents", "A cent is one one-hundredth of a semi-tone.");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_Pitch_semitones_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "ratio", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ratio"));
    brna.def_property_range(prop, 0.5, 2.0);
    brna.def_property_ui_range(prop, 0.5, 2.0, 0.1, -1);
    brna.def_property_ui_text(prop, "Ratio", "Factor by which the audio pitch is scaled.");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "preserve_formant", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("preserve_formant"), 0);
    brna.def_property_ui_text(prop, "Preserve Vocal Formants", "Whether to preserve the vocal formants when shifting the pitch.");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "quality", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("quality"));
    brna.def_property_enum_items(prop, rna_enum_pitch_quality_items);
    brna.def_property_ui_text(prop, "Quality", "Quality of the pitch shifting");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
}

fn rna_def_echo_modifier(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("EchoModifier", Some("StripModifier"));
    brna.def_struct_sdna(srna, "EchoModifierData");
    brna.def_struct_ui_text(srna, "EchoModifier", "Tooltip");
    prop = brna.def_property(srna, "delay", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("delay"));
    brna.def_property_range(prop, 0.05, 5.0);
    brna.def_property_ui_range(prop, 0.05, 5.0, 0.2, -1);
    brna.def_property_ui_text(prop, "Delay", "The delay of the effect in seconds");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "feedback", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("feedback"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Feedback", "The feedback of the effect");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "mix", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("mix"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Mix", "The wet/dry mix of the effect");
    brna.def_property_update(prop, NC_SCENE | ND_SEQUENCER, Some("rna_StripModifier_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
}

fn rna_def_sound_modifiers(brna: &mut BlenderRna) {
    rna_def_sound_equalizer_modifier(brna);
    rna_def_pitch_modifier(brna);
    rna_def_echo_modifier(brna);
}

pub fn def_sequencer(brna: &mut BlenderRna) {
    rna_def_color_balance(brna);
    rna_def_strip_element(brna);
    rna_def_retiming_key(brna);
    rna_def_strip_proxy(brna);
    rna_def_strip_color_balance(brna);
    rna_def_strip_crop(brna);
    rna_def_strip_transform(brna);
    rna_def_strip(brna);
    rna_def_editor(brna);
    rna_def_channel(brna);
    rna_def_image(brna);
    rna_def_meta(brna);
    rna_def_scene(brna);
    rna_def_movie(brna);
    rna_def_movieclip(brna);
    rna_def_mask(brna);
    rna_def_sound(brna);
    rna_def_effect(brna);
    rna_def_effects(brna);
    rna_def_modifiers(brna);
    rna_def_sound_modifiers(brna);
    api_strip_retiming_keys(brna);
}

// By hand (tools/by_hand).

fn rna_def_effects(brna: &mut BlenderRna) {
    rna_def_compositor_effect_nodes_properties(brna);
    for effect in def_effects {
        let srna = brna.def_struct(effect.struct_name, Some("EffectStrip"));
        brna.def_struct_ui_text(srna, effect.ui_name, effect.ui_desc);
        brna.def_struct_sdna(srna, "Strip");
        rna_def_effect_inputs(brna, srna, effect.inputs);
        if let Some(func) = effect.func {
            func(brna, srna);
        }
    }
}
