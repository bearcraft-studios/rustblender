// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_collection.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_collection_color_items: &[EnumPropertyItem] = &[
    item(COLLECTION_COLOR_NONE, "NONE", ICON_X, "None", "Assign no color tag to the collection"),
    item(COLLECTION_COLOR_01, "COLOR_01", ICON_COLLECTION_COLOR_01, "Color 01", ""),
    item(COLLECTION_COLOR_02, "COLOR_02", ICON_COLLECTION_COLOR_02, "Color 02", ""),
    item(COLLECTION_COLOR_03, "COLOR_03", ICON_COLLECTION_COLOR_03, "Color 03", ""),
    item(COLLECTION_COLOR_04, "COLOR_04", ICON_COLLECTION_COLOR_04, "Color 04", ""),
    item(COLLECTION_COLOR_05, "COLOR_05", ICON_COLLECTION_COLOR_05, "Color 05", ""),
    item(COLLECTION_COLOR_06, "COLOR_06", ICON_COLLECTION_COLOR_06, "Color 06", ""),
    item(COLLECTION_COLOR_07, "COLOR_07", ICON_COLLECTION_COLOR_07, "Color 07", ""),
    item(COLLECTION_COLOR_08, "COLOR_08", ICON_COLLECTION_COLOR_08, "Color 08", ""),
];

fn rna_def_collection_objects(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "CollectionObjects");
    srna = brna.def_struct("CollectionObjects", None);
    brna.def_struct_sdna(srna, "Collection");
    brna.def_struct_ui_text(srna, "Collection Objects", "Collection of collection objects");
    func = brna.def_function(srna, "link", Some("rna_Collection_objects_link"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add this object to a collection");
    parm = brna.def_pointer(func, "object", "Object", "", "Object to add");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "unlink", Some("rna_Collection_objects_unlink"));
    brna.def_function_ui_description(func, "Remove this object from a collection");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "object", "Object", "", "Object to remove");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_collection_children(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "CollectionChildren");
    srna = brna.def_struct("CollectionChildren", None);
    brna.def_struct_sdna(srna, "Collection");
    brna.def_struct_ui_text(srna, "Collection Children", "Collection of child collections");
    func = brna.def_function(srna, "link", Some("rna_Collection_children_link"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add this collection as child of this collection");
    parm = brna.def_pointer(func, "child", "Collection", "", "Collection to add");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "unlink", Some("rna_Collection_children_unlink"));
    brna.def_function_ui_description(func, "Remove this child collection from a collection");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "child", "Collection", "", "Collection to remove");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_collection_exporters(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "CollectionExports");
    srna = brna.def_struct("CollectionExports", None);
    brna.def_struct_sdna(srna, "Collection");
    brna.def_struct_ui_text(srna, "Export Handlers", "Collection of export handlers");
    func = brna.def_function(srna, "new", Some("rna_CollectionExport_new"));
    brna.def_function_ui_description(func, "Add an export handler to the collection");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_enum(func, "type", rna_enum_dummy_DEFAULT_items, 0, "Type", "The type of export handler to add");
    brna.def_property_enum_funcs(parm, None, None, Some("rna_CollectionExport_type_itemf"));
    brna.def_parameter_flags(parm, PROP_ENUM_NO_CONTEXT, PARM_REQUIRED);
    brna.def_string(func, "name", None, 0, "Name", "Name of the new export handler");
    parm = brna.def_pointer(func, "exporter", "CollectionExport", "", "Newly created export handler");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_CollectionExport_remove"));
    brna.def_function_ui_description(func, "Remove an export handler from the collection");
    parm = brna.def_pointer(func, "exporter", "CollectionExport", "", "Export Handler to remove");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "move", Some("rna_CollectionExport_move"));
    brna.def_function_ui_description(func, "Move an export handler");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "from_index", -1, INT_MIN, INT_MAX, "From Index", "Index to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_index", -1, INT_MIN, INT_MAX, "To Index", "Target index", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_collection_light_linking(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static light_linking_state_items: &[EnumPropertyItem] = &[
        item(COLLECTION_LIGHT_LINKING_STATE_INCLUDE, "INCLUDE", ICON_OUTLINER_OB_LIGHT, "Include", ""),
        item(COLLECTION_LIGHT_LINKING_STATE_EXCLUDE, "EXCLUDE", ICON_LIGHT, "Exclude", ""),
    ];
    brna.define_lib_overridable(true);
    srna = brna.def_struct("CollectionLightLinking", None);
    brna.def_struct_sdna(srna, "CollectionLightLinking");
    brna.def_struct_ui_text(srna, "Collection Light Linking", "Light linking settings of objects and children collections of a collection");
    brna.def_struct_path_func(srna, Some("rna_CollectionLightLinking_path"));
    prop = brna.def_property(srna, "link_state", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, light_linking_state_items);
    brna.def_property_ui_text(prop, "Link State", "Light or shadow receiving state of the object or collection");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_CollectionLightLinking_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_collection_object(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CollectionObject", None);
    brna.def_struct_sdna(srna, "CollectionObject");
    brna.def_struct_ui_text(srna, "Collection Object", "Object of a collection with its collection related settings");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "sort_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("sort_index"));
    brna.def_property_ui_text(prop, "Sort Index", "Custom sort index of the object in the collection");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, Some("rna_Collection_sort_index_update"));
    prop = brna.def_property(srna, "parented_sort_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("parented_sort_index"));
    brna.def_property_ui_text(prop, "Sort Index Child", "Custom sort index when the object is shown under a parent of another object");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, Some("rna_Collection_sort_index_update"));
    prop = brna.def_property(srna, "light_linking", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "CollectionLightLinking");
    brna.def_property_ui_text(prop, "Light Linking", "Light linking settings of the collection");
    brna.define_lib_overridable(false);
}

