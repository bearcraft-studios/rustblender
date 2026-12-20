// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_rna.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_dummy_NULL_items: &[EnumPropertyItem] = &[
];

pub static rna_enum_dummy_DEFAULT_items: &[EnumPropertyItem] = &[
    item(0, "DEFAULT", 0, "Default", ""),
];

pub static rna_enum_property_type_items: &[EnumPropertyItem] = &[
    item(PROP_BOOLEAN as i32, "BOOLEAN", 0, "Boolean", ""),
    item(PROP_INT as i32, "INT", 0, "Integer", ""),
    item(PROP_FLOAT as i32, "FLOAT", 0, "Float", ""),
    item(PROP_STRING as i32, "STRING", 0, "String", ""),
    item(PROP_ENUM as i32, "ENUM", 0, "Enumeration", ""),
    item(PROP_POINTER as i32, "POINTER", 0, "Pointer", ""),
    item(PROP_COLLECTION as i32, "COLLECTION", 0, "Collection", ""),
];

pub static rna_enum_property_subtype_string_items: &[EnumPropertyItem] = &[
    item(PROP_FILEPATH, "FILE_PATH", 0, "File Path", ""),
    item(PROP_DIRPATH, "DIR_PATH", 0, "Directory Path", ""),
    item(PROP_FILENAME, "FILE_NAME", 0, "File Name", ""),
    item(PROP_BYTESTRING, "BYTE_STRING", 0, "Byte String", ""),
    item(PROP_PASSWORD, "PASSWORD", 0, "Password", "A string that is displayed hidden ('********')"),
    item(PROP_NONE, "NONE", 0, "None", ""),
];

pub static rna_enum_property_subtype_number_items: &[EnumPropertyItem] = &[
    item(PROP_PIXEL, "PIXEL", 0, "Pixel", "A distance on screen"),
    item(PROP_PIXEL_DIAMETER, "PIXEL_DIAMETER", 0, "Pixel", "A distance on screen, specifically representing a diameter value"),
    item(PROP_UNSIGNED, "UNSIGNED", 0, "Unsigned", ""),
    item(PROP_PERCENTAGE, "PERCENTAGE", 0, "Percentage", "A percentage between 0 and 100"),
    item(PROP_FACTOR, "FACTOR", 0, "Factor", "A factor between 0.0 and 1.0"),
    item(PROP_MASS, "MASS", 0, "Mass", "A mass, based on scene unit settings"),
    item(PROP_ANGLE, "ANGLE", 0, "Angle", "A rotational value specified in radians"),
    item(PROP_TIME, "TIME", 0, "Time (Scene Relative)", "Time specified in frames, converted to seconds based on scene frame rate"),
    item(PROP_TIME_ABSOLUTE, "TIME_ABSOLUTE", 0, "Time (Absolute)", "Time specified in seconds, independent of the scene"),
    item(PROP_DISTANCE, "DISTANCE", 0, "Distance", "A distance between two points"),
    item(PROP_DISTANCE_DIAMETER, "DISTANCE_DIAMETER", 0, "Distance", "A distance between two points, specifically representing a diameter value"),
    item(PROP_DISTANCE_CAMERA, "DISTANCE_CAMERA", 0, "Camera Distance", ""),
    item(PROP_POWER, "POWER", 0, "Power", ""),
    item(PROP_TEMPERATURE, "TEMPERATURE", 0, "Temperature", ""),
    item(PROP_WAVELENGTH, "WAVELENGTH", 0, "Wavelength", ""),
    item(PROP_COLOR_TEMPERATURE, "COLOR_TEMPERATURE", 0, "Color Temperature", ""),
    item(PROP_FREQUENCY, "FREQUENCY", 0, "Frequency", ""),
    item(PROP_NONE, "NONE", 0, "None", ""),
];

pub static rna_enum_property_subtype_number_array_items: &[EnumPropertyItem] = &[
    item(PROP_COLOR, "COLOR", 0, "Linear Color", "Color in the scene linear working color space"),
    item(PROP_TRANSLATION, "TRANSLATION", 0, "Translation", ""),
    item(PROP_DIRECTION, "DIRECTION", 0, "Direction", ""),
    item(PROP_VELOCITY, "VELOCITY", 0, "Velocity", ""),
    item(PROP_ACCELERATION, "ACCELERATION", 0, "Acceleration", ""),
    item(PROP_MATRIX, "MATRIX", 0, "Matrix", ""),
    item(PROP_EULER, "EULER", 0, "Euler Angles", "Euler rotation angles in radians"),
    item(PROP_QUATERNION, "QUATERNION", 0, "Quaternion", "Quaternion rotation (affects NLA blending)"),
    item(PROP_AXISANGLE, "AXISANGLE", 0, "Axis-Angle", "Angle and axis to rotate around"),
    item(PROP_XYZ, "XYZ", 0, "XYZ", ""),
    item(PROP_XYZ_LENGTH, "XYZ_LENGTH", 0, "XYZ Length", ""),
    item(PROP_COLOR_GAMMA, "COLOR_GAMMA", 0, "sRGB Color", "Color in sRGB color space (mainly for user interface colors)"),
    item(PROP_COORDS, "COORDINATES", 0, "Coordinates", ""),
    item(PROP_LAYER, "LAYER", 0, "Layer", ""),
    item(PROP_LAYER_MEMBER, "LAYER_MEMBER", 0, "Layer Member", ""),
    item(PROP_NONE, "NONE", 0, "None", ""),
];

