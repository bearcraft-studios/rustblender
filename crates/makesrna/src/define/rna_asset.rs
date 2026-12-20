// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_asset.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_asset_library_type_items: &[EnumPropertyItem] = &[
    item(ASSET_LIBRARY_ALL, "ALL", 0, "All Libraries", "Show assets from all of the listed asset libraries"),
    item(ASSET_LIBRARY_LOCAL, "LOCAL", 0, "Current File", "Show the assets currently available in this Blender session"),
    item(ASSET_LIBRARY_ESSENTIALS, "ESSENTIALS", 0, "Essentials", "Show basic building blocks and utilities coming with Blender"),
    item(ASSET_LIBRARY_ONLINE_ESSENTIALS, "ONLINE_ESSENTIALS", 0, "Online Essentials", "Show additional building blocks and utilities available online"),
    item(ASSET_LIBRARY_CUSTOM, "CUSTOM", 0, "Custom", "Show assets from the asset libraries configured in the Preferences"),
];

pub static rna_enum_asset_import_method_items: &[EnumPropertyItem] = &[
    item(ASSET_IMPORT_LINK, "LINK", ICON_LINK_BLEND, "Link", "Import the assets as linked data-block"),
    item(ASSET_IMPORT_APPEND, "APPEND", ICON_APPEND_BLEND, "Append", "Import the assets as copied data-block, with no link to the original asset data-block"),
    item(ASSET_IMPORT_APPEND_REUSE, "APPEND_REUSE", ICON_APPEND_BLEND, "Append (Reuse Data)", "Import the assets as copied data-block while avoiding multiple copies of nested, typically heavy data. For example the textures of a material asset, or the mesh of an object asset, don't have to be copied every time this asset is imported. The instances of the asset share the data instead."),
    item(ASSET_IMPORT_PACK, "PACK", ICON_PACKAGE, "Pack", "Import the asset as linked data-block, and pack it in the current file (ensures that it remains unchanged in case the library data is modified, is not available anymore, etc.)"),
];

fn rna_def_asset_tag(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AssetTag", None);
    brna.def_struct_path_func(srna, Some("rna_AssetTag_path"));
    brna.def_struct_ui_text(srna, "Asset Tag", "User defined tag (name token)");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_editable_func(prop, Some("rna_AssetTag_editable"));
    brna.def_property_string_maxlength(prop, MAX_NAME);
    brna.def_property_ui_text(prop, "Name", "The identifier that makes up this tag");
    brna.def_struct_name_property(srna, prop);
}

