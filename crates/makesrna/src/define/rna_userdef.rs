// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_userdef.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_preference_section_items: &[EnumPropertyItem] = &[
    item(USER_SECTION_INTERFACE, "INTERFACE", 0, "Interface", ""),
    item(USER_SECTION_VIEWPORT, "VIEWPORT", 0, "Viewport", ""),
    item(USER_SECTION_LIGHT, "LIGHTS", 0, "Lights", ""),
    item(USER_SECTION_EDITING, "EDITING", 0, "Editing", ""),
    item(USER_SECTION_ANIMATION, "ANIMATION", 0, "Animation", ""),
    item_opt(0, "", 0, None, None),
    item(USER_SECTION_EXTENSIONS, "EXTENSIONS", 0, "Get Extensions", "Browse, install and manage extensions from remote and local repositories"),
    item_opt(0, "", 0, None, None),
    item(USER_SECTION_ADDONS, "ADDONS", 0, "Add-ons", "Manage add-ons installed via Extensions"),
    item(USER_SECTION_ASSETS, "ASSETS", 0, "Asset Libraries", "Manage remote, local, and extension asset libraries"),
    item(USER_SECTION_THEME, "THEMES", 0, "Themes", "Edit and save themes installed via Extensions"),
    item_opt(0, "", 0, None, None),
    item(USER_SECTION_INPUT, "INPUT", 0, "Input", ""),
    item(USER_SECTION_NAVIGATION, "NAVIGATION", 0, "Navigation", ""),
    item(USER_SECTION_KEYMAP, "KEYMAP", 0, "Keymap", ""),
    item_opt(0, "", 0, None, None),
    item(USER_SECTION_SYSTEM, "SYSTEM", 0, "System", ""),
    item(USER_SECTION_SAVE_LOAD, "SAVE_LOAD", 0, "Save & Load", ""),
    item(USER_SECTION_FILE_PATHS, "FILE_PATHS", 0, "File Paths", ""),
    item_opt(0, "", 0, None, None),
    item(USER_SECTION_DEVELOPER_TOOLS, "DEVELOPER_TOOLS", 0, "Developer Tools", ""),
    item(USER_SECTION_EXPERIMENTAL, "EXPERIMENTAL", 0, "Experimental", ""),
];

pub(crate) static rna_enum_date_format_items: &[EnumPropertyItem] = &[
    item(date_string::DateFormat::Default, "DEFAULT", 0, "Default", "Default date formatting based on output language"),
    item(date_string::DateFormat::LE_Slash, "LE_SLASH", 0, "dd/mm/yyyy", "Date format: dd/mm/yyyy, eg: 27/02/2019"),
    item(date_string::DateFormat::LE_Dot, "LE_DOT", 0, "dd.mm.yyyy", "Date format: dd.mm.yyyy, eg: 27.02.2019"),
    item(date_string::DateFormat::LE_Dash, "LE_DASH", 0, "dd-mm-yyyy", "Date format: dd-mm-yyyy, eg: 27-02-2019"),
    item(date_string::DateFormat::ME_Slash, "ME_SLASH", 0, "mm/dd/yyyy", "Date format: mm/dd/yyyy, eg: 02/27/2019"),
    item(date_string::DateFormat::BE_Slash, "BE_SLASH", 0, "yyyy/mm/dd", "Date format: yyyy/mm/dd, eg: 2019/02/27"),
    item(date_string::DateFormat::BE_Dot, "BE_DOT", 0, "yyyy.mm.dd", "Date format: yyyy.mm.dd, eg: 2019.02.27"),
    item(date_string::DateFormat::BE_Dash, "BE_DASH", 0, "yyyy-mm-dd", "Date format: yyyy-mm-dd, eg: 2019-02-27"),
];

pub(crate) static audio_device_items: &[EnumPropertyItem] = &[
    item(0, "None", 0, "None", "No device - there will be no audio output"),
];

pub static rna_enum_navigation_mode_items: &[EnumPropertyItem] = &[
    item(VIEW_NAVIGATION_WALK, "WALK", 0, "Walk", "Interactively walk or free navigate around the scene"),
    item(VIEW_NAVIGATION_FLY, "FLY", 0, "Fly", "Use fly dynamics to navigate the scene"),
];

pub(crate) static rna_enum_language_default_items: &[EnumPropertyItem] = &[
    item(0, "DEFAULT", 0, "Automatic (Automatic)", "Automatically choose the system-defined language if available, or fall-back to English (US)"),
];

pub(crate) static rna_enum_studio_light_type_items: &[EnumPropertyItem] = &[
    item(STUDIOLIGHT_TYPE_STUDIO, "STUDIO", 0, "Studio", ""),
    item(STUDIOLIGHT_TYPE_WORLD, "WORLD", 0, "World", ""),
    item(STUDIOLIGHT_TYPE_MATCAP, "MATCAP", 0, "MatCap", ""),
];

pub(crate) static rna_enum_userdef_viewport_aa_items: &[EnumPropertyItem] = &[
    item(SCE_DISPLAY_AA_OFF, "OFF", 0, "No Anti-Aliasing", "Scene will be rendering without any anti-aliasing"),
    item(SCE_DISPLAY_AA_FXAA, "FXAA", 0, "Single Pass Anti-Aliasing", "Scene will be rendered using a single pass anti-aliasing method (FXAA)"),
    item(SCE_DISPLAY_AA_SAMPLES_5, "5", 0, "5 Samples", "Scene will be rendered using 5 anti-aliasing samples"),
    item(SCE_DISPLAY_AA_SAMPLES_8, "8", 0, "8 Samples", "Scene will be rendered using 8 anti-aliasing samples"),
    item(SCE_DISPLAY_AA_SAMPLES_11, "11", 0, "11 Samples", "Scene will be rendered using 11 anti-aliasing samples"),
    item(SCE_DISPLAY_AA_SAMPLES_16, "16", 0, "16 Samples", "Scene will be rendered using 16 anti-aliasing samples"),
    item(SCE_DISPLAY_AA_SAMPLES_32, "32", 0, "32 Samples", "Scene will be rendered using 32 anti-aliasing samples"),
];

pub(crate) static rna_enum_key_insert_channels: &[EnumPropertyItem] = &[
    item(USER_ANIM_KEY_CHANNEL_LOCATION, "LOCATION", 0, "Location", ""),
    item(USER_ANIM_KEY_CHANNEL_ROTATION, "ROTATION", 0, "Rotation", ""),
    item(USER_ANIM_KEY_CHANNEL_SCALE, "SCALE", 0, "Scale", ""),
    item(USER_ANIM_KEY_CHANNEL_ROTATION_MODE, "ROTATE_MODE", 0, "Rotation Mode", ""),
    item(USER_ANIM_KEY_CHANNEL_CUSTOM_PROPERTIES, "CUSTOM_PROPS", 0, "Custom Properties", ""),
];

pub(crate) static rna_enum_preference_gpu_backend_items: &[EnumPropertyItem] = &[
    item(GPU_BACKEND_OPENGL, "OPENGL", 0, "OpenGL", "Use OpenGL backend"),
    item(GPU_BACKEND_METAL, "METAL", 0, "Metal", "Use Metal backend"),
    item(GPU_BACKEND_VULKAN, "VULKAN", 0, "Vulkan", "Use Vulkan backend"),
];

pub(crate) static rna_enum_preference_video_decoding_device_items: &[EnumPropertyItem] = &[
    item(USER_VIDEO_DECODING_DEVICE_AUTOMATIC, "AUTOMATIC", 0, "Automatic", "Use the first device that supports the video"),
    item(USER_VIDEO_DECODING_DEVICE_VIDEOTOOLBOX, "VIDEOTOOLBOX", 0, "VideoToolbox", ""),
    item(USER_VIDEO_DECODING_DEVICE_D3D11VA, "D3D11VA", 0, "Direct3D 11", ""),
    item(USER_VIDEO_DECODING_DEVICE_CUDA, "CUDA", 0, "CUDA", ""),
    item(USER_VIDEO_DECODING_DEVICE_VULKAN, "VULKAN", 0, "Vulkan", ""),
];

pub(crate) static rna_enum_preference_gpu_preferred_device_items: &[EnumPropertyItem] = &[
    item(0, "AUTO", 0, "Auto", "Auto detect best GPU for running Blender"),
    item_opt(0, "", 0, None, None),
];

pub(crate) static rna_enum_preferences_extension_repo_source_type_items: &[EnumPropertyItem] = &[
    item(USER_EXTENSION_REPO_SOURCE_USER, "USER", 0, "User", "Repository managed by the user, stored in user directories"),
    item(USER_EXTENSION_REPO_SOURCE_SYSTEM, "SYSTEM", 0, "System", "Read-only repository provided by the system"),
];

