// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_blendfile_import.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_blendfile_import_library(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BlendImportContextLibrary", None);
    brna.def_struct_ui_text(srna, "BlendFile Import Context Library", "Library (blend-file) reference in a BlendImportContext data. Currently only exposed as read-only data for the pre/post blend-import handlers");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_BlendImportContextLibrary_filepath_get"), Some("rna_BlendImportContextLibrary_filepath_len"), None);
    brna.define_verify_sdna(true);
}

fn def_blendfile_import_libraries(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    brna.def_property_srna(cprop, "BlendImportContextLibraries");
    srna = brna.def_struct("BlendImportContextLibraries", None);
    brna.def_struct_ui_text(srna, "Blendfile Import Context Libraries", "Collection of source libraries, i.e. blendfile paths");
}

fn rna_def_blendfile_import_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BlendImportContextItem", None);
    brna.def_struct_ui_text(srna, "Blendfile Import Context Item", "An item (representing a data-block) in a BlendImportContext data. Currently only exposed as read-only data for the pre/post linking handlers");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "ID Name", "ID name of the item");
    brna.def_property_string_funcs(prop, Some("rna_BlendImportContextItem_name_get"), Some("rna_BlendImportContextItem_name_len"), None);
    prop = brna.def_property(srna, "id_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_id_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "ID Type", "ID type of the item");
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_enum_funcs(prop, Some("rna_BlendImportContextItem_id_type_get"), None, None);
    prop = brna.def_property(srna, "source_libraries", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BlendImportContextLibrary");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Source Libraries", "List of libraries to search and import that ID from. The ID will be imported from the first file in that list that contains it");
    brna.def_property_collection_funcs(prop, Some("rna_BlendImportContextItem_libraries_begin"), Some("rna_BlendImportContextItem_libraries_next"), Some("rna_BlendImportContextItem_libraries_end"), Some("rna_BlendImportContextItem_libraries_get"), Some("rna_BlendImportContextItem_libraries_len"), None, None, None);
    def_blendfile_import_libraries(brna, prop);
    static blend_import_item_append_action_items: &[EnumPropertyItem] = &[
        item(LINK_APPEND_ACT_UNSET, "UNSET", 0, "", "Not yet defined"),
        item(LINK_APPEND_ACT_KEEP_LINKED, "KEEP_LINKED", 0, "", "ID has been kept linked"),
        item(LINK_APPEND_ACT_REUSE_LOCAL, "REUSE_LOCAL", 0, "", "An existing matching local ID has been re-used"),
        item(LINK_APPEND_ACT_MAKE_LOCAL, "MAKE_LOCAL", 0, "", "The newly linked ID has been made local"),
        item(LINK_APPEND_ACT_COPY_LOCAL, "COPY_LOCAL", 0, "", "The linked ID had other unrelated usages, so it has been duplicated into a local copy"),
    ];
    prop = brna.def_property(srna, "append_action", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, blend_import_item_append_action_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Append Action", "How this item has been handled by the append operation. Only set if the data has been appended");
    brna.def_property_enum_funcs(prop, Some("rna_BlendImportContextItem_append_action_get"), None, None);
    static blend_import_item_import_info_items: &[EnumPropertyItem] = &[
        item(LINK_APPEND_TAG_INDIRECT, "INDIRECT_USAGE", 0, "", "That item was added for an indirectly imported ID, as a dependency of another data-block"),
        item(LINK_APPEND_TAG_LIBOVERRIDE_DEPENDENCY, "LIBOVERRIDE_DEPENDENCY", 0, "", "That item represents an ID also used as liboverride dependency (either directly, as a liboverride reference, or indirectly, as data used by a liboverride reference). It should never be directly made local. Mutually exclusive with `LIBOVERRIDE_DEPENDENCY_ONLY`"),
        item(LINK_APPEND_TAG_LIBOVERRIDE_DEPENDENCY_ONLY, "LIBOVERRIDE_DEPENDENCY_ONLY", 0, "", "That item represents an ID only used as liboverride dependency (either directly or indirectly, see `LIBOVERRIDE_DEPENDENCY` for precisions). It should not be considered during the 'make local' (append) process, and remain purely linked data. Mutually exclusive with `LIBOVERRIDE_DEPENDENCY`"),
    ];
    prop = brna.def_property(srna, "import_info", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, blend_import_item_import_info_items);
    brna.def_property_ui_text(prop, "Import Info", "Various status info about an item after it has been imported");
    brna.def_property_enum_funcs(prop, Some("rna_BlendImportContextItem_import_info_get"), None, None);
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Imported ID", "The imported ID. None until it has been linked or appended. May be the same as ``reusable_local_id`` when appended");
    brna.def_property_pointer_funcs(prop, Some("rna_BlendImportContextItem_id_get"), None, None, None);
    prop = brna.def_property(srna, "source_library", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Library");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Source Library", "Library ID representing the blendfile from which the ID was imported. None until the ID has been linked or appended");
    brna.def_property_pointer_funcs(prop, Some("rna_BlendImportContextItem_source_library_get"), None, None, None);
    prop = brna.def_property(srna, "library_override_id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Library Overridden ID", "The library override of the linked ID. None until it has been created");
    brna.def_property_pointer_funcs(prop, Some("rna_BlendImportContextItem_library_override_id_get"), None, None, None);
    prop = brna.def_property(srna, "reusable_local_id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Reusable Local ID", "The already existing local ID that may be reused in append & reuse case. None until it has been found");
    brna.def_property_pointer_funcs(prop, Some("rna_BlendImportContextItem_reusable_local_id_get"), None, None, None);
    brna.define_verify_sdna(true);
}

fn rna_def_blendfile_import_items(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    brna.def_property_srna(cprop, "BlendImportContextItems");
    srna = brna.def_struct("BlendImportContextItems", None);
    brna.def_struct_ui_text(srna, "Blendfile Import Context Items", "Collection of blendfile import context items");
}

fn rna_def_blendfile_import_context(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BlendImportContext", None);
    brna.def_struct_ui_text(srna, "Blendfile Import Context", "Contextual data for a blendfile library/linked-data related operation. Currently only exposed as read-only data for the pre/post blendimport handlers");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "import_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BlendImportContextItem");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_collection_funcs(prop, Some("rna_BlendImportContext_import_items_begin"), Some("rna_BlendImportContext_import_items_next"), Some("rna_BlendImportContext_import_items_end"), Some("rna_BlendImportContext_import_items_get"), Some("rna_BlendImportContext_import_items_len"), None, None, None);
    rna_def_blendfile_import_items(brna, prop);
    static blend_import_options_items: &[EnumPropertyItem] = &[
        item(FILE_LINK, "LINK", 0, "", "Only link data, instead of appending it"),
        item(FILE_RELPATH, "MAKE_PATHS_RELATIVE", 0, "", "Make paths of used library blendfiles relative to current blendfile"),
        item(BLO_LIBLINK_USE_PLACEHOLDERS, "USE_PLACEHOLDERS", 0, "", "Generate a placeholder (empty ID) if not found in any library files"),
        item(BLO_LIBLINK_FORCE_INDIRECT, "FORCE_INDIRECT", 0, "", "Force loaded ID to be tagged as indirectly linked (used in reload context only)"),
        item(BLO_LIBLINK_APPEND_SET_FAKEUSER, "APPEND_SET_FAKEUSER", 0, "", "Set fake user on appended IDs"),
        item(BLO_LIBLINK_APPEND_RECURSIVE, "APPEND_RECURSIVE", 0, "", "Append (make local) also indirect dependencies of appended IDs coming from other libraries. NOTE: All IDs (including indirectly linked ones) coming from the same initial library are always made local"),
        item(BLO_LIBLINK_APPEND_LOCAL_ID_REUSE, "APPEND_LOCAL_ID_REUSE", 0, "", "Try to re-use previously appended matching IDs when appending them again, instead of creating local duplicates"),
        item(BLO_LIBLINK_APPEND_ASSET_DATA_CLEAR, "APPEND_ASSET_DATA_CLEAR", 0, "", "Clear the asset data on append (it is always kept for linked data)"),
        item(FILE_AUTOSELECT, "SELECT_OBJECTS", 0, "", "Automatically select imported objects"),
        item(FILE_ACTIVE_COLLECTION, "USE_ACTIVE_COLLECTION", 0, "", "Use the active Collection of the current View Layer to instantiate imported collections and objects"),
        item(BLO_LIBLINK_OBDATA_INSTANCE, "OBDATA_INSTANCE", 0, "", "Instantiate object data IDs (i.e. create objects for them if needed)"),
        item(BLO_LIBLINK_COLLECTION_INSTANCE, "COLLECTION_INSTANCE", 0, "", "Instantiate collections as empties, instead of linking them into the current view layer"),
    ];
    prop = brna.def_property(srna, "options", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, blend_import_options_items);
    brna.def_property_enum_funcs(prop, Some("rna_BlendImportContext_options_get"), None, None);
    brna.def_property_ui_text(prop, "", "Options for this blendfile import operation");
    static blend_import_process_stage_items: &[EnumPropertyItem] = &[
        item(BlendfileLinkAppendContext::ProcessStage::Init, "INIT", 0, "", "Blendfile import context has been initialized and filled with a list of items to import, no data has been linked or appended yet"),
        item(BlendfileLinkAppendContext::ProcessStage::Done, "DONE", 0, "", "All data has been imported and is available in the list of \"import_items\""),
    ];
    prop = brna.def_property(srna, "process_stage", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, blend_import_process_stage_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "", "Current stage of the import process");
    brna.def_property_enum_funcs(prop, Some("rna_BlendImportContext_process_stage_get"), None, None);
    brna.define_verify_sdna(true);
}

pub fn def_blendfile_import(brna: &mut BlenderRna) {
    rna_def_blendfile_import_library(brna);
    rna_def_blendfile_import_item(brna);
    rna_def_blendfile_import_context(brna);
}