pub static rna_enum_property_subtype_items: &[EnumPropertyItem] = &[
    item(PROP_NONE, "NONE", 0, "None", ""),
    item(PROP_FILEPATH, "FILE_PATH", 0, "File Path", ""),
    item(PROP_DIRPATH, "DIR_PATH", 0, "Directory Path", ""),
    item(PROP_FILENAME, "FILE_NAME", 0, "File Name", ""),
    item(PROP_BYTESTRING, "BYTE_STRING", 0, "Byte String", ""),
    item(PROP_PASSWORD, "PASSWORD", 0, "Password", "A string that is displayed hidden ('********')"),
    item(PROP_PIXEL, "PIXEL", 0, "Pixel", "A distance on screen"),
    item(PROP_PIXEL_DIAMETER, "PIXEL_DIAMETER", 0, "Pixel", "A distance on screen, specifically representing a diameter value"),
    item(PROP_UNSIGNED, "UNSIGNED", 0, "Unsigned", ""),
    item(PROP_PERCENTAGE, "PERCENTAGE", 0, "Percentage", "A percentage between 0 and 100"),
    item(PROP_FACTOR, "FACTOR", 0, "Factor", "A factor between 0.0 and 1.0"),
    item(PROP_MASS, "MASS", 0, "Mass", "A mass, based on scene unit settings"),
    item(PROP_ANGLE, "ANGLE", 0, "Angle", "A rotational value specified in radians"),
    item(PROP_TIME, "TIME", 0, "Time (Scene Relative)", "Time specified in frames, converted to seconds based on scene frame rate"),
    item(PROP_TIME_ABSOLUTE, "TIME_ABSOLUTE", 0, "Time (Absolute)", "Time specified in seconds, independent of the scene"),
    item(PROP_DISTANCE, "DISTANCE", 0, "Distance", "A distance between two points"),
    item(PROP_DISTANCE_DIAMETER, "DISTANCE_DIAMETER", 0, "Distance", "A distance between two points, specifically representing a diameter value"),
    item(PROP_DISTANCE_CAMERA, "DISTANCE_CAMERA", 0, "Camera Distance", ""),
    item(PROP_POWER, "POWER", 0, "Power", ""),
    item(PROP_TEMPERATURE, "TEMPERATURE", 0, "Temperature", ""),
    item(PROP_WAVELENGTH, "WAVELENGTH", 0, "Wavelength", ""),
    item(PROP_COLOR_TEMPERATURE, "COLOR_TEMPERATURE", 0, "Color Temperature", ""),
    item(PROP_FREQUENCY, "FREQUENCY", 0, "Frequency", ""),
    item(PROP_COLOR, "COLOR", 0, "Linear Color", "Color in the scene linear working color space"),
    item(PROP_TRANSLATION, "TRANSLATION", 0, "Translation", ""),
    item(PROP_DIRECTION, "DIRECTION", 0, "Direction", ""),
    item(PROP_VELOCITY, "VELOCITY", 0, "Velocity", ""),
    item(PROP_ACCELERATION, "ACCELERATION", 0, "Acceleration", ""),
    item(PROP_MATRIX, "MATRIX", 0, "Matrix", ""),
    item(PROP_EULER, "EULER", 0, "Euler Angles", "Euler rotation angles in radians"),
    item(PROP_QUATERNION, "QUATERNION", 0, "Quaternion", "Quaternion rotation (affects NLA blending)"),
    item(PROP_AXISANGLE, "AXISANGLE", 0, "Axis-Angle", "Angle and axis to rotate around"),
    item(PROP_XYZ, "XYZ", 0, "XYZ", ""),
    item(PROP_XYZ_LENGTH, "XYZ_LENGTH", 0, "XYZ Length", ""),
    item(PROP_COLOR_GAMMA, "COLOR_GAMMA", 0, "sRGB Color", "Color in sRGB color space (mainly for user interface colors)"),
    item(PROP_COORDS, "COORDINATES", 0, "Coordinates", ""),
    item(PROP_LAYER, "LAYER", 0, "Layer", ""),
    item(PROP_LAYER_MEMBER, "LAYER_MEMBER", 0, "Layer Member", ""),
];