fn rna_def_asset_tags_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "AssetTags");
    srna = brna.def_struct("AssetTags", None);
    brna.def_struct_sdna(srna, "AssetMetaData");
    brna.def_struct_ui_text(srna, "Asset Tags", "Collection of custom asset tags");
    func = brna.def_function(srna, "new", Some("rna_AssetMetaData_tag_new"));
    brna.def_function_ui_description(func, "Add a new tag to this asset");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "skip_if_exists", false, "Skip if Exists", "Do not add a new tag if one of the same type already exists");
    parm = brna.def_pointer(func, "tag", "AssetTag", "", "New tag");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_AssetMetaData_tag_remove"));
    brna.def_function_ui_description(func, "Remove an existing tag from this asset");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "tag", "AssetTag", "", "Removed tag");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_asset_data(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AssetMetaData", None);
    brna.def_struct_path_func(srna, Some("rna_AssetMetaData_path"));
    brna.def_struct_ui_text(srna, "Asset Data", "Additional data stored for an asset data-block");
    brna.def_struct_idprops_func(srna, Some("rna_AssetMetaData_idprops"));
    brna.def_struct_flag(srna, STRUCT_NO_DATABLOCK_IDPROPERTIES);
    prop = brna.def_property(srna, "author", PROP_STRING, PROP_NONE);
    brna.def_property_editable_func(prop, Some("rna_AssetMetaData_editable"));
    brna.def_property_string_funcs(prop, Some("rna_AssetMetaData_author_get"), Some("rna_AssetMetaData_author_length"), Some("rna_AssetMetaData_author_set"));
    brna.def_property_ui_text(prop, "Author", "Name of the creator of the asset");
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_editable_func(prop, Some("rna_AssetMetaData_editable"));
    brna.def_property_string_funcs(prop, Some("rna_AssetMetaData_description_get"), Some("rna_AssetMetaData_description_length"), Some("rna_AssetMetaData_description_set"));
    brna.def_property_ui_text(prop, "Description", "A description of the asset to be displayed for the user");
    prop = brna.def_property(srna, "copyright", PROP_STRING, PROP_NONE);
    brna.def_property_editable_func(prop, Some("rna_AssetMetaData_editable"));
    brna.def_property_string_funcs(prop, Some("rna_AssetMetaData_copyright_get"), Some("rna_AssetMetaData_copyright_length"), Some("rna_AssetMetaData_copyright_set"));
    brna.def_property_ui_text(prop, "Copyright", "Copyright notice for this asset. An empty copyright notice does not necessarily indicate that this is copyright-free. Contact the author if any clarification is needed.");
    prop = brna.def_property(srna, "license", PROP_STRING, PROP_NONE);
    brna.def_property_editable_func(prop, Some("rna_AssetMetaData_editable"));
    brna.def_property_string_funcs(prop, Some("rna_AssetMetaData_license_get"), Some("rna_AssetMetaData_license_length"), Some("rna_AssetMetaData_license_set"));
    brna.def_property_ui_text(prop, "License", "The type of license this asset is distributed under. An empty license name does not necessarily indicate that this is free of licensing terms. Contact the author if any clarification is needed.");
    prop = brna.def_property(srna, "tags", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "AssetTag");
    brna.def_property_editable_func(prop, Some("rna_AssetMetaData_editable"));
    brna.def_property_ui_text(prop, "Tags", "Custom tags (name tokens) for the asset, used for filtering and general asset management");
    rna_def_asset_tags_api(brna, prop);
    prop = brna.def_property(srna, "active_tag", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, None, None, Some("rna_AssetMetaData_active_tag_range"));
    brna.def_property_ui_text(prop, "Active Tag", "Index of the tag set for editing");
    prop = brna.def_property(srna, "catalog_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_AssetMetaData_catalog_id_get"), Some("rna_AssetMetaData_catalog_id_length"), Some("rna_AssetMetaData_catalog_id_set"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_AssetMetaData_catalog_id_update"));
    brna.def_property_ui_text(prop, "Catalog UUID", "Identifier for the asset's catalog, used by Blender to look up the asset's catalog path. Must be a UUID according to RFC4122.");
    prop = brna.def_property(srna, "catalog_simple_name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Catalog Simple Name", "Simple name of the asset's catalog, for debugging and data recovery purposes");
    prop = brna.def_property(srna, "use_preferred_import_method", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ASSETDATA_USE_OWN_IMPORT_METHOD as i64);
    brna.def_property_editable_func(prop, Some("rna_AssetMetaData_editable"));
    brna.def_property_ui_text(prop, "Use Preferred Import Method", "When \"Follow Asset or Preferences\" is selected for the import method in the Asset Browser, use the preferred import method of this asset");
    prop = brna.def_property(srna, "preferred_import_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_asset_import_method_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_AssetMetaData_preferred_import_method_itemf"));
    brna.def_property_enum_default_func(prop, Some("rna_AssetMetaData_preferred_import_method_default"));
    brna.def_property_editable_func(prop, Some("rna_AssetMetaData_editable"));
    brna.def_property_ui_text(prop, "Default Import Method", "");
}