fn rna_def_collection_child(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CollectionChild", None);
    brna.def_struct_sdna(srna, "CollectionChild");
    brna.def_struct_ui_text(srna, "Collection Child", "Child collection with its collection related settings");
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "sort_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("sort_index"));
    brna.def_property_ui_text(prop, "Sort Index", "Custom sort index of the collection in the parent collection");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, Some("rna_Collection_sort_index_update"));
    prop = brna.def_property(srna, "light_linking", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "CollectionLightLinking");
    brna.def_property_ui_text(prop, "Light Linking", "Light linking settings of the collection object");
    brna.define_lib_overridable(false);
}

fn rna_def_collection_importer_data(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CollectionImport", None);
    brna.def_struct_sdna(srna, "CollectionImport");
    brna.def_struct_ui_text(srna, "Collection Import Data", "Importer configured for the collection");
    prop = brna.def_property(srna, "archive_library", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("runtime->archive_library"));
    brna.def_property_struct_type(prop, "Library");
    brna.def_property_pointer_funcs(prop, Some("rna_CollectionImport_archive_library_get"), None, None, None);
    brna.def_property_ui_text(prop, "Imported Library", "Archive library owning all imported data from this collection importer (None if no data has been imported yet)");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_open", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IO_HANDLER_PANEL_OPEN as i64);
    brna.def_property_ui_text(prop, "Is Open", "Whether the panel is expanded or closed");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, None);
    prop = brna.def_property(srna, "import_properties", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "PropertyGroup");
    brna.def_property_ui_text(prop, "Import Properties", "Properties associated with the configured importer");
    brna.def_property_pointer_funcs(prop, Some("rna_CollectionImport_import_properties_get"), None, None, None);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_string_funcs(prop, Some("rna_CollectionImport_filepath_get"), Some("rna_CollectionImport_filepath_length"), Some("rna_CollectionImport_filepath_set"));
    brna.def_property_string_maxlength(prop, FILE_MAX);
    brna.def_property_ui_text(prop, "File Path", "The file path used for importing");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_editable_func(prop, Some("rna_CollectionImport_filepath_is_editable"));
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, None);
}