pub static rna_enum_property_unit_items: &[EnumPropertyItem] = &[
    item(PROP_UNIT_NONE, "NONE", 0, "None", ""),
    item(PROP_UNIT_LENGTH, "LENGTH", 0, "Length", ""),
    item(PROP_UNIT_AREA, "AREA", 0, "Area", ""),
    item(PROP_UNIT_VOLUME, "VOLUME", 0, "Volume", ""),
    item(PROP_UNIT_ROTATION, "ROTATION", 0, "Rotation", ""),
    item(PROP_UNIT_TIME, "TIME", 0, "Time (Scene Relative)", ""),
    item(PROP_UNIT_TIME_ABSOLUTE, "TIME_ABSOLUTE", 0, "Time (Absolute)", ""),
    item(PROP_UNIT_VELOCITY, "VELOCITY", 0, "Velocity", ""),
    item(PROP_UNIT_ACCELERATION, "ACCELERATION", 0, "Acceleration", ""),
    item(PROP_UNIT_MASS, "MASS", 0, "Mass", ""),
    item(PROP_UNIT_CAMERA, "CAMERA", 0, "Camera", ""),
    item(PROP_UNIT_POWER, "POWER", 0, "Power", ""),
    item(PROP_UNIT_TEMPERATURE, "TEMPERATURE", 0, "Temperature", ""),
    item(PROP_UNIT_WAVELENGTH, "WAVELENGTH", 0, "Wavelength", ""),
    item(PROP_UNIT_COLOR_TEMPERATURE, "COLOR_TEMPERATURE", 0, "Color Temperature", ""),
    item(PROP_UNIT_FREQUENCY, "FREQUENCY", 0, "Frequency", ""),
];

pub static rna_enum_property_flag_items: &[EnumPropertyItem] = &[
    item(PROP_EDITABLE as i32, "READ_ONLY", 0, "Read Only", "When set, the property cannot be edited"),
    item(PROP_HIDDEN as i32, "HIDDEN", 0, "Hidden", "For operators: hide from places in the user interface where Blender would add the property automatically, like Adjust Last Operation. Also this property is not written to presets."),
    item(PROP_SKIP_SAVE as i32, "SKIP_SAVE", 0, "Skip Save", "For operators: the value of this property will not be remembered between invocations of the operator; instead, each invocation will start by using the default value. Also this property is not written to presets."),
    item(PROP_SKIP_PRESET as i32, "SKIP_PRESET", 0, "Skip Preset", "Do not write in presets"),
    item(PROP_ANIMATABLE as i32, "ANIMATABLE", 0, "Animatable", ""),
    item(PROP_LIB_EXCEPTION as i32, "LIBRARY_EDITABLE", 0, "Library Editable", "This property can be edited, even when it is used on linked data (which normally is read-only). Note that edits to the property will not be saved to the blend file."),
    item(PROP_PROPORTIONAL as i32, "PROPORTIONAL", 0, "Adjust values proportionally to each other", ""),
    item(PROP_TEXTEDIT_UPDATE as i32, "TEXTEDIT_UPDATE", 0, "Update on every keystroke in textedit 'mode'", ""),
    item(PROP_PATH_OUTPUT as i32, "OUTPUT_PATH", 0, "Output Path", ""),
    item(PROP_PATH_SUPPORTS_BLEND_RELATIVE as i32, "PATH_SUPPORTS_BLEND_RELATIVE", 0, "Relative Path Support", "This path supports relative prefix \"//\" which is expanded the directory where the current \".blend\" file is located."),
    item(PROP_PATH_SUPPORTS_TEMPLATES as i32, "SUPPORTS_TEMPLATES", 0, "Variable expression support", "This path supports the \"{variable_name}\" template syntax, which substitutes the value of the referenced variable in place of the template expression"),
];

pub static rna_enum_property_flag_enum_items: &[EnumPropertyItem] = &[
    item(PROP_EDITABLE as i32, "READ_ONLY", 0, "Read Only", "When set, the property cannot be edited"),
    item(PROP_HIDDEN as i32, "HIDDEN", 0, "Hidden", "For operators: hide from places in the user interface where Blender would add the property automatically, like Adjust Last Operation. Also this property is not written to presets."),
    item(PROP_SKIP_SAVE as i32, "SKIP_SAVE", 0, "Skip Save", "For operators: the value of this property will not be remembered between invocations of the operator; instead, each invocation will start by using the default value. Also this property is not written to presets."),
    item(PROP_ANIMATABLE as i32, "ANIMATABLE", 0, "Animatable", ""),
    item(PROP_LIB_EXCEPTION as i32, "LIBRARY_EDITABLE", 0, "Library Editable", "This property can be edited, even when it is used on linked data (which normally is read-only). Note that edits to the property will not be saved to the blend file."),
    item(PROP_ENUM_FLAG as i32, "ENUM_FLAG", 0, "Enum Flag", ""),
];