fn rna_def_asset_representation(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AssetRepresentation", None);
    brna.def_struct_ui_text(srna, "Asset Representation", "Information about an entity that makes it possible for the asset system to deal with the entity as asset");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_FILENAME);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_AssetRepresentation_name_get"), Some("rna_AssetRepresentation_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "owner_asset_library", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "AssetLibrary");
    brna.def_property_pointer_funcs(prop, Some("rna_AssetRepresentation_owner_asset_library_get"), None, None, None);
    brna.def_property_ui_text(prop, "Owner Asset Library", "The asset library containing this asset");
    prop = brna.def_property(srna, "metadata", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "AssetMetaData");
    brna.def_property_pointer_funcs(prop, Some("rna_AssetRepresentation_metadata_get"), None, None, None);
    brna.def_property_ui_text(prop, "Asset Metadata", "Additional information about the asset");
    prop = brna.def_property(srna, "id_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_id_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_AssetRepresentation_id_type_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Data-block Type", "The type of the data-block, if the asset represents one ('NONE' otherwise)");
    brna.def_property_translation_context(prop, Some("ID"));
    prop = brna.def_property(srna, "local_id", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_pointer_funcs(prop, Some("rna_AssetRepresentation_local_id_get"), None, None, None);
    brna.def_property_ui_text(prop, "", "The local data-block this asset represents; only valid if that is a data-block in this file");
    prop = brna.def_property(srna, "full_library_path", PROP_STRING, PROP_FILENAME);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_AssetRepresentation_full_library_path_get"), Some("rna_AssetRepresentation_full_library_path_length"), None);
    brna.def_property_ui_text(prop, "Full Library Path", "Absolute path to the .blend file containing this asset");
    prop = brna.def_property(srna, "full_path", PROP_STRING, PROP_FILENAME);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_AssetRepresentation_full_path_get"), Some("rna_AssetRepresentation_full_path_length"), None);
    brna.def_property_ui_text(prop, "Full Path", "Absolute path to the .blend file containing this asset extended with the path of the asset inside the file");
    prop = brna.def_property(srna, "is_online", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_AssetRepresentation_is_online_get"), None);
    brna.def_property_ui_text(prop, "Is Online", "True if this asset is accessed via internet, not stored on disk");
}

fn rna_def_asset_library_reference(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("AssetLibraryReference", None);
    brna.def_struct_ui_text(srna, "Asset Library Reference", "Identifier to refer to the asset library");
}

fn rna_def_asset_library(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("AssetLibrary", None);
    brna.def_struct_ui_text(srna, "Asset Library", "Container for asset catalogs and assets");
    let mut prop: PropId;
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_asset_library_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_AssetLibrary_type_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Library Type", "");
    prop = brna.def_property(srna, "is_editable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_AssetLibrary_is_editable_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Editable", "Assets and catalogs in this library can be edited from the current Blender instance");
    prop = brna.def_property(srna, "user_library", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "UserAssetLibrary");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, Some("rna_AssetLibrary_user_library_get"), None, None, None);
    brna.def_property_ui_text(prop, "User Library", "The preferences entry defining this library, if there is one");
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "online_assets_url", Some("rna_AssetLibrary_online_assets_url"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "url", None, 0, "URL", "Remote location of the Online Essentials library");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "online_assets_cache_path", Some("rna_AssetLibrary_online_assets_cache_path"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "path", None, 0, "Path", "Local location of the Online Essentials library's disk cache");
    brna.def_function_return(func, parm);
}

pub fn rna_def_asset_library_ui_reference_common(brna: &mut BlenderRna, srna: StructId, get: &'static str, set: &'static str) -> PropId {
    let mut prop: PropId = brna.def_property(srna, "asset_library_reference", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_asset_library_type_items);
    brna.def_property_enum_funcs(prop, Some(get), Some(set), Some("rna_asset_library_ui_reference_itemf"));
    prop
}

fn rna_def_asset_weak_reference(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AssetWeakReference", None);
    brna.def_struct_ui_text(srna, "Asset Weak Reference", "Weak reference to some asset");
    prop = brna.def_property(srna, "asset_library_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_asset_library_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "asset_library_identifier", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "relative_asset_identifier", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

pub fn def_asset(brna: &mut BlenderRna) {
    brna.define_animate_sdna(false);
    rna_def_asset_tag(brna);
    rna_def_asset_data(brna);
    rna_def_asset_library_reference(brna);
    rna_def_asset_library(brna);
    rna_def_asset_representation(brna);
    rna_def_asset_weak_reference(brna);
    brna.define_animate_sdna(true);
}