fn rna_def_collection_exporter_data(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CollectionExport", None);
    brna.def_struct_sdna(srna, "CollectionExport");
    brna.def_struct_ui_text(srna, "Collection Export Data", "Exporter configured for the collection");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_struct_ui_text(srna, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, None, None, Some("rna_CollectionExport_name_set"));
    prop = brna.def_property(srna, "is_open", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IO_HANDLER_PANEL_OPEN as i64);
    brna.def_property_ui_text(prop, "Is Open", "Whether the panel is expanded or closed");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, None);
    prop = brna.def_property(srna, "export_properties", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "PropertyGroup");
    brna.def_property_ui_text(prop, "Export Properties", "Properties associated with the configured exporter");
    brna.def_property_pointer_funcs(prop, Some("rna_CollectionExport_export_properties_get"), None, None, None);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_string_funcs(prop, Some("rna_CollectionExport_filepath_get"), Some("rna_CollectionExport_filepath_length"), Some("rna_CollectionExport_filepath_set"));
    brna.def_property_string_maxlength(prop, FILE_MAX);
    brna.def_property_ui_text(prop, "File Path", "The file path used for exporting");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_SPACE_PROPERTIES, None);
}

pub fn def_collections(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Collection", Some("ID"));
    brna.def_struct_ui_text(srna, "Collection", "Collection of Object data-blocks");
    brna.def_struct_ui_icon(srna, ICON_GROUP);
    brna.def_struct_clear_flag(srna, STRUCT_ID_REFCOUNT);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "instance_offset", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_ui_text(prop, "Instance Offset", "Offset from the origin to use when instancing");
    brna.def_property_ui_range(prop, -10000.0, 10000.0, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Collection_instance_offset_update"));
    prop = brna.def_property(srna, "objects", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_override_funcs(prop, None, None, Some("rna_Collection_objects_override_apply"));
    brna.def_property_ui_text(prop, "Objects", "Objects that are directly in this collection");
    brna.def_property_collection_funcs(prop, Some("rna_Collection_objects_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_Collection_objects_get"), None, None, None, None);
    rna_def_collection_objects(brna, prop);
    prop = brna.def_property(srna, "all_objects", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_ui_text(prop, "All Objects", "Objects that are in this collection and its child collections");
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_collection_funcs(prop, Some("rna_Collection_all_objects_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_Collection_all_objects_get"), None, None, None, None);
    prop = brna.def_property(srna, "children", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_override_funcs(prop, None, None, Some("rna_Collection_children_override_apply"));
    brna.def_property_ui_text(prop, "Children", "Collections that are immediate children of this collection");
    brna.def_property_collection_funcs(prop, Some("rna_Collection_children_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_Collection_children_get"), None, None, None, None);
    rna_def_collection_children(brna, prop);
    prop = brna.def_property(srna, "collection_objects", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "CollectionObject");
    brna.def_property_collection_sdna(prop, None, Some("gobject"), None);
    brna.def_property_ui_text(prop, "Collection Objects", "Objects of the collection with their parent-collection-specific settings");
    prop = brna.def_property(srna, "collection_children", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "CollectionChild");
    brna.def_property_collection_sdna(prop, None, Some("children"), None);
    brna.def_property_ui_text(prop, "Collection Children", "Children collections with their parent-collection-specific settings");
    prop = brna.def_property(srna, "importer", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "CollectionImport");
    brna.def_property_ui_text(prop, "Collection Import Handler", "Import Handler configured for the collection");
    prop = brna.def_property(srna, "exporters", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "CollectionExport");
    brna.def_property_collection_sdna(prop, None, Some("exporters"), None);
    brna.def_property_ui_text(prop, "Collection Export Handlers", "Export Handlers configured for the collection");
    rna_def_collection_exporters(brna, prop);
    prop = brna.def_property(srna, "active_exporter_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Collection Exporter Index", "Active index in the exporters list");
    prop = brna.def_property(srna, "hide_select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), COLLECTION_HIDE_SELECT as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Collection_hide_select_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_icon(prop, ICON_RESTRICT_SELECT_OFF, -1);
    brna.def_property_ui_text(prop, "Disable Selection", "Disable selection in viewport");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER_CONTENT, Some("rna_Collection_flag_update"));
    prop = brna.def_property(srna, "hide_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), COLLECTION_HIDE_VIEWPORT as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Collection_hide_viewport_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_OFF, -1);
    brna.def_property_ui_text(prop, "Disable in Viewports", "Globally disable in viewports");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER_CONTENT, Some("rna_Collection_flag_update"));
    prop = brna.def_property(srna, "hide_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), COLLECTION_HIDE_RENDER as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Collection_hide_render_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_icon(prop, ICON_RESTRICT_RENDER_OFF, -1);
    brna.def_property_ui_text(prop, "Disable in Renders", "Globally disable in renders");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER_CONTENT, Some("rna_Collection_flag_update"));
    static rna_collection_lineart_usage: &[EnumPropertyItem] = &[
        item(COLLECTION_LRT_INCLUDE, "INCLUDE", 0, "Include", "Generate feature lines for this collection"),
        item(COLLECTION_LRT_OCCLUSION_ONLY, "OCCLUSION_ONLY", 0, "Occlusion Only", "Only use the collection to produce occlusion"),
        item(COLLECTION_LRT_EXCLUDE, "EXCLUDE", 0, "Exclude", "Don't use this collection in Line Art"),
        item(COLLECTION_LRT_INTERSECTION_ONLY, "INTERSECTION_ONLY", 0, "Intersection Only", "Only generate intersection lines for this collection"),
        item(COLLECTION_LRT_NO_INTERSECTION, "NO_INTERSECTION", 0, "No Intersection", "Include this collection but do not generate intersection lines"),
        item(COLLECTION_LRT_FORCE_INTERSECTION, "FORCE_INTERSECTION", 0, "Force Intersection", "Generate intersection lines even with objects that disabled intersection"),
    ];
    prop = brna.def_property(srna, "lineart_usage", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_collection_lineart_usage);
    brna.def_property_ui_text(prop, "Usage", "How to use this collection in Line Art calculation");
    brna.def_property_update(prop, NC_SCENE, None);
    prop = brna.def_property(srna, "lineart_use_intersection_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("lineart_flags"), 1);
    brna.def_property_ui_text(prop, "Use Intersection Masks", "Use custom intersection mask for faces in this collection");
    brna.def_property_update(prop, NC_SCENE, None);
    prop = brna.def_property(srna, "lineart_intersection_mask", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("lineart_intersection_mask"), 1 << 0, 8);
    brna.def_property_ui_text(prop, "Masks", "Intersection generated by this collection will have this mask value");
    brna.def_property_update(prop, NC_SCENE, None);
    prop = brna.def_property(srna, "lineart_intersection_priority", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Intersection Priority", "The intersection line will be included into the object with the higher intersection priority value");
    brna.def_property_update(prop, NC_SCENE, None);
    prop = brna.def_property(srna, "use_lineart_intersection_priority", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_default(prop, false);
    brna.def_property_boolean_sdna(prop, None, Some("lineart_flags"), COLLECTION_LRT_USE_INTERSECTION_PRIORITY as i64);
    brna.def_property_ui_text(prop, "Use Intersection Priority", "Assign intersection priority value for this collection");
    brna.def_property_update(prop, NC_SCENE, None);
    prop = brna.def_property(srna, "color_tag", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("color_tag"));
    brna.def_property_enum_funcs(prop, Some("rna_Collection_color_tag_get"), Some("rna_Collection_color_tag_set"), None);
    brna.def_property_enum_items(prop, rna_enum_collection_color_items);
    brna.def_property_ui_text(prop, "Collection Color", "Color tag for a collection");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER_CONTENT, Some("rna_Collection_color_tag_update"));
    brna.define_lib_overridable(false);
    rna_def_collection_light_linking(brna);
    rna_def_collection_object(brna);
    rna_def_collection_child(brna);
    rna_def_collection_importer_data(brna);
    rna_def_collection_exporter_data(brna);
}