const rna_enum_property_item_library_overridable: EnumPropertyItem = item(PROPOVERRIDE_OVERRIDABLE_LIBRARY, "LIBRARY_OVERRIDABLE", 0, "Library Overridable", "Make that property editable in library overrides of linked data-blocks.\nNOTE: For a property to be overridable, its whole chain of parent properties must also be defined as overridable");

pub static rna_enum_property_override_flag_items: &[EnumPropertyItem] = &[
    rna_enum_property_item_library_overridable,
];

pub static rna_enum_property_override_flag_collection_items: &[EnumPropertyItem] = &[
    rna_enum_property_item_library_overridable,
    item(PROPOVERRIDE_NO_PROP_NAME, "NO_PROPERTY_NAME", 0, "No Name", "Do not use the names of the items, only their indices in the collection"),
    item(PROPOVERRIDE_LIBRARY_INSERTION, "USE_INSERTION", 0, "Use Insertion", "Allow users to add new items in that collection in library overrides"),
];

pub static rna_enum_property_string_search_flag_items: &[EnumPropertyItem] = &[
    item(PROP_STRING_SEARCH_SORT, "SORT", 0, "Sort Search Results", ""),
    item(PROP_STRING_SEARCH_SUGGESTION, "SUGGESTION", 0, "Suggestion", "Search results are suggestions (other values may be entered)"),
];

