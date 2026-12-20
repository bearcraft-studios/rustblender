// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_blender_project.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_project_variable_type_items: &[EnumPropertyItem] = &[
    item(bke::ProjectVariableType::STRING, "STRING", 0, "String", "A string variable"),
    item(bke::ProjectVariableType::INT, "INTEGER", 0, "Integer", "An integer variable"),
    item(bke::ProjectVariableType::FLOAT, "FLOAT", 0, "Float", "A floating point variable"),
];

pub static rna_enum_project_variable_string_subtype_items: &[EnumPropertyItem] = &[
    item(bke::ProjectVariableStringSubtype::NONE, "NONE", 0, "None", "A standard string"),
    item(bke::ProjectVariableStringSubtype::FILEPATH, "FILEPATH", 0, "Filepath", "A string interpreted as a filepath. Will be used as-is (unescaped) when substituted into part of a filepath"),
];

pub(crate) static rna_enum_project_ocio_config_items: &[EnumPropertyItem] = &[
    item(ProjectOCIOConfig::Blender, "BLENDER", 0, "Blender", "The default Blender OpenColorIO configuration. Works with both ACES workflows and Blender specific views and color spaces"),
    item(ProjectOCIOConfig::ACES_2_0_Studio, "ACES_2_0_STUDIO", 0, "ACES 2.0 Studio", "Academy Color Encoding System 2.0, Studio Config v4.0.0. Less compatible with existing assets and add-ons, but more consistent with other applications using the same configuration"),
    item(ProjectOCIOConfig::ACES_1_3_Studio, "ACES_1_3_STUDIO", 0, "ACES 1.3 Studio", "Academy Color Encoding System 1.3, Studio Config v2.2.0. Less compatible with existing assets and add-ons, but more consistent with other applications using the same configuration"),
    item(ProjectOCIOConfig::Path, "PATH", 0, "Path", "OpenColorIO configuration from a file path or ocio:// URI"),
];