fn rna_def_userdef_theme_ui_font_style(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeFontStyle", None);
    brna.def_struct_sdna(srna, "uiFontStyle");
    brna.def_struct_ui_text(srna, "Font Style", "Theme settings for Font");
    prop = brna.def_property(srna, "points", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_range(prop, 6.0, 32.0);
    brna.def_property_ui_range(prop, 8.0, 20.0, 10.0, 1);
    brna.def_property_ui_text(prop, "Points", "Font size in points");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_and_text_update"));
    prop = brna.def_property(srna, "character_weight", PROP_INT, PROP_NONE);
    brna.def_property_int_default(prop, 400);
    brna.def_property_range(prop, 100.0, 900.0);
    brna.def_property_ui_range(prop, 100.0, 900.0, 50.0, 0);
    brna.def_property_ui_text(prop, "Character Weight", "Weight of the characters. 100-900, 400 is normal.");
    brna.def_property_update(prop, 0, Some("rna_userdef_text_update"));
    prop = brna.def_property(srna, "shadow", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 6.0);
    brna.def_property_ui_text(prop, "Shadow Size", "Shadow type (0 none, 3, 5 blur, 6 outline)");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_text_style_update"));
    prop = brna.def_property(srna, "shadow_offset_x", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("shadx"));
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_ui_text(prop, "Shadow X Offset", "Shadow offset in pixels");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_text_style_update"));
    prop = brna.def_property(srna, "shadow_offset_y", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("shady"));
    brna.def_property_range(prop, -10.0, 10.0);
    brna.def_property_ui_text(prop, "Shadow Y Offset", "Shadow offset in pixels");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_text_style_update"));
    prop = brna.def_property(srna, "shadow_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("shadowalpha"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Shadow Alpha", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_text_style_update"));
    prop = brna.def_property(srna, "shadow_value", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("shadowcolor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Shadow Brightness", "Shadow color in gray value");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_text_style_update"));
}

fn rna_def_userdef_theme_ui_style(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_userdef_theme_ui_font_style(brna);
    srna = brna.def_struct("ThemeStyle", None);
    brna.def_struct_sdna(srna, "uiStyle");
    brna.def_struct_ui_text(srna, "Style", "Theme settings for style sets");
    prop = brna.def_property(srna, "panel_title", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("paneltitle"));
    brna.def_property_struct_type(prop, "ThemeFontStyle");
    brna.def_property_ui_text(prop, "Panel Title Font", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "widget", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("widget"));
    brna.def_property_struct_type(prop, "ThemeFontStyle");
    brna.def_property_ui_text(prop, "Widget Style", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "tooltip", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("tooltip"));
    brna.def_property_struct_type(prop, "ThemeFontStyle");
    brna.def_property_ui_text(prop, "Tooltip Style", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_ui_wcol(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeWidgetColors", None);
    brna.def_struct_sdna(srna, "uiWidgetColors");
    brna.def_struct_ui_text(srna, "Theme Widget Color Set", "Theme settings for widget color sets");
    prop = brna.def_property(srna, "outline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Outline", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "outline_sel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Outline Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Inner", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_sel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Inner Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "item", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Item", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "text_sel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Text Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "show_shaded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shaded"), 1);
    brna.def_property_ui_text(prop, "Shaded", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "shadetop", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_text(prop, "Shade Top", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "shadedown", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, -100.0, 100.0);
    brna.def_property_ui_text(prop, "Shade Down", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "roundness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_funcs(prop, Some("rna_ThemeUI_roundness_get"), Some("rna_ThemeUI_roundness_set"), None);
    brna.def_property_ui_text(prop, "Roundness", "Amount of edge rounding");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_ui_wcol_state(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeWidgetStateColors", None);
    brna.def_struct_sdna(srna, "uiWidgetStateColors");
    brna.def_struct_ui_text(srna, "Theme Widget State Color", "Theme settings for widget state colors");
    prop = brna.def_property(srna, "error", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Error", "Color for error items");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "warning", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Warning", "Color for warning items");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Info", "Color for informational items");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "success", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Success", "Color for successful items");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_anim", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Animated", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_anim_sel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Animated Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_key", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Keyframe", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_key_sel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Keyframe Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_driven", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Driven", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_driven_sel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Driven Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_overridden", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Overridden", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_overridden_sel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Overridden Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_changed", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Changed", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "inner_changed_sel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Changed Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "blend", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Blend", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

pub(crate) static rna_enum_userdef_theme_background_types_items: &[EnumPropertyItem] = &[
    item(TH_BACKGROUND_SINGLE_COLOR, "SINGLE_COLOR", 0, "Single Color", "Use a solid color as viewport background"),
    item(TH_BACKGROUND_GRADIENT_LINEAR, "LINEAR", 0, "Linear Gradient", "Use a screen space vertical linear gradient as viewport background"),
    item(TH_BACKGROUND_GRADIENT_RADIAL, "RADIAL", 0, "Vignette", "Use a radial gradient as viewport background"),
];

fn rna_def_userdef_theme_ui_gradient(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeGradientColors", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Background Color", "Theme settings for background colors and gradient");
    prop = brna.def_property(srna, "background_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("background_type"));
    brna.def_property_enum_items(prop, rna_enum_userdef_theme_background_types_items);
    brna.def_property_ui_text(prop, "Background Type", "Type of background in the 3D viewport");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "high_gradient", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("back"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Gradient High/Off", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gradient", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("back_grad"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Gradient Low", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_ui(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_userdef_theme_ui_wcol(brna);
    rna_def_userdef_theme_ui_wcol_state(brna);
    rna_def_userdef_theme_ui_gradient(brna);
    srna = brna.def_struct("ThemeUserInterface", None);
    brna.def_struct_sdna(srna, "ThemeUI");
    brna.def_struct_ui_text(srna, "Theme User Interface", "Theme settings for user interface elements");
    prop = brna.def_property(srna, "wcol_regular", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Regular Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_tool", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Tool Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_toolbar_item", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Toolbar Item Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_radio", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Radio Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_text", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Text Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_option", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Option Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_toggle", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Toggle Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_num", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Number Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_numslider", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Slider Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_box", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Box Backdrop Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_curve", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Curve Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_menu", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Menu Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_pulldown", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Pulldown Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_menu_back", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Menu Backdrop Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_pie_menu", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Pie Menu Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_tooltip", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Tooltip Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_menu_item", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Menu Item Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_scroll", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Scroll Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_progress", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Progress Bar Widget Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_list_item", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "List Item Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_state", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "State Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wcol_tab", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Tab Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "menu_shadow_fac", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Panel/Menu Shadow Strength", "Blending factor for panel and menu shadows");
    brna.def_property_range(prop, 0.01, 1.0);
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "menu_shadow_width", PROP_INT, PROP_PIXEL);
    brna.def_property_ui_text(prop, "Panel/Menu Shadow Width", "Width of panel and menu shadows, set to zero to disable");
    brna.def_property_range(prop, 0.0, 24.0);
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Icon Alpha", "Transparency of icons in the interface, to reduce contrast");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_saturation", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Icon Saturation", "Saturation of icons in the interface");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "widget_emboss", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("widget_emboss"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Widget Emboss", "Color of the 1px shadow line underlying widgets");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "link", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("link"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Link", "Color of link widgets");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "editor_border", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("editor_border"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Editor Border", "Color of the border between editors");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "editor_outline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("editor_outline"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Editor Outline", "Color of the outline of each editor, except the active one");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "editor_outline_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("editor_outline_active"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Active Editor Outline", "Color of the outline of the active editor");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "widget_text_cursor", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("widget_text_cursor"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Text Cursor", "Color of the text insertion cursor (caret)");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "panel_roundness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Panel Roundness", "Roundness of the corners of panels and sub-panels");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.4);
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "panel_header", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Panel Header", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "panel_title", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Panel Title", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "panel_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Panel Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "panel_back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Panel Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "panel_sub_back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Sub-Panel Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "panel_outline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_ui_text(prop, "Panel Outline", "Color of the outline of top-level panels");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "panel_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Active Panel Outline", "Color of the outline of top-level panels that are active");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "transparent_checker_primary", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("transparent_checker_primary"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Primary Color", "Primary color of checkerboard pattern indicating transparent areas");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "transparent_checker_secondary", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("transparent_checker_secondary"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Secondary Color", "Secondary color of checkerboard pattern indicating transparent areas");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "transparent_checker_size", PROP_INT, PROP_PIXEL);
    brna.def_property_ui_text(prop, "Checkerboard Size", "Size of checkerboard pattern indicating transparent areas");
    brna.def_property_range(prop, 2.0, 48.0);
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "axis_x", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("xaxis"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "X Axis", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "axis_y", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("yaxis"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Y Axis", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "axis_z", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("zaxis"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Z Axis", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "axis_w", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("waxis"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "W Axis", "W-axis for quaternion and axis-angle rotations");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gizmo_hi", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gizmo_hi"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Gizmo Highlight", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gizmo_primary", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gizmo_primary"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Gizmo Primary", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gizmo_secondary", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gizmo_secondary"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Gizmo Secondary", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gizmo_view_align", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gizmo_view_align"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Gizmo View Align", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gizmo_a", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gizmo_a"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Gizmo A", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gizmo_b", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gizmo_b"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Gizmo B", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_scene", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("icon_scene"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Scene", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_collection", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("icon_collection"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Collection", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "icon_object", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("icon_object"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Object", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_object_data", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("icon_object_data"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Object Data", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_modifier", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("icon_modifier"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Modifier", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_shading", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("icon_shading"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Shading", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_folder", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("icon_folder"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "File Folders", "Color of folders in the file browser");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "icon_autokey", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("icon_autokey"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Auto Keying Indicator", "Color of Auto Keying indicator when enabled");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "icon_border_intensity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("icon_border_intensity"));
    brna.def_property_ui_text(prop, "Icon Border", "Control the intensity of the border around themes icons");
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update_icons"));
}

fn rna_def_userdef_theme_regions_asset_shelf(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeRegionsAssetShelf", None);
    brna.def_struct_ui_text(srna, "Asset Shelf Region Theme", "Theme settings for asset shelves");
    prop = brna.def_property(srna, "back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "header_back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Header Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_regions_channels(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeRegionsChannels", None);
    brna.def_struct_ui_text(srna, "Source List Region Settings", "");
    prop = brna.def_property(srna, "back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "text_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Selected Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_regions_scrubbing(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeRegionsScrubbing", None);
    brna.def_struct_ui_text(srna, "Scrubbing & Markers Region Settings", "");
    prop = brna.def_property(srna, "back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Timestamp", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "time_marker", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Marker", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "time_marker_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Marker Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_regions_sidebars(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeRegionsSidebars", None);
    brna.def_struct_ui_text(srna, "Sidebar & Toolbar Region Settings", "");
    prop = brna.def_property(srna, "back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "tab_back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Navigation/Tabs Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_regions(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_userdef_theme_regions_channels(brna);
    rna_def_userdef_theme_regions_asset_shelf(brna);
    rna_def_userdef_theme_regions_scrubbing(brna);
    rna_def_userdef_theme_regions_sidebars(brna);
    srna = brna.def_struct("ThemeRegions", None);
    brna.def_struct_ui_text(srna, "Shared Region Properties", "Theme settings for regions that are common among editors");
    prop = brna.def_property(srna, "asset_shelf", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Asset Shelf", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "channels", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Channels", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "scrubbing", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Scrubbing / Markers", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "sidebars", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Toolbar / Sidebar", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_common_anim(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeCommonAnim", None);
    brna.def_struct_sdna(srna, "ThemeCommonAnim");
    brna.def_struct_ui_text(srna, "Common Animation Properties", "Shared animation theme properties");
    prop = brna.def_property(srna, "playhead", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("playhead"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Playhead", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "preview_range", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_range"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Preview Range", "Color of preview range overlay");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "scene_strip_range", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("scene_strip_range"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Scene Strip Range", "Color of scene strip range overlay");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "channels", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Channels", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "channels_sub", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Sub-channels", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "channel_group", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("channel_group"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Channel Group", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "channel_group_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("channel_group_active"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Active Channel Group", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "channel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Channel", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "channel_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Selected Channel", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Keyframe", "Color of regular keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Keyframe Selected", "Color of selected keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_extreme", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Extreme Keyframe", "Color of extreme keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_extreme_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Extreme Keyframe Selected", "Color of selected extreme keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_breakdown", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Breakdown Keyframe", "Color of breakdown keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_breakdown_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Breakdown Keyframe Selected", "Color of selected breakdown keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_jitter", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Jitter Keyframe", "Color of jitter keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_jitter_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Jitter Keyframe Selected", "Color of selected jitter keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_moving_hold", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Moving Hold Keyframe", "Color of moving hold keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_moving_hold_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Moving Hold Keyframe Selected", "Color of selected moving hold keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_generated", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Generated Keyframe", "Color of generated keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_generated_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Generated Keyframe Selected", "Color of selected generated keyframe");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "long_key", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Long Key", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "long_key_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Long Key Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_common_curves(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeCommonCurves", None);
    brna.def_struct_sdna(srna, "ThemeCommonCurves");
    brna.def_struct_ui_text(srna, "Common Curve Properties", "Shared curve theme properties");
    prop = brna.def_property(srna, "handle_free", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_free"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Free Handle", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_sel_free", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_sel_free"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Free Handle Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_auto", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_auto"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Auto Handle", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_sel_auto", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_sel_auto"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Auto Handle Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_vect", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_vect"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Vector Handle", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_sel_vect", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_sel_vect"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Vector Handle Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_align", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_align"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Align Handle", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_sel_align", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_sel_align"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Align Handle Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_auto_clamped", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_auto_clamped"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Auto-Clamped Handle", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_sel_auto_clamped", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("handle_sel_auto_clamped"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Auto-Clamped Handle Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_vertex", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Handle Vertex", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_vertex_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Handle Vertex Select", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "handle_vertex_size", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 100.0);
    brna.def_property_ui_text(prop, "Handle Vertex Size", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_common(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_userdef_theme_common_anim(brna);
    rna_def_userdef_theme_common_curves(brna);
    srna = brna.def_struct("ThemeCommon", None);
    brna.def_struct_ui_text(srna, "Common Theme Properties", "Theme properties shared by different editors");
    prop = brna.def_property(srna, "anim", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Animation", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "curves", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Curves", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "header", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Header", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "text_hi", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Text Highlight", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_gradient(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeSpaceGradient", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Space Settings", "");
    prop = brna.def_property(srna, "gradients", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ThemeGradientColors");
    brna.def_property_pointer_funcs(prop, Some("rna_Theme_gradient_colors_get"), None, None, None);
    brna.def_property_ui_text(prop, "Gradient Colors", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_space_common(brna, srna);
}

fn rna_def_userdef_theme_space_generic(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeSpaceGeneric", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Space Settings", "");
    prop = brna.def_property(srna, "back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Window Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_space_common(brna, srna);
}

fn rna_def_userdef_theme_spaces_main(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "space", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ThemeSpaceGeneric");
    brna.def_property_pointer_funcs(prop, Some("rna_Theme_space_generic_get"), None, None, None);
    brna.def_property_ui_text(prop, "Theme Space", "Settings for space");
}

fn rna_def_userdef_theme_spaces_gradient(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "space", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ThemeSpaceGradient");
    brna.def_property_pointer_funcs(prop, Some("rna_Theme_space_gradient_get"), None, None, None);
    brna.def_property_ui_text(prop, "Theme Space", "Settings for space");
}

fn rna_def_userdef_theme_spaces_vertex(brna: &mut BlenderRna, srna: StructId, has_vertex_active: bool) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "vertex", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Vertex", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "vertex_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Vertex Select", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    if has_vertex_active {
        prop = brna.def_property(srna, "vertex_active", PROP_FLOAT, PROP_COLOR_GAMMA);
        brna.def_property_array(prop, 3);
        brna.def_property_ui_text(prop, "Active Vertex", "");
        brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    }
    prop = brna.def_property(srna, "vertex_size", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 32.0);
    brna.def_property_ui_text(prop, "Vertex Size", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_spaces_edge(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "edge_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Edge Selection", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "edge_mode_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Edge Mode Selection", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_spaces_face(brna: &mut BlenderRna, srna: StructId, has_face_orientation: bool) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "face", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Face", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "face_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Face Selection", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "face_mode_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Face Mode Selection", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "facedot_size", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_ui_text(prop, "Face Dot Size", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    if has_face_orientation {
        prop = brna.def_property(srna, "face_back", PROP_FLOAT, PROP_COLOR_GAMMA);
        brna.def_property_array(prop, 4);
        brna.def_property_ui_text(prop, "Face Orientation Back", "");
        brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
        prop = brna.def_property(srna, "face_front", PROP_FLOAT, PROP_COLOR_GAMMA);
        brna.def_property_array(prop, 4);
        brna.def_property_ui_text(prop, "Face Orientation Front", "");
        brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    }
}

fn rna_def_userdef_theme_spaces_gpencil(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "gp_wire_edit", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Grease Pencil Wire Edit", "Grease Pencil wireframe color when in edit mode");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gp_vertex", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grease Pencil Vertex", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gp_vertex_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grease Pencil Vertex Select", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "gp_vertex_size", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_ui_text(prop, "Grease Pencil Vertex Size", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_view3d(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeView3D", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme 3D Viewport", "Theme settings for the 3D viewport");
    rna_def_userdef_theme_spaces_gradient(brna, srna);
    prop = brna.def_property(srna, "grid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Grid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "grid_major", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Major Grid Lines", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "grid_axis_brightness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_axis_brightness"));
    brna.def_property_float_default(prop, 0.46);
    brna.def_property_ui_text(prop, "Grid Axis Brightness", "Brightness of the grid axis lines");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "clipping_border_3d", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Clipping Border", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wire", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Wire", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wire_edit", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Wire Edit", "Color for wireframe when in edit mode, but edge selection is active");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "edge_width", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 32.0);
    brna.def_property_ui_text(prop, "Edge Width", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_spaces_gpencil(brna, srna);
    prop = brna.def_property(srna, "text_grease_pencil", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("time_gp_keyframe"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grease Pencil Keyframe", "Color for indicating Grease Pencil keyframes");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "object_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("select"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Object Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "object_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("active"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Active Object", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "camera", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Camera", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "empty", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Empty", "");
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "light", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("lamp"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Light", "");
    brna.def_property_translation_context(prop, Some("Light"));
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "speaker", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Speaker", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_spaces_vertex(brna, srna, false);
    rna_def_userdef_theme_spaces_edge(brna, srna);
    rna_def_userdef_theme_spaces_face(brna, srna, true);
    prop = brna.def_property(srna, "bevel", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Bevel", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "seam", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Seam", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "sharp", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Sharp", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "crease", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Crease", "");
    brna.def_property_translation_context(prop, Some("WindowManager"));
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "freestyle", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Freestyle", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "extra_edge_len", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Edge Length Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "extra_edge_angle", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Edge Angle Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "extra_face_angle", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Face Angle Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "extra_face_area", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Face Area Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "editmesh_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Active Vertex/Edge/Face", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "normal", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Face Normal", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "vertex_normal", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Vertex Normal", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "split_normal", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("loop_normal"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Custom Normal", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "vertex_unreferenced", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Vertex Group Unreferenced", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "face_retopology", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Face Retopology", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "nurb_uline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nurb_uline"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "NURBS U Lines", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "nurb_vline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nurb_vline"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "NURBS V Lines", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "nurb_sel_uline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nurb_sel_uline"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "NURBS Active U Lines", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "nurb_sel_vline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nurb_sel_vline"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "NURBS Active V Lines", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "bone_pose", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Bone Pose Selected", "Outline color of selected pose bones");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "bone_pose_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Bone Pose Active", "Outline color of active pose bones");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "bone_solid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Bone Solid", "Default color of the solid shapes of bones");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "bone_locked_weight", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Bone Locked Weight", "Shade for bones corresponding to a locked weight group during painting");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "before_current_frame", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Before Current Frame", "The color for things before the current frame (for onion skinning, motion paths, etc.)");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "after_current_frame", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "After Current Frame", "The color for things after the current frame (for onion skinning, motion paths, etc.)");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "bundle_solid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("bundle_solid"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Bundle Solid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "camera_path", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("camera_path"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Camera Path", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "camera_passepartout", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Camera Passepartout", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "skin_root", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Skin Root", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "view_overlay", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "View Overlay", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "transform", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Transform", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "outline_width", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 5.0);
    brna.def_property_ui_text(prop, "Outline Width", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "object_origin_size", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("obcenter_dia"));
    brna.def_property_range(prop, 4.0, 10.0);
    brna.def_property_ui_text(prop, "Object Origin Size", "Diameter in pixels for object/light origin display");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_graph(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeGraphEditor", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Graph Editor", "Theme settings for the graph editor");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "grid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_spaces_vertex(brna, srna, true);
}

fn rna_def_userdef_theme_space_file(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeFileBrowser", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme File Browser", "Theme settings for the File Browser");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "row_alternate", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Alternate Rows", "Overlay color on every other row");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_outliner(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeOutliner", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Outliner", "Theme settings for the Outliner");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "match", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Filter Match", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "selected_highlight", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Selected Highlight", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Active Highlight", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "selected_object", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Selected Objects", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "active_object", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Active Object", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "edited_object", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Edited Object", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "row_alternate", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Alternate Rows", "Overlay color on every other row");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_userpref(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemePreferences", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Preferences", "Theme settings for the Blender Preferences");
    prop = brna.def_property(srna, "match", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Search Match", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_spaces_main(brna, srna);
}

fn rna_def_userdef_theme_space_console(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeConsole", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Console", "Theme settings for the Console");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "line_output", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("console_output"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Line Output", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "line_input", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("console_input"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Line Input", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "line_info", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("console_info"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Line Info", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "line_error", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("console_error"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Line Error", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "cursor", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("console_cursor"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Cursor", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("console_select"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Selection", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_info(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeInfo", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Info", "Theme settings for Info");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "info_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Selected Line Background", "Background color of selected line");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_selected_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Selected Line Text Color", "Text color of selected line");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_error_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Error Icon Foreground", "Foreground color of Error icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_warning_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Warning Icon Foreground", "Foreground color of Warning icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_info_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Info Icon Foreground", "Foreground color of Info icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_debug", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Debug Icon Background", "Background color of Debug icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_debug_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Debug Icon Foreground", "Foreground color of Debug icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_property", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Property Icon Background", "Background color of Property icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_property_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Property Icon Foreground", "Foreground color of Property icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_operator", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Operator Icon Background", "Background color of Operator icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "info_operator_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Operator Icon Foreground", "Foreground color of Operator icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_text(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeTextEditor", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Text Editor", "Theme settings for the Text Editor");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "line_numbers", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("line_numbers"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Line Numbers", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "line_numbers_background", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("grid"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Line Numbers Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "selected_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("shade2"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Selected Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "cursor", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("hilite"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Cursor", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "syntax_builtin", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxb"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Syntax Built-In", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "syntax_symbols", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxs"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Syntax Symbols", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "syntax_special", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxv"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Syntax Special", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "syntax_preprocessor", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxd"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Syntax Preprocessor", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "syntax_reserved", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxr"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Syntax Reserved", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "syntax_comment", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxc"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Syntax Comment", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "syntax_string", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxl"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Syntax String", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "syntax_numbers", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxn"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Syntax Numbers", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeNodeEditor", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Node Editor", "Theme settings for the Node Editor");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "grid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "node_outline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("node_outline"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Node Outline", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "node_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("select"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Node Selected", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "node_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("active"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Active Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wire", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("wire"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Wires", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wire_inner", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxr"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Wire Color", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wire_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("edge_select"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Wire Select", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "node_backdrop", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxl"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Node Backdrop", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "converter_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxv"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Converter Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "color_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxb"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "group_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxc"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Group Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "group_socket_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("console_output"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Group Socket Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "frame_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("movie"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Frame Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "matte_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxs"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Matte Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "distor_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxd"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Distort Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "noodle_curving", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("noodle_curving"));
    brna.def_property_int_default(prop, 5);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Noodle Curving", "Curving of the noodle");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "grid_levels", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("grid_levels"));
    brna.def_property_int_default(prop, 3);
    brna.def_property_range(prop, 0.0, 3.0);
    brna.def_property_ui_text(prop, "Grid Levels", "Number of subdivisions for the dot grid displayed in the background");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "dash_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_ui_text(prop, "Dashed Lines Opacity", "Opacity for the dashed lines in wires");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "input_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("syntaxn"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Input Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "output_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nodeclass_output"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Output Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "filter_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nodeclass_filter"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Filter Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "vector_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nodeclass_vector"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Vector Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "texture_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nodeclass_texture"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Texture Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "shader_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nodeclass_shader"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Shader Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "script_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nodeclass_script"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Script Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "geometry_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nodeclass_geometry"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Geometry Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "attribute_node", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nodeclass_attribute"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Attribute Node", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "simulation_zone", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("node_zone_simulation"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Simulation Zone", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "repeat_zone", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("node_zone_repeat"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Repeat Zone", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "foreach_geometry_element_zone", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("node_zone_foreach_geometry_element"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "For Each Geometry Element Zone", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "closure_zone", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("node_zone_closure"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Closure Zone", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_buts(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeProperties", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Properties", "Theme settings for the Properties");
    prop = brna.def_property(srna, "match", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Search Match", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_spaces_main(brna, srna);
}

fn rna_def_userdef_theme_space_image(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeImageEditor", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Image Editor", "Theme settings for the Image Editor");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "grid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Grid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_spaces_vertex(brna, srna, false);
    rna_def_userdef_theme_spaces_face(brna, srna, false);
    prop = brna.def_property(srna, "editmesh_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Active Vertex/Edge/Face", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "wire_edit", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Wire Edit", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "edge_width", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 32.0);
    brna.def_property_ui_text(prop, "Edge Width", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "edge_select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Edge Select", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "scope_back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_back"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Scope Region Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "preview_stitch_face", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_stitch_face"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Stitch Preview Face", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "preview_stitch_edge", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_stitch_edge"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Stitch Preview Edge", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "preview_stitch_vert", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_stitch_vert"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Stitch Preview Vertex", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "preview_stitch_stitchable", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_stitch_stitchable"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Stitch Preview Stitchable", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "preview_stitch_unstitchable", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_stitch_unstitchable"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Stitch Preview Unstitchable", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "preview_stitch_active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_stitch_active"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Stitch Preview Active Island", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "uv_shadow", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("uv_shadow"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Texture Paint/Modifier UVs", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "metadatabg", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("metadatabg"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Metadata Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "metadatatext", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("metadatatext"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Metadata Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_seq(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeSequenceEditor", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Sequence Editor", "Theme settings for the Sequence Editor");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "grid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "movie_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("movie"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Movie Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "movieclip_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("movieclip"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Clip Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "image_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("image"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Image Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "scene_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("scene"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Scene Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "audio_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("audio"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Audio Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "effect_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("effect"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Effect Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "transition_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("transition"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Transition Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "color_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "meta_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("meta"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Meta Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "mask_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("mask"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Mask Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "text_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Text Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "active_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Active Strip", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "selected_strip", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Selected Strips", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_border", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("keyborder"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Keyframe Border", "Color of keyframe border");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_border_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("keyborder_select"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Keyframe Border Selected", "Color of selected keyframe border");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "preview_back", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("preview_back"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Preview Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "metadatabg", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("metadatabg"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Metadata Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "metadatatext", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("metadatatext"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Metadata Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "row_alternate", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Alternate Rows", "Overlay color on every other row");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "text_strip_cursor", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("text_strip_cursor"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Text Strip Cursor", "Text strip editing cursor");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "selected_text", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("selected_text"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Selected Text", "Text strip editing selection");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_action(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeDopeSheet", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Dope Sheet", "Theme settings for the Dope Sheet");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "grid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_border", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("keyborder"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Keyframe Border", "Color of keyframe border");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_border_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("keyborder_select"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Keyframe Border Selected", "Color of selected keyframe border");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_scale_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("keyframe_scale_fac"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Keyframe Scale Factor", "Scale factor for adjusting the height of keyframes");
    brna.def_property_range(prop, 0.8, 5.0);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_DOPESHEET, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "summary", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("anim_active"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Summary", "Color of summary channel");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "anim_interpolation_linear", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Linear Interpolation", "Color of lines showing linear interpolation mode");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "anim_interpolation_constant", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Constant Interpolation", "Color of lines showing constant interpolation mode");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "anim_interpolation_other", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Other Interpolation", "Color of lines showing easings & dynamic interpolation mode");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "simulated_frames", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("simulated_frames"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Simulated Frames", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_nla(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeNLAEditor", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Nonlinear Animation", "Theme settings for the NLA Editor");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "grid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Grid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "active_action", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("anim_active"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Active Action", "Animation data-block has active action");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "active_action_unset", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("anim_non_active"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "No Active Action", "Animation data-block does not have active action");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "strips", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("strip"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Strips", "Unselected Action-Clip Strip");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "strips_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("strip_select"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Strips Selected", "Selected Action-Clip Strip");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "transition_strips", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nla_transition"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Transitions", "Unselected Transition Strip");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "transition_strips_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nla_transition_sel"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Transitions Selected", "Selected Transition Strip");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "meta_strips", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nla_meta"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Meta Strips", "Unselected Meta Strip (for grouping related strips)");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "meta_strips_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nla_meta_sel"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Meta Strips Selected", "Selected Meta Strip (for grouping related strips)");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "sound_strips", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nla_sound"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Sound Strips", "Unselected Sound Strip (for timing speaker sounds)");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "sound_strips_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nla_sound_sel"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Sound Strips Selected", "Selected Sound Strip (for timing speaker sounds)");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "tweak", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nla_tweaking"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Tweak", "Color for strip/action being \"tweaked\" or edited");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "tweak_duplicate", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("nla_tweakdupli"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Tweak Duplicate Flag", "Warning/error indicator color for strips referencing the strip being tweaked");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_border", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("keyborder"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Keyframe Border", "Color of keyframe border");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "keyframe_border_selected", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("keyborder_select"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Keyframe Border Selected", "Color of selected keyframe border");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_colorset(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeBoneColorSet", None);
    brna.def_struct_sdna(srna, "ThemeWireColor");
    brna.def_struct_ui_text(srna, "Theme Bone Color Set", "Theme settings for bone color sets");
    prop = brna.def_property(srna, "normal", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("solid"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Regular", "Color used for the surface of bones");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "select", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("select"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Select", "Color used for selected bones");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "active", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Active", "Color used for active bones");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "show_colored_constraints", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), TH_WIRECOLOR_CONSTCOLS as i64);
    brna.def_property_ui_text(prop, "Colored Constraints", "Allow the use of colors indicating constraints/keyed status");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_collection_color(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeCollectionColor", None);
    brna.def_struct_sdna(srna, "ThemeCollectionColor");
    brna.def_struct_ui_text(srna, "Theme Collection Color", "Theme settings for collection colors");
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color", "Collection Color Tag");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
}

fn rna_def_userdef_theme_strip_color(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeStripColor", None);
    brna.def_struct_sdna(srna, "ThemeStripColor");
    brna.def_struct_ui_text(srna, "Theme Strip Color", "Theme settings for strip colors");
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Color", "Strip Color");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_clip(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeClipEditor", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Clip Editor", "Theme settings for the Movie Clip Editor");
    rna_def_userdef_theme_spaces_main(brna, srna);
    prop = brna.def_property(srna, "grid", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Grid", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "marker_outline", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("marker_outline"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Marker Outline", "Color of marker's outline");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "marker", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("marker"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Marker", "Color of marker");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "active_marker", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("act_marker"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Active Marker", "Color of active marker");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "selected_marker", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("sel_marker"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Selected Marker", "Color of selected marker");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "disabled_marker", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("dis_marker"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Disabled Marker", "Color of disabled marker");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "locked_marker", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("lock_marker"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Locked Marker", "Color of locked marker");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "path_before", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("path_before"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Path Before", "Color of path before current frame");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "path_after", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("path_after"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Path After", "Color of path after current frame");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "path_keyframe_before", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Path Keyframe Before", "Color of keyframes on a path before current frame");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "path_keyframe_after", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Path Keyframe After", "Color of keyframes on a path after current frame");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "metadatabg", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("metadatabg"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Metadata Background", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    prop = brna.def_property(srna, "metadatatext", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("metadatatext"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Metadata Text", "");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
}

fn rna_def_userdef_theme_space_topbar(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("ThemeTopBar", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Top Bar", "Theme settings for the Top Bar");
    rna_def_userdef_theme_spaces_main(brna, srna);
}

fn rna_def_userdef_theme_space_statusbar(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("ThemeStatusBar", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Status Bar", "Theme settings for the Status Bar");
    rna_def_userdef_theme_spaces_main(brna, srna);
}

fn rna_def_userdef_theme_space_spreadsheet(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ThemeSpreadsheet", None);
    brna.def_struct_sdna(srna, "ThemeSpace");
    brna.def_struct_ui_text(srna, "Theme Spreadsheet", "Theme settings for the Spreadsheet");
    prop = brna.def_property(srna, "row_alternate", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Alternate Rows", "Overlay color on every other row");
    brna.def_property_update(prop, 0, Some("rna_userdef_theme_update"));
    rna_def_userdef_theme_spaces_main(brna, srna);
}

fn rna_def_userdef_themes(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static active_theme_area: &[EnumPropertyItem] = &[
        item(0, "USER_INTERFACE", ICON_WORKSPACE, "User Interface", ""),
        item(19, "STYLE", ICON_FONTPREVIEW, "Text Style", ""),
        item(26, "REGIONS", ICON_NONE, "Regions", ""),
        item(25, "COMMON", ICON_NONE, "Common", ""),
        item(1, "VIEW_3D", ICON_VIEW3D, "3D Viewport", ""),
        item(4, "DOPESHEET_EDITOR", ICON_ACTION, "Dope Sheet/Timeline", ""),
        item(16, "FILE_BROWSER", ICON_FILEBROWSER, "File/Asset Browser", ""),
        item(3, "GRAPH_EDITOR", ICON_GRAPH, "Graph Editor/Drivers", ""),
        item(6, "IMAGE_EDITOR", ICON_IMAGE, "Image/UV Editor", ""),
        item(15, "INFO", ICON_INFO, "Info", ""),
        item(20, "CLIP_EDITOR", ICON_TRACKER, "Movie Clip Editor", ""),
        item(9, "NODE_EDITOR", ICON_NODETREE, "Node Editor", ""),
        item(5, "NLA_EDITOR", ICON_NLA, "Nonlinear Animation", ""),
        item(12, "OUTLINER", ICON_OUTLINER, "Outliner", ""),
        item(14, "PREFERENCES", ICON_PREFERENCES, "Preferences", ""),
        item(11, "PROPERTIES", ICON_PROPERTIES, "Properties", ""),
        item(17, "CONSOLE", ICON_CONSOLE, "Python Console", ""),
        item_opt(23, "SPREADSHEET", ICON_SPREADSHEET, Some("Spreadsheet"), None),
        item(22, "STATUSBAR", ICON_STATUSBAR, "Status Bar", ""),
        item(8, "TEXT_EDITOR", ICON_TEXT, "Text Editor", ""),
        item(21, "TOPBAR", ICON_TOPBAR, "Top Bar", ""),
        item(7, "SEQUENCE_EDITOR", ICON_SEQUENCE, "Video Sequencer", ""),
        item(18, "BONE_COLOR_SETS", ICON_COLOR, "Bone Color Sets", ""),
    ];
    srna = brna.def_struct("Theme", None);
    brna.def_struct_sdna(srna, "bTheme");
    brna.def_struct_ui_text(srna, "Theme", "User interface styling and color settings");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Name of the theme");
    brna.def_property_string_funcs(prop, None, None, Some("rna_Theme_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_flag(prop, PROP_SKIP_SAVE);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("filepath"));
    brna.def_property_ui_text(prop, "File Path", "The path to the preset loaded into this theme (if any)");
    brna.def_property_flag(prop, PROP_SKIP_SAVE);
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "theme_area", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("active_theme_area"));
    brna.def_property_flag(prop, PROP_SKIP_SAVE);
    brna.def_property_enum_items(prop, active_theme_area);
    brna.def_property_ui_text(prop, "Active Theme Area", "");
    prop = brna.def_property(srna, "user_interface", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("tui"));
    brna.def_property_struct_type(prop, "ThemeUserInterface");
    brna.def_property_ui_text(prop, "User Interface", "");
    prop = brna.def_property(srna, "regions", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ThemeRegions");
    brna.def_property_ui_text(prop, "Regions", "Theme properties for common editor regions");
    prop = brna.def_property(srna, "common", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ThemeCommon");
    brna.def_property_ui_text(prop, "Common", "Theme properties shared by different editors");
    prop = brna.def_property(srna, "view_3d", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_view3d"));
    brna.def_property_struct_type(prop, "ThemeView3D");
    brna.def_property_ui_text(prop, "3D Viewport", "");
    prop = brna.def_property(srna, "graph_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_graph"));
    brna.def_property_struct_type(prop, "ThemeGraphEditor");
    brna.def_property_ui_text(prop, "Graph Editor", "");
    prop = brna.def_property(srna, "file_browser", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_file"));
    brna.def_property_struct_type(prop, "ThemeFileBrowser");
    brna.def_property_ui_text(prop, "File Browser", "");
    prop = brna.def_property(srna, "nla_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_nla"));
    brna.def_property_struct_type(prop, "ThemeNLAEditor");
    brna.def_property_ui_text(prop, "Nonlinear Animation", "");
    prop = brna.def_property(srna, "dopesheet_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_action"));
    brna.def_property_struct_type(prop, "ThemeDopeSheet");
    brna.def_property_ui_text(prop, "Dope Sheet", "");
    prop = brna.def_property(srna, "image_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_image"));
    brna.def_property_struct_type(prop, "ThemeImageEditor");
    brna.def_property_ui_text(prop, "Image Editor", "");
    prop = brna.def_property(srna, "sequence_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_sequencer"));
    brna.def_property_struct_type(prop, "ThemeSequenceEditor");
    brna.def_property_ui_text(prop, "Sequence Editor", "");
    prop = brna.def_property(srna, "properties", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_properties"));
    brna.def_property_struct_type(prop, "ThemeProperties");
    brna.def_property_ui_text(prop, "Properties", "");
    prop = brna.def_property(srna, "text_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_text"));
    brna.def_property_struct_type(prop, "ThemeTextEditor");
    brna.def_property_ui_text(prop, "Text Editor", "");
    prop = brna.def_property(srna, "node_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_node"));
    brna.def_property_struct_type(prop, "ThemeNodeEditor");
    brna.def_property_ui_text(prop, "Node Editor", "");
    prop = brna.def_property(srna, "outliner", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_outliner"));
    brna.def_property_struct_type(prop, "ThemeOutliner");
    brna.def_property_ui_text(prop, "Outliner", "");
    prop = brna.def_property(srna, "info", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_info"));
    brna.def_property_struct_type(prop, "ThemeInfo");
    brna.def_property_ui_text(prop, "Info", "");
    prop = brna.def_property(srna, "preferences", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_preferences"));
    brna.def_property_struct_type(prop, "ThemePreferences");
    brna.def_property_ui_text(prop, "Preferences", "");
    prop = brna.def_property(srna, "console", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_console"));
    brna.def_property_struct_type(prop, "ThemeConsole");
    brna.def_property_ui_text(prop, "Console", "");
    prop = brna.def_property(srna, "clip_editor", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_clip"));
    brna.def_property_struct_type(prop, "ThemeClipEditor");
    brna.def_property_ui_text(prop, "Clip Editor", "");
    prop = brna.def_property(srna, "topbar", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_topbar"));
    brna.def_property_struct_type(prop, "ThemeTopBar");
    brna.def_property_ui_text(prop, "Top Bar", "");
    prop = brna.def_property(srna, "statusbar", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_statusbar"));
    brna.def_property_struct_type(prop, "ThemeStatusBar");
    brna.def_property_ui_text(prop, "Status Bar", "");
    prop = brna.def_property(srna, "spreadsheet", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("space_spreadsheet"));
    brna.def_property_struct_type(prop, "ThemeSpreadsheet");
    brna.def_property_ui_text(prop, "Spreadsheet", "");
    prop = brna.def_property(srna, "bone_color_sets", PROP_COLLECTION, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_collection_sdna(prop, None, Some("tarm"), Some(""));
    brna.def_property_struct_type(prop, "ThemeBoneColorSet");
    brna.def_property_ui_text(prop, "Bone Color Sets", "");
    prop = brna.def_property(srna, "collection_color", PROP_COLLECTION, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_collection_sdna(prop, None, Some("collection_color"), Some(""));
    brna.def_property_struct_type(prop, "ThemeCollectionColor");
    brna.def_property_ui_text(prop, "Collection Color", "");
    prop = brna.def_property(srna, "strip_color", PROP_COLLECTION, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_collection_sdna(prop, None, Some("strip_color"), Some(""));
    brna.def_property_struct_type(prop, "ThemeStripColor");
    brna.def_property_ui_text(prop, "Strip Color", "");
}

fn rna_def_userdef_addon(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Addon", None);
    brna.def_struct_sdna(srna, "bAddon");
    brna.def_struct_ui_text(srna, "Add-on", "Python add-ons to be loaded automatically");
    prop = brna.def_property(srna, "module", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Module", "Module name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_Addon_module_set"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "preferences", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "AddonPreferences");
    brna.def_property_pointer_funcs(prop, Some("rna_Addon_preferences_get"), None, None, None);
}

fn rna_def_userdef_studiolights(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("StudioLights", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_ui_text(srna, "Studio Lights", "Collection of studio lights");
    func = brna.def_function(srna, "load", Some("rna_StudioLights_load"));
    brna.def_function_ui_description(func, "Load studiolight from file");
    parm = brna.def_string(func, "path", None, 0, "File Path", "File path where the studio light file can be found");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_studio_light_type_items, STUDIOLIGHT_TYPE_WORLD, "Type", "The type for the new studio light");
    brna.def_property_translation_context(parm, Some("Light"));
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "studio_light", "StudioLight", "", "Newly created StudioLight");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new", Some("rna_StudioLights_new"));
    brna.def_function_ui_description(func, "Create studiolight from default lighting");
    parm = brna.def_string(func, "path", None, 0, "Path", "Path to the file that will contain the lighting info (without extension)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "studio_light", "StudioLight", "", "Newly created StudioLight");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_StudioLights_remove"));
    brna.def_function_ui_description(func, "Remove a studio light");
    parm = brna.def_pointer(func, "studio_light", "StudioLight", "", "The studio light to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "refresh", Some("rna_StudioLights_refresh"));
    brna.def_function_ui_description(func, "Refresh Studio Lights from disk");
}

fn rna_def_userdef_studiolight(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.define_verify_sdna(false);
    srna = brna.def_struct("StudioLight", None);
    brna.def_struct_ui_text(srna, "Studio Light", "Studio light");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_UserDef_studiolight_index_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Index", "");
    prop = brna.def_property(srna, "is_user_defined", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UserDef_studiolight_is_user_defined_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "User Defined", "");
    prop = brna.def_property(srna, "has_specular_highlight_pass", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UserDef_studiolight_has_specular_highlight_pass_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Specular Highlight", "Studio light image file has separate \"diffuse\" and \"specular\" passes");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_studio_light_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_UserDef_studiolight_type_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_translation_context(prop, Some("Light"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_UserDef_studiolight_name_get"), Some("rna_UserDef_studiolight_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "path", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_funcs(prop, Some("rna_UserDef_studiolight_path_get"), Some("rna_UserDef_studiolight_path_length"), None);
    brna.def_property_ui_text(prop, "Path", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "solid_lights", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("light_param"), Some(""));
    brna.def_property_struct_type(prop, "UserSolidLight");
    brna.def_property_collection_funcs(prop, Some("rna_UserDef_studiolight_solid_lights_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_UserDef_studiolight_solid_lights_length"), None, None, None);
    brna.def_property_ui_text(prop, "Solid Lights", "Lights used to display objects in solid draw mode");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "light_ambient", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_UserDef_studiolight_light_ambient_get"), None, None);
    brna.def_property_ui_text(prop, "Ambient Color", "Color of the ambient light that uniformly lit the scene");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.define_verify_sdna(true);
}

fn rna_def_userdef_pathcompare(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PathCompare", None);
    brna.def_struct_sdna(srna, "bPathCompare");
    brna.def_struct_ui_text(srna, "Path Compare", "Match paths against this value");
    prop = brna.def_property(srna, "path", PROP_STRING, PROP_DIRPATH);
    brna.def_property_ui_text(prop, "Path", "");
    brna.def_property_translation_context(prop, Some("File browser"));
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "use_glob", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_PATHCMP_GLOB as i64);
    brna.def_property_ui_text(prop, "Use Wildcard", "Enable wildcard globbing");
}

fn rna_def_userdef_addon_pref(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AddonPreferences", None);
    brna.def_struct_ui_text(srna, "Add-on Preferences", "");
    brna.def_struct_sdna(srna, "bAddon");
    brna.def_struct_refine_func(srna, Some("rna_AddonPref_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_AddonPref_register"), Some("rna_AddonPref_unregister"), None);
    brna.def_struct_system_idprops_func(srna, Some("rna_AddonPref_idprops"));
    brna.def_struct_flag(srna, STRUCT_NO_DATABLOCK_IDPROPERTIES);
    brna.define_fallback_property_update(0, None);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("module"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.define_verify_sdna(true);
    brna.define_fallback_property_update(0, Some("rna_userdef_is_dirty_update"));
}

fn rna_def_userdef_dothemes(brna: &mut BlenderRna) {
    rna_def_userdef_theme_ui_style(brna);
    rna_def_userdef_theme_ui(brna);
    rna_def_userdef_theme_regions(brna);
    rna_def_userdef_theme_common(brna);
    rna_def_userdef_theme_space_generic(brna);
    rna_def_userdef_theme_space_gradient(brna);
    rna_def_userdef_theme_space_view3d(brna);
    rna_def_userdef_theme_space_graph(brna);
    rna_def_userdef_theme_space_file(brna);
    rna_def_userdef_theme_space_nla(brna);
    rna_def_userdef_theme_space_action(brna);
    rna_def_userdef_theme_space_image(brna);
    rna_def_userdef_theme_space_seq(brna);
    rna_def_userdef_theme_space_buts(brna);
    rna_def_userdef_theme_space_text(brna);
    rna_def_userdef_theme_space_node(brna);
    rna_def_userdef_theme_space_outliner(brna);
    rna_def_userdef_theme_space_info(brna);
    rna_def_userdef_theme_space_userpref(brna);
    rna_def_userdef_theme_space_console(brna);
    rna_def_userdef_theme_space_clip(brna);
    rna_def_userdef_theme_space_topbar(brna);
    rna_def_userdef_theme_space_statusbar(brna);
    rna_def_userdef_theme_space_spreadsheet(brna);
    rna_def_userdef_theme_colorset(brna);
    rna_def_userdef_theme_collection_color(brna);
    rna_def_userdef_theme_strip_color(brna);
    rna_def_userdef_themes(brna);
}

fn rna_def_userdef_solidlight(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("UserSolidLight", None);
    brna.def_struct_sdna(srna, "SolidLight");
    brna.def_struct_ui_text(srna, "Solid Light", "Light used for Studio lighting in solid shading mode");
    prop = brna.def_property(srna, "use", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), 1);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Enabled", "Enable this light in solid shading mode");
    brna.def_property_update(prop, 0, Some("rna_UserDef_viewport_lights_update"));
    prop = brna.def_property(srna, "smooth", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("smooth"));
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Smooth", "Smooth the lighting from this light");
    brna.def_property_translation_context(prop, Some("Operator"));
    brna.def_property_update(prop, 0, Some("rna_UserDef_viewport_lights_update"));
    prop = brna.def_property(srna, "direction", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_float_sdna(prop, None, Some("vec"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Direction", "Direction that the light is shining");
    brna.def_property_update(prop, 0, Some("rna_UserDef_viewport_lights_update"));
    prop = brna.def_property(srna, "specular_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("spec"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Specular Color", "Color of the light's specular highlight");
    brna.def_property_update(prop, 0, Some("rna_UserDef_viewport_lights_update"));
    prop = brna.def_property(srna, "diffuse_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("col"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Diffuse Color", "Color of the light's diffuse highlight");
    brna.def_property_update(prop, 0, Some("rna_UserDef_viewport_lights_update"));
}

fn rna_def_userdef_walk_navigation(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WalkNavigation", None);
    brna.def_struct_sdna(srna, "WalkNavigation");
    brna.def_struct_ui_text(srna, "Walk Navigation", "Walk navigation settings");
    prop = brna.def_property(srna, "mouse_speed", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.01, 10.0);
    brna.def_property_ui_text(prop, "Mouse Sensitivity", "Speed factor for when looking around, high values mean faster mouse movement");
    prop = brna.def_property(srna, "walk_speed", PROP_FLOAT, PROP_VELOCITY);
    brna.def_property_range(prop, 0.01, 100.0);
    brna.def_property_ui_text(prop, "Walk Speed", "Base speed for walking and flying");
    prop = brna.def_property(srna, "walk_speed_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.01, 10.0);
    brna.def_property_ui_text(prop, "Speed Factor", "Multiplication factor when using the fast or slow modifiers");
    prop = brna.def_property(srna, "view_height", PROP_FLOAT, PROP_UNIT_LENGTH);
    brna.def_property_ui_range(prop, 0.1, 10.0, 0.1, 2);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "View Height", "View distance from the floor when walking");
    prop = brna.def_property(srna, "jump_height", PROP_FLOAT, PROP_UNIT_LENGTH);
    brna.def_property_ui_range(prop, 0.1, 10.0, 0.1, 2);
    brna.def_property_range(prop, 0.1, 100.0);
    brna.def_property_ui_text(prop, "Jump Height", "Maximum height of a jump");
    prop = brna.def_property(srna, "teleport_time", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Teleport Duration", "Interval of time warp when teleporting in navigation mode");
    prop = brna.def_property(srna, "use_gravity", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_WALK_GRAVITY as i64);
    brna.def_property_ui_text(prop, "Gravity", "Walk with gravity, or free navigate");
    prop = brna.def_property(srna, "use_mouse_reverse", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_WALK_MOUSE_REVERSE as i64);
    brna.def_property_ui_text(prop, "Reverse Mouse", "Reverse the vertical movement of the mouse");
}

fn rna_def_userdef_xr_navigation(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("XrNavigation", None);
    brna.def_struct_sdna(srna, "XrNavigation");
    brna.def_struct_ui_text(srna, "VR Navigation", "VR navigation settings");
    prop = brna.def_property(srna, "vignette_intensity", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 100.0, 1000.0, 0);
    brna.def_property_ui_text(prop, "Vignette Intensity", "Intensity of vignette that appears when moving");
    prop = brna.def_property(srna, "turn_speed", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1000.0, 0);
    brna.def_property_ui_text(prop, "Turn Speed", "Turn speed in degrees per second");
    prop = brna.def_property(srna, "turn_amount", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, 6.283185307179586);
    brna.def_property_ui_range(prop, 0.0, 6.283185307179586, 1000.0, 0);
    brna.def_property_ui_text(prop, "Turn Amount", "Amount in degrees per turn when using snap turn");
    prop = brna.def_property(srna, "snap_turn", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_XR_NAV_SNAP_TURN as i64);
    brna.def_property_ui_text(prop, "Snap Turn", "Instantly rotates the camera by a fixed angle instead of smoothly turning");
    prop = brna.def_property(srna, "invert_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_XR_NAV_INVERT_ROTATION as i64);
    brna.def_property_ui_text(prop, "Invert Rotation", "Reverses the direction of rotation input");
}

fn rna_def_userdef_view(brna: &mut BlenderRna) {
    static timecode_styles: &[EnumPropertyItem] = &[
        item(USER_TIMECODE_MINIMAL, "MINIMAL", 0, "Minimal Info", "Most compact representation, uses '+' as separator for sub-second frame numbers, with left and right truncation of the timecode as necessary"),
        item(USER_TIMECODE_SMPTE_FULL, "SMPTE", 0, "SMPTE (Full)", "Full SMPTE timecode (format is HH:MM:SS:FF)"),
        item(USER_TIMECODE_SMPTE_MSF, "SMPTE_COMPACT", 0, "SMPTE (Compact)", "SMPTE timecode showing minutes, seconds, and frames only - hours are also shown if necessary, but not by default"),
        item(USER_TIMECODE_MILLISECONDS, "MILLISECONDS", 0, "Compact with Decimals", "Similar to SMPTE (Compact), except that the decimal part of the second is shown instead of frames"),
        item(USER_TIMECODE_SECONDS_ONLY, "SECONDS_ONLY", 0, "Only Seconds", "Direct conversion of frame numbers to seconds"),
    ];
    static color_picker_types: &[EnumPropertyItem] = &[
        item(USER_CP_CIRCLE_HSV, "CIRCLE_HSV", 0, "Circle (HSV)", "A circular Hue/Saturation color wheel, with Value slider"),
        item(USER_CP_CIRCLE_HSL, "CIRCLE_HSL", 0, "Circle (HSL)", "A circular Hue/Saturation color wheel, with Lightness slider"),
        item(USER_CP_SQUARE_SV, "SQUARE_SV", 0, "Square (SV + H)", "A square showing Saturation/Value, with Hue slider"),
        item(USER_CP_SQUARE_HS, "SQUARE_HS", 0, "Square (HS + V)", "A square showing Hue/Saturation, with Value slider"),
        item(USER_CP_SQUARE_HV, "SQUARE_HV", 0, "Square (HV + S)", "A square showing Hue/Value, with Saturation slider"),
    ];
    static zoom_frame_modes: &[EnumPropertyItem] = &[
        item(ZOOM_FRAME_MODE_KEEP_RANGE, "KEEP_RANGE", 0, "Keep Range", ""),
        item(ZOOM_FRAME_MODE_SECONDS, "SECONDS", 0, "Seconds", ""),
        item(ZOOM_FRAME_MODE_KEYFRAMES, "KEYFRAMES", 0, "Keyframes", ""),
    ];
    static line_width: &[EnumPropertyItem] = &[
        item(-1, "THIN", 0, "Thin", "Thinner lines than the default"),
        item(0, "AUTO", 0, "Default", "Automatic line width based on UI scale"),
        item(1, "THICK", 0, "Thick", "Thicker lines than the default"),
    ];
    static render_display_types: &[EnumPropertyItem] = &[
        item(USER_RENDER_DISPLAY_NONE, "NONE", 0, "Keep User Interface", "Images are rendered without changing the user interface"),
        item(USER_RENDER_DISPLAY_SCREEN, "SCREEN", 0, "Maximized Area", "Images are rendered in a maximized Image Editor"),
        item(USER_RENDER_DISPLAY_AREA, "AREA", 0, "Image Editor", "Images are rendered in an Image Editor"),
        item(USER_RENDER_DISPLAY_WINDOW, "WINDOW", 0, "New Window", "Images are rendered in a new window"),
    ];
    static temp_space_display_types: &[EnumPropertyItem] = &[
        item(USER_TEMP_SPACE_DISPLAY_FULLSCREEN, "SCREEN", 0, "Maximized Area", "Open the temporary editor in a maximized screen"),
        item(USER_TEMP_SPACE_DISPLAY_WINDOW, "WINDOW", 0, "New Window", "Open the temporary editor in a new window"),
    ];
    let mut prop: PropId;
    let mut srna: StructId;
    srna = brna.def_struct("PreferencesView", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "View & Controls", "Preferences related to viewing data");
    prop = brna.def_property(srna, "ui_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "UI Scale", "Changes the size of the fonts and widgets in the interface");
    brna.def_property_range(prop, 0.5, 6.0);
    brna.def_property_ui_range(prop, 0.5, 3.0, 1.0, 2);
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_and_text_update"));
    prop = brna.def_property(srna, "border_width", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Border Width", "Size of the padding around each editor.");
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "ui_line_width", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, line_width);
    brna.def_property_ui_text(prop, "UI Line Width", "Changes the thickness of widget outlines, lines and dots in the interface");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "show_tooltips", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_TOOLTIPS as i64);
    brna.def_property_ui_text(prop, "Tooltips", "Display tooltips (when disabled, hold Alt then hover to force display)");
    prop = brna.def_property(srna, "show_tooltips_python", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_TOOLTIPS_PYTHON as i64);
    brna.def_property_ui_text(prop, "Python Tooltips", "Show Python references in tooltips");
    prop = brna.def_property(srna, "show_developer_ui", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_DEVELOPER_UI as i64);
    brna.def_property_ui_text(prop, "Developer Extras", "Display advanced settings and tools for developers");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_area_handle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_AREA_CORNER_HANDLE as i64);
    brna.def_property_ui_text(prop, "Corner Handles", "Show visible area maintenance corner handles");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "show_number_arrows", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag2"), USER_ALWAYS_SHOW_NUMBER_ARROWS as i64);
    brna.def_property_ui_text(prop, "Show Numeric Input Arrows", "Display arrows in numeric input fields for increasing or decreasing values");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_object_info", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_DRAWVIEWINFO as i64);
    brna.def_property_ui_text(prop, "Display Object Info", "Include the name of the active object and the current frame number in the text info overlay");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_view_name", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_SHOW_VIEWPORTNAME as i64);
    brna.def_property_ui_text(prop, "Display View Name", "Include the name of the view orientation in the text info overlay");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_splash", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("uiflag"), USER_SPLASH_DISABLE as i64);
    brna.def_property_ui_text(prop, "Show Splash", "Display splash screen on startup");
    prop = brna.def_property(srna, "show_playback_fps", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_SHOW_FPS as i64);
    brna.def_property_ui_text(prop, "Display Playback Frame Rate (FPS)", "Include the number of frames displayed per second in the text info overlay while animation is played back");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "playback_fps_samples", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("playback_fps_samples"));
    brna.def_property_range(prop, 0.0, 5000.0);
    brna.def_property_ui_range(prop, 0.0, 500.0, 1.0, 3);
    brna.def_property_ui_text(prop, "FPS Average Samples", "The number of frames to use for calculating FPS average. Zero to calculate this automatically, where the number of samples matches the target FPS.");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_fresnel_edit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpu_flag"), USER_GPU_FLAG_FRESNEL_EDIT as i64);
    brna.def_property_ui_text(prop, "Edit Mode", "Enable a fresnel effect on edit mesh overlays.\nIt improves shape readability of very dense meshes, but increases eye fatigue when modeling lower poly");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    brna.define_fallback_property_update(0, None);
    prop = brna.def_property(srna, "show_addons_enabled_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("space_data.flag"), USER_SPACEDATA_ADDONS_SHOW_ONLY_ENABLED as i64);
    brna.def_property_ui_text(prop, "Enabled Add-ons Only", "Only show enabled add-ons. Un-check to see all installed add-ons.");
    brna.define_fallback_property_update(0, Some("rna_userdef_is_dirty_update"));
    static factor_display_items: &[EnumPropertyItem] = &[
        item(USER_FACTOR_AS_FACTOR, "FACTOR", 0, "Factor", "Display factors as values between 0 and 1"),
        item(USER_FACTOR_AS_PERCENTAGE, "PERCENTAGE", 0, "Percentage", "Display factors as percentages"),
    ];
    prop = brna.def_property(srna, "factor_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, factor_display_items);
    brna.def_property_ui_text(prop, "Factor Display Type", "How factor values are displayed");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_weight_color_range", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_CUSTOM_RANGE as i64);
    brna.def_property_ui_text(prop, "Use Weight Color Range", "Enable color range used for weight visualization in weight painting mode");
    brna.def_property_update(prop, 0, Some("rna_UserDef_weight_color_update"));
    prop = brna.def_property(srna, "weight_color_range", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("coba_weight"));
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Weight Color Range", "Color range used for weight visualization in weight painting mode");
    brna.def_property_update(prop, 0, Some("rna_UserDef_weight_color_update"));
    prop = brna.def_property(srna, "show_navigate_ui", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_SHOW_GIZMO_NAVIGATE as i64);
    brna.def_property_ui_text(prop, "Navigation Controls", "Show navigation controls in 2D and 3D views which do not have scroll bars");
    brna.def_property_update(prop, 0, Some("rna_userdef_gizmo_update"));
    prop = brna.def_property(srna, "use_mouse_over_open", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_MENUOPENAUTO as i64);
    brna.def_property_ui_text(prop, "Open on Mouse Over", "Open menu buttons and pull-downs automatically when the mouse is hovering");
    prop = brna.def_property(srna, "menu_close_leave", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_MENU_CLOSE_LEAVE as i64);
    brna.def_property_ui_text(prop, "Close Menu on Leave", "Close menus when the mouse is moved out of the region.");
    prop = brna.def_property(srna, "open_toplevel_delay", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("menuthreshold1"));
    brna.def_property_range(prop, 1.0, 40.0);
    brna.def_property_ui_text(prop, "Top Level Menu Open Delay", "Time delay in 1/10 seconds before automatically opening top level menus");
    prop = brna.def_property(srna, "open_sublevel_delay", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("menuthreshold2"));
    brna.def_property_range(prop, 1.0, 40.0);
    brna.def_property_ui_text(prop, "Sub Level Menu Open Delay", "Time delay in 1/10 seconds before automatically opening sub level menus");
    prop = brna.def_property(srna, "color_picker_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, color_picker_types);
    brna.def_property_enum_sdna(prop, None, Some("color_picker_type"));
    brna.def_property_ui_text(prop, "Color Picker Type", "Different styles of displaying the color picker widget");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "pie_initial_timeout", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Recenter Timeout", "Pie menus will use the initial mouse position as center for this amount of time (in 1/100ths of sec)");
    prop = brna.def_property(srna, "pie_tap_timeout", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Tap Key Timeout", "Pie menu button held longer than this will dismiss menu on release (in 1/100ths of sec)");
    prop = brna.def_property(srna, "pie_animation_timeout", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Animation Timeout", "Time needed to fully animate the pie to unfolded state (in 1/100ths of sec)");
    prop = brna.def_property(srna, "pie_menu_radius", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Radius", "Pie menu size in pixels");
    prop = brna.def_property(srna, "pie_menu_threshold", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Threshold", "Distance from center needed before a selection can be made");
    prop = brna.def_property(srna, "pie_menu_confirm", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Confirm Threshold", "Distance threshold after which selection is made (zero to disable)");
    prop = brna.def_property(srna, "use_save_prompt", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_SAVE_PROMPT as i64);
    brna.def_property_ui_text(prop, "Save Prompt", "Ask for confirmation when quitting with unsaved changes");
    prop = brna.def_property(srna, "show_column_layout", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_PLAINMENUS as i64);
    brna.def_property_ui_text(prop, "Toolbox Column Layout", "Use a column layout for toolbox");
    prop = brna.def_property(srna, "use_filter_brushes_by_tool", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_FILTER_BRUSHES_BY_TOOL as i64);
    brna.def_property_ui_text(prop, "Filter Brushes by Tool", "Only show brushes applicable for the currently active tool in the asset shelf. Stored in the Preferences, which may have to be saved manually if Auto-Save Preferences is disabled");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "asset_access", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_asset_access_items);
    brna.def_property_ui_text(prop, "Asset Access", "Choose the visibility of online and offline assets");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    static header_align_items: &[EnumPropertyItem] = &[
        item(0, "NONE", 0, "Keep Existing", "Keep existing header alignment"),
        item(USER_HEADER_FROM_PREF, "TOP", 0, "Top", "Top aligned on load"),
        item(USER_HEADER_FROM_PREF | USER_HEADER_BOTTOM, "BOTTOM", 0, "Bottom", "Bottom align on load (except for property editors)"),
    ];
    prop = brna.def_property(srna, "header_align", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, header_align_items);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("uiflag"));
    brna.def_property_enum_default(prop, USER_HEADER_FROM_PREF | USER_HEADER_BOTTOM);
    brna.def_property_ui_text(prop, "Header Position", "Default header position for new space-types");
    brna.def_property_update(prop, 0, Some("rna_userdef_screen_update_header_default"));
    prop = brna.def_property(srna, "render_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, render_display_types);
    brna.def_property_ui_text(prop, "Render Display Type", "Default location where rendered images will be displayed in");
    prop = brna.def_property(srna, "filebrowser_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, temp_space_display_types);
    brna.def_property_ui_text(prop, "File Browser Display Type", "Default location where the File Editor will be displayed in");
    prop = brna.def_property(srna, "preferences_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, temp_space_display_types);
    brna.def_property_ui_text(prop, "Preferences Display Type", "Default location where the Preferences will be displayed in");
    static text_hinting_items: &[EnumPropertyItem] = &[
        item(0, "AUTO", 0, "Auto", ""),
        item(USER_TEXT_HINTING_NONE, "NONE", 0, "None", ""),
        item(USER_TEXT_HINTING_SLIGHT, "SLIGHT", 0, "Slight", ""),
        item(USER_TEXT_HINTING_FULL, "FULL", 0, "Full", ""),
    ];
    static mini_axis_type_items: &[EnumPropertyItem] = &[
        item(USER_MINI_AXIS_TYPE_NONE, "NONE", 0, "Off", ""),
        item(USER_MINI_AXIS_TYPE_MINIMAL, "MINIMAL", 0, "Simple Axes", ""),
        item(USER_MINI_AXIS_TYPE_GIZMO, "GIZMO", 0, "Interactive Navigation", ""),
    ];
    prop = brna.def_property(srna, "mini_axis_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, mini_axis_type_items);
    brna.def_property_ui_text(prop, "Mini Axes Type", "Show small rotating 3D axes in the top right corner of the 3D viewport");
    brna.def_property_update(prop, 0, Some("rna_userdef_gizmo_update"));
    prop = brna.def_property(srna, "mini_axis_size", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("rvisize"));
    brna.def_property_range(prop, 10.0, 64.0);
    brna.def_property_ui_text(prop, "Mini Axes Size", "The axes icon's size");
    brna.def_property_update(prop, 0, Some("rna_userdef_gizmo_update"));
    prop = brna.def_property(srna, "mini_axis_brightness", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("rvibright"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Mini Axes Brightness", "Brightness of the icon");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "smooth_view", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("smooth_viewtx"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Smooth View", "Time to animate the view in milliseconds, zero to disable");
    prop = brna.def_property(srna, "rotation_angle", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("pad_rot_angle"));
    brna.def_property_range(prop, 0.0, 90.0);
    brna.def_property_ui_text(prop, "Rotation Angle", "Rotation step for numerical pad keys (2 4 6 8)");
    prop = brna.def_property(srna, "show_gizmo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gizmo_flag"), USER_GIZMO_DRAW as i64);
    brna.def_property_ui_text(prop, "Gizmos", "Use transform gizmos by default");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "gizmo_size", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gizmo_size"));
    brna.def_property_range(prop, 10.0, 200.0);
    brna.def_property_ui_text(prop, "Gizmo Size", "Diameter of the gizmo");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "gizmo_size_navigate_v3d", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 30.0, 200.0);
    brna.def_property_ui_text(prop, "Navigate Gizmo Size", "The Navigate Gizmo size");
    brna.def_property_update(prop, 0, Some("rna_userdef_gizmo_update"));
    prop = brna.def_property(srna, "lookdev_sphere_size", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("lookdev_sphere_size"));
    brna.def_property_range(prop, 50.0, 400.0);
    brna.def_property_ui_text(prop, "Reference Sphere Size", "Diameter of the HDRI reference spheres");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "view2d_grid_spacing_min", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("v2d_min_gridsize"));
    brna.def_property_range(prop, 1.0, 500.0);
    brna.def_property_ui_text(prop, "2D View Minimum Grid Spacing", "Minimum number of pixels between each gridline in 2D Viewports");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "timecode_style", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, timecode_styles);
    brna.def_property_enum_sdna(prop, None, Some("timecode_style"));
    brna.def_property_enum_funcs(prop, None, Some("rna_userdef_timecode_style_set"), None);
    brna.def_property_ui_text(prop, "Timecode Style", "Format of timecode displayed when not displaying timing in terms of frames");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "view_frame_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, zoom_frame_modes);
    brna.def_property_enum_sdna(prop, None, Some("view_frame_type"));
    brna.def_property_ui_text(prop, "Zoom to Frame Type", "How zooming to frame focuses around current frame");
    prop = brna.def_property(srna, "view_frame_keyframes", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 500.0);
    brna.def_property_ui_text(prop, "Zoom Keyframes", "Keyframes around cursor that we zoom around");
    prop = brna.def_property(srna, "view_frame_seconds", PROP_FLOAT, PROP_TIME);
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_ui_text(prop, "Zoom Seconds", "Seconds around cursor that we zoom around");
    prop = brna.def_property(srna, "use_text_antialiasing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("text_render"), USER_TEXT_DISABLE_AA as i64);
    brna.def_property_ui_text(prop, "Text Anti-Aliasing", "Smooth jagged edges of user interface text");
    brna.def_property_update(prop, 0, Some("rna_userdef_text_update"));
    prop = brna.def_property(srna, "use_text_render_subpixelaa", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("text_render"), USER_TEXT_RENDER_SUBPIXELAA as i64);
    brna.def_property_ui_text(prop, "Text Subpixel Anti-Aliasing", "Render text for optimal horizontal placement");
    brna.def_property_update(prop, 0, Some("rna_userdef_text_update"));
    prop = brna.def_property(srna, "text_hinting", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("text_render"));
    brna.def_property_enum_items(prop, text_hinting_items);
    brna.def_property_ui_text(prop, "Text Hinting", "Method for making user interface text render sharp");
    brna.def_property_update(prop, 0, Some("rna_userdef_text_update"));
    prop = brna.def_property(srna, "font_path_ui", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("font_path_ui"));
    brna.def_property_ui_text(prop, "Interface Font", "Path to interface font");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_userdef_font_update"));
    prop = brna.def_property(srna, "font_path_ui_mono", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("font_path_ui_mono"));
    brna.def_property_ui_text(prop, "Monospaced Font", "Path to interface monospaced Font");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_userdef_font_update"));
    prop = brna.def_property(srna, "language", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_enum_items(prop, rna_enum_language_default_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_lang_enum_properties_itemf"));
    brna.def_property_ui_text(prop, "Language", "Language used for translation");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_userdef_language_update"));
    prop = brna.def_property(srna, "use_translate_tooltips", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transopts"), USER_TR_TOOLTIPS as i64);
    brna.def_property_ui_text(prop, "Translate Tooltips", "Translate the descriptions when hovering UI elements (recommended)");
    brna.def_property_update(prop, 0, Some("rna_userdef_translation_update"));
    prop = brna.def_property(srna, "use_translate_interface", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transopts"), USER_TR_IFACE as i64);
    brna.def_property_ui_text(prop, "Translate Interface", "Translate all labels in menus, buttons and panels (note that this might make it hard to follow tutorials or the manual)");
    brna.def_property_update(prop, 0, Some("rna_userdef_translation_update"));
    prop = brna.def_property(srna, "use_translate_reports", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transopts"), USER_TR_REPORTS as i64);
    brna.def_property_ui_text(prop, "Translate Reports", "Translate additional information, such as error messages");
    brna.def_property_update(prop, 0, Some("rna_userdef_translation_update"));
    prop = brna.def_property(srna, "use_translate_new_dataname", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transopts"), USER_TR_NEWDATANAME as i64);
    brna.def_property_ui_text(prop, "Translate New Names", "Translate the names of new data-blocks (objects, materials...)");
    brna.def_property_update(prop, 0, Some("rna_userdef_translation_update"));
    prop = brna.def_property(srna, "date_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_date_format_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_userdef_date_format_itemf"));
    brna.def_property_ui_text(prop, "Date Format", "Format for displaying date strings");
    brna.def_property_update(prop, 0, Some("rna_userdef_language_update"));
    static rna_enum_time_format_items: &[EnumPropertyItem] = &[
        item(date_string::TimeFormat::H24, "H24", 0, "24-Hour (23:59)", "Time format: 24-hour clock with colon, eg: 23:59"),
        item(date_string::TimeFormat::H12, "H12", 0, "12-Hour (11:59 PM)", "Time format: 12-hour clock, eg: 11:59 PM"),
    ];
    prop = brna.def_property(srna, "time_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_time_format_items);
    brna.def_property_ui_text(prop, "Time Format", "Format for displaying time strings");
    brna.def_property_update(prop, 0, Some("rna_userdef_language_update"));
    prop = brna.def_property(srna, "show_statusbar_memory", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("statusbar_flag"), STATUSBAR_SHOW_MEMORY as i64);
    brna.def_property_ui_text(prop, "Show Memory", "Show Blender memory usage");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_statusbar_vram", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("statusbar_flag"), STATUSBAR_SHOW_VRAM as i64);
    brna.def_property_ui_text(prop, "Show VRAM", "Show GPU video memory usage");
    brna.def_property_editable_func(prop, Some("rna_show_statusbar_vram_editable"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_statusbar_version", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("statusbar_flag"), STATUSBAR_SHOW_VERSION as i64);
    brna.def_property_ui_text(prop, "Show Version", "Show Blender version string");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_statusbar_stats", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("statusbar_flag"), STATUSBAR_SHOW_STATS as i64);
    brna.def_property_ui_text(prop, "Show Statistics", "Show scene statistics");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_statusbar_scene_duration", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("statusbar_flag"), STATUSBAR_SHOW_SCENE_DURATION as i64);
    brna.def_property_ui_text(prop, "Show Scene Duration", "Show scene duration");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_extensions_updates", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("statusbar_flag"), STATUSBAR_SHOW_EXTENSIONS_UPDATES as i64);
    brna.def_property_ui_text(prop, "Extensions Updates", "Show Extensions Update Count");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_INFO, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_reduce_motion", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_REDUCE_MOTION as i64);
    brna.def_property_ui_text(prop, "Reduce Motion", "Avoid animations and other motion effects in the interface");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
}

fn rna_def_userdef_edit(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId;
    static auto_key_modes: &[EnumPropertyItem] = &[
        item(AUTOKEY_MODE_NORMAL, "ADD_REPLACE_KEYS", 0, "Add/Replace", ""),
        item(AUTOKEY_MODE_EDITKEYS, "REPLACE_KEYS", 0, "Replace", ""),
    ];
    static material_link_items: &[EnumPropertyItem] = &[
        item(0, "OBDATA", 0, "Object Data", "Toggle whether the material is linked to object data or the object block"),
        item(USER_MAT_ON_OB, "OBJECT", 0, "Object", "Toggle whether the material is linked to object data or the object block"),
    ];
    static object_align_items: &[EnumPropertyItem] = &[
        item(0, "WORLD", 0, "World", "Align newly added objects to the world coordinate system"),
        item(USER_ADD_VIEWALIGNED, "VIEW", 0, "View", "Align newly added objects to the active 3D view orientation"),
        item(USER_ADD_CURSORALIGNED, "CURSOR", 0, "3D Cursor", "Align newly added objects to the 3D Cursor's rotation"),
    ];
    srna = brna.def_struct("PreferencesEdit", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "Edit Methods", "Settings for interacting with Blender data");
    prop = brna.def_property(srna, "material_link", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, material_link_items);
    brna.def_property_ui_text(prop, "Material Link To", "Toggle whether the material is linked to object data or the object block");
    prop = brna.def_property(srna, "object_align", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, object_align_items);
    brna.def_property_ui_text(prop, "Align Object To", "The default alignment for objects added from a 3D viewport menu");
    prop = brna.def_property(srna, "use_enter_edit_mode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_ADD_EDITMODE as i64);
    brna.def_property_ui_text(prop, "Enter Edit Mode", "Enter edit mode automatically after adding a new object");
    prop = brna.def_property(srna, "collection_instance_empty_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.001, FLT_MAX);
    brna.def_property_ui_text(prop, "Collection Instance Empty Size", "Display size of the empty when new collection instances are created");
    prop = brna.def_property(srna, "use_text_edit_auto_close", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("text_flag"), USER_TEXT_EDIT_AUTO_CLOSE as i64);
    brna.def_property_ui_text(prop, "Auto Close Character Pairs", "Automatically close relevant character pairs when typing in the text editor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_TEXT, None);
    prop = brna.def_property(srna, "undo_steps", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("undosteps"));
    brna.def_property_range(prop, 0.0, 256.0);
    brna.def_property_int_funcs(prop, None, Some("rna_userdef_undo_steps_set"), None);
    brna.def_property_ui_text(prop, "Undo Steps", "Number of undo steps available (smaller values conserve memory)");
    prop = brna.def_property(srna, "undo_memory_limit", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("undomemory"));
    brna.def_property_range(prop, 0.0, f64::from(max_memory_in_megabytes_int()));
    brna.def_property_ui_text(prop, "Undo Memory Size", "Maximum memory usage in megabytes (0 means unlimited)");
    prop = brna.def_property(srna, "use_global_undo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_GLOBALUNDO as i64);
    brna.def_property_ui_text(prop, "Global Undo", "Global undo works by keeping a full copy of the file itself in memory, so takes extra memory");
    prop = brna.def_property(srna, "use_auto_keying", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("autokey_mode"), AUTOKEY_ON as i64);
    brna.def_property_ui_text(prop, "Auto Keying Enable", "Automatic keyframe insertion for Objects and Bones (default setting used for new Scenes)");
    prop = brna.def_property(srna, "auto_keying_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, auto_key_modes);
    brna.def_property_enum_funcs(prop, Some("rna_userdef_autokeymode_get"), Some("rna_userdef_autokeymode_set"), None);
    brna.def_property_ui_text(prop, "Auto Keying Mode", "Mode of automatic keyframe insertion for Objects and Bones (default setting used for new Scenes)");
    prop = brna.def_property(srna, "use_keyframe_insert_available", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keying_flag"), AUTOKEY_FLAG_INSERTAVAILABLE as i64);
    brna.def_property_ui_text(prop, "Auto Keyframe Insert Available", "Insert Keyframes only for properties that are already animated");
    prop = brna.def_property(srna, "use_auto_keying_warning", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("keying_flag"), AUTOKEY_FLAG_NOWARNING as i64);
    brna.def_property_ui_text(prop, "Show Auto Keying Warning", "Show warning indicators when transforming objects and bones if auto keying is enabled");
    prop = brna.def_property(srna, "key_insert_channels", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("key_insert_channels"));
    brna.def_property_enum_items(prop, rna_enum_key_insert_channels);
    brna.def_property_ui_text(prop, "Default Key Channels", "Which channels to insert keys at when no keying set is active");
    brna.def_property_enum_default(prop, USER_ANIM_KEY_CHANNEL_LOCATION | USER_ANIM_KEY_CHANNEL_ROTATION | USER_ANIM_KEY_CHANNEL_SCALE | USER_ANIM_KEY_CHANNEL_CUSTOM_PROPERTIES);
    prop = brna.def_property(srna, "use_auto_keyframe_insert_needed", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keying_flag"), AUTOKEY_FLAG_INSERTNEEDED as i64);
    brna.def_property_ui_text(prop, "Autokey Insert Needed", "Auto-Keying will skip inserting keys that don't affect the animation");
    prop = brna.def_property(srna, "use_keyframe_insert_needed", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keying_flag"), MANUALKEY_FLAG_INSERTNEEDED as i64);
    brna.def_property_ui_text(prop, "Keyframe Insert Needed", "When keying manually, skip inserting keys that don't affect the animation");
    prop = brna.def_property(srna, "use_visual_keying", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keying_flag"), KEYING_FLAG_VISUALKEY as i64);
    brna.def_property_ui_text(prop, "Visual Keying", "Use Visual keying automatically for constrained objects");
    prop = brna.def_property(srna, "use_insertkey_xyz_to_rgb", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("keying_flag"), KEYING_FLAG_XYZ2RGB as i64);
    brna.def_property_ui_text(prop, "New F-Curve Colors - XYZ to RGB", "Color for newly added transformation F-Curves (Location, Rotation, Scale) and also Color is based on the transform axis");
    prop = brna.def_property(srna, "use_anim_channel_group_colors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("animation_flag"), USER_ANIM_SHOW_CHANNEL_GROUP_COLORS as i64);
    brna.def_property_ui_text(prop, "Channel Group Colors", "Use animation channel group colors; generally this is used to show bone group colors");
    brna.def_property_update(prop, 0, Some("rna_userdef_anim_update"));
    prop = brna.def_property(srna, "fcurve_new_auto_smoothing", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_fcurve_auto_smoothing_items);
    brna.def_property_enum_sdna(prop, None, Some("auto_smoothing_new"));
    brna.def_property_ui_text(prop, "New Curve Smoothing Mode", "Auto Handle Smoothing mode used for newly added F-Curves");
    prop = brna.def_property(srna, "keyframe_new_interpolation_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_beztriple_interpolation_mode_items);
    brna.def_property_enum_sdna(prop, None, Some("ipo_new"));
    brna.def_property_ui_text(prop, "New Interpolation Type", "Interpolation mode used for first keyframe on newly added F-Curves (subsequent keyframes take interpolation from preceding keyframe)");
    brna.def_property_translation_context(prop, Some("Action"));
    prop = brna.def_property(srna, "keyframe_new_handle_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_keyframe_handle_type_items);
    brna.def_property_enum_sdna(prop, None, Some("keyhandles_new"));
    brna.def_property_enum_default(prop, HD_AUTO_ANIM);
    brna.def_property_ui_text(prop, "New Handles Type", "Handle type for handles of new keyframes");
    prop = brna.def_property(srna, "use_negative_frames", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), USER_NONEGFRAMES as i64);
    brna.def_property_ui_text(prop, "Allow Negative Frames", "Current frame number can be manually set to a negative value");
    prop = brna.def_property(srna, "fcurve_unselected_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("fcu_inactive_alpha"));
    brna.def_property_range(prop, 0.001, 1.0);
    brna.def_property_ui_text(prop, "Unselected F-Curve Opacity", "The opacity of unselected F-Curves against the background of the Graph Editor");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_only_selected_curve_keyframes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("animation_flag"), USER_ANIM_ONLY_SHOW_SELECTED_CURVE_KEYS as i64);
    brna.def_property_ui_text(prop, "Only Show Selected F-Curve Keyframes", "Only keyframes of selected F-Curves are visible and editable");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_fcurve_high_quality_drawing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("animation_flag"), USER_ANIM_HIGH_QUALITY_DRAWING as i64);
    brna.def_property_ui_text(prop, "F-Curve High Quality Drawing", "Draw F-Curves using Anti-Aliasing (disable for better performance)");
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_GRAPH, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "grease_pencil_manhattan_distance", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gp_manhattandist"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Grease Pencil Manhattan Distance", "Pixels moved by mouse per axis when drawing stroke");
    prop = brna.def_property(srna, "grease_pencil_euclidean_distance", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gp_euclideandist"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Grease Pencil Euclidean Distance", "Distance moved by mouse when drawing stroke to include");
    prop = brna.def_property(srna, "grease_pencil_eraser_radius", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gp_eraser"));
    brna.def_property_range(prop, 1.0, 500.0);
    brna.def_property_ui_text(prop, "Grease Pencil Eraser Radius", "Radius of eraser 'brush'");
    prop = brna.def_property(srna, "grease_pencil_default_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gpencil_new_layer_col"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Annotation Default Color", "Color of new annotation layers");
    prop = brna.def_property(srna, "sculpt_paint_overlay_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("sculpt_paint_overlay_col"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Sculpt/Paint Overlay Color", "Color of texture overlay");
    prop = brna.def_property(srna, "connect_strips_by_default", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("sequencer_editor_flag"), USER_SEQ_ED_CONNECT_STRIPS_BY_DEFAULT as i64);
    brna.def_property_ui_text(prop, "Connect Movie Strips by Default", "Connect newly added movie strips by default if they have multiple channels");
    prop = brna.def_property(srna, "clamp_strips_by_default", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("sequencer_editor_flag"), USER_SEQ_ED_CLAMP_STRIPS_BY_DEFAULT as i64);
    brna.def_property_ui_text(prop, "Clamp Strips by Default", "When slipping or adjusting handles, clamp movement to the underlying content bounds by default to avoid producing extra hold frames or silence");
    prop = brna.def_property(srna, "default_strip_length", PROP_FLOAT, PROP_TIME_ABSOLUTE);
    brna.def_property_float_sdna(prop, None, Some("sequencer_default_strip_length"));
    brna.def_property_range(prop, 0.0, 36000.0);
    brna.def_property_ui_range(prop, 0.1, 360.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Default Strip Length", "Duration of newly added strips that have no inherent length, such as color, text and image strips");
    prop = brna.def_property(srna, "use_duplicate_mesh", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_MESH as i64);
    brna.def_property_ui_text(prop, "Duplicate Mesh", "Causes mesh data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_surface", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_SURF as i64);
    brna.def_property_ui_text(prop, "Duplicate Surface", "Causes surface data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_curve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_CURVE as i64);
    brna.def_property_ui_text(prop, "Duplicate Curve", "Causes curve data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_lattice", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_LATTICE as i64);
    brna.def_property_ui_text(prop, "Duplicate Lattice", "Causes lattice data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_text", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_FONT as i64);
    brna.def_property_ui_text(prop, "Duplicate Text", "Causes text data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_metaball", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_MBALL as i64);
    brna.def_property_ui_text(prop, "Duplicate Metaball", "Causes metaball data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_armature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_ARM as i64);
    brna.def_property_ui_text(prop, "Duplicate Armature", "Causes armature data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_CAMERA as i64);
    brna.def_property_ui_text(prop, "Duplicate Camera", "Causes camera data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_speaker", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_SPEAKER as i64);
    brna.def_property_ui_text(prop, "Duplicate Speaker", "Causes speaker data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_light", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_LAMP as i64);
    brna.def_property_ui_text(prop, "Duplicate Light", "Causes light data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_material", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_MAT as i64);
    brna.def_property_ui_text(prop, "Duplicate Material", "Causes material data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_action", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_ACT as i64);
    brna.def_property_ui_text(prop, "Duplicate Action", "Causes actions to be duplicated with the data-blocks");
    prop = brna.def_property(srna, "use_duplicate_particle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_PSYS as i64);
    brna.def_property_ui_text(prop, "Duplicate Particle", "Causes particle systems to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_lightprobe", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_LIGHTPROBE as i64);
    brna.def_property_ui_text(prop, "Duplicate Light Probe", "Causes light probe data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_grease_pencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_GPENCIL as i64);
    brna.def_property_ui_text(prop, "Duplicate Grease Pencil", "Causes Grease Pencil data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_curves", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_CURVES as i64);
    brna.def_property_ui_text(prop, "Duplicate Curves", "Causes curves data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_pointcloud", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_POINTCLOUD as i64);
    brna.def_property_ui_text(prop, "Duplicate Point Cloud", "Causes point cloud data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_VOLUME as i64);
    brna.def_property_ui_text(prop, "Duplicate Volume", "Causes volume data to be duplicated with the object");
    prop = brna.def_property(srna, "use_duplicate_node_tree", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dupflag"), USER_DUP_NTREE as i64);
    brna.def_property_ui_text(prop, "Duplicate Node Tree", "Make copies of node groups when duplicating nodes in the node editor");
    prop = brna.def_property(srna, "node_use_insert_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_NODE_AUTO_OFFSET as i64);
    brna.def_property_ui_text(prop, "Auto-offset", "Automatically offset the following or previous nodes in a chain when inserting a new node");
    prop = brna.def_property(srna, "node_margin", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("node_margin"));
    brna.def_property_ui_text(prop, "Auto-offset Margin", "Minimum distance between nodes for Auto-offsetting nodes");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "node_preview_resolution", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("node_preview_res"));
    brna.def_property_range(prop, 50.0, 250.0);
    brna.def_property_ui_text(prop, "Node Preview Resolution", "Resolution used for Shader node previews (should be changed for performance convenience)");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_cursor_lock_adjust", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_LOCK_CURSOR_ADJUST as i64);
    brna.def_property_ui_text(prop, "Cursor Lock Adjust", "Place the cursor without 'jumping' to the new location (when lock-to-cursor is used)");
    prop = brna.def_property(srna, "use_mouse_depth_cursor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_DEPTH_CURSOR as i64);
    brna.def_property_ui_text(prop, "Cursor Surface Project", "Use the surface depth for cursor placement");
}

fn rna_def_userdef_system(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId;
    static gl_texture_clamp_items: &[EnumPropertyItem] = &[
        item(0, "CLAMP_OFF", 0, "Off", ""),
        item(8192, "CLAMP_8192", 0, "8192", ""),
        item(4096, "CLAMP_4096", 0, "4096", ""),
        item(2048, "CLAMP_2048", 0, "2048", ""),
        item(1024, "CLAMP_1024", 0, "1024", ""),
        item(512, "CLAMP_512", 0, "512", ""),
        item(256, "CLAMP_256", 0, "256", ""),
        item(128, "CLAMP_128", 0, "128", ""),
    ];
    static anisotropic_items: &[EnumPropertyItem] = &[
        item(1, "FILTER_0", 0, "Off", ""),
        item(2, "FILTER_2", 0, "2×", ""),
        item(4, "FILTER_4", 0, "4×", ""),
        item(8, "FILTER_8", 0, "8×", ""),
        item(16, "FILTER_16", 0, "16×", ""),
    ];
    static audio_mixing_samples_items: &[EnumPropertyItem] = &[
        item(256, "SAMPLES_256", 0, "256 Samples", "Set audio mixing buffer size to 256 samples"),
        item(512, "SAMPLES_512", 0, "512 Samples", "Set audio mixing buffer size to 512 samples"),
        item(1024, "SAMPLES_1024", 0, "1024 Samples", "Set audio mixing buffer size to 1024 samples"),
        item(2048, "SAMPLES_2048", 0, "2048 Samples", "Set audio mixing buffer size to 2048 samples"),
        item(4096, "SAMPLES_4096", 0, "4096 Samples", "Set audio mixing buffer size to 4096 samples"),
        item(8192, "SAMPLES_8192", 0, "8192 Samples", "Set audio mixing buffer size to 8192 samples"),
        item(16384, "SAMPLES_16384", 0, "16384 Samples", "Set audio mixing buffer size to 16384 samples"),
        item(32768, "SAMPLES_32768", 0, "32768 Samples", "Set audio mixing buffer size to 32768 samples"),
    ];
    static audio_rate_items: &[EnumPropertyItem] = &[
        item(44100, "RATE_44100", 0, "44.1 kHz", "Set audio sampling rate to 44100 samples per second"),
        item(48000, "RATE_48000", 0, "48 kHz", "Set audio sampling rate to 48000 samples per second"),
        item(96000, "RATE_96000", 0, "96 kHz", "Set audio sampling rate to 96000 samples per second"),
        item(192000, "RATE_192000", 0, "192 kHz", "Set audio sampling rate to 192000 samples per second"),
    ];
    static audio_format_items: &[EnumPropertyItem] = &[
        item(1, "U8", 0, "8-bit Unsigned", "Set audio sample format to 8-bit unsigned integer"),
        item(18, "S16", 0, "16-bit Signed", "Set audio sample format to 16-bit signed integer"),
        item(19, "S24", 0, "24-bit Signed", "Set audio sample format to 24-bit signed integer"),
        item(20, "S32", 0, "32-bit Signed", "Set audio sample format to 32-bit signed integer"),
        item(36, "FLOAT", 0, "32-bit Float", "Set audio sample format to 32-bit float"),
        item(40, "DOUBLE", 0, "64-bit Float", "Set audio sample format to 64-bit float"),
    ];
    static audio_channel_items: &[EnumPropertyItem] = &[
        item(1, "MONO", 0, "Mono", "Set audio channels to mono"),
        item(2, "STEREO", 0, "Stereo", "Set audio channels to stereo"),
        item(4, "SURROUND4", 0, "4 Channels", "Set audio channels to 4 channels"),
        item(6, "SURROUND51", 0, "5.1 Surround", "Set audio channels to 5.1 surround sound"),
        item(8, "SURROUND71", 0, "7.1 Surround", "Set audio channels to 7.1 surround sound"),
    ];
    static seq_proxy_setup_options: &[EnumPropertyItem] = &[
        item(USER_SEQ_PROXY_SETUP_MANUAL, "MANUAL", 0, "Manual", "Set up proxies manually"),
        item(USER_SEQ_PROXY_SETUP_AUTOMATIC, "AUTOMATIC", 0, "Automatic", "Build proxies for added movie and image strips in each preview size"),
    ];
    srna = brna.def_struct("PreferencesSystem", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "System & OpenGL", "Graphics driver and operating system settings");
    prop = brna.def_property(srna, "ui_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_sdna(prop, None, Some("scale_factor"));
    brna.def_property_ui_text(prop, "UI Scale", "Size multiplier to use when displaying custom user interface elements, so that they are scaled correctly on screens with different DPI. This value is based on operating system DPI settings and Blender display scale.");
    prop = brna.def_property(srna, "ui_line_width", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_sdna(prop, None, Some("pixelsize"));
    brna.def_property_ui_text(prop, "UI Line Width", "Suggested line thickness and point size in pixels, for add-ons displaying custom user interface elements, based on operating system settings and Blender UI scale");
    prop = brna.def_property(srna, "dpi", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "pixel_size", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_sdna(prop, None, Some("pixelsize"));
    prop = brna.def_property(srna, "memory_cache_limit", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("memcachelimit"));
    brna.def_property_range(prop, 0.0, f64::from(max_memory_in_megabytes_int()));
    brna.def_property_ui_text(prop, "Memory Cache Limit", "Memory cache limit (in megabytes)");
    brna.def_property_update(prop, 0, Some("rna_Userdef_memcache_update"));
    prop = brna.def_property(srna, "nodes_stack_limit", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 1.0, INT32_MAX as f64);
    brna.def_property_ui_text(prop, "Nodes Stack Limit", "Approximate maximum size of the call stack used by node group evaluation. For example, this corresponds to the number of allowed nested node groups. Setting this too high can result in crashes caused by running out of stack memory.");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "sequencer_proxy_setup", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, seq_proxy_setup_options);
    brna.def_property_enum_sdna(prop, None, Some("sequencer_proxy_setup"));
    brna.def_property_ui_text(prop, "Proxy Setup", "When and how proxies are created");
    prop = brna.def_property(srna, "use_hardware_video_decoding", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpu_flag"), USER_GPU_FLAG_VIDEO_DECODING as i64);
    brna.def_property_ui_text(prop, "Hardware Video Decoding", "Use the GPU to decode videos when supported. Videos that are already open are not affected");
    prop = brna.def_property(srna, "video_decoding_device", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("video_decoding_device"));
    brna.def_property_enum_items(prop, rna_enum_preference_video_decoding_device_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_preference_video_decoding_device_itemf"));
    brna.def_property_ui_text(prop, "Video Decoding Device", "Force a specific hardware device to decode videos with. Videos that are already open are not affected");
    prop = brna.def_property(srna, "scrollback", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("scrollback"));
    brna.def_property_range(prop, 32.0, 32768.0);
    brna.def_property_ui_text(prop, "Scrollback", "Maximum number of lines to store for the console buffer");
    prop = brna.def_property(srna, "use_overlay_smooth_wire", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpu_flag"), USER_GPU_FLAG_OVERLAY_SMOOTH_WIRE as i64);
    brna.def_property_ui_text(prop, "Overlay Smooth Wires", "Enable overlay smooth wires, reducing aliasing");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "use_edit_mode_smooth_wire", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("gpu_flag"), USER_GPU_FLAG_NO_EDIT_MODE_SMOOTH_WIRE as i64);
    brna.def_property_ui_text(prop, "Edit Mode Smooth Wires", "Enable edit mode edge smoothing, reducing aliasing (requires restart)");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "use_rt_shadows", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpu_flag"), USER_GPU_FLAG_WORKBENCH_RT_SHADOWS as i64);
    brna.def_property_ui_text(prop, "Raytraced Shadows", "Enable raytraced shadows. Requires Vulkan and a GPU with hardware raytracing support");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "use_region_overlap", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag2"), USER_REGION_OVERLAP as i64);
    brna.def_property_ui_text(prop, "Region Overlap", "Display tool/property regions over the main region");
    brna.def_property_update(prop, 0, Some("rna_userdef_gpu_update"));
    prop = brna.def_property(srna, "show_panel_tabs_compact", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag2"), USER_UIFLAG2_PANEL_TABS_COMPACT as i64);
    brna.def_property_ui_text(prop, "Compact Sidebar Tabs", "Display sidebar tabs in a compact size that shows icons when available");
    brna.def_property_update(prop, 0, Some("rna_userdef_update_compact_tabs"));
    prop = brna.def_property(srna, "viewport_aa", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_userdef_viewport_aa_items);
    brna.def_property_ui_text(prop, "Viewport Anti-Aliasing", "Method of anti-aliasing in 3d viewport");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "solid_lights", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("light_param"), Some(""));
    brna.def_property_struct_type(prop, "UserSolidLight");
    brna.def_property_ui_text(prop, "Solid Lights", "Lights used to display objects in solid shading mode");
    prop = brna.def_property(srna, "light_ambient", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("light_ambient"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Ambient Color", "Color of the ambient light that uniformly lit the scene");
    brna.def_property_update(prop, 0, Some("rna_UserDef_viewport_lights_update"));
    prop = brna.def_property(srna, "use_studio_light_edit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("edit_studio_light"), 1);
    brna.def_property_ui_text(prop, "Edit Studio Light", "View the result of the studio light editor in the viewport");
    brna.def_property_update(prop, 0, Some("rna_UserDef_viewport_lights_update"));
    prop = brna.def_property(srna, "gl_clip_alpha", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("glalphaclip"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Clip Alpha", "Clip alpha below this threshold in the 3D textured view");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "anisotropic_filter", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("anisotropic_filter"));
    brna.def_property_enum_items(prop, anisotropic_items);
    brna.def_property_ui_text(prop, "Anisotropic Filtering", "Quality of anisotropic filtering");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "gl_texture_limit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("glreslimit"));
    brna.def_property_enum_items(prop, gl_texture_clamp_items);
    brna.def_property_ui_text(prop, "GL Texture Limit", "Limit the texture size to save graphics memory");
    brna.def_property_update(prop, 0, Some("rna_userdef_gl_texture_limit_update"));
    prop = brna.def_property(srna, "texture_time_out", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("textimeout"));
    brna.def_property_range(prop, 0.0, 3600.0);
    brna.def_property_ui_text(prop, "Texture Time Out", "Time since last access of a GL texture in seconds after which it is freed (set to 0 to keep textures allocated)");
    prop = brna.def_property(srna, "texture_collection_rate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("texcollectrate"));
    brna.def_property_range(prop, 1.0, 3600.0);
    brna.def_property_ui_text(prop, "Texture Collection Rate", "Number of seconds between each run of the GL texture garbage collector");
    prop = brna.def_property(srna, "vbo_time_out", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("vbotimeout"));
    brna.def_property_range(prop, 0.0, 3600.0);
    brna.def_property_ui_text(prop, "VBO Time Out", "Time since last access of a GL vertex buffer object in seconds after which it is freed (set to 0 to keep VBO allocated)");
    prop = brna.def_property(srna, "vbo_collection_rate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("vbocollectrate"));
    brna.def_property_range(prop, 1.0, 3600.0);
    brna.def_property_ui_text(prop, "VBO Collection Rate", "Number of seconds between each run of the GL vertex buffer object garbage collector");
    prop = brna.def_property(srna, "use_gpu_subdivision", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gpu_flag"), USER_GPU_FLAG_SUBDIVISION_EVALUATION as i64);
    brna.def_property_ui_text(prop, "GPU Subdivision", "Enable GPU acceleration for evaluating the last subdivision surface modifiers in the stack");
    brna.def_property_update(prop, 0, Some("rna_UserDef_subdivision_update"));
    prop = brna.def_property(srna, "gpu_backend", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gpu_backend"));
    brna.def_property_enum_items(prop, rna_enum_preference_gpu_backend_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_preference_gpu_backend_itemf"));
    brna.def_property_ui_text(prop, "GPU Backend", "GPU backend to use (requires restarting Blender for changes to take effect)");
    prop = brna.def_property(srna, "gpu_preferred_device", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_preference_gpu_preferred_device_items);
    brna.def_property_enum_funcs(prop, Some("rna_preference_gpu_preferred_device_get"), Some("rna_preference_gpu_preferred_device_set"), Some("rna_preference_gpu_preferred_device_itemf"));
    brna.def_property_enum_default(prop, 0);
    brna.def_property_ui_text(prop, "Device", "Preferred device to select during detection (requires restarting Blender for changes to take effect)");
    prop = brna.def_property(srna, "gpu_shader_workers", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 32.0);
    brna.def_property_ui_text(prop, "Shader Compilation Workers", "Number of shader compilation threads or subprocesses, clamped at the max threads supported by the CPU (requires restarting Blender for changes to take effect). A higher number increases the RAM usage while reducing compilation time. A value of 0 will use automatic configuration. (OpenGL only)");
    static shader_compilation_method_items: &[EnumPropertyItem] = &[
        item(USER_SHADER_COMPILE_THREAD, "THREAD", 0, "Thread", "Use threads for compiling shaders"),
        item(USER_SHADER_COMPILE_SUBPROCESS, "SUBPROCESS", 0, "Subprocess", "Use subprocesses for compiling shaders"),
    ];
    prop = brna.def_property(srna, "shader_compilation_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, shader_compilation_method_items);
    brna.def_property_ui_text(prop, "Shader Compilation Method", "Compilation method used for compiling shaders in parallel. Subprocess requires a lot more RAM for each worker but might compile shaders faster on some systems. Requires restarting Blender for changes to take effect. (OpenGL only)");
    prop = brna.def_property(srna, "use_online_access", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_INTERNET_ALLOW as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_userdef_use_online_access_set"));
    brna.def_property_ui_text(prop, "Allow Online Access", "Allow Blender to access the internet. Add-ons that follow this setting will only connect to the internet if enabled. However, Blender cannot prevent third-party add-ons from violating this rule.");
    brna.def_property_editable_func(prop, Some("rna_userdef_use_online_access_editable"));
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "network_timeout", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("network_timeout"));
    brna.def_property_ui_text(prop, "Network Timeout", "The time in seconds to wait for online operations before a connection may fail with a time-out error. Zero uses the systems default.");
    prop = brna.def_property(srna, "network_connection_limit", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("network_connection_limit"));
    brna.def_property_ui_text(prop, "Network Connection Limit", "Limit the number of simultaneous internet connections online operations may make at once. Zero disables the limit.");
    prop = brna.def_property(srna, "audio_mixing_buffer", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mixbufsize"));
    brna.def_property_enum_items(prop, audio_mixing_samples_items);
    brna.def_property_ui_text(prop, "Audio Mixing Buffer", "Number of samples used by the audio mixing buffer");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_UserDef_audio_update"));
    prop = brna.def_property(srna, "audio_device", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("audiodevice"));
    brna.def_property_enum_items(prop, audio_device_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_userdef_audio_device_itemf"));
    brna.def_property_ui_text(prop, "Audio Device", "Audio output device");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_UserDef_audio_update"));
    prop = brna.def_property(srna, "audio_sample_rate", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("audiorate"));
    brna.def_property_enum_items(prop, audio_rate_items);
    brna.def_property_ui_text(prop, "Audio Sample Rate", "Audio sample rate");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_UserDef_audio_update"));
    prop = brna.def_property(srna, "audio_sample_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("audioformat"));
    brna.def_property_enum_items(prop, audio_format_items);
    brna.def_property_ui_text(prop, "Audio Sample Format", "Audio sample format");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_UserDef_audio_update"));
    prop = brna.def_property(srna, "audio_channels", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("audiochannels"));
    brna.def_property_enum_items(prop, audio_channel_items);
    brna.def_property_ui_text(prop, "Audio Channels", "Audio channel count");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_UserDef_audio_update"));
    prop = brna.def_property(srna, "legacy_compute_device_type", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("compute_device_type"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_HIDDEN);
    brna.def_property_ui_text(prop, "Legacy Compute Device Type", "For backwards compatibility only");
    prop = brna.def_property(srna, "register_all_users", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_REGISTER_ALL_USERS as i64);
    brna.def_property_ui_text(prop, "Register for All Users", "Make this Blender version open blend files for all users. Requires elevated privileges.");
    prop = brna.def_boolean(srna, "is_microsoft_store_install", false, "Is Microsoft Store Install", "Whether this blender installation is a sandboxed Microsoft Store version");
    brna.def_property_boolean_funcs(prop, Some("rna_userdef_is_microsoft_store_install_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_userdef_input(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId;
    static view_rotation_items: &[EnumPropertyItem] = &[
        item(0, "TURNTABLE", 0, "Turntable", "Turntable keeps the Z-axis upright while orbiting"),
        item(USER_TRACKBALL, "TRACKBALL", 0, "Trackball", "Trackball allows you to tumble your view at any angle"),
    ];
    static ndof_view_navigation_items: &[EnumPropertyItem] = &[
        item(NDOF_NAVIGATION_MODE_OBJECT, "OBJECT", 0, "Object", "This mode is like reaching into the screen and holding the model in your hand. Push the 3D Mouse cap left, and the model moves left. Push right and the model moves right"),
        item(NDOF_NAVIGATION_MODE_FLY, "FLY", 0, "Fly", "Enables using the 3D Mouse as if it is a camera. Push into the scene and the camera moves forward into the scene. You are entering the scene as if flying around in it. This also inverts pan & zoom for 2D views"),
        item(NDOF_NAVIGATION_MODE_DRONE, "DRONE", 0, "Drone", "Enables a Fly Mode navigation but pushing the cap forward while looking down will not change the altitude of the camera."),
    ];
    static ndof_zoom_direction_items: &[EnumPropertyItem] = &[
        item(0, "NDOF_ZOOM_FORWARD", 0, "Forward/Backward", "Zoom by pulling the 3D Mouse cap upwards or pushing the cap downwards"),
        item(NDOF_SWAP_YZ_AXIS, "NDOF_ZOOM_UP", 0, "Up/Down", "Zoom by pulling the 3D Mouse cap upwards or pushing the cap downwards"),
    ];
    static tablet_api: &[EnumPropertyItem] = &[
        item(USER_TABLET_AUTOMATIC, "AUTOMATIC", 0, "Automatic", "Automatically choose Wintab or Windows Ink depending on the device"),
        item(USER_TABLET_NATIVE, "WINDOWS_INK", 0, "Windows Ink", "Use native Windows Ink API, for modern tablet and pen devices. Requires Windows 8 or newer."),
        item(USER_TABLET_WINTAB, "WINTAB", 0, "Wintab", "Use Wintab driver for older tablets and Windows versions"),
    ];
    static view_zoom_styles: &[EnumPropertyItem] = &[
        item(USER_ZOOM_CONTINUE, "CONTINUE", 0, "Continue", "Continuous zooming. The zoom direction and speed depends on how far along the set Zoom Axis the mouse has moved."),
        item(USER_ZOOM_DOLLY, "DOLLY", 0, "Dolly", "Zoom in and out based on mouse movement along the set Zoom Axis"),
        item(USER_ZOOM_SCALE, "SCALE", 0, "Scale", "Zoom in and out as if you are scaling the view, mouse movements relative to center"),
    ];
    static view_zoom_axes: &[EnumPropertyItem] = &[
        item(0, "VERTICAL", 0, "Vertical", "Zoom in and out based on vertical mouse movement"),
        item(USER_ZOOM_HORIZ, "HORIZONTAL", 0, "Horizontal", "Zoom in and out based on horizontal mouse movement"),
    ];
    srna = brna.def_struct("PreferencesInput", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "Input", "Settings for input devices");
    prop = brna.def_property(srna, "view_zoom_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("viewzoom"));
    brna.def_property_enum_items(prop, view_zoom_styles);
    brna.def_property_ui_text(prop, "Zoom Style", "Which style to use for viewport scaling");
    prop = brna.def_property(srna, "view_zoom_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("uiflag"));
    brna.def_property_enum_items(prop, view_zoom_axes);
    brna.def_property_ui_text(prop, "Zoom Axis", "Axis of mouse movement to zoom in or out on");
    prop = brna.def_property(srna, "use_multitouch_gestures", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("uiflag"), USER_NO_MULTITOUCH_GESTURES as i64);
    brna.def_property_ui_text(prop, "Multi-touch Gestures", "Use multi-touch gestures for navigation with touchpad, instead of scroll wheel emulation");
    brna.def_property_update(prop, 0, Some("rna_userdef_input_devices"));
    prop = brna.def_property(srna, "invert_mouse_zoom", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_ZOOM_INVERT as i64);
    brna.def_property_ui_text(prop, "Invert Zoom Direction", "Invert the axis of mouse movement for zooming");
    prop = brna.def_property(srna, "use_mouse_depth_navigate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_DEPTH_NAVIGATE as i64);
    brna.def_property_ui_text(prop, "Auto Depth", "Use the depth under the mouse to improve view pan/rotate/zoom functionality");
    prop = brna.def_property(srna, "use_zoom_to_mouse", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_ZOOM_TO_MOUSEPOS as i64);
    brna.def_property_ui_text(prop, "Zoom to Mouse Position", "Zoom in towards the mouse pointer's position in the 3D view, rather than the 2D window center");
    prop = brna.def_property(srna, "use_auto_perspective", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_AUTOPERSP as i64);
    brna.def_property_ui_text(prop, "Auto Perspective", "Automatically switch between orthographic and perspective when changing from top/front/side views");
    prop = brna.def_property(srna, "use_rotate_around_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_ORBIT_SELECTION as i64);
    brna.def_property_ui_text(prop, "Orbit Around Selection", "Use the selection (or the last stroke center in Paint modes) as the pivot point for orbiting");
    prop = brna.def_property(srna, "view_rotate_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, view_rotation_items);
    brna.def_property_ui_text(prop, "Orbit Method", "Orbit method in the viewport");
    prop = brna.def_property(srna, "use_mouse_continuous", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_CONTINUOUS_MOUSE as i64);
    brna.def_property_ui_text(prop, "Continuous Grab", "Let the mouse wrap around the view boundaries so mouse movements are not limited by the screen size (used by transform, dragging of UI controls, etc.)");
    prop = brna.def_property(srna, "use_drag_immediately", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_RELEASECONFIRM as i64);
    brna.def_property_ui_text(prop, "Release Confirms", "Moving things with a mouse drag confirms when releasing the button");
    prop = brna.def_property(srna, "use_numeric_input_advanced", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_FLAG_NUMINPUT_ADVANCED as i64);
    brna.def_property_ui_text(prop, "Default to Advanced Numeric Input", "When entering numbers while transforming, default to advanced mode for full math expression evaluation");
    prop = brna.def_property(srna, "navigation_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("navigation_mode"));
    brna.def_property_enum_items(prop, rna_enum_navigation_mode_items);
    brna.def_property_ui_text(prop, "View Navigation", "Which method to use for viewport navigation");
    prop = brna.def_property(srna, "walk_navigation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("walk_navigation"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "WalkNavigation");
    brna.def_property_ui_text(prop, "Walk Navigation", "Settings for walk navigation mode");
    prop = brna.def_property(srna, "view_rotate_sensitivity_turntable", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 1.7453292e-05, 0.2617994);
    brna.def_property_ui_range(prop, 1.7453292e-05, 0.2617994, 1.0, 2);
    brna.def_property_ui_text(prop, "Orbit Sensitivity", "Rotation amount per pixel to control how fast the viewport orbits");
    prop = brna.def_property(srna, "view_rotate_sensitivity_trackball", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.1, 10.0);
    brna.def_property_ui_range(prop, 0.1, 2.0, 0.01, 2);
    brna.def_property_ui_text(prop, "Orbit Sensitivity", "Scale trackball orbit sensitivity");
    prop = brna.def_property(srna, "drag_threshold_mouse", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 255.0);
    brna.def_property_ui_text(prop, "Mouse Drag Threshold", "Number of pixels to drag before a drag event is triggered for mouse/trackpad input (otherwise click events are detected)");
    brna.def_property_update(prop, 0, Some("rna_userdef_window_csd_params_update"));
    prop = brna.def_property(srna, "drag_threshold_tablet", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 255.0);
    brna.def_property_ui_text(prop, "Tablet Drag Threshold", "Number of pixels to drag before a drag event is triggered for tablet input (otherwise click events are detected)");
    prop = brna.def_property(srna, "drag_threshold", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 1.0, 255.0);
    brna.def_property_ui_text(prop, "Drag Threshold", "Number of pixels to drag before a drag event is triggered for keyboard and other non mouse/tablet input (otherwise click events are detected)");
    prop = brna.def_property(srna, "move_threshold", PROP_INT, PROP_PIXEL);
    brna.def_property_range(prop, 0.0, 255.0);
    brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, -1);
    brna.def_property_ui_text(prop, "Motion Threshold", "Number of pixels to before the cursor is considered to have moved (used for cycling selected items on successive clicks)");
    prop = brna.def_property(srna, "pressure_threshold_max", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 3);
    brna.def_property_ui_text(prop, "Max Threshold", "Raw input pressure value that is interpreted as 100% by Blender");
    prop = brna.def_property(srna, "pressure_softness", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_range(prop, -1.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Softness", "Adjusts softness of the low pressure response onset using a gamma curve");
    prop = brna.def_property(srna, "tablet_api", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, tablet_api);
    brna.def_property_ui_text(prop, "Tablet API", "Select the tablet API to use for pressure sensitivity (may require restarting Blender for changes to take effect)");
    brna.def_property_update(prop, 0, Some("rna_userdef_input_devices"));
    prop = brna.def_property(srna, "show_tablet_debug_values", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("tablet_flag"), USER_TABLET_SHOW_DEBUG_VALUES as i64);
    brna.def_property_ui_text(prop, "Show Tablet Debug Values", "Show pressure values when using a paint operator");
    prop = brna.def_property(srna, "xr_navigation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("xr_navigation"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "XrNavigation");
    brna.def_property_ui_text(prop, "XR Navigation", "Settings for navigation in XR");
    prop = brna.def_property(srna, "ndof_translation_sensitivity", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.01, 40.0);
    brna.def_property_ui_text(prop, "Pan Sensitivity", "Overall sensitivity of the 3D Mouse for translation");
    prop = brna.def_property(srna, "ndof_rotation_sensitivity", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.01, 40.0);
    brna.def_property_ui_text(prop, "Orbit Sensitivity", "Overall sensitivity of the 3D Mouse for rotation");
    prop = brna.def_property(srna, "ndof_deadzone", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Deadzone", "Threshold of initial movement needed from the device's rest position");
    brna.def_property_update(prop, 0, Some("rna_userdef_ndof_deadzone_update"));
    prop = brna.def_property(srna, "ndof_zoom_direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("ndof_flag"));
    brna.def_property_enum_items(prop, ndof_zoom_direction_items);
    brna.def_property_ui_text(prop, "Zoom direction", "Which axis of the 3D Mouse cap zooms the view");
    prop = brna.def_property(srna, "ndof_show_guide_orbit_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_SHOW_GUIDE_ORBIT_AXIS as i64);
    brna.def_property_ui_text(prop, "Show Orbit Axis Guide", "Display the center and axis during rotation");
    prop = brna.def_property(srna, "ndof_show_guide_orbit_center", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_SHOW_GUIDE_ORBIT_CENTER as i64);
    brna.def_property_ui_text(prop, "Show Orbit Center Guide", "Display the orbit center during rotation");
    prop = brna.def_property(srna, "ndof_navigation_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, ndof_view_navigation_items);
    brna.def_property_ui_text(prop, "NDOF View Navigate", "3D Mouse Navigation Mode");
    prop = brna.def_property(srna, "ndof_lock_horizon", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_LOCK_HORIZON as i64);
    brna.def_property_ui_text(prop, "NDOF Lock Horizon", "Lock Horizon forces the horizon to be kept leveled as it currently is");
    prop = brna.def_property(srna, "ndof_fly_speed_auto", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_FLY_SPEED_AUTO as i64);
    brna.def_property_ui_text(prop, "Auto Fly Speed", "Automatically adjusts fly navigation speed based on the distance of objects near the center of the viewport, making it easier to navigate complex scenes. Speed is recalculated each time movement starts.");
    prop = brna.def_property(srna, "ndof_orbit_center_auto", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_ORBIT_CENTER_AUTO as i64);
    brna.def_property_ui_text(prop, "Auto", "Auto sets the orbit center dynamically. When the complete model is in view, the center of volume of the whole model is used as the rotation point. When you move closer, the orbit center will be set on an object close to your center of the view.");
    prop = brna.def_property(srna, "ndof_orbit_center_selected", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_ORBIT_CENTER_SELECTED as i64);
    brna.def_property_ui_text(prop, "Selected Items", "Selected Item forces the orbit center to only take the currently selected objects into account.");
    prop = brna.def_property(srna, "ndof_rotx_invert_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_ROTX_INVERT_AXIS as i64);
    brna.def_property_ui_text(prop, "Invert Pitch (X) Axis", "");
    prop = brna.def_property(srna, "ndof_roty_invert_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_ROTY_INVERT_AXIS as i64);
    brna.def_property_ui_text(prop, "Invert Yaw (Y) Axis", "");
    prop = brna.def_property(srna, "ndof_rotz_invert_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_ROTZ_INVERT_AXIS as i64);
    brna.def_property_ui_text(prop, "Invert Roll (Z) Axis", "");
    prop = brna.def_property(srna, "ndof_panx_invert_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_PANX_INVERT_AXIS as i64);
    brna.def_property_ui_text(prop, "Invert X Axis", "");
    prop = brna.def_property(srna, "ndof_pany_invert_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_PANY_INVERT_AXIS as i64);
    brna.def_property_ui_text(prop, "Invert Y Axis", "");
    prop = brna.def_property(srna, "ndof_panz_invert_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_PANZ_INVERT_AXIS as i64);
    brna.def_property_ui_text(prop, "Invert Z Axis", "");
    prop = brna.def_property(srna, "ndof_fly_helicopter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_FLY_HELICOPTER as i64);
    brna.def_property_ui_text(prop, "Helicopter Mode", "Device up/down directly controls the Z position of the 3D viewport");
    prop = brna.def_property(srna, "ndof_lock_camera_pan_zoom", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ndof_flag"), NDOF_CAMERA_PAN_ZOOM as i64);
    brna.def_property_ui_text(prop, "Pan / Zoom Camera View", "Pan/zoom the camera view instead of leaving the camera view when orbiting");
    prop = brna.def_property(srna, "mouse_double_click_time", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("dbl_click_time"));
    brna.def_property_range(prop, 1.0, 1000.0);
    brna.def_property_ui_text(prop, "Double Click Timeout", "Time/delay (in ms) for a double click");
    brna.def_property_update(prop, 0, Some("rna_userdef_window_csd_params_update"));
    prop = brna.def_property(srna, "use_mouse_emulate_3_button", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_TWOBUTTONMOUSE as i64);
    brna.def_property_ui_text(prop, "Emulate 3 Button Mouse", "Emulate Middle Mouse with Alt+Left Mouse");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_keyconfig_reload_update"));
    static mouse_emulate_3_button_modifier: &[EnumPropertyItem] = &[
        item(USER_EMU_MMB_MOD_ALT, "ALT", 0, "Alt", ""),
        item(USER_EMU_MMB_MOD_OSKEY, "OSKEY", 0, "OS-Key", ""),
    ];
    prop = brna.def_property(srna, "mouse_emulate_3_button_modifier", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, Some("rna_UserDef_mouse_emulate_3_button_modifier_get"), None, None);
    brna.def_property_enum_items(prop, mouse_emulate_3_button_modifier);
    brna.def_property_ui_text(prop, "Emulate 3 Button Modifier", "Hold this modifier to emulate the middle mouse button");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_keyconfig_reload_update"));
    prop = brna.def_property(srna, "use_emulate_numpad", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_NONUMPAD as i64);
    brna.def_property_ui_text(prop, "Emulate Numpad", "Main 1 to 0 keys act as the numpad ones (useful for laptops)");
    prop = brna.def_property(srna, "invert_zoom_wheel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_WHEELZOOMDIR as i64);
    brna.def_property_ui_text(prop, "Wheel Invert Zoom", "Swap the Mouse Wheel zoom direction");
    static touchpad_scroll_direction_items: &[EnumPropertyItem] = &[
        item(USER_TRACKPAD_SCROLL_DIR_TRADITIONAL, "TRADITIONAL", 0, "Traditional", "Traditional scroll direction"),
        item(USER_TRACKPAD_SCROLL_DIR_NATURAL, "NATURAL", 0, "Natural", "Natural scroll direction"),
    ];
    prop = brna.def_property(srna, "touchpad_scroll_direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("trackpad_scroll_direction"));
    brna.def_property_enum_items(prop, touchpad_scroll_direction_items);
    brna.def_property_ui_text(prop, "Touchpad Scroll Direction", "Scroll direction (Wayland only)");
}

fn rna_def_userdef_keymap(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("PreferencesKeymap", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "Keymap", "Shortcut setup for keyboards and other input devices");
    prop = brna.def_property(srna, "show_ui_keyconfig", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("space_data.flag"), USER_SPACEDATA_INPUT_HIDE_UI_KEYCONFIG as i64);
    brna.def_property_ui_text(prop, "Show UI Key-Config", "");
    prop = brna.def_property(srna, "active_keyconfig", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("keyconfigstr"));
    brna.def_property_ui_text(prop, "Key Config", "The name of the active key configuration");
}

fn rna_def_userdef_filepaths_asset_library(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("UserAssetLibrary", None);
    brna.def_struct_sdna(srna, "bUserAssetLibrary");
    brna.def_struct_ui_text(srna, "Asset Library", "Settings to define a reusable library for Asset Browsers to use");
    brna.def_struct_refine_func(srna, Some("rna_UserAssetLibrary_refine"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Identifier (not necessarily unique) for the asset library");
    brna.def_property_string_funcs(prop, None, None, Some("rna_userdef_asset_library_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_update"));
    prop = brna.def_property(srna, "enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), ASSET_LIBRARY_DISABLED as i64);
    brna.def_property_ui_text(prop, "Enabled", "Enable the asset library");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_refresh"));
    prop = brna.def_property(srna, "remote_url", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("remote_url"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_userdef_asset_library_remote_url_set"));
    brna.def_property_ui_text(prop, "URL", "Remote URL to the asset library");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_library_remote_url_update"));
    prop = brna.def_property(srna, "import_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_asset_import_method_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_preference_asset_libray_import_method_itemf"));
    brna.def_property_enum_default_func(prop, Some("rna_preference_asset_libray_import_method_default"));
    brna.def_property_ui_text(prop, "Default Import Method", "Determine how the asset will be imported, unless overridden by the Asset Browser");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_refresh"));
    prop = brna.def_property(srna, "use_relative_path", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ASSET_LIBRARY_RELATIVE_PATH as i64);
    brna.def_property_ui_text(prop, "Relative Path", "Use relative path when linking assets from this asset library");
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_update"));
    prop = brna.def_property(srna, "use_remote_url", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ASSET_LIBRARY_USE_REMOTE_URL as i64);
    brna.def_property_ui_text(prop, "Use Remote", "Synchronize the asset library with a remote URL");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "use_auth_token", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ASSET_LIBRARY_USE_AUTH_TOKEN as i64);
    brna.def_property_ui_text(prop, "Requires Access Token", "Asset library requires an authentication token");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_library_use_auth_token_update"));
    prop = brna.def_property(srna, "auth_token", PROP_STRING, PROP_PASSWORD);
    brna.def_property_ui_text(prop, "Access Token", "Personal authentication token, may be required by some asset libraries");
    brna.def_property_string_funcs(prop, Some("rna_userdef_asset_library_auth_token_get"), Some("rna_userdef_asset_library_auth_token_length"), Some("rna_userdef_asset_library_auth_token_set"));
    prop = brna.def_property(srna, "is_project_defined", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ASSET_LIBRARY_PROJECT_DEFINED as i64);
    brna.def_property_ui_text(prop, "Project Defined", "Signifies if the asset library is defined by a project");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "extension_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("extension_id"));
    brna.def_property_ui_text(prop, "Extension ID", "Identifier of the extension defining this asset library (repository module and package ID), empty for user defined libraries");
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_update"));
    prop = brna.def_property(srna, "uuid", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_userdef_asset_library_uuid_get"), Some("rna_userdef_asset_library_uuid_length"), None);
    brna.def_property_ui_text(prop, "UUID", "The unique identifier for the asset library");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "invalid_uuid", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("invalid_uuid"));
    brna.def_property_ui_text(prop, "Invalid UUID", "If the UUID is invalid for the asset, the invalid string will be available here.");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    func = brna.def_function(srna, "is_available", Some("rna_userdef_asset_library_is_available"));
    brna.def_function_ui_description(func, "Check if this asset library can be used, this matches \"enabled\" except asset libraries defined by extensions also require their repository to be enabled");
    let ret = brna.def_boolean(func, "result", false, "", "");
    brna.def_function_return(func, ret);
}

fn rna_def_userdef_preferences_asset_library(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PreferencesAssetLibrary", Some("UserAssetLibrary"));
    brna.def_struct_sdna(srna, "bUserAssetLibrary");
    brna.def_struct_ui_text(srna, "Preferences Asset Library", "An asset library defined in the Preferences, available whatever project or blend file is open");
    prop = brna.def_property(srna, "path", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("dirpath"));
    brna.def_property_ui_text(prop, "Path", "Path to a directory with .blend files to use as an asset library");
    brna.def_property_translation_context(prop, Some("File browser"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_userdef_asset_library_path_set"));
    brna.def_property_editable_func(prop, Some("rna_userdef_asset_library_path_editable"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_refresh"));
}

fn rna_def_project_asset_library(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ProjectAssetLibrary", Some("UserAssetLibrary"));
    brna.def_struct_sdna(srna, "bUserAssetLibrary");
    brna.def_struct_ui_text(srna, "Project Asset Library", "Settings to define a reusable library for Asset Browsers to use");
    prop = brna.def_property(srna, "path", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("dirpath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_TEMPLATES);
    brna.def_property_path_template_type(prop, PROP_VARIABLES_PROJECT);
    brna.def_property_ui_text(prop, "Path", "Path to a directory with .blend files to use as an asset library");
    brna.def_property_translation_context(prop, Some("File browser"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_userdef_asset_library_path_set"));
    brna.def_property_editable_func(prop, Some("rna_userdef_asset_library_path_editable"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_refresh"));
}

fn rna_def_userdef_filepaths_extension_repo(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("UserExtensionRepo", None);
    brna.def_struct_sdna(srna, "bUserExtensionRepo");
    brna.def_struct_ui_text(srna, "Extension Repository", "Settings to define an extension repository");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Unique repository name");
    brna.def_property_string_funcs(prop, None, None, Some("rna_userdef_extension_repo_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "module", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Module", "Unique module identifier");
    brna.def_property_string_funcs(prop, None, None, Some("rna_userdef_extension_repo_module_set"));
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "custom_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("custom_dirpath"));
    brna.def_property_ui_text(prop, "Custom Directory", "The local directory containing extensions");
    brna.def_property_translation_context(prop, Some("File browser"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_userdef_extension_repo_custom_directory_set"));
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_ui_text(prop, "Directory", "The local directory containing extensions");
    brna.def_property_translation_context(prop, Some("File browser"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_userdef_extension_repo_directory_get"), Some("rna_userdef_extension_repo_directory_length"), None);
    prop = brna.def_property(srna, "remote_url", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("remote_url"));
    brna.def_property_ui_text(prop, "URL", "Remote URL to the extension repository, the file-system may be referenced using the file URI scheme: \"file://\"");
    brna.def_property_translation_context(prop, Some("File browser"));
    brna.def_property_update(prop, 0, Some("rna_userdef_extension_sync_update"));
    prop = brna.def_property(srna, "access_token", PROP_STRING, PROP_PASSWORD);
    brna.def_property_ui_text(prop, "Secret", "Personal access token, may be required by some repositories");
    brna.def_property_string_funcs(prop, Some("rna_userdef_extension_repo_access_token_get"), Some("rna_userdef_extension_repo_access_token_length"), Some("rna_userdef_extension_repo_access_token_set"));
    brna.def_property_update(prop, 0, Some("rna_userdef_extension_sync_update"));
    prop = brna.def_property(srna, "source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_preferences_extension_repo_source_type_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_userdef_extension_repo_source_set"), None);
    brna.def_property_ui_text(prop, "Source", "Select if the repository is in a user managed or system provided directory");
    prop = brna.def_property(srna, "use_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_EXTENSION_REPO_FLAG_NO_CACHE as i64);
    brna.def_property_ui_text(prop, "Clean Files After Install", "Downloaded package files are deleted after installation");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), USER_EXTENSION_REPO_FLAG_DISABLED as i64);
    brna.def_property_ui_text(prop, "Enabled", "Enable the repository");
    brna.def_property_boolean_funcs(prop, None, Some("rna_userdef_extension_repo_enabled_set"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_refresh"));
    prop = brna.def_property(srna, "use_sync_on_startup", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_EXTENSION_REPO_FLAG_SYNC_ON_STARTUP as i64);
    brna.def_property_ui_text(prop, "Check for Updates on Startup", "Allow Blender to check for updates upon launch");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), USER_EXTENSION_REPO_FLAG_ASSET_LIBRARIES_COLLAPSED as i64);
    brna.def_property_ui_text(prop, "Expanded", "Show the asset libraries of this repository in the preferences");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_access_token", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_EXTENSION_REPO_FLAG_USE_ACCESS_TOKEN as i64);
    brna.def_property_ui_text(prop, "Requires Access Token", "Repository requires an access token");
    brna.def_property_update(prop, 0, Some("rna_userdef_extension_sync_update"));
    prop = brna.def_property(srna, "use_access_token_for_asset_libraries", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_EXTENSION_REPO_FLAG_USE_ACCESS_TOKEN_ASSET_LIBRARIES as i64);
    brna.def_property_ui_text(prop, "Access Token for Asset Libraries", "Asset libraries installed from this repository use its access token (cached from the repository listing when syncing)");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_custom_directory", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_EXTENSION_REPO_FLAG_USE_CUSTOM_DIRECTORY as i64);
    brna.def_property_ui_text(prop, "Custom Directory", "Manually set the path for extensions to be stored. When disabled a user's extensions directory is created.");
    brna.def_property_boolean_funcs(prop, None, Some("rna_userdef_extension_repo_use_custom_directory_set"));
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_remote_url", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_EXTENSION_REPO_FLAG_USE_REMOTE_URL as i64);
    brna.def_property_ui_text(prop, "Use Remote", "Synchronize the repository with a remote URL");
    brna.def_property_boolean_funcs(prop, None, Some("rna_userdef_extension_repo_use_remote_url_set"));
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
}

fn rna_def_userdef_script_directory(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("ScriptDirectory", None);
    brna.def_struct_sdna(srna, "bUserScriptDirectory");
    brna.def_struct_ui_text(srna, "Python Scripts Directory", "");
    let mut prop: PropId;
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Identifier for the Python scripts directory");
    brna.def_property_string_funcs(prop, None, None, Some("rna_userdef_script_directory_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("dir_path"));
    brna.def_property_ui_text(prop, "Python Scripts Directory", "Alternate script path, matching the default layout with sub-directories: startup, add-ons, modules, and presets (requires restart)");
}

fn rna_def_userdef_script_directory_collection(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ScriptDirectoryCollection");
    srna = brna.def_struct("ScriptDirectoryCollection", None);
    brna.def_struct_ui_text(srna, "Python Scripts Directories", "");
    func = brna.def_function(srna, "new", Some("rna_userdef_script_directory_new"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    brna.def_function_ui_description(func, "Add a new Python script directory");
    parm = brna.def_pointer(func, "script_directory", "ScriptDirectory", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_userdef_script_directory_remove"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a Python script directory");
    parm = brna.def_pointer(func, "script_directory", "ScriptDirectory", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_userdef_asset_library_collection(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "AssetLibraryCollection");
    srna = brna.def_struct("AssetLibraryCollection", None);
    brna.def_struct_ui_text(srna, "User Asset Libraries", "Collection of user asset libraries");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "UserAssetLibrary");
    brna.def_property_pointer_funcs(prop, Some("rna_AssetLibraryCollection_active_get"), Some("rna_AssetLibraryCollection_active_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Asset Library", "The asset library being edited in the Preferences UI");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
    func = brna.def_function(srna, "new", Some("rna_userdef_asset_library_new"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new Asset Library");
    brna.def_string(func, "name", None, 64, "Name", "");
    brna.def_string(func, "directory", None, 1024, "Directory", "");
    brna.def_string(func, "remote_url", None, 1024, "Remote URL", "When set, add a remote asset library instead of a local directory");
    brna.def_string(func, "extension_id", None, 128, "Extension ID", "When set, the library is defined by this extension (repository module and package ID)");
    parm = brna.def_pointer(func, "library", "UserAssetLibrary", "", "Newly added asset library");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_userdef_asset_library_remove"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an Asset Library");
    parm = brna.def_pointer(func, "library", "UserAssetLibrary", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_userdef_extension_repos_collection(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "UserExtensionRepoCollection");
    srna = brna.def_struct("UserExtensionRepoCollection", None);
    brna.def_struct_ui_text(srna, "User Extension Repositories", "Collection of user extension repositories");
    func = brna.def_function(srna, "new", Some("rna_userdef_extension_repo_new"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    brna.def_function_ui_description(func, "Add a new repository");
    brna.def_string(func, "name", None, 64, "Name", "");
    brna.def_string(func, "module", None, 48, "Module", "");
    brna.def_string(func, "custom_directory", None, 1024, "Custom Directory", "");
    brna.def_string(func, "remote_url", None, 1024, "Remote URL", "");
    brna.def_enum(func, "source", rna_enum_preferences_extension_repo_source_type_items, USER_EXTENSION_REPO_SOURCE_USER, "Source", "How the repository is managed");
    parm = brna.def_pointer(func, "repo", "UserExtensionRepo", "", "Newly added repository");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_userdef_extension_repo_remove"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove repos");
    parm = brna.def_pointer(func, "repo", "UserExtensionRepo", "", "Repository to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_userdef_filepaths(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId;
    static anim_player_presets: &[EnumPropertyItem] = &[
        item(0, "INTERNAL", 0, "Internal", "Built-in animation player"),
        item(2, "DJV", 0, "DJV", "Open source frame player"),
        item(3, "FRAMECYCLER", 0, "FrameCycler", "Frame player from IRIDAS"),
        item(4, "RV", 0, "RV", "Frame player from Tweak Software"),
        item(5, "MPLAYER", 0, "MPlayer", "Media player for video and PNG/JPEG/SGI image sequences"),
        item(50, "CUSTOM", 0, "Custom", "Custom animation player executable path"),
    ];
    static preview_type_items: &[EnumPropertyItem] = &[
        item(USER_FILE_PREVIEW_NONE, "NONE", 0, "None", "Do not create blend previews"),
        item(USER_FILE_PREVIEW_AUTO, "AUTO", 0, "Auto", "Automatically select best preview type"),
        item(USER_FILE_PREVIEW_SCREENSHOT, "SCREENSHOT", 0, "Screenshot", "Capture the entire window"),
        item(USER_FILE_PREVIEW_CAMERA, "CAMERA", 0, "Camera View", "Workbench render of scene"),
    ];
    static save_modified_images_items: &[EnumPropertyItem] = &[
        item(USER_SAVE_MODIFIED_IMAGES_ASK, "ASK", 0, "Ask Every Time", "Show dialog to save modified images when saving the .blend file"),
        item(USER_SAVE_MODIFIED_IMAGES_ALWAYS, "ALWAYS_SAVE", 0, "Always Save", "Always save modified images when saving the .blend file"),
        item(USER_SAVE_MODIFIED_IMAGES_NEVER, "NEVER_SAVE", 0, "Never Save", "Never save modified images when saving the .blend file"),
    ];
    srna = brna.def_struct("PreferencesFilePaths", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "File Paths", "Default paths for external files");
    prop = brna.def_property(srna, "show_hidden_files_datablocks", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("uiflag"), USER_HIDE_DOT as i64);
    brna.def_property_ui_text(prop, "Show Hidden Files/Data-Blocks", "Show files and data-blocks that are normally hidden");
    prop = brna.def_property(srna, "use_filter_files", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("uiflag"), USER_FILTERFILEEXTS as i64);
    brna.def_property_ui_text(prop, "Filter Files", "Enable filtering of files in the File Browser");
    prop = brna.def_property(srna, "show_recent_locations", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("uiflag"), USER_HIDE_RECENT as i64);
    brna.def_property_ui_text(prop, "Show Recent Locations", "Show Recent locations list in the File Browser");
    prop = brna.def_property(srna, "show_system_bookmarks", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("uiflag"), USER_HIDE_SYSTEM_BOOKMARKS);
    brna.def_property_ui_text(prop, "Show System Locations", "Show System locations list in the File Browser");
    prop = brna.def_property(srna, "use_relative_paths", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_RELPATHS as i64);
    brna.def_property_ui_text(prop, "Relative Paths", "Default relative path option for the file selector, when no path is defined yet");
    prop = brna.def_property(srna, "use_file_compression", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_FILECOMPRESS as i64);
    brna.def_property_ui_text(prop, "Compress File", "Enable file compression when saving .blend files");
    prop = brna.def_property(srna, "use_load_ui", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), USER_FILENOUI as i64);
    brna.def_property_ui_text(prop, "Load UI", "Load user interface setup when loading .blend files");
    brna.def_property_update(prop, 0, Some("rna_userdef_load_ui_update"));
    prop = brna.def_property(srna, "use_scripts_auto_execute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), USER_SCRIPT_AUTOEXEC_DISABLE as i64);
    brna.def_property_ui_text(prop, "Auto Run Python Scripts", "Allow any .blend file to run scripts automatically (unsafe with blend files from an untrusted source)");
    brna.def_property_update(prop, 0, Some("rna_userdef_script_autoexec_update"));
    prop = brna.def_property(srna, "use_tabs_as_spaces", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), USER_TXT_TABSTOSPACES_DISABLE as i64);
    brna.def_property_ui_text(prop, "Tabs as Spaces", "Automatically convert all new tabs into spaces for new and loaded text files");
    prop = brna.def_property(srna, "use_extension_online_access_handled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("extension_flag"), USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED as i64);
    brna.def_property_ui_text(prop, "Online Access", "The user has been shown the \"Online Access\" prompt and made a choice");
    prop = brna.def_property(srna, "font_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("fontdir"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "Fonts Directory", "The default directory to search for loading fonts");
    prop = brna.def_property(srna, "texture_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("textudir"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "Textures Directory", "The default directory to search for textures");
    prop = brna.def_property(srna, "render_output_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("renderdir"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "Render Output Directory", "The default directory for rendering output, for new scenes");
    rna_def_userdef_script_directory(brna);
    prop = brna.def_property(srna, "script_directories", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "ScriptDirectory");
    brna.def_property_ui_text(prop, "Python Scripts Directory", "");
    rna_def_userdef_script_directory_collection(brna, prop);
    prop = brna.def_property(srna, "i18n_branches_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("i18ndir"));
    brna.def_property_ui_text(prop, "Translation Branches Directory", "The path to the '/branches' directory of your local svn-translation copy, to allow translating from the UI");
    prop = brna.def_property(srna, "sound_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("sounddir"));
    brna.def_property_ui_text(prop, "Sounds Directory", "The default directory to search for sounds");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    prop = brna.def_property(srna, "temporary_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("tempdir"));
    brna.def_property_ui_text(prop, "Temporary Directory", "The directory for storing temporary save files. The path must reference an existing directory or it will be ignored");
    brna.def_property_update(prop, 0, Some("rna_userdef_temp_update"));
    prop = brna.def_property(srna, "render_cache_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("render_cachedir"));
    brna.def_property_ui_text(prop, "Render Cache Path", "Where to cache raw render results");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    prop = brna.def_property(srna, "texture_cache_directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("texture_cachedir"));
    brna.def_property_ui_text(prop, "Texture Cache Path", "The directory for storing tx files generated from image files, for more efficient rendering. Paths may be absolute, or relative to the image file. Leave blank to store tx files in the same directory as image files");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    prop = brna.def_property(srna, "image_editor", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("image_editor"));
    brna.def_property_ui_text(prop, "Image Editor", "Path to an image editor");
    prop = brna.def_property(srna, "text_editor", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("text_editor"));
    brna.def_property_ui_text(prop, "Text Editor", "Command to launch the text editor, either a full path or a command in $PATH.\nUse the internal editor when left blank");
    prop = brna.def_property(srna, "text_editor_args", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("text_editor_args"));
    brna.def_property_ui_text(prop, "Text Editor Args", "Defines the specific format of the arguments with which the text editor opens files. The supported expansions are as follows:\n\n$filepath The absolute path of the file.\n$line The line to open at (Optional).\n$column The column to open from the beginning of the line (Optional).\n$line0 & column0 start at zero.\nExample: -f $filepath -l $line -c $column");
    prop = brna.def_property(srna, "animation_player", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("anim_player"));
    brna.def_property_ui_text(prop, "Animation Player", "Path to a custom animation/frame sequence player");
    prop = brna.def_property(srna, "animation_player_preset", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("anim_player_preset"));
    brna.def_property_enum_items(prop, anim_player_presets);
    brna.def_property_ui_text(prop, "Animation Player Preset", "Preset configs for external animation players");
    prop = brna.def_property(srna, "save_version", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("versions"));
    brna.def_property_range(prop, 0.0, 32.0);
    brna.def_property_ui_text(prop, "Save Versions", "The number of old versions to maintain in the current directory, when manually saving");
    prop = brna.def_property(srna, "use_auto_save_temporary_files", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), USER_AUTOSAVE as i64);
    brna.def_property_ui_text(prop, "Auto Save Temporary Files", "Automatic saving of temporary files in temp directory, uses process ID.\nWarning: Sculpt and edit mode data won't be saved");
    brna.def_property_update(prop, 0, Some("rna_userdef_autosave_update"));
    prop = brna.def_property(srna, "save_modified_images", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, save_modified_images_items);
    brna.def_property_ui_text(prop, "Save Modified Images", "How modified images should be handled when saving the .blend file");
    prop = brna.def_property(srna, "auto_save_time", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("savetime"));
    brna.def_property_range(prop, 1.0, 60.0);
    brna.def_property_ui_text(prop, "Auto Save Time", "The time (in minutes) to wait between automatic temporary saves");
    brna.def_property_update(prop, 0, Some("rna_userdef_autosave_update"));
    prop = brna.def_property(srna, "recent_files", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Recent Files", "Maximum number of recently opened files to remember");
    prop = brna.def_property(srna, "file_preview_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, preview_type_items);
    brna.def_property_ui_text(prop, "File Preview Type", "What type of blend preview to create");
    rna_def_userdef_filepaths_asset_library(brna);
    rna_def_userdef_preferences_asset_library(brna);
    rna_def_project_asset_library(brna);
    prop = brna.def_property(srna, "asset_libraries", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "UserAssetLibrary");
    brna.def_property_ui_text(prop, "Asset Libraries", "");
    rna_def_userdef_asset_library_collection(brna, prop);
    prop = brna.def_property(srna, "active_asset_library", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Active Asset Library", "Index of the asset library being edited in the Preferences UI");
}

fn rna_def_userdef_asset_libraries(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("PreferencesAssetLibraries", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "Asset Libraries", "");
    let mut prop: PropId;
    prop = brna.def_property(srna, "use_online_essentials", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("asset_flag"), USER_ASSETS_USE_ONLINE_ESSENTIALS as i64);
    brna.def_property_ui_text(prop, "Online Essentials", "Include remote assets in the Essentials asset library. Downloading requires Online Access to be enabled under System > Network in the Preferences");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_userdef_asset_libraries_use_online_essentials_update"));
}

fn rna_def_userdef_extensions(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId;
    srna = brna.def_struct("PreferencesExtensions", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "Extensions", "Settings for extensions");
    prop = brna.def_property(srna, "use_online_access_handled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("extension_flag"), USER_EXTENSION_FLAG_ONLINE_ACCESS_HANDLED as i64);
    brna.def_property_ui_text(prop, "Online Access", "The user has been shown the \"Online Access\" prompt and made a choice");
    rna_def_userdef_filepaths_extension_repo(brna);
    prop = brna.def_property(srna, "repos", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("extension_repos"), None);
    brna.def_property_struct_type(prop, "UserExtensionRepo");
    brna.def_property_ui_text(prop, "Extension Repositories", "");
    rna_def_userdef_extension_repos_collection(brna, prop);
    prop = brna.def_property(srna, "active_repo", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("active_extension_repo"));
    brna.def_property_ui_text(prop, "Active Extension Repository", "Index of the extensions repository being edited in the Preferences UI");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
}

fn rna_def_userdef_apps(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId;
    srna = brna.def_struct("PreferencesApps", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "Apps", "Preferences that work only for apps");
    prop = brna.def_property(srna, "show_corner_split", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("app_flag"), USER_APP_LOCK_CORNER_SPLIT as i64);
    brna.def_property_ui_text(prop, "Corner Splitting", "Split and join editors by dragging from corners");
    brna.def_property_update(prop, 0, Some("rna_userdef_screen_update"));
    prop = brna.def_property(srna, "show_edge_resize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("app_flag"), USER_APP_LOCK_EDGE_RESIZE as i64);
    brna.def_property_ui_text(prop, "Edge Resize", "Resize editors by dragging from the edges");
    brna.def_property_update(prop, 0, Some("rna_userdef_screen_update"));
    prop = brna.def_property(srna, "show_regions_visibility_toggle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("app_flag"), USER_APP_HIDE_REGION_TOGGLE as i64);
    brna.def_property_ui_text(prop, "Regions Visibility Toggle", "Header and side bars visibility toggles");
    brna.def_property_update(prop, 0, Some("rna_userdef_screen_update"));
}

fn rna_def_userdef_experimental(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PreferencesExperimental", None);
    brna.def_struct_sdna(srna, "UserDef_Experimental");
    brna.def_struct_nested(srna, "Preferences");
    brna.def_struct_ui_text(srna, "Experimental", "Experimental features");
    prop = brna.def_property(srna, "use_undo_legacy", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_undo_legacy"), 1);
    brna.def_property_ui_text(prop, "Undo Legacy", "Use legacy undo (slower than the new default one, but may be more stable in some cases)");
    prop = brna.def_property(srna, "override_auto_resync", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("no_override_auto_resync"), 1);
    brna.def_property_ui_text(prop, "No Override Auto Resync", "Disable library overrides automatic resync detection and process on file load (can be useful to help fixing broken files). Also see the \"--disable-liboverride-auto-resync\" command line option");
    prop = brna.def_property(srna, "use_new_curves_tools", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_new_curves_tools"), 1);
    brna.def_property_ui_text(prop, "New Curves Tools", "Enable additional features for the new curves data block");
    prop = brna.def_property(srna, "use_cycles_debug", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_cycles_debug"), 1);
    brna.def_property_ui_text(prop, "Cycles Debug", "Enable Cycles debugging options for developers");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_eevee_debug", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_eevee_debug"), 1);
    brna.def_property_ui_text(prop, "EEVEE Debug", "Enable EEVEE debugging options for developers");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_3d_texture_paint", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_3d_texture_paint"), 1);
    brna.def_property_ui_text(prop, "3D Texture Paint", "Use experimental 3D texture painting");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_experimental_use_3d_texture_paint_update"));
    prop = brna.def_property(srna, "use_extended_asset_browser", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Extended Asset Browser", "Enable Asset Browser editor and operators to manage regular data-blocks as assets, not just poses");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
    prop = brna.def_property(srna, "show_asset_debug_info", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Asset Debug Info", "Enable some extra fields in the Asset Browser to aid in debugging");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
    prop = brna.def_property(srna, "use_asset_indexing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("no_asset_indexing"), 1);
    brna.def_property_ui_text(prop, "No Asset Indexing", "Disable the asset indexer, to force every asset library refresh to completely reread assets from disk");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
    prop = brna.def_property(srna, "use_viewport_debug", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_viewport_debug"), 1);
    brna.def_property_ui_text(prop, "Viewport Debug", "Enable viewport debugging options for developers in the overlays pop-over");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
    prop = brna.def_property(srna, "write_legacy_blend_file_format", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("write_legacy_blend_file_format"), 1);
    brna.def_property_ui_text(prop, "Write Legacy Blend File Format", "Use file format used before Blender 5.0. This format is more limited but it may have better compatibility with tools that don't support the new format yet");
    prop = brna.def_property(srna, "no_data_block_packing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("no_data_block_packing"), 1);
    brna.def_property_ui_text(prop, "No Data-Block Packing", "Fall-back to appending instead of packing data-blocks");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_experimental_no_data_block_packing_update"));
    prop = brna.def_property(srna, "use_all_linked_data_direct", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "All Linked Data Direct", "Forces all linked data to be considered as directly linked. Workaround for current issues/limitations in BAT (Blender studio pipeline tool)");
    prop = brna.def_property(srna, "use_shader_node_previews", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Shader Node Previews", "Enables previews in the shader node editor");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
    prop = brna.def_property(srna, "use_remote_asset_libraries", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Remote Asset Libraries", "Enable asset libraries served over HTTP/HTTPS");
    prop = brna.def_property(srna, "use_extensions_debug", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Extensions Debug", "Extra debugging information & developer support utilities for extensions");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_recompute_usercount_on_save_debug", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Recompute ID User Count On Save", "Recompute all ID user-counts before saving to a blend-file. Allows to work around invalid user-count handling in code that may lead to loss of data due to wrongly detected unused data-blocks");
    prop = brna.def_property(srna, "use_paint_debug", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_paint_debug"), 1);
    brna.def_property_ui_text(prop, "Paint Debug", "Enable paint & sculpt debugging options for developers");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_video_decoding_debug", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_video_decoding_debug"), 1);
    brna.def_property_ui_text(prop, "Video Decoding Debug", "Enable video decoding debugging options for developers");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
}

fn rna_def_userdef_addon_collection(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "Addons");
    srna = brna.def_struct("Addons", None);
    brna.def_struct_ui_text(srna, "User Add-ons", "Collection of add-ons");
    func = brna.def_function(srna, "new", Some("rna_userdef_addon_new"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    brna.def_function_ui_description(func, "Add a new add-on");
    parm = brna.def_pointer(func, "addon", "Addon", "", "Add-on data");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_userdef_addon_remove"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove add-on");
    parm = brna.def_pointer(func, "addon", "Addon", "", "Add-on to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_userdef_autoexec_path_collection(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "PathCompareCollection");
    srna = brna.def_struct("PathCompareCollection", None);
    brna.def_struct_ui_text(srna, "Paths Compare", "Collection of paths");
    func = brna.def_function(srna, "new", Some("rna_userdef_pathcompare_new"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    brna.def_function_ui_description(func, "Add a new path");
    parm = brna.def_pointer(func, "pathcmp", "PathCompare", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_userdef_pathcompare_remove"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove path");
    parm = brna.def_pointer(func, "pathcmp", "PathCompare", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

pub fn def_userdef(brna: &mut BlenderRna) {
    brna.define_fallback_property_update(0, Some("rna_userdef_is_dirty_update"));
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_userdef_dothemes(brna);
    rna_def_userdef_solidlight(brna);
    rna_def_userdef_walk_navigation(brna);
    rna_def_userdef_xr_navigation(brna);
    srna = brna.def_struct("Preferences", None);
    brna.def_struct_sdna(srna, "UserDef");
    brna.def_struct_ui_text(srna, "Preferences", "Global preferences");
    prop = brna.def_property(srna, "active_section", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("space_data.section_active"));
    brna.def_property_enum_items(prop, rna_enum_preference_section_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_UseDef_active_section_itemf"));
    brna.def_property_ui_text(prop, "Active Section", "Preferences");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
    prop = brna.def_property(srna, "app_template", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("app_template"));
    brna.def_property_ui_text(prop, "Application Template", "");
    prop = brna.def_property(srna, "themes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("themes"), None);
    brna.def_property_struct_type(prop, "Theme");
    brna.def_property_ui_text(prop, "Themes", "");
    prop = brna.def_property(srna, "ui_styles", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("uistyles"), None);
    brna.def_property_struct_type(prop, "ThemeStyle");
    brna.def_property_ui_text(prop, "Styles", "");
    prop = brna.def_property(srna, "addons", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("addons"), None);
    brna.def_property_struct_type(prop, "Addon");
    brna.def_property_ui_text(prop, "Add-on", "");
    rna_def_userdef_addon_collection(brna, prop);
    prop = brna.def_property(srna, "autoexec_paths", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("autoexec_paths"), None);
    brna.def_property_struct_type(prop, "PathCompare");
    brna.def_property_ui_text(prop, "Auto-Execution Paths", "");
    rna_def_userdef_autoexec_path_collection(brna, prop);
    prop = brna.def_property(srna, "use_recent_searches", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), USER_FLAG_RECENT_SEARCHES_DISABLE as i64);
    brna.def_property_ui_text(prop, "Recent Searches", "Sort the recently searched items at the top");
    prop = brna.def_property(srna, "show_hidden_ids", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), USER_HIDE_DOT_DATABLOCK as i64);
    brna.def_property_ui_text(prop, "Show Hidden", "Show data-blocks with dot-prefixed names in search menus");
    prop = brna.def_property(srna, "view", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesView");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_view_get"), None, None, None);
    brna.def_property_ui_text(prop, "View & Controls", "Preferences related to viewing data");
    prop = brna.def_property(srna, "edit", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesEdit");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_edit_get"), None, None, None);
    brna.def_property_ui_text(prop, "Edit Methods", "Settings for interacting with Blender data");
    prop = brna.def_property(srna, "inputs", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesInput");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_input_get"), None, None, None);
    brna.def_property_ui_text(prop, "Inputs", "Settings for input devices");
    prop = brna.def_property(srna, "keymap", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesKeymap");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_keymap_get"), None, None, None);
    brna.def_property_ui_text(prop, "Keymap", "Shortcut setup for keyboards and other input devices");
    prop = brna.def_property(srna, "filepaths", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesFilePaths");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_filepaths_get"), None, None, None);
    brna.def_property_ui_text(prop, "File Paths", "Default paths for external files");
    prop = brna.def_property(srna, "asset_libraries", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesAssetLibraries");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_asset_libraries_get"), None, None, None);
    brna.def_property_ui_text(prop, "Asset Libraries", "Setup for custom and builtin asset libraries");
    prop = brna.def_property(srna, "extensions", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesExtensions");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_extensions_get"), None, None, None);
    brna.def_property_ui_text(prop, "Extensions", "Settings for extensions");
    prop = brna.def_property(srna, "system", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesSystem");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_system_get"), None, None, None);
    brna.def_property_ui_text(prop, "System & OpenGL", "Graphics driver and operating system settings");
    prop = brna.def_property(srna, "apps", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesApps");
    brna.def_property_pointer_funcs(prop, Some("rna_UserDef_apps_get"), None, None, None);
    brna.def_property_ui_text(prop, "Apps", "Preferences that work only for apps");
    prop = brna.def_property(srna, "experimental", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "PreferencesExperimental");
    brna.def_property_ui_text(prop, "Experimental", "Settings for features that are still early in their development stage");
    prop = brna.def_int_vector(srna, "version", 3, NO_INTS, 0, INT_MAX, "Version", "Version of Blender the userpref.blend was saved with", 0, INT_MAX);
    brna.def_property_int_funcs(prop, Some("rna_userdef_version_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_THICK_WRAP);
    prop = brna.def_property(srna, "studio_lights", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "StudioLight");
    brna.def_property_srna(prop, "StudioLights");
    brna.def_property_collection_funcs(prop, Some("rna_UserDef_studiolight_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Studio Lights", "");
    prop = brna.def_property(srna, "use_preferences_save", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pref_flag"), USER_PREF_FLAG_SAVE as i64);
    brna.def_property_ui_text(prop, "Save on Exit", "Save preferences on exit when modified (unless factory settings have been loaded)");
    prop = brna.def_property(srna, "use_project_auto_save", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pref_flag"), USER_PREF_FLAG_PROJECT_SAVE as i64);
    brna.def_property_ui_text(prop, "Auto-save Project", "Save projects automatically on exit and when saving or switching blend files");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "use_project_remember", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("pref_flag"), USER_PREF_FLAG_PROJECT_REMEMBER as i64);
    brna.def_property_ui_text(prop, "Remember Last Project", "On startup, automatically re-open the project that was last open when Blender was closed");
    brna.def_property_update(prop, 0, Some("rna_userdef_update"));
    prop = brna.def_property(srna, "is_dirty", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("runtime.is_dirty"), 0);
    brna.def_property_ui_text(prop, "Dirty", "Preferences have changed");
    brna.def_property_update(prop, 0, Some("rna_userdef_ui_update"));
    rna_def_userdef_view(brna);
    rna_def_userdef_edit(brna);
    rna_def_userdef_input(brna);
    rna_def_userdef_keymap(brna);
    rna_def_userdef_filepaths(brna);
    rna_def_userdef_asset_libraries(brna);
    rna_def_userdef_extensions(brna);
    rna_def_userdef_system(brna);
    rna_def_userdef_addon(brna);
    rna_def_userdef_addon_pref(brna);
    rna_def_userdef_studiolights(brna);
    rna_def_userdef_studiolight(brna);
    rna_def_userdef_pathcompare(brna);
    rna_def_userdef_apps(brna);
    rna_def_userdef_experimental(brna);
    brna.define_fallback_property_update(0, None);
}

// By hand (tools/by_hand).

/// `max_memory_in_megabytes_int`: the most memory a 64-bit program can use, in megabytes, as far
/// as an int holds it.
fn max_memory_in_megabytes_int() -> i32 {
    let limit_bytes: u64 = 1 << (size_of::<[u64; 8]>() - 1);
    i32::try_from(limit_bytes >> 20).unwrap_or(i32::MAX)
}