fn rna_def_struct(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Struct", None);
    brna.def_struct_ui_text(srna, "Struct Definition", "RNA structure definition");
    brna.def_struct_ui_icon(srna, ICON_RNA);
    brna.def_struct_flag(srna, STRUCT_RNA_DEFINITION);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Struct_name_get"), Some("rna_Struct_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Human readable name");
    prop = brna.def_property(srna, "identifier", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Struct_identifier_get"), Some("rna_Struct_identifier_length"), None);
    brna.def_property_ui_text(prop, "Identifier", "Unique name used in the code and scripting");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Struct_description_get"), Some("rna_Struct_description_length"), None);
    brna.def_property_ui_text(prop, "Description", "Description of the Struct's purpose");
    prop = brna.def_property(srna, "translation_context", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Struct_translation_context_get"), Some("rna_Struct_translation_context_length"), None);
    brna.def_property_ui_text(prop, "Translation Context", "Translation context of the struct's name");
    prop = brna.def_property(srna, "base", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Struct");
    brna.def_property_pointer_funcs(prop, Some("rna_Struct_base_get"), None, None, None);
    brna.def_property_ui_text(prop, "Base", "Struct definition this is derived from");
    prop = brna.def_property(srna, "nested", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Struct");
    brna.def_property_pointer_funcs(prop, Some("rna_Struct_nested_get"), None, None, None);
    brna.def_property_ui_text(prop, "Nested", "Struct in which this struct is always nested, and to which it logically belongs");
    prop = brna.def_property(srna, "name_property", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "StringProperty");
    brna.def_property_pointer_funcs(prop, Some("rna_Struct_name_property_get"), None, None, None);
    brna.def_property_ui_text(prop, "Name Property", "Property that gives the name of the struct");
    prop = brna.def_property(srna, "properties", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Property");
    brna.def_property_collection_funcs(prop, Some("rna_Struct_properties_begin"), Some("rna_Struct_properties_next"), Some("rna_iterator_listbase_end"), Some("rna_Struct_properties_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Properties", "Properties in the struct");
    prop = brna.def_property(srna, "functions", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Function");
    brna.def_property_collection_funcs(prop, Some("rna_Struct_functions_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_Struct_functions_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Functions", "");
    prop = brna.def_property(srna, "property_tags", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "EnumPropertyItem");
    brna.def_property_collection_funcs(prop, Some("rna_Struct_property_tags_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Property Tags", "Tags that properties can use to influence behavior");
}

fn rna_def_property(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static dummy_prop_tags: &[EnumPropertyItem] = &[
    ];
    srna = brna.def_struct("Property", None);
    brna.def_struct_ui_text(srna, "Property Definition", "RNA property definition");
    brna.def_struct_refine_func(srna, Some("rna_Property_refine"));
    brna.def_struct_ui_icon(srna, ICON_RNA);
    brna.def_struct_flag(srna, STRUCT_RNA_DEFINITION);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Property_name_get"), Some("rna_Property_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Human readable name");
    prop = brna.def_property(srna, "identifier", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Property_identifier_get"), Some("rna_Property_identifier_length"), None);
    brna.def_property_ui_text(prop, "Identifier", "Unique name used in the code and scripting");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Property_description_get"), Some("rna_Property_description_length"), None);
    brna.def_property_ui_text(prop, "Description", "Description of the property for tooltips");
    prop = brna.def_property(srna, "translation_context", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Property_translation_context_get"), Some("rna_Property_translation_context_length"), None);
    brna.def_property_ui_text(prop, "Translation Context", "Translation context of the property's name");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_property_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_Property_type_get"), None, None);
    brna.def_property_ui_text(prop, "Type", "Data type of the property");
    prop = brna.def_property(srna, "subtype", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_property_subtype_items);
    brna.def_property_enum_funcs(prop, Some("rna_Property_subtype_get"), None, None);
    brna.def_property_ui_text(prop, "Subtype", "Semantic interpretation of the property");
    brna.def_property_translation_context(prop, Some("Unit"));
    prop = brna.def_property(srna, "srna", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Struct");
    brna.def_property_pointer_funcs(prop, Some("rna_Property_srna_get"), None, None, None);
    brna.def_property_ui_text(prop, "Base", "Struct definition used for properties assigned to this item");
    prop = brna.def_property(srna, "unit", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_property_unit_items);
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_enum_funcs(prop, Some("rna_Property_unit_get"), None, None);
    brna.def_property_ui_text(prop, "Unit", "Type of units for this property");
    prop = brna.def_property(srna, "icon", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_icon_items);
    brna.def_property_enum_funcs(prop, Some("rna_Property_icon_get"), None, None);
    brna.def_property_ui_text(prop, "Icon", "Icon of the item");
    prop = brna.def_property(srna, "is_readonly", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_readonly_get"), None);
    brna.def_property_ui_text(prop, "Read Only", "Property is editable through RNA");
    prop = brna.def_property(srna, "is_animatable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_animatable_get"), None);
    brna.def_property_ui_text(prop, "Animatable", "Property is animatable through RNA");
    prop = brna.def_property(srna, "is_overridable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_overridable_get"), None);
    brna.def_property_ui_text(prop, "Overridable", "Property is overridable through RNA");
    prop = brna.def_property(srna, "is_required", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_required_get"), None);
    brna.def_property_ui_text(prop, "Required", "False when this property is an optional argument in an RNA function");
    prop = brna.def_property(srna, "is_argument_optional", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_argument_optional_get"), None);
    brna.def_property_ui_text(prop, "Optional Argument", "True when the property is optional in a Python function implementing an RNA function");
    prop = brna.def_property(srna, "is_never_none", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_never_none_get"), None);
    brna.def_property_ui_text(prop, "Never None", "True when this value cannot be set to None");
    prop = brna.def_property(srna, "is_hidden", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_hidden_get"), None);
    brna.def_property_ui_text(prop, "Hidden", "True when the property is hidden");
    prop = brna.def_property(srna, "is_skip_save", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_skip_save_get"), None);
    brna.def_property_ui_text(prop, "Skip Save", "True when the property uses ghost values");
    prop = brna.def_property(srna, "is_skip_preset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_skip_preset_get"), None);
    brna.def_property_ui_text(prop, "Skip Preset", "True when the property is not saved in presets");
    prop = brna.def_property(srna, "is_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_use_output_get"), None);
    brna.def_property_ui_text(prop, "Return", "True when this property is an output value from an RNA function");
    prop = brna.def_property(srna, "is_registered", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_registered_get"), None);
    brna.def_property_ui_text(prop, "Registered", "Property is registered as part of type registration");
    prop = brna.def_property(srna, "is_registered_optional", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_registered_optional_get"), None);
    brna.def_property_ui_text(prop, "Registered Optionally", "Property is optionally registered as part of type registration");
    prop = brna.def_property(srna, "is_runtime", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_runtime_get"), None);
    brna.def_property_ui_text(prop, "Runtime", "Property has been dynamically created at runtime");
    prop = brna.def_property(srna, "is_enum_flag", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_enum_flag_get"), None);
    brna.def_property_ui_text(prop, "Enum Flag", "True when multiple enums");
    prop = brna.def_property(srna, "is_library_editable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_library_editable_flag_get"), None);
    brna.def_property_ui_text(prop, "Library Editable", "Property is editable from linked instances (changes not saved)");
    prop = brna.def_property(srna, "is_path_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_path_output_flag_get"), None);
    brna.def_property_ui_text(prop, "Path Output", "Property is a filename, filepath or directory output");
    prop = brna.def_property(srna, "is_path_supports_blend_relative", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_path_supports_blend_relative_flag_get"), None);
    brna.def_property_ui_text(prop, "Path Relative", "Property is a path which supports the \"//\" prefix, signifying the location as relative to the \".blend\" file's directory");
    prop = brna.def_property(srna, "is_path_supports_templates", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_path_supports_templates_flag_get"), None);
    brna.def_property_ui_text(prop, "Variable Expression Support", "Property is a path which supports the \"{variable_name}\" variable expression syntax, which substitutes the value of the referenced variable in place of the expression");
    prop = brna.def_property(srna, "is_deprecated", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Property_is_deprecated_get"), None);
    brna.def_property_ui_text(prop, "Deprecated", "The property is deprecated");
    prop = brna.def_property(srna, "deprecated_note", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Property_deprecated_note_get"), Some("rna_Property_deprecated_note_length"), None);
    brna.def_property_ui_text(prop, "Deprecated Note", "A note regarding deprecation");
    prop = brna.def_property(srna, "deprecated_version", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Deprecated Version", "The Blender version this was deprecated");
    brna.def_property_int_funcs(prop, Some("rna_Property_deprecated_version_get"), None, None);
    prop = brna.def_property(srna, "deprecated_removal_version", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Deprecated Removal Version", "The Blender version this is expected to be removed");
    brna.def_property_int_funcs(prop, Some("rna_Property_deprecated_removal_version_get"), None, None);
    prop = brna.def_property(srna, "tags", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL | PROP_ENUM_FLAG);
    brna.def_property_enum_items(prop, dummy_prop_tags);
    brna.def_property_enum_funcs(prop, Some("rna_Property_tags_get"), None, Some("rna_Property_tags_itemf"));
    brna.def_property_ui_text(prop, "Tags", "Subset of tags (defined in parent struct) that are set for this property");
}

fn rna_def_function(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Function", None);
    brna.def_struct_ui_text(srna, "Function Definition", "RNA function definition");
    brna.def_struct_ui_icon(srna, ICON_RNA);
    prop = brna.def_property(srna, "identifier", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Function_identifier_get"), Some("rna_Function_identifier_length"), None);
    brna.def_property_ui_text(prop, "Identifier", "Unique name used in the code and scripting");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Function_description_get"), Some("rna_Function_description_length"), None);
    brna.def_property_ui_text(prop, "Description", "Description of the Function's purpose");
    prop = brna.def_property(srna, "parameters", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Property");
    brna.def_property_collection_funcs(prop, Some("rna_Function_parameters_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Parameters", "Parameters for the function");
    prop = brna.def_property(srna, "is_registered", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Function_registered_get"), None);
    brna.def_property_ui_text(prop, "Registered", "Function is registered as callback as part of type registration");
    prop = brna.def_property(srna, "is_registered_optional", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Function_registered_optional_get"), None);
    brna.def_property_ui_text(prop, "Registered Optionally", "Function is optionally registered as callback part of type registration");
    prop = brna.def_property(srna, "use_self", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Function_no_self_get"), None);
    brna.def_property_ui_text(prop, "No Self", "Function does not pass itself as an argument (becomes a static method in Python)");
    prop = brna.def_property(srna, "use_self_type", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Function_use_self_type_get"), None);
    brna.def_property_ui_text(prop, "Use Self Type", "Function passes itself type as an argument (becomes a class method in Python if use_self is false)");
}

fn rna_def_number_property(brna: &mut BlenderRna, srna: StructId, type_: PropertyType) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "default", type_, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Default", "Default value for this number");
    match type_ {
        PROP_BOOLEAN => {
            brna.def_property_boolean_funcs(prop, Some("rna_BoolProperty_default_get"), None);
        }
        PROP_INT => {
            brna.def_property_int_funcs(prop, Some("rna_IntProperty_default_get"), None, None);
        }
        PROP_FLOAT => {
            brna.def_property_float_funcs(prop, Some("rna_FloatProperty_default_get"), None, None);
        }
        _ => {
        }
    }
    prop = brna.def_property(srna, "default_array", type_, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_array(prop, RNA_MAX_ARRAY_DIMENSION as i32);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_NumberProperty_default_array_get_length"));
    match type_ {
        PROP_BOOLEAN => {
            brna.def_property_boolean_funcs(prop, Some("rna_BoolProperty_default_array_get"), None);
        }
        PROP_INT => {
            brna.def_property_int_funcs(prop, Some("rna_IntProperty_default_array_get"), None, None);
        }
        PROP_FLOAT => {
            brna.def_property_float_funcs(prop, Some("rna_FloatProperty_default_array_get"), None, None);
        }
        _ => {
        }
    }
    brna.def_property_ui_text(prop, "Default Array", "Default value for this array");
    prop = brna.def_property(srna, "array_length", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_Property_array_length_get"), None, None);
    brna.def_property_ui_text(prop, "Array Length", "Maximum length of the array, 0 means unlimited");
    prop = brna.def_property(srna, "array_dimensions", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_array(prop, RNA_MAX_ARRAY_DIMENSION as i32);
    brna.def_property_int_funcs(prop, Some("rna_Property_array_dimensions_get"), None, None);
    brna.def_property_ui_text(prop, "Array Dimensions", "Length of each dimension of the array");
    prop = brna.def_property(srna, "is_array", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_NumberProperty_is_array_get"), None);
    brna.def_property_ui_text(prop, "Is Array", "");
    if type_ == PROP_BOOLEAN {
        return;
    }
    prop = brna.def_property(srna, "hard_min", type_, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    if type_ == PROP_INT {
        brna.def_property_int_funcs(prop, Some("rna_IntProperty_hard_min_get"), None, None);
    } else {
        brna.def_property_float_funcs(prop, Some("rna_FloatProperty_hard_min_get"), None, None);
    }
    brna.def_property_ui_text(prop, "Hard Minimum", "Hard minimum, trying to assign a value below will silently assign this minimum instead");
    prop = brna.def_property(srna, "hard_max", type_, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    if type_ == PROP_INT {
        brna.def_property_int_funcs(prop, Some("rna_IntProperty_hard_max_get"), None, None);
    } else {
        brna.def_property_float_funcs(prop, Some("rna_FloatProperty_hard_max_get"), None, None);
    }
    brna.def_property_ui_text(prop, "Hard Maximum", "Hard maximum, trying to assign a value above will silently assign this maximum instead");
    prop = brna.def_property(srna, "soft_min", type_, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    if type_ == PROP_INT {
        brna.def_property_int_funcs(prop, Some("rna_IntProperty_soft_min_get"), None, None);
    } else {
        brna.def_property_float_funcs(prop, Some("rna_FloatProperty_soft_min_get"), None, None);
    }
    brna.def_property_ui_text(prop, "Soft Minimum", "Soft minimum (>= hard_min), user cannot drag widgets below this value in the UI");
    prop = brna.def_property(srna, "soft_max", type_, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    if type_ == PROP_INT {
        brna.def_property_int_funcs(prop, Some("rna_IntProperty_soft_max_get"), None, None);
    } else {
        brna.def_property_float_funcs(prop, Some("rna_FloatProperty_soft_max_get"), None, None);
    }
    brna.def_property_ui_text(prop, "Soft Maximum", "Soft maximum (<= hard_max), user cannot drag widgets above this value in the UI");
    prop = brna.def_property(srna, "step", type_, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    if type_ == PROP_INT {
        brna.def_property_int_funcs(prop, Some("rna_IntProperty_step_get"), None, None);
    } else {
        brna.def_property_float_funcs(prop, Some("rna_FloatProperty_step_get"), None, None);
    }
    brna.def_property_ui_text(prop, "Step", "Step size used by number buttons, for floats 1/100th of the step size");
    if type_ == PROP_FLOAT {
        prop = brna.def_property(srna, "precision", PROP_INT, PROP_UNSIGNED);
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
        brna.def_property_int_funcs(prop, Some("rna_FloatProperty_precision_get"), None, None);
        brna.def_property_ui_text(prop, "Precision", "Number of digits after the dot used by buttons. Fraction is automatically hidden for exact integer values of fields with unit 'NONE' or 'TIME' (frame count) and step divisible by 100.");
    }
}

fn rna_def_string_property(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "default", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_StringProperty_default_get"), Some("rna_StringProperty_default_length"), None);
    brna.def_property_ui_text(prop, "Default", "String default value");
    prop = brna.def_property(srna, "length_max", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_StringProperty_max_length_get"), None, None);
    brna.def_property_ui_text(prop, "Maximum Length", "Maximum length of the string, 0 means unlimited");
}

fn rna_def_enum_property(brna: &mut BlenderRna, mut srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "default", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, Some("rna_EnumProperty_default_get"), None, Some("rna_EnumProperty_default_itemf"));
    brna.def_property_ui_text(prop, "Default", "Default value for this enum");
    prop = brna.def_property(srna, "default_flag", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, Some("rna_EnumProperty_default_get"), None, Some("rna_EnumProperty_default_itemf"));
    brna.def_property_ui_text(prop, "Default", "Default value for this enum");
    prop = brna.def_property(srna, "enum_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "EnumPropertyItem");
    brna.def_property_collection_funcs(prop, Some("rna_EnumProperty_items_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Items", "Possible values for the property");
    prop = brna.def_property(srna, "enum_items_static", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "EnumPropertyItem");
    brna.def_property_collection_funcs(prop, Some("rna_EnumProperty_items_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Static Items", "Possible values for the property (never calls optional dynamic generation of those)");
    prop = brna.def_property(srna, "enum_items_static_ui", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "EnumPropertyItem");
    brna.def_property_collection_funcs(prop, Some("rna_EnumProperty_items_ui_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Static Items with UI Elements", "Possible values for the property (never calls optional dynamic generation of those). Includes UI elements (separators and section headings).");
    srna = brna.def_struct("EnumPropertyItem", None);
    brna.def_struct_flag(srna, STRUCT_RNA_DEFINITION);
    brna.def_struct_ui_text(srna, "Enum Item Definition", "Definition of a choice in an RNA enum property");
    brna.def_struct_ui_icon(srna, ICON_RNA);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_EnumPropertyItem_name_get"), Some("rna_EnumPropertyItem_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Human readable name");
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_EnumPropertyItem_description_get"), Some("rna_EnumPropertyItem_description_length"), None);
    brna.def_property_ui_text(prop, "Description", "Description of the item's purpose");
    prop = brna.def_property(srna, "identifier", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_EnumPropertyItem_identifier_get"), Some("rna_EnumPropertyItem_identifier_length"), None);
    brna.def_property_ui_text(prop, "Identifier", "Unique name used in the code and scripting");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "value", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_EnumPropertyItem_value_get"), None, None);
    brna.def_property_ui_text(prop, "Value", "Value of the item");
    prop = brna.def_property(srna, "icon", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_icon_items);
    brna.def_property_enum_funcs(prop, Some("rna_EnumPropertyItem_icon_get"), None, None);
    brna.def_property_ui_text(prop, "Icon", "Icon of the item");
}

fn rna_def_pointer_property(brna: &mut BlenderRna, srna: StructId, type_: PropertyType) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "fixed_type", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Struct");
    if type_ == PROP_POINTER {
        brna.def_property_pointer_funcs(prop, Some("rna_PointerProperty_fixed_type_get"), None, None, None);
    } else {
        brna.def_property_pointer_funcs(prop, Some("rna_CollectionProperty_fixed_type_get"), None, None, None);
    }
    brna.def_property_ui_text(prop, "Pointer Type", "Fixed pointer type, empty if variable type");
}

fn rna_def_rna_primitive(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PrimitiveString", None);
    brna.def_struct_ui_text(srna, "String Value", "RNA wrapped string");
    prop = brna.def_property(srna, "value", PROP_STRING, PROP_BYTESTRING);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_PrimitiveString_value_get"), Some("rna_PrimitiveString_value_length"), None);
    srna = brna.def_struct("PrimitiveInt", None);
    brna.def_struct_ui_text(srna, "Primitive Int", "RNA wrapped int");
    prop = brna.def_property(srna, "value", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_PrimitiveInt_value_get"), None, None);
    srna = brna.def_struct("PrimitiveFloat", None);
    brna.def_struct_ui_text(srna, "Primitive Float", "RNA wrapped float");
    prop = brna.def_property(srna, "value", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_PrimitiveFloat_value_get"), None, None);
    srna = brna.def_struct("PrimitiveBoolean", None);
    brna.def_struct_ui_text(srna, "Primitive Boolean", "RNA wrapped boolean");
    prop = brna.def_property(srna, "value", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_PrimitiveBoolean_value_get"), None);
}

pub fn def_rna(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    rna_def_struct(brna);
    rna_def_property(brna);
    srna = brna.def_struct("BoolProperty", Some("Property"));
    brna.def_struct_ui_text(srna, "Boolean Definition", "RNA boolean property definition");
    rna_def_number_property(brna, srna, PROP_BOOLEAN);
    srna = brna.def_struct("IntProperty", Some("Property"));
    brna.def_struct_ui_text(srna, "Int Definition", "RNA integer number property definition");
    rna_def_number_property(brna, srna, PROP_INT);
    srna = brna.def_struct("FloatProperty", Some("Property"));
    brna.def_struct_ui_text(srna, "Float Definition", "RNA floating-point number (single precision) property definition");
    rna_def_number_property(brna, srna, PROP_FLOAT);
    srna = brna.def_struct("StringProperty", Some("Property"));
    brna.def_struct_ui_text(srna, "String Definition", "RNA text string property definition");
    rna_def_string_property(brna, srna);
    srna = brna.def_struct("EnumProperty", Some("Property"));
    brna.def_struct_ui_text(srna, "Enum Definition", "RNA enumeration property definition, to choose from a number of predefined options");
    rna_def_enum_property(brna, srna);
    srna = brna.def_struct("PointerProperty", Some("Property"));
    brna.def_struct_ui_text(srna, "Pointer Definition", "RNA pointer property to point to another RNA struct");
    rna_def_pointer_property(brna, srna, PROP_POINTER);
    srna = brna.def_struct("CollectionProperty", Some("Property"));
    brna.def_struct_ui_text(srna, "Collection Definition", "RNA collection property to define lists, arrays and mappings");
    rna_def_pointer_property(brna, srna, PROP_COLLECTION);
    rna_def_function(brna);
    srna = brna.def_struct("BlenderRNA", None);
    brna.def_struct_flag(srna, STRUCT_RNA_DEFINITION);
    brna.def_struct_ui_text(srna, "Blender RNA", "Blender RNA structure definitions");
    brna.def_struct_ui_icon(srna, ICON_RNA);
    prop = brna.def_property(srna, "structs", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "Struct");
    brna.def_property_collection_funcs(prop, Some("rna_BlenderRNA_structs_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), Some("rna_BlenderRNA_structs_length"), Some("rna_BlenderRNA_structs_lookup_int"), Some("rna_BlenderRNA_structs_lookup_string"), None);
    brna.def_property_ui_text(prop, "Structs", "");
    rna_def_rna_primitive(brna);
}
