// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_movieclip.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_movieclip_proxy(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MovieClipProxy", None);
    brna.def_struct_ui_text(srna, "Movie Clip Proxy", "Proxy parameters for a movie clip");
    brna.def_struct_sdna(srna, "MovieClipProxy");
    prop = brna.def_property(srna, "build_25", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flag"), MCLIP_PROXY_SIZE_25 as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "25%", "Build proxy resolution 25% of the original footage dimension");
    prop = brna.def_property(srna, "build_50", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flag"), MCLIP_PROXY_SIZE_50 as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "50%", "Build proxy resolution 50% of the original footage dimension");
    prop = brna.def_property(srna, "build_75", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flag"), MCLIP_PROXY_SIZE_75 as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "75%", "Build proxy resolution 75% of the original footage dimension");
    prop = brna.def_property(srna, "build_100", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flag"), MCLIP_PROXY_SIZE_100 as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "100%", "Build proxy resolution 100% of the original footage dimension");
    prop = brna.def_property(srna, "build_undistorted_25", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flag"), MCLIP_PROXY_UNDISTORTED_SIZE_25 as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "25%", "Build proxy resolution 25% of the original undistorted footage dimension");
    prop = brna.def_property(srna, "build_undistorted_50", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flag"), MCLIP_PROXY_UNDISTORTED_SIZE_50 as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "50%", "Build proxy resolution 50% of the original undistorted footage dimension");
    prop = brna.def_property(srna, "build_undistorted_75", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flag"), MCLIP_PROXY_UNDISTORTED_SIZE_75 as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "75%", "Build proxy resolution 75% of the original undistorted footage dimension");
    prop = brna.def_property(srna, "build_undistorted_100", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("build_size_flag"), MCLIP_PROXY_UNDISTORTED_SIZE_100 as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "100%", "Build proxy resolution 100% of the original undistorted footage dimension");
    prop = brna.def_property(srna, "quality", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("quality"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Quality", "JPEG quality of proxy images");
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, -1);
    prop = brna.def_property(srna, "directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("dir"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Directory", "Location to store the proxy files");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_MovieClip_reload_update"));
}

fn rna_def_movieclipUser(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static clip_render_size_items: &[EnumPropertyItem] = &[
        item(MCLIP_PROXY_RENDER_SIZE_25, "PROXY_25", 0, "25%", ""),
        item(MCLIP_PROXY_RENDER_SIZE_50, "PROXY_50", 0, "50%", ""),
        item(MCLIP_PROXY_RENDER_SIZE_75, "PROXY_75", 0, "75%", ""),
        item(MCLIP_PROXY_RENDER_SIZE_100, "PROXY_100", 0, "100%", ""),
        item(MCLIP_PROXY_RENDER_SIZE_FULL, "FULL", 0, "None, full render", ""),
    ];
    srna = brna.def_struct("MovieClipUser", None);
    brna.def_struct_ui_text(srna, "Movie Clip User", "Parameters defining how a MovieClip data-block is used by another data-block");
    brna.def_struct_path_func(srna, Some("rna_MovieClipUser_path"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "frame_current", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("framenr"));
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Current Frame", "Current frame number in movie or image sequence");
    prop = brna.def_property(srna, "proxy_render_size", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("render_size"));
    brna.def_property_enum_items(prop, clip_render_size_items);
    brna.def_property_ui_text(prop, "Proxy Render Size", "Display preview using full resolution or different proxy resolutions");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_MovieClipUser_proxy_render_settings_update"));
    prop = brna.def_property(srna, "use_render_undistorted", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("render_flag"), MCLIP_PROXY_RENDER_UNDISTORT as i64);
    brna.def_property_ui_text(prop, "Render Undistorted", "Render preview using undistorted proxy");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_MovieClipUser_proxy_render_settings_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_movieClipScopes(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("MovieClipScopes", None);
    brna.def_struct_ui_text(srna, "MovieClipScopes", "Scopes for statistical view of a movie clip");
}

fn rna_def_movieclip(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static clip_source_items: &[EnumPropertyItem] = &[
        item(MCLIP_SRC_SEQUENCE, "SEQUENCE", 0, "Image Sequence", "Multiple image files, as a sequence"),
        item(MCLIP_SRC_MOVIE, "MOVIE", 0, "Movie File", "Movie file"),
    ];
    srna = brna.def_struct("MovieClip", Some("ID"));
    brna.def_struct_ui_text(srna, "MovieClip", "MovieClip data-block referencing an external movie file");
    brna.def_struct_ui_icon(srna, ICON_SEQUENCE);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("filepath"));
    brna.def_property_ui_text(prop, "File Path", "Filename of the movie or sequence file");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_MovieClip_reload_update"));
    prop = brna.def_property(srna, "tracking", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieTracking");
    prop = brna.def_property(srna, "proxy", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "MovieClipProxy");
    prop = brna.def_property(srna, "use_proxy", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MCLIP_USE_PROXY as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Proxy", "Use a preview proxy for this clip");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_MovieClip_use_proxy_update"));
    prop = brna.def_int_vector(srna, "size", 2, NO_INTS, 0, 0, "Size", "Width and height in pixels, zero when image data cannot be loaded", 0, 0);
    brna.def_property_int_funcs(prop, Some("rna_MovieClip_size_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "display_aspect", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("aspx"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, 0.1, FLT_MAX);
    brna.def_property_ui_range(prop, 0.1, 5000.0, 1.0, 2);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Display Aspect", "Display Aspect for this clip, does not affect rendering");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, clip_source_items);
    brna.def_property_ui_text(prop, "Source", "Where the clip comes from");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "use_proxy_custom_directory", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MCLIP_USE_PROXY_CUSTOM_DIR as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Proxy Custom Directory", "Create proxy images in a custom directory (default is movie location)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, Some("rna_MovieClip_reload_update"));
    prop = brna.def_property(srna, "annotation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gpd"));
    brna.def_property_struct_type(prop, "Annotation");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_GPencil_datablocks_annotations_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Annotation", "Annotation data for this movie clip");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("start_frame"));
    brna.def_property_ui_text(prop, "Start Frame", "Global scene frame number at which this movie starts playing (affects all data associated with a clip)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "frame_offset", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("frame_offset"));
    brna.def_property_ui_text(prop, "Frame Offset", "Offset of footage first frame relative to its file name (affects only how footage is loading, does not change data associated with a clip)");
    brna.def_property_update(prop, NC_MOVIECLIP | ND_DISPLAY, None);
    prop = brna.def_property(srna, "frame_duration", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_sdna(prop, None, Some("len"));
    brna.def_property_ui_text(prop, "Duration", "Detected duration of movie clip in frames");
    prop = brna.def_property(srna, "fps", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_MovieClip_fps_get"), None, None);
    brna.def_property_ui_text(prop, "Frame Rate", "Detected frame rate of the movie clip in frames per second");
    prop = brna.def_property(srna, "colorspace_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("colorspace_settings"));
    brna.def_property_struct_type(prop, "ColorManagedInputColorspaceSettings");
    brna.def_property_ui_text(prop, "Color Space Settings", "Input color space settings");
    func = brna.def_function(srna, "metadata", Some("rna_MovieClip_metadata_get"));
    brna.def_function_ui_description(func, "Retrieve metadata of the movie file");
    parm = brna.def_pointer(func, "metadata", "IDPropertyWrapPtr", "", "Dict-like object containing the metadata");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    rna_def_animdata_common(brna, srna);
}

pub fn def_movieclip(brna: &mut BlenderRna) {
    rna_def_movieclip(brna);
    rna_def_movieclip_proxy(brna);
    rna_def_movieclipUser(brna);
    rna_def_movieClipScopes(brna);
}
