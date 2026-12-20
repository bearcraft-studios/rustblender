// SPDX-FileCopyrightText: 2016 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_cachefile.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_velocity_unit_items: &[EnumPropertyItem] = &[
    item(CACHEFILE_VELOCITY_UNIT_SECOND, "SECOND", 0, "Second", ""),
    item(CACHEFILE_VELOCITY_UNIT_FRAME, "FRAME", 0, "Frame", ""),
];

fn rna_def_alembic_object_path(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("CacheObjectPath", None);
    brna.def_struct_sdna(srna, "CacheObjectPath");
    brna.def_struct_ui_text(srna, "Object Path", "Path of an object inside of an Alembic archive");
    brna.def_struct_ui_icon(srna, ICON_NONE);
    brna.define_lib_overridable(true);
    let mut prop: PropId = brna.def_property(srna, "path", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Path", "Object path");
    brna.def_property_translation_context(prop, Some("File browser"));
    brna.def_struct_name_property(srna, prop);
    brna.define_lib_overridable(false);
}

fn rna_def_cachefile_object_paths(brna: &mut BlenderRna, cprop: PropId) {
    brna.def_property_srna(cprop, "CacheObjectPaths");
    let mut srna: StructId = brna.def_struct("CacheObjectPaths", None);
    brna.def_struct_sdna(srna, "CacheFile");
    brna.def_struct_ui_text(srna, "Object Paths", "Collection of object paths");
}

fn rna_def_cachefile_layer(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("CacheFileLayer", None);
    brna.def_struct_sdna(srna, "CacheFileLayer");
    brna.def_struct_ui_text(srna, "Cache Layer", "Layer of the cache, used to load or override data from the first the first layer");
    let mut prop: PropId = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "File Path", "Path to the archive");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, 0, Some("rna_CacheFileLayer_update"));
    prop = brna.def_property(srna, "hide_layer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), CACHEFILE_LAYER_HIDDEN as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_CacheFileLayer_hidden_flag_set"));
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    brna.def_property_ui_text(prop, "Hide Layer", "Do not load data from this layer");
    brna.def_property_update(prop, 0, Some("rna_CacheFileLayer_update"));
}

fn rna_def_cachefile_layers(brna: &mut BlenderRna, cprop: PropId) {
    brna.def_property_srna(cprop, "CacheFileLayers");
    let mut srna: StructId = brna.def_struct("CacheFileLayers", None);
    brna.def_struct_sdna(srna, "CacheFile");
    brna.def_struct_ui_text(srna, "Cache Layers", "Collection of cache layers");
    let mut prop: PropId = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CacheFileLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_CacheFile_active_layer_get"), Some("rna_CacheFile_active_layer_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Layer", "Active layer of the CacheFile");
    let mut func: FuncId = brna.def_function(srna, "new", Some("rna_CacheFile_layer_new"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Add a new layer");
    let mut parm: PropId = brna.def_string(func, "filepath", Some("File Path"), 0, "", "File path to the archive used as a layer");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "layer", "CacheFileLayer", "", "Newly created layer");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_CacheFile_layer_remove"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Remove an existing layer from the cache file");
    parm = brna.def_pointer(func, "layer", "CacheFileLayer", "", "Layer to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_cachefile(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("CacheFile", Some("ID"));
    brna.def_struct_sdna(srna, "CacheFile");
    brna.def_struct_ui_text(srna, "CacheFile", "");
    brna.def_struct_ui_icon(srna, ICON_FILE);
    brna.define_lib_overridable(true);
    let mut prop: PropId = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "File Path", "Path to external displacements file");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    prop = brna.def_property(srna, "is_sequence", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Sequence", "Whether the cache is separated in a series of files");
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    prop = brna.def_property(srna, "override_frame", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Override Frame", "Whether to use a custom frame for looking up data in the cache file, instead of using the current scene frame");
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    prop = brna.def_property(srna, "frame", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("frame"));
    brna.def_property_range(prop, -1048574.0, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Frame", "The time to use for looking up the data in the cache file, or to determine which file to use in a file sequence");
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    prop = brna.def_property(srna, "frame_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("frame_offset"));
    brna.def_property_range(prop, -1048574.0, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Frame Offset", "Subtracted from the current frame to use for looking up the data in the cache file, or to determine which file to use in a file sequence");
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    prop = brna.def_property(srna, "forward_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("forward_axis"));
    brna.def_property_enum_items(prop, rna_enum_object_axis_items);
    brna.def_property_ui_text(prop, "Forward", "");
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    prop = brna.def_property(srna, "up_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("up_axis"));
    brna.def_property_enum_items(prop, rna_enum_object_axis_items);
    brna.def_property_ui_text(prop, "Up", "");
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_range(prop, 0.0001, 1000.0);
    brna.def_property_ui_text(prop, "Scale", "Value by which to enlarge or shrink the object with respect to the world's origin (only applicable through a Transform Cache constraint)");
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    prop = brna.def_property(srna, "object_paths", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("object_paths"), None);
    brna.def_property_collection_funcs(prop, Some("rna_CacheFile_object_paths_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "CacheObjectPath");
    brna.def_property_srna(prop, "CacheObjectPaths");
    brna.def_property_ui_text(prop, "Object Paths", "Paths of the objects inside the Alembic archive");
    prop = brna.def_property(srna, "velocity_name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Velocity Attribute", "Name of the Alembic attribute used for generating motion blur data");
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "velocity_unit", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("velocity_unit"));
    brna.def_property_enum_items(prop, rna_enum_velocity_unit_items);
    brna.def_property_ui_text(prop, "Velocity Unit", "Define how the velocity vectors are interpreted with regard to time, 'frame' means the delta time is 1 frame, 'second' means the delta time is 1 / FPS");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, 0, Some("rna_CacheFile_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "layers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("layers"), None);
    brna.def_property_struct_type(prop, "CacheFileLayer");
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Cache Layers", "Layers of the cache");
    rna_def_cachefile_layers(brna, prop);
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_sdna(prop, None, Some("active_layer"));
    brna.def_property_int_funcs(prop, Some("rna_CacheFile_active_layer_index_get"), Some("rna_CacheFile_active_layer_index_set"), Some("rna_CacheFile_active_layer_index_range"));
    brna.define_lib_overridable(false);
    rna_def_cachefile_object_paths(brna, prop);
    rna_def_animdata_common(brna, srna);
}

pub fn def_cachefile(brna: &mut BlenderRna) {
    rna_def_cachefile(brna);
    rna_def_alembic_object_path(brna);
    rna_def_cachefile_layer(brna);
}
