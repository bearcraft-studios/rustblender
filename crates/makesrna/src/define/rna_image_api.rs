// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_image_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_image_packed_file(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    func = brna.def_function(srna, "save", Some("rna_ImagePackedFile_save"));
    brna.def_function_ui_description(func, "Save the packed file to its filepath");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
}

pub fn api_image(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "save_render", Some("rna_Image_save_render"));
    brna.def_function_ui_description(func, "Save image to a specific path using a scenes render settings");
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_string_file_path(func, "filepath", None, 0, "", "Output path");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_pointer(func, "scene", "Scene", "", "Scene to take image parameters from");
    brna.def_int(func, "quality", 0, 0, 100, "Quality", "Quality for image formats that support lossy compression, uses default quality if not specified", 0, 100);
    func = brna.def_function(srna, "save", Some("rna_Image_save"));
    brna.def_function_ui_description(func, "Save image");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_string_file_path(func, "filepath", None, 0, "", "Output path, uses image data-block filepath if not specified");
    brna.def_int(func, "quality", 0, 0, 100, "Quality", "Quality for image formats that support lossy compression, uses default quality if not specified", 0, 100);
    brna.def_boolean(func, "save_copy", false, "Save Copy", "Save the image as a copy, without updating current image's filepath");
    func = brna.def_function(srna, "pack", Some("rna_Image_pack"));
    brna.def_function_ui_description(func, "Pack an image as embedded data into the .blend file");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_property(func, "data", PROP_STRING, PROP_BYTESTRING);
    brna.def_property_ui_text(parm, "data", "Raw data (bytes, exact content of the embedded file)");
    brna.def_int(func, "data_len", 0, 0, INT_MAX, "data_len", "length of given data (mandatory if data is provided)", 0, INT_MAX);
    func = brna.def_function(srna, "unpack", Some("rna_Image_unpack"));
    brna.def_function_ui_description(func, "Save an image packed in the .blend file to disk");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_enum(func, "method", rna_enum_unpack_method_items, PF_USE_LOCAL, "method", "How to unpack");
    func = brna.def_function(srna, "reload", Some("rna_Image_reload"));
    brna.def_function_flag(func, FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Reload the image from its source path");
    func = brna.def_function(srna, "update", Some("rna_Image_update"));
    brna.def_function_ui_description(func, "Update the display image from the floating-point buffer");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    func = brna.def_function(srna, "scale", Some("rna_Image_scale"));
    brna.def_function_ui_description(func, "Scale the buffer of the image, in pixels");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "width", 1, 1, INT_MAX, "", "Width", 1, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "height", 1, 1, INT_MAX, "", "Height", 1, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_int(func, "frame", 0, 0, INT_MAX, "Frame", "Frame (for image sequences)", 0, INT_MAX);
    brna.def_int(func, "tile_index", 0, 0, INT_MAX, "Tile", "Tile index (for tiled images)", 0, INT_MAX);
    func = brna.def_function(srna, "gl_touch", Some("rna_Image_gl_touch"));
    brna.def_function_ui_description(func, "Delay the image from being cleaned from the cache due inactivity");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_int(func, "frame", 0, 0, INT_MAX, "Frame", "Frame of image sequence or movie", 0, INT_MAX);
    brna.def_int(func, "layer_index", 0, 0, INT_MAX, "Layer", "Index of layer that should be loaded", 0, INT_MAX);
    brna.def_int(func, "pass_index", 0, 0, INT_MAX, "Pass", "Index of pass that should be loaded", 0, INT_MAX);
    parm = brna.def_int(func, "error", 0, INT_MIN, INT_MAX, "Error", "OpenGL error value", INT_MIN, INT_MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "gl_load", Some("rna_Image_gl_load"));
    brna.def_function_ui_description(func, "Load the image into an OpenGL texture. On success, image.bindcode will contain the OpenGL texture bindcode. Colors read from the texture will be in scene linear color space and have premultiplied or straight alpha matching the image alpha mode.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_int(func, "frame", 0, 0, INT_MAX, "Frame", "Frame of image sequence or movie", 0, INT_MAX);
    brna.def_int(func, "layer_index", 0, 0, INT_MAX, "Layer", "Index of layer that should be loaded", 0, INT_MAX);
    brna.def_int(func, "pass_index", 0, 0, INT_MAX, "Pass", "Index of pass that should be loaded", 0, INT_MAX);
    parm = brna.def_int(func, "error", 0, INT_MIN, INT_MAX, "Error", "OpenGL error value", INT_MIN, INT_MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "gl_free", Some("rna_Image_gl_free"));
    brna.def_function_ui_description(func, "Free the image from OpenGL graphics memory");
    func = brna.def_function(srna, "filepath_from_user", Some("rna_Image_filepath_from_user"));
    brna.def_function_ui_description(func, "Return the absolute path to the filepath of an image frame specified by the image user");
    brna.def_pointer(func, "image_user", "ImageUser", "", "Image user of the image to get filepath for");
    parm = brna.def_string_file_path(func, "filepath", None, FILE_MAX, "File Path", "The resulting filepath from the image and its user");
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "buffers_free", Some("rna_Image_buffers_free"));
    brna.def_function_ui_description(func, "Free the image buffers from memory");
}
