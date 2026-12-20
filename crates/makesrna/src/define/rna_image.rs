// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_image.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_image_generated_type_items: &[EnumPropertyItem] = &[
    item(IMA_GENTYPE_BLANK, "BLANK", 0, "Blank", "Generate a blank image"),
    item(IMA_GENTYPE_GRID, "UV_GRID", 0, "UV Grid", "Generated grid to test UV mappings"),
    item(IMA_GENTYPE_GRID_COLOR, "COLOR_GRID", 0, "Color Grid", "Generated improved UV grid to test UV mappings"),
];

pub(crate) static image_source_items: &[EnumPropertyItem] = &[
    item(IMA_SRC_FILE, "FILE", 0, "Single Image", "Single image file"),
    item(IMA_SRC_SEQUENCE, "SEQUENCE", 0, "Image Sequence", "Multiple image files, as a sequence"),
    item(IMA_SRC_MOVIE, "MOVIE", 0, "Movie", "Movie file"),
    item(IMA_SRC_GENERATED, "GENERATED", 0, "Generated", "Generated image"),
    item(IMA_SRC_VIEWER, "VIEWER", 0, "Viewer", "Compositing node viewer"),
    item(IMA_SRC_TILED, "TILED", 0, "UDIM Tiles", "Tiled UDIM image texture"),
];