fn rna_def_project_variable_string(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ProjectVariableString", Some("ProjectVariable"));
    brna.def_struct_ui_text(srna, "String Project Variable", "A project variable of type string");
    prop = brna.def_property(srna, "value", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Value", "The variable's string/path value");
    brna.def_property_string_funcs(prop, Some("rna_ProjectVariableString_value_get"), Some("rna_ProjectVariableString_value_length"), Some("rna_ProjectVariableString_value_set"));
    brna.def_property_update(prop, 0, Some("rna_ProjectVariable_update"));
    prop = brna.def_property(srna, "subtype", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(prop, "Subtype", "The string variable's subtype");
    brna.def_property_enum_items(prop, rna_enum_project_variable_string_subtype_items);
    brna.def_property_enum_funcs(prop, Some("rna_ProjectVariableString_subtype_get"), Some("rna_ProjectVariableString_subtype_set"), None);
    brna.def_property_update(prop, 0, Some("rna_ProjectVariable_update"));
}

fn rna_def_project_variable_integer(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ProjectVariableInteger", Some("ProjectVariable"));
    brna.def_struct_ui_text(srna, "Integer Project Variable", "A project variable of type integer");
    prop = brna.def_property(srna, "value", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Value", "The variable's integer value");
    brna.def_property_int_funcs(prop, Some("rna_ProjectVariableInteger_value_get"), Some("rna_ProjectVariableInteger_value_set"), None);
    brna.def_property_update(prop, 0, Some("rna_ProjectVariable_update"));
}

fn rna_def_project_variable_float(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ProjectVariableFloat", Some("ProjectVariable"));
    brna.def_struct_ui_text(srna, "Float Project Variable", "A project variable of type float");
    prop = brna.def_property(srna, "value", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Value", "The variable's float value");
    brna.def_property_float_funcs(prop, Some("rna_ProjectVariableFloat_value_get"), Some("rna_ProjectVariableFloat_value_set"), None);
    brna.def_property_update(prop, 0, Some("rna_ProjectVariable_update"));
}

fn rna_def_project_variable(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ProjectVariable", None);
    brna.def_struct_ui_text(srna, "Blender Project Variable", "");
    brna.def_struct_refine_func(srna, Some("rna_ProjectVariable_refine"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(prop, "Type", "The variable's data type");
    brna.def_property_enum_items(prop, rna_enum_project_variable_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_ProjectVariable_type_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_ui_text(prop, "Name", "The variable's name. Must not start with a digit, and must contain only alphanumeric characters and underscores");
    brna.def_property_string_funcs(prop, Some("rna_ProjectVariable_name_get"), Some("rna_ProjectVariable_name_length"), Some("rna_ProjectVariable_name_set"));
    brna.def_property_update(prop, 0, Some("rna_ProjectVariable_update"));
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Description", "Description of the variable (e.g. purpose, semantics, etc.)");
    brna.def_property_string_funcs(prop, Some("rna_ProjectVariable_description_get"), Some("rna_ProjectVariable_description_length"), Some("rna_ProjectVariable_description_set"));
    brna.def_property_update(prop, 0, Some("rna_ProjectVariable_update"));
    rna_def_project_variable_string(brna);
    rna_def_project_variable_integer(brna);
    rna_def_project_variable_float(brna);
}

fn rna_def_ProjectVariables(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ProjectVariables");
    srna = brna.def_struct("ProjectVariables", None);
    brna.def_struct_sdna(srna, "BlenderProject");
    brna.def_struct_ui_text(srna, "Project Variables", "Collection of project variables");
    func = brna.def_function(srna, "new", Some("rna_ProjectVariables_new"));
    brna.def_function_ui_description(func, "Add a new variable to the project");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", Some("Variable"), 0, "Name", "Name of the new variable");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_project_variable_type_items, eIDPropertyType::IDP_STRING, "Variable Type", "The data type of the variable");
    parm = brna.def_pointer(func, "variable", "ProjectVariable", "", "Newly created project variable");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_ProjectVariables_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a variable from the project");
    parm = brna.def_pointer(func, "variable", "ProjectVariable", "Variable", "The variable to remove");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "move", Some("rna_ProjectVariables_move"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Move a variable from one position to another in the list of variables");
    parm = brna.def_int(func, "from_index", 0, 0, INT_MAX, "From Index", "The index of the variable to move", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_index", 0, 0, INT_MAX, "To Index", "The index to move the variable to", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_project_asset_library_collection(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ProjectAssetLibraryCollection");
    srna = brna.def_struct("ProjectAssetLibraryCollection", None);
    brna.def_struct_ui_text(srna, "Project Asset Libraries", "Collection of project asset libraries");
    func = brna.def_function(srna, "new", Some("rna_BlenderProject_asset_library_new"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Add a new Project Asset Library");
    brna.def_string(func, "name", None, 64, "Name", "");
    brna.def_string(func, "directory", None, 1024, "Directory", "");
    brna.def_string(func, "uuid", None, 16, "UUID", "");
    brna.def_string(func, "remote_url", None, 1024, "Remote URL", "When set, add a remote asset library instead of a local directory");
    parm = brna.def_pointer(func, "library", "ProjectAssetLibrary", "", "Newly added asset library");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_BlenderProject_asset_library_remove"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a Project Asset Library");
    parm = brna.def_pointer(func, "library", "ProjectAssetLibrary", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_blender_project(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("BlenderProject", None);
    brna.def_struct_ui_text(srna, "Blender Project", "");
    let mut prop: PropId;
    prop = brna.def_property(srna, "is_dirty", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_BlenderProject_is_dirty_get"), Some("rna_BlenderProject_is_dirty_set"));
    brna.def_property_ui_text(prop, "Dirty", "Whether the project has unsaved changes");
    brna.def_property_update(prop, 0, Some("rna_BlenderProject_ui_update"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_BlenderProject_name_get"), Some("rna_BlenderProject_name_length"), Some("rna_BlenderProject_name_set"));
    brna.def_property_ui_text(prop, "Name", "The project's name");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, 0, Some("rna_BlenderProject_name_update"));
    prop = brna.def_property(srna, "root_path", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_maxlength(prop, FILE_MAX);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_BlenderProject_root_path_get"), Some("rna_BlenderProject_root_path_length"), None);
    brna.def_property_ui_text(prop, "Root Folder", "The path to the root folder of the project");
    prop = brna.def_property(srna, "ocio_config", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_project_ocio_config_items);
    brna.def_property_enum_funcs(prop, Some("rna_BlenderProject_ocio_config_get"), Some("rna_BlenderProject_ocio_config_set"), None);
    brna.def_property_ui_text(prop, "OpenColorIO Configuration", "OpenColorIO configuration to use for this project");
    brna.def_property_update(prop, 0, Some("rna_BlenderProject_ui_update"));
    prop = brna.def_property(srna, "ocio_config_path", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_maxlength(prop, FILE_MAX);
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_TEMPLATES);
    brna.def_property_path_template_type(prop, PROP_VARIABLES_PROJECT);
    brna.def_property_string_funcs(prop, Some("rna_BlenderProject_ocio_config_path_get"), Some("rna_BlenderProject_ocio_config_path_length"), Some("rna_BlenderProject_ocio_config_path_set"));
    brna.def_property_string_filepath_filter_func(prop, Some("rna_BlenderProject_ocio_config_path_filter"));
    brna.def_property_ui_text(prop, "OpenColorIO Configuration Path", "Path to the OpenColorIO configuration to use for this project. May be an absolute file path, project relative path with {project_root}, or an ocio:// built-in OpenColorIO config");
    brna.def_property_update(prop, 0, Some("rna_BlenderProject_update"));
    prop = brna.def_property(srna, "splash_image_path", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_maxlength(prop, FILE_MAX);
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_TEMPLATES);
    brna.def_property_path_template_type(prop, PROP_VARIABLES_PROJECT);
    brna.def_property_string_funcs(prop, Some("rna_BlenderProject_splash_image_path_get"), Some("rna_BlenderProject_splash_image_path_length"), Some("rna_BlenderProject_splash_image_path_set"));
    brna.def_property_string_filepath_filter_func(prop, Some("rna_BlenderProject_splash_image_path_filter"));
    brna.def_property_ui_text(prop, "Splash Artwork", "Image to show in the splash screen for this project. Expected size is 1000x500 pixels");
    brna.def_property_update(prop, 0, Some("rna_BlenderProject_update"));
    prop = brna.def_property(srna, "active_variable_index", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_BlenderProject_active_variable_index_get"), Some("rna_BlenderProject_active_variable_index_set"), Some("rna_BlenderProject_active_variable_index_range"));
    brna.def_property_ui_text(prop, "Active Project Variable", "Index of the currently active variable in the UI");
    prop = brna.def_property(srna, "variables", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "ProjectVariable");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_BlenderProject_variables_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_BlenderProject_variables_get"), Some("rna_iterator_BlenderProject_variables_length"), None, None, None);
    brna.def_property_ui_text(prop, "Project Variables", "The variables in this project");
    rna_def_ProjectVariables(brna, prop);
    prop = brna.def_property(srna, "asset_libraries", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_BlenderProject_asset_library_list_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "ProjectAssetLibrary");
    brna.def_property_ui_text(prop, "Project Asset Libraries", "");
    rna_def_project_asset_library_collection(brna, prop);
    prop = brna.def_property(srna, "active_asset_library", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_BlenderProject_active_asset_library_get"), Some("rna_BlenderProject_active_asset_library_set"), None);
    brna.def_property_ui_text(prop, "Active Asset Library", "Index of the asset library being edited in the Project Settings UI");
}

pub fn def_blender_project(brna: &mut BlenderRna) {
    rna_def_project_variable(brna);
    rna_def_blender_project(brna);
}