fn rna_def_imageuser(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ImageUser", None);
    brna.def_struct_ui_text(srna, "Image User", "Parameters defining how an Image data-block is used by another data-block");
    brna.def_struct_path_func(srna, Some("rna_ImageUser_path"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_auto_refresh", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IMA_ANIM_ALWAYS as i64);
    brna.def_property_ui_text(prop, "Auto Refresh", "Always refresh image on frame changes");
    brna.def_property_update(prop, 0, Some("rna_ImageUser_relations_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "frame_current", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("framenr"));
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Current Frame", "Current frame number in image sequence or movie");
    prop = brna.def_property(srna, "use_cyclic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cycl"), 0);
    brna.def_property_ui_text(prop, "Cyclic", "Cycle the images in the movie");
    brna.def_property_update(prop, 0, Some("rna_ImageUser_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "frame_duration", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("frames"));
    brna.def_property_range(prop, 0.0, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Frames", "Number of images of a movie to use");
    brna.def_property_update(prop, 0, Some("rna_ImageUser_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "frame_offset", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("offset"));
    brna.def_property_ui_text(prop, "Offset", "Offset the number of the frame to use in the animation");
    brna.def_property_update(prop, 0, Some("rna_ImageUser_update"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_TIME);
    brna.def_property_int_sdna(prop, None, Some("sfra"));
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Start Frame", "Global starting frame of the movie/sequence, assuming first picture has a #1");
    brna.def_property_update(prop, 0, Some("rna_ImageUser_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "multilayer_layer", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("layer"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Layer", "Layer in multilayer image");
    prop = brna.def_property(srna, "multilayer_pass", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("pass"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Pass", "Pass in multilayer image");
    prop = brna.def_property(srna, "multilayer_view", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("view"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "View", "View in multilayer image");
    prop = brna.def_property(srna, "tile", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("tile"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Tile", "Tile in tiled image");
    brna.define_lib_overridable(false);
}

fn rna_def_image_packed_files(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ImagePackedFile", None);
    brna.def_struct_sdna(srna, "ImagePackedFile");
    prop = brna.def_property(srna, "packed_file", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("packedfile"));
    brna.def_property_ui_text(prop, "Packed File", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("filepath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "view", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("view"));
    brna.def_property_ui_text(prop, "View Index", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "tile_number", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("tile_number"));
    brna.def_property_ui_text(prop, "Tile Number", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    api_image_packed_file(brna, srna);
}

fn rna_def_render_slot(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("RenderSlot", None);
    brna.def_struct_ui_text(srna, "Render Slot", "Parameters defining the render slot");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Name", "Render slot name");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    func = brna.def_function(srna, "clear", Some("rna_RenderSlot_clear"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Clear the render slot");
    parm = brna.def_pointer(func, "iuser", "ImageUser", "ImageUser", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_render_slots(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "RenderSlots");
    srna = brna.def_struct("RenderSlots", None);
    brna.def_struct_sdna(srna, "Image");
    brna.def_struct_ui_text(srna, "Render Layers", "Collection of render layers");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("render_slot"));
    brna.def_property_int_funcs(prop, Some("rna_render_slots_active_index_get"), Some("rna_render_slots_active_index_set"), Some("rna_render_slots_active_index_range"));
    brna.def_property_ui_text(prop, "Active", "Active render slot of the image");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RenderSlot");
    brna.def_property_pointer_funcs(prop, Some("rna_render_slots_active_get"), Some("rna_render_slots_active_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active", "Active render slot of the image");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    func = brna.def_function(srna, "new", Some("BKE_image_add_renderslot"));
    brna.def_function_ui_description(func, "Add a render slot to the image");
    parm = brna.def_string(func, "name", None, 0, "Name", "New name for the render slot");
    parm = brna.def_pointer(func, "result", "RenderSlot", "", "Newly created render layer");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
}

fn rna_def_udim_tile(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("UDIMTile", None);
    brna.def_struct_sdna(srna, "ImageTile");
    brna.def_struct_ui_text(srna, "UDIM Tile", "Properties of the UDIM tile");
    prop = brna.def_property(srna, "label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("label"));
    brna.def_property_ui_text(prop, "Label", "Tile label");
    brna.def_property_string_funcs(prop, Some("rna_UDIMTile_label_get"), Some("rna_UDIMTile_label_length"), None);
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "number", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("tile_number"));
    brna.def_property_ui_text(prop, "Number", "Number of the position that this tile covers");
    brna.def_property_int_funcs(prop, None, Some("rna_UDIMTile_tile_number_set"), None);
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    prop = brna.def_int_vector(srna, "size", 2, NO_INTS, 0, 0, "Size", "Width and height of the tile buffer in pixels, zero when image data cannot be loaded", 0, 0);
    brna.def_property_subtype(prop, PROP_PIXEL);
    brna.def_property_int_funcs(prop, Some("rna_UDIMTile_size_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "channels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_UDIMTile_channels_get"), None, None);
    brna.def_property_ui_text(prop, "Channels", "Number of channels in the tile pixels buffer");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "generated_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gen_type"));
    brna.def_property_enum_items(prop, rna_enum_image_generated_type_items);
    brna.def_property_ui_text(prop, "Generated Type", "Generated image type");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_UDIMTile_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "generated_width", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gen_x"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 1.0, 65536.0);
    brna.def_property_ui_text(prop, "Generated Width", "Generated image width");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_UDIMTile_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "generated_height", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gen_y"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 1.0, 65536.0);
    brna.def_property_ui_text(prop, "Generated Height", "Generated image height");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_UDIMTile_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_generated_float", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gen_flag"), IMA_GEN_FLOAT as i64);
    brna.def_property_ui_text(prop, "Float Buffer", "Generate floating-point buffer");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_UDIMTile_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "is_generated_tile", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gen_flag"), IMA_GEN_TILE as i64);
    brna.def_property_ui_text(prop, "Is Generated Tile", "Is this image tile generated");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "generated_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gen_color"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Color", "Fill color for the generated image");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_UDIMTile_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
}

fn rna_def_udim_tiles(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "UDIMTiles");
    srna = brna.def_struct("UDIMTiles", None);
    brna.def_struct_sdna(srna, "Image");
    brna.def_struct_ui_text(srna, "UDIM Tiles", "Collection of UDIM tiles");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_tile_index"));
    brna.def_property_int_funcs(prop, Some("rna_Image_active_tile_index_get"), Some("rna_Image_active_tile_index_set"), Some("rna_Image_active_tile_index_range"));
    brna.def_property_ui_text(prop, "Active Tile Index", "Active index in tiles array");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "UDIMTile");
    brna.def_property_pointer_funcs(prop, Some("rna_Image_active_tile_get"), Some("rna_Image_active_tile_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Active Image Tile", "Active Image Tile");
    func = brna.def_function(srna, "new", Some("rna_UDIMTile_new"));
    brna.def_function_ui_description(func, "Add a tile to the image");
    parm = brna.def_int(func, "tile_number", 1, 1, INT_MAX, "", "Number of the newly created tile", 1, 100);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "label", None, 0, "", "Optional label for the tile");
    parm = brna.def_pointer(func, "result", "UDIMTile", "", "Newly created image tile");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "get", Some("BKE_image_get_tile"));
    brna.def_function_ui_description(func, "Get a tile based on its tile number");
    parm = brna.def_int(func, "tile_number", 0, 0, INT_MAX, "", "Number of the tile", 0, 100);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "UDIMTile", "", "The tile");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_UDIMTile_remove"));
    brna.def_function_ui_description(func, "Remove an image tile");
    parm = brna.def_pointer(func, "tile", "UDIMTile", "", "Image tile to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_image(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_type_items: &[EnumPropertyItem] = &[
        item(IMA_TYPE_IMAGE, "IMAGE", 0, "Image", ""),
        item(IMA_TYPE_MULTILAYER, "MULTILAYER", 0, "Multilayer", ""),
        item(IMA_TYPE_UV_TEST, "UV_TEST", 0, "UV Test", ""),
        item(IMA_TYPE_R_RESULT, "RENDER_RESULT", 0, "Render Result", ""),
        item(IMA_TYPE_COMPOSITE, "COMPOSITING", 0, "Compositing", ""),
    ];
    static alpha_mode_items: &[EnumPropertyItem] = &[
        item(IMA_ALPHA_STRAIGHT, "STRAIGHT", 0, "Straight", "Store RGB and alpha channels separately with alpha acting as a mask, also known as unassociated alpha. Commonly used by image editing applications and file formats like PNG."),
        item(IMA_ALPHA_PREMUL, "PREMUL", 0, "Premultiplied", "Store RGB channels with alpha multiplied in, also known as associated alpha. The natural format for renders and used by file formats like OpenEXR."),
        item(IMA_ALPHA_CHANNEL_PACKED, "CHANNEL_PACKED", 0, "Channel Packed", "Different images are packed in the RGB and alpha channels, and they should not affect each other. Channel packing is commonly used by game engines to save memory."),
        item(IMA_ALPHA_IGNORE, "NONE", 0, "None", "Ignore alpha channel from the file and make image fully opaque"),
    ];
    srna = brna.def_struct("Image", Some("ID"));
    brna.def_struct_ui_text(srna, "Image", "Image data-block referencing an external or packed image");
    brna.def_struct_ui_icon(srna, ICON_IMAGE_DATA);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_string_sdna(prop, None, Some("filepath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "File Name", "Image/Movie file name");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_reload_update"));
    prop = brna.def_property(srna, "filepath_raw", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("filepath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "File Name", "Image/Movie file name (without data refreshing)");
    prop = brna.def_property(srna, "file_format", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_image_type_all_items);
    brna.def_property_enum_funcs(prop, Some("rna_Image_file_format_get"), Some("rna_Image_file_format_set"), None);
    brna.def_property_ui_text(prop, "File Format", "Format used for re-saving this file");
    prop = brna.def_property(srna, "source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, image_source_items);
    brna.def_property_translation_context(prop, Some("Image"));
    brna.def_property_enum_funcs(prop, None, Some("rna_Image_source_set"), Some("rna_Image_source_itemf"));
    brna.def_property_ui_text(prop, "Source", "Where the image comes from");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Type", "How to generate the image");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "packed_file", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "PackedFile");
    brna.def_property_pointer_sdna(prop, None, Some("packedfile"));
    brna.def_property_pointer_funcs(prop, Some("rna_Image_packed_file_get"), None, None, None);
    brna.def_property_ui_text(prop, "Packed File", "First packed file of the image");
    prop = brna.def_property(srna, "packed_files", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("packedfiles"), None);
    brna.def_property_struct_type(prop, "ImagePackedFile");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Packed Files", "Collection of packed images");
    prop = brna.def_property(srna, "use_view_as_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IMA_VIEW_AS_RENDER as i64);
    brna.def_property_ui_text(prop, "View as Render", "Apply render part of display transformation when displaying this image on the screen");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "use_deinterlace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IMA_DEINTERLACE as i64);
    brna.def_property_ui_text(prop, "Deinterlace", "Deinterlace movie file on load");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_reload_update"));
    prop = brna.def_property(srna, "use_multiview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IMA_USE_VIEWS as i64);
    brna.def_property_ui_text(prop, "Use Multi-View", "Use Multiple Views (when available)");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_views_format_update"));
    prop = brna.def_property(srna, "is_stereo_3d", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_funcs(prop, Some("rna_Image_is_stereo_3d_get"), None);
    brna.def_property_ui_text(prop, "Stereo 3D", "Image has left and right views");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_multiview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_funcs(prop, Some("rna_Image_is_multiview_get"), None);
    brna.def_property_ui_text(prop, "Multiple Views", "Image has more than one view");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_dirty", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_funcs(prop, Some("rna_Image_dirty_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Dirty", "Image has changed and is not saved");
    prop = brna.def_property(srna, "generated_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("gen_type"));
    brna.def_property_enum_items(prop, rna_enum_image_generated_type_items);
    brna.def_property_ui_text(prop, "Generated Type", "Generated image type");
    brna.def_property_enum_funcs(prop, Some("rna_Image_generated_type_get"), Some("rna_Image_generated_type_set"), None);
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "generated_width", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gen_x"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 1.0, 65536.0);
    brna.def_property_ui_text(prop, "Generated Width", "Generated image width");
    brna.def_property_int_funcs(prop, Some("rna_Image_generated_width_get"), Some("rna_Image_generated_width_set"), None);
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "generated_height", PROP_INT, PROP_PIXEL);
    brna.def_property_int_sdna(prop, None, Some("gen_y"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 1.0, 65536.0);
    brna.def_property_ui_text(prop, "Generated Height", "Generated image height");
    brna.def_property_int_funcs(prop, Some("rna_Image_generated_height_get"), Some("rna_Image_generated_height_set"), None);
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_generated_float", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("gen_flag"), IMA_GEN_FLOAT as i64);
    brna.def_property_ui_text(prop, "Float Buffer", "Generate floating-point buffer");
    brna.def_property_boolean_funcs(prop, Some("rna_Image_generated_float_get"), Some("rna_Image_generated_float_set"));
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "generated_color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_float_sdna(prop, None, Some("gen_color"));
    brna.def_property_array(prop, 4);
    brna.def_property_ui_text(prop, "Color", "Fill color for the generated image");
    brna.def_property_float_funcs(prop, Some("rna_Image_generated_color_get"), Some("rna_Image_generated_color_set"), None);
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_generated_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "display_aspect", PROP_FLOAT, PROP_XYZ);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_sdna(prop, None, Some("aspx"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, 0.1, FLT_MAX);
    brna.def_property_ui_range(prop, 0.1, 5000.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Display Aspect", "Display Aspect for this image, does not affect rendering");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "render_slots", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "RenderSlot");
    brna.def_property_collection_sdna(prop, None, Some("renderslots"), None);
    brna.def_property_ui_text(prop, "Render Slots", "Render slots of the image");
    rna_def_render_slots(brna, prop);
    prop = brna.def_property(srna, "tiles", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "UDIMTile");
    brna.def_property_collection_sdna(prop, None, Some("tiles"), None);
    brna.def_property_ui_text(prop, "Image Tiles", "Tiles of the image");
    rna_def_udim_tiles(brna, prop);
    prop = brna.def_property(srna, "has_data", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Image_has_data_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Data", "True if the image data is loaded into memory");
    prop = brna.def_property(srna, "depth", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Image_depth_get"), None, None);
    brna.def_property_ui_text(prop, "Depth", "Image bit depth");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_int_vector(srna, "size", 2, NO_INTS, 0, 0, "Size", "Width and height of the image buffer in pixels, zero when image data cannot be loaded", 0, 0);
    brna.def_property_subtype(prop, PROP_PIXEL);
    brna.def_property_int_funcs(prop, Some("rna_Image_size_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_float_vector(srna, "resolution", 2, NO_FLOATS, 0.0, 0.0, "Resolution", "X/Y pixels per meter, for the image buffer", 0.0, 0.0);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, Some("rna_Image_resolution_get"), Some("rna_Image_resolution_set"), None);
    prop = brna.def_property(srna, "frame_duration", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Image_frame_duration_get"), None, None);
    brna.def_property_ui_text(prop, "Duration", "Duration (in frames) of the image (1 when not a video/sequence)");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "pixels", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_multi_array(prop, 1, &[]);
    brna.def_property_ui_text(prop, "Pixels", "Image buffer pixels in floating-point values");
    brna.def_property_dynamic_array_funcs(prop, Some("rna_Image_pixels_get_length"));
    brna.def_property_float_funcs(prop, Some("rna_Image_pixels_get"), Some("rna_Image_pixels_set"), None);
    prop = brna.def_property(srna, "channels", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_funcs(prop, Some("rna_Image_channels_get"), None, None);
    brna.def_property_ui_text(prop, "Channels", "Number of channels in pixels buffer");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_float", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Image_is_float_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Float", "True if this image is stored in floating-point buffer");
    prop = brna.def_property(srna, "colorspace_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("colorspace_settings"));
    brna.def_property_struct_type(prop, "ColorManagedInputColorspaceSettings");
    brna.def_property_ui_text(prop, "Color Space Settings", "Input color space settings");
    prop = brna.def_property(srna, "alpha_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_enum_items(prop, alpha_mode_items);
    brna.def_property_ui_text(prop, "Alpha Mode", "Representation of alpha in the image file, to convert to and from when saving and loading the image");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_alpha_mode_update"));
    prop = brna.def_property(srna, "use_half_precision", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), IMA_HIGH_BITDEPTH as i64);
    brna.def_property_ui_text(prop, "Half Float Precision", "Use 16 bits per channel to lower the memory usage during rendering.\nNote: Not supported by Cycles");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_gpu_texture_update"));
    prop = brna.def_property(srna, "seam_margin", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Seam Margin", "Margin to take into account when fixing UV seams during painting. Higher number would improve seam-fixes for mipmaps, but decreases performance.");
    brna.def_property_ui_range(prop, 1.0, 100.0, 1.0, 1);
    prop = brna.def_property(srna, "views_format", PROP_ENUM, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_enum_sdna(prop, None, Some("views_format"));
    brna.def_property_enum_items(prop, rna_enum_views_format_items);
    brna.def_property_ui_text(prop, "Views Format", "Mode to load image views");
    brna.def_property_update(prop, NC_IMAGE | ND_DISPLAY, Some("rna_Image_views_format_update"));
    prop = brna.def_property(srna, "stereo_3d_format", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("stereo3d_format"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "Stereo3dFormat");
    brna.def_property_ui_text(prop, "Stereo 3D Format", "Settings for stereo 3d");
    api_image(brna, srna);
}

pub fn def_image(brna: &mut BlenderRna) {
    rna_def_render_slot(brna);
    rna_def_udim_tile(brna);
    rna_def_image(brna);
    rna_def_imageuser(brna);
    rna_def_image_packed_files(brna);
}
