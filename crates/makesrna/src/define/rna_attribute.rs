// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_attribute.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_attribute_type_items: &[EnumPropertyItem] = &[
    item(CD_PROP_FLOAT, "FLOAT", 0, "Float", "Floating-point value"),
    item(CD_PROP_INT32, "INT", 0, "Integer", "32-bit integer"),
    item(CD_PROP_BOOL, "BOOLEAN", 0, "Boolean", "True or false"),
    item(CD_PROP_FLOAT3, "FLOAT_VECTOR", 0, "Vector", "3D vector with floating-point values"),
    item(CD_PROP_COLOR, "FLOAT_COLOR", 0, "Color", "RGBA color with 32-bit floating-point values"),
    item(CD_PROP_QUATERNION, "QUATERNION", 0, "Quaternion", "Floating point quaternion rotation"),
    item(CD_PROP_FLOAT4X4, "FLOAT4X4", 0, "4x4 Matrix", "Floating point matrix"),
    item(CD_PROP_STRING, "STRING", 0, "String", "Text string"),
    item(CD_PROP_INT8, "INT8", 0, "8-Bit Integer", "Smaller integer with a range from -128 to 127"),
    item(CD_PROP_INT16_2D, "INT16_2D", 0, "2D 16-Bit Integer Vector", "16-bit signed integer vector"),
    item(CD_PROP_INT32_2D, "INT32_2D", 0, "2D Integer Vector", "32-bit signed integer vector"),
    item(CD_PROP_FLOAT2, "FLOAT2", 0, "2D Vector", "2D vector with floating-point values"),
    item(CD_PROP_FLOAT4, "FLOAT4", 0, "4D Vector", "4D vector with floating-point values"),
    item(CD_PROP_BYTE_COLOR, "BYTE_COLOR", 0, "Byte Color", "RGBA color with 8-bit positive integer values"),
];

pub static rna_enum_attrtype_items: &[EnumPropertyItem] = &[
    item(bke::AttrType::Float, "FLOAT", 0, "Float", "Floating-point value"),
    item(bke::AttrType::Int32, "INT", 0, "Integer", "32-bit integer"),
    item(bke::AttrType::Bool, "BOOLEAN", 0, "Boolean", "True or false"),
    item(bke::AttrType::Float3, "FLOAT_VECTOR", 0, "Vector", "3D vector with floating-point values"),
    item(bke::AttrType::ColorFloat, "FLOAT_COLOR", 0, "Color", "RGBA color with 32-bit floating-point values"),
    item(bke::AttrType::Quaternion, "QUATERNION", 0, "Quaternion", "Floating point quaternion rotation"),
    item(bke::AttrType::Float4x4, "FLOAT4X4", 0, "4x4 Matrix", "Floating point matrix"),
    item(bke::AttrType::String, "STRING", 0, "String", "Text string"),
    item(bke::AttrType::Int8, "INT8", 0, "8-Bit Integer", "Smaller integer with a range from -128 to 127"),
    item(bke::AttrType::Int16_2D, "INT16_2D", 0, "2D 16-Bit Integer Vector", "16-bit signed integer vector"),
    item(bke::AttrType::Int32_2D, "INT32_2D", 0, "2D Integer Vector", "32-bit signed integer vector"),
    item(bke::AttrType::Float2, "FLOAT2", 0, "2D Vector", "2D vector with floating-point values"),
    item(bke::AttrType::Float4, "FLOAT4", 0, "4D Vector", "4D vector with floating-point values"),
    item(bke::AttrType::ColorByte, "BYTE_COLOR", 0, "Byte Color", "RGBA color with 8-bit positive integer values"),
];

pub static rna_enum_color_attribute_type_items: &[EnumPropertyItem] = &[
    item(CD_PROP_COLOR, "FLOAT_COLOR", 0, "Color", "RGBA color 32-bit floating-point values"),
    item(CD_PROP_BYTE_COLOR, "BYTE_COLOR", 0, "Byte Color", "RGBA color with 8-bit positive integer values"),
];

pub static rna_enum_attribute_type_with_auto_items: &[EnumPropertyItem] = &[
    item(CD_AUTO_FROM_NAME, "AUTO", 0, "Auto", ""),
    item(CD_PROP_FLOAT, "FLOAT", 0, "Float", "Floating-point value"),
    item(CD_PROP_INT32, "INT", 0, "Integer", "32-bit integer"),
    item(CD_PROP_BOOL, "BOOLEAN", 0, "Boolean", "True or false"),
    item(CD_PROP_FLOAT3, "FLOAT_VECTOR", 0, "Vector", "3D vector with floating-point values"),
    item(CD_PROP_COLOR, "FLOAT_COLOR", 0, "Color", "RGBA color with 32-bit floating-point values"),
    item(CD_PROP_QUATERNION, "QUATERNION", 0, "Quaternion", "Floating point quaternion rotation"),
    item(CD_PROP_FLOAT4X4, "FLOAT4X4", 0, "4x4 Matrix", "Floating point matrix"),
    item(CD_PROP_STRING, "STRING", 0, "String", "Text string"),
    item(CD_PROP_INT8, "INT8", 0, "8-Bit Integer", "Smaller integer with a range from -128 to 127"),
    item(CD_PROP_INT16_2D, "INT16_2D", 0, "2D 16-Bit Integer Vector", "16-bit signed integer vector"),
    item(CD_PROP_INT32_2D, "INT32_2D", 0, "2D Integer Vector", "32-bit signed integer vector"),
    item(CD_PROP_FLOAT2, "FLOAT2", 0, "2D Vector", "2D vector with floating-point values"),
    item(CD_PROP_FLOAT4, "FLOAT4", 0, "4D Vector", "4D vector with floating-point values"),
    item(CD_PROP_BYTE_COLOR, "BYTE_COLOR", 0, "Byte Color", "RGBA color with 8-bit positive integer values"),
];

pub static rna_enum_attr_storage_type_items: &[EnumPropertyItem] = &[
    item(bke::AttrStorageType::Array, "ARRAY", 0, "Array", "Store a value for every element"),
    item(bke::AttrStorageType::Single, "SINGLE", 0, "Single", "Store a single value for the entire domain"),
];

const domain_item_auto: EnumPropertyItem = item(bke::AttrDomainSelection::Auto, "AUTO", 0, "Auto", "");

const domain_item_point: EnumPropertyItem = item(bke::AttrDomain::Point, "POINT", ICON_VERTEXSEL, "Point", "Vertex or point");

const domain_item_edge: EnumPropertyItem = item(bke::AttrDomain::Edge, "EDGE", ICON_EDGESEL, "Edge", "Mesh edge");

const domain_item_face: EnumPropertyItem = item(bke::AttrDomain::Face, "FACE", ICON_FACESEL, "Face", "Mesh face");

const domain_item_corner: EnumPropertyItem = item(bke::AttrDomain::Corner, "CORNER", ICON_FACE_CORNER, "Face Corner", "Mesh face corner");

const domain_item_curve: EnumPropertyItem = item(bke::AttrDomain::Curve, "CURVE", ICON_CURVE_DATA, "Spline", "");

const domain_item_instance: EnumPropertyItem = item(bke::AttrDomain::Instance, "INSTANCE", ICON_EMPTY_AXIS, "Instance", "");

const domain_item_layer: EnumPropertyItem = item(bke::AttrDomain::Layer, "LAYER", ICON_OUTLINER_DATA_GP_LAYER, "Layer", "Grease Pencil layer");

pub static rna_enum_attribute_domain_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_edge,
    domain_item_face,
    domain_item_corner,
    domain_item_curve,
    domain_item_instance,
    domain_item_layer,
];

pub static rna_enum_attribute_domain_only_mesh_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_edge,
    domain_item_face,
    domain_item_corner,
];

pub static rna_enum_attribute_domain_only_mesh_no_edge_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_face,
    domain_item_corner,
];

pub static rna_enum_attribute_domain_only_mesh_no_corner_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_edge,
    domain_item_face,
];

pub static rna_enum_attribute_domain_point_face_curve_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_face,
    domain_item_curve,
];

pub static rna_enum_attribute_domain_point_edge_face_curve_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_edge,
    domain_item_face,
    domain_item_curve,
];

pub static rna_enum_attribute_domain_edge_face_items: &[EnumPropertyItem] = &[
    domain_item_edge,
    domain_item_face,
];

pub static rna_enum_attribute_domain_without_corner_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_edge,
    domain_item_face,
    domain_item_curve,
    domain_item_instance,
    domain_item_layer,
];

pub static rna_enum_attribute_domain_with_auto_items: &[EnumPropertyItem] = &[
    domain_item_auto,
    domain_item_point,
    domain_item_edge,
    domain_item_face,
    domain_item_corner,
    domain_item_curve,
    domain_item_instance,
    domain_item_layer,
];

pub static rna_enum_color_attribute_domain_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_corner,
];

pub static rna_enum_attribute_curves_domain_items: &[EnumPropertyItem] = &[
    domain_item_point,
    domain_item_curve,
];

fn rna_def_attribute_float(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FloatAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Float Attribute", "Geometry attribute that stores floating-point values");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "FloatAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("FloatAttributeValue", None);
    brna.def_struct_sdna(srna, "MFloatProperty");
    brna.def_struct_ui_text(srna, "Float Attribute Value", "Floating-point value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("f"));
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_float_vector(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FloatVectorAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Float Vector Attribute", "Geometry attribute that stores floating-point 3D vectors");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "FloatVectorAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("FloatVectorAttributeValue", None);
    brna.def_struct_sdna(srna, "vec3f");
    brna.def_struct_ui_text(srna, "Float Vector Attribute Value", "Vector value in geometry attribute");
    prop = brna.def_property(srna, "vector", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_ui_text(prop, "Vector", "3D vector");
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 3);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_float_color(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FloatColorAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Float Color Attribute", "Geometry attribute that stores RGBA colors as floating-point values using 32-bits per channel");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "FloatColorAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("FloatColorAttributeValue", None);
    brna.def_struct_sdna(srna, "MPropCol");
    brna.def_struct_ui_text(srna, "Float Color Attribute Value", "Color value in geometry attribute");
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_ui_text(prop, "Color", "RGBA color in scene linear color space");
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_array(prop, 4);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    prop = brna.def_property(srna, "color_srgb", PROP_FLOAT, PROP_COLOR);
    brna.def_property_ui_text(prop, "Color", "RGBA color in sRGB color space");
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_FloatColorAttributeValue_color_srgb_get"), Some("rna_FloatColorAttributeValue_color_srgb_set"), None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_byte_color(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ByteColorAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Byte Color Attribute", "Geometry attribute that stores RGBA colors as positive integer values using 8-bits per channel");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "ByteColorAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("ByteColorAttributeValue", None);
    brna.def_struct_sdna(srna, "MLoopCol");
    brna.def_struct_ui_text(srna, "Byte Color Attribute Value", "Color value in geometry attribute");
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 4);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_funcs(prop, Some("rna_ByteColorAttributeValue_color_get"), Some("rna_ByteColorAttributeValue_color_set"), None);
    brna.def_property_ui_text(prop, "Color", "RGBA color in scene linear color space");
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    prop = brna.def_property(srna, "color_srgb", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 4);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_funcs(prop, Some("rna_ByteColorAttributeValue_color_srgb_get"), Some("rna_ByteColorAttributeValue_color_srgb_set"), None);
    brna.def_property_ui_text(prop, "Color", "RGBA color in sRGB color space");
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_int(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("IntAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Integer Attribute", "Geometry attribute that stores integer values");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "IntAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("IntAttributeValue", None);
    brna.def_struct_sdna(srna, "MIntProperty");
    brna.def_struct_ui_text(srna, "Integer Attribute Value", "Integer value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("i"));
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_string(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("StringAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "String Attribute", "Geometry attribute that stores strings");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "StringAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("StringAttributeValue", None);
    brna.def_struct_sdna(srna, "MStringProperty");
    brna.def_struct_ui_text(srna, "String Attribute Value", "String value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_STRING, PROP_BYTESTRING);
    brna.def_property_string_sdna(prop, None, Some("s"));
    brna.def_property_string_funcs(prop, Some("rna_StringAttributeValue_s_get"), Some("rna_StringAttributeValue_s_length"), Some("rna_StringAttributeValue_s_set"));
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_bool(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoolAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Bool Attribute", "Geometry attribute that stores booleans");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoolAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("BoolAttributeValue", None);
    brna.def_struct_sdna(srna, "MBoolProperty");
    brna.def_struct_ui_text(srna, "Bool Attribute Value", "Bool value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("b"), 0);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_int8(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ByteIntAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "8-bit Integer Attribute", "Geometry attribute that stores 8-bit integers");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "ByteIntAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("ByteIntAttributeValue", None);
    brna.def_struct_sdna(srna, "MInt8Property");
    brna.def_struct_ui_text(srna, "8-bit Integer Attribute Value", "8-bit value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("i"));
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_short2(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Short2Attribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "2D 16-Bit Integer Vector Attribute", "Geometry attribute that stores 2D integer vectors");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Short2AttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("Short2AttributeValue", None);
    brna.def_struct_sdna(srna, "vec2s");
    brna.def_struct_ui_text(srna, "2D 16-Bit Integer Vector Attribute Value", "2D value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Vector", "2D vector");
    brna.def_property_int_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 2);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_int2(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Int2Attribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "2D Integer Vector Attribute", "Geometry attribute that stores 2D integer vectors");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Int2AttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("Int2AttributeValue", None);
    brna.def_struct_sdna(srna, "vec2i");
    brna.def_struct_ui_text(srna, "2D Integer Vector Attribute Value", "2D value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Vector", "2D vector");
    brna.def_property_int_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 2);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_quaternion(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("QuaternionAttribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Quaternion Attribute", "Geometry attribute that stores rotation");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "QuaternionAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("QuaternionAttributeValue", None);
    brna.def_struct_sdna(srna, "vec4f");
    brna.def_struct_ui_text(srna, "Quaternion Attribute Value", "Rotation value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Value", "Quaternion");
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 4);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_float4x4(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Float4x4Attribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "4x4 Matrix Attribute", "Geometry attribute that stores a 4 by 4 float matrix");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Float4x4AttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("Float4x4AttributeValue", None);
    brna.def_struct_sdna(srna, "mat4x4f");
    brna.def_struct_ui_text(srna, "Matrix Attribute Value", "Matrix value in geometry attribute");
    prop = brna.def_property(srna, "value", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_ui_text(prop, "Value", "Matrix");
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_float2(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Float2Attribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Float2 Attribute", "Geometry attribute that stores floating-point 2D vectors");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Float2AttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("Float2AttributeValue", None);
    brna.def_struct_sdna(srna, "vec2f");
    brna.def_struct_ui_text(srna, "Float2 Attribute Value", "2D Vector value in geometry attribute");
    prop = brna.def_property(srna, "vector", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_ui_text(prop, "Vector", "2D vector");
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 2);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute_float4(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Float4Attribute", Some("Attribute"));
    brna.def_struct_ui_text(srna, "Float4 Attribute", "Geometry attribute that stores floating-point 4D vectors");
    prop = brna.def_property(srna, "data", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Float4AttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_Attribute_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_Attribute_data_length"), Some("rna_Attribute_data_lookup_int"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
    srna = brna.def_struct("Float4AttributeValue", None);
    brna.def_struct_sdna(srna, "vec4f");
    brna.def_struct_ui_text(srna, "Float4 Attribute Value", "4D Vector value in geometry attribute");
    prop = brna.def_property(srna, "vector", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_ui_text(prop, "Vector", "4D vector");
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 4);
    brna.def_property_update(prop, 0, Some("rna_Attribute_update_data"));
}

fn rna_def_attribute(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId;
    srna = brna.def_struct("Attribute", None);
    brna.def_struct_ui_text(srna, "Attribute", "Geometry attribute");
    brna.def_struct_path_func(srna, Some("rna_Attribute_path"));
    brna.def_struct_refine_func(srna, Some("rna_Attribute_refine"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_Attribute_name_get"), Some("rna_Attribute_name_length"), Some("rna_Attribute_name_set"));
    brna.def_property_editable_func(prop, Some("rna_Attribute_name_editable"));
    brna.def_property_ui_text(prop, "Name", "Name of the Attribute");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_Attribute_type_get"), None, None);
    brna.def_property_ui_text(prop, "Data Type", "Type of data stored in attribute");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "storage_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attr_storage_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_Attribute_storage_type_get"), None, None);
    brna.def_property_ui_text(prop, "Storage Type", "Method used to store the data");
    brna.def_property_translation_context(prop, Some("Amount"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_enum_funcs(prop, Some("rna_Attribute_domain_get"), None, Some("rna_Attribute_domain_itemf"));
    brna.def_property_ui_text(prop, "Domain", "Domain of the Attribute");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_internal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Attribute_is_internal_get"), None);
    brna.def_property_ui_text(prop, "Is Internal", "The attribute is meant for internal use by Blender");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_required", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Attribute_is_required_get"), None);
    brna.def_property_ui_text(prop, "Is Required", "Whether the attribute can be removed or renamed");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    rna_def_attribute_float(brna);
    rna_def_attribute_float_vector(brna);
    rna_def_attribute_float_color(brna);
    rna_def_attribute_byte_color(brna);
    rna_def_attribute_int(brna);
    rna_def_attribute_short2(brna);
    rna_def_attribute_int2(brna);
    rna_def_attribute_quaternion(brna);
    rna_def_attribute_float4x4(brna);
    rna_def_attribute_string(brna);
    rna_def_attribute_bool(brna);
    rna_def_attribute_float2(brna);
    rna_def_attribute_float4(brna);
    rna_def_attribute_int8(brna);
}

fn rna_def_attribute_group_id_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "new", Some("rna_AttributeGroupID_new"));
    brna.def_function_ui_description(func, "Add attribute to geometry");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", Some("Attribute"), 0, "Name", "Name of geometry attribute");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_attribute_type_items, CD_PROP_FLOAT, "Type", "Attribute type");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "domain", rna_enum_attribute_domain_items, bke::AttrDomain::Point, "Domain", "Type of element that attribute is stored on");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "attribute", "Attribute", "", "New geometry attribute");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_AttributeGroupID_remove"));
    brna.def_function_ui_description(func, "Remove attribute from geometry");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "attribute", "Attribute", "", "Geometry Attribute");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Attribute");
    brna.def_property_ui_text(prop, "Active Attribute", "Active attribute");
    brna.def_property_pointer_funcs(prop, Some("rna_AttributeGroupID_active_get"), Some("rna_AttributeGroupID_active_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_update(prop, 0, Some("rna_AttributeGroup_update_active"));
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Active Attribute Index", "Active attribute index or -1 when none are active");
    brna.def_property_range(prop, -1.0, f64::from(i32::MAX));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_AttributeGroupID_active_index_get"), Some("rna_AttributeGroupID_active_index_set"), Some("rna_AttributeGroupID_active_index_range"));
    brna.def_property_update(prop, 0, Some("rna_AttributeGroup_update_active"));
    func = brna.def_function(srna, "domain_size", Some("rna_AttributeGroupID_domain_size"));
    brna.def_function_ui_description(func, "Get the size of a given domain");
    parm = brna.def_enum(func, "domain", rna_enum_attribute_domain_items, bke::AttrDomain::Point, "Domain", "Type of element that attribute is stored on");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "size", 0, 0, INT_MAX, "Size", "Size of the domain", 0, INT_MAX);
    brna.def_function_return(func, parm);
}

fn rna_def_attribute_group_mesh(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("AttributeGroupMesh", None);
    brna.def_struct_ui_text(srna, "Attribute Group", "Group of geometry attributes");
    brna.def_struct_sdna(srna, "ID");
    rna_def_attribute_group_id_common(brna, srna);
    prop = brna.def_property(srna, "active_color", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Attribute");
    brna.def_property_ui_text(prop, "Active Color", "Active color attribute for display and editing");
    brna.def_property_pointer_funcs(prop, Some("rna_AttributeGroupMesh_active_color_get"), Some("rna_AttributeGroupMesh_active_color_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_update(prop, 0, Some("rna_AttributeGroup_update_active_color"));
    prop = brna.def_property(srna, "active_color_index", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Active Color Index", "Active color attribute index");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_AttributeGroupMesh_active_color_index_get"), Some("rna_AttributeGroupMesh_active_color_index_set"), Some("rna_AttributeGroupMesh_active_color_index_range"));
    brna.def_property_update(prop, 0, Some("rna_AttributeGroup_update_active_color"));
    prop = brna.def_property(srna, "render_color_index", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Active Render Color Index", "The index of the color attribute used as a fallback for rendering");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_AttributeGroupMesh_render_color_index_get"), Some("rna_AttributeGroupMesh_render_color_index_set"), Some("rna_AttributeGroupMesh_render_color_index_range"));
    brna.def_property_update(prop, 0, Some("rna_AttributeGroup_update_active_color"));
    prop = brna.def_property(srna, "default_color_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX);
    brna.def_property_string_funcs(prop, Some("rna_AttributeGroupMesh_default_color_name_get"), Some("rna_AttributeGroupMesh_default_color_name_length"), Some("rna_AttributeGroupMesh_default_color_name_set"));
    brna.def_property_ui_text(prop, "Default Color Attribute", "The name of the default color attribute used as a fallback for rendering");
    prop = brna.def_property(srna, "active_color_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_maxlength(prop, MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX);
    brna.def_property_string_funcs(prop, Some("rna_AttributeGroupMesh_active_color_name_get"), Some("rna_AttributeGroupMesh_active_color_name_length"), Some("rna_AttributeGroupMesh_active_color_name_set"));
    brna.def_property_ui_text(prop, "Active Color Attribute", "The name of the active color attribute for display and editing");
}

fn rna_def_attribute_group_pointcloud(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("AttributeGroupPointCloud", None);
    brna.def_struct_ui_text(srna, "Attribute Group", "Group of geometry attributes");
    brna.def_struct_sdna(srna, "ID");
    rna_def_attribute_group_id_common(brna, srna);
}

fn rna_def_attribute_group_curves(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("AttributeGroupCurves", None);
    brna.def_struct_ui_text(srna, "Attribute Group", "Group of geometry attributes");
    brna.def_struct_sdna(srna, "ID");
    rna_def_attribute_group_id_common(brna, srna);
}

fn rna_def_attribute_group_grease_pencil(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("AttributeGroupGreasePencil", None);
    brna.def_struct_ui_text(srna, "Attribute Group", "Group of geometry attributes");
    brna.def_struct_sdna(srna, "ID");
    rna_def_attribute_group_id_common(brna, srna);
}

fn rna_def_attribute_group_grease_pencil_drawing(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    let mut srna: StructId;
    srna = brna.def_struct("AttributeGroupGreasePencilDrawing", None);
    brna.def_struct_ui_text(srna, "Attribute Group", "Group of geometry attributes");
    brna.def_struct_sdna(srna, "GreasePencilDrawing");
    func = brna.def_function(srna, "new", Some("rna_AttributeGroupGreasePencilDrawing_new"));
    brna.def_function_ui_description(func, "Add attribute to geometry");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", Some("Attribute"), 0, "Name", "Name of geometry attribute");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_attribute_type_items, CD_PROP_FLOAT, "Type", "Attribute type");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "domain", rna_enum_attribute_domain_items, bke::AttrDomain::Point, "Domain", "Type of element that attribute is stored on");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "attribute", "Attribute", "", "New geometry attribute");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_AttributeGroupGreasePencilDrawing_remove"));
    brna.def_function_ui_description(func, "Remove attribute from geometry");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "attribute", "Attribute", "", "Geometry Attribute");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Attribute");
    brna.def_property_ui_text(prop, "Active Attribute", "Active attribute");
    brna.def_property_pointer_funcs(prop, Some("rna_AttributeGroupGreasePencilDrawing_active_get"), Some("rna_AttributeGroupGreasePencilDrawing_active_set"), None, Some("rna_AttributeGroupGreasePencilDrawing_active_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_update(prop, 0, Some("rna_AttributeGroup_update_active"));
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Active Attribute Index", "Active attribute index or -1 when none are active");
    brna.def_property_range(prop, -1.0, f64::from(i32::MAX));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_AttributeGroupGreasePencilDrawing_active_index_get"), Some("rna_AttributeGroupGreasePencilDrawing_active_index_set"), Some("rna_AttributeGroupGreasePencilDrawing_active_index_range"));
    brna.def_property_update(prop, 0, Some("rna_AttributeGroup_update_active"));
    func = brna.def_function(srna, "domain_size", Some("rna_AttributeGroupGreasePencilDrawing_domain_size"));
    brna.def_function_ui_description(func, "Get the size of a given domain");
    parm = brna.def_enum(func, "domain", rna_enum_attribute_domain_items, bke::AttrDomain::Point, "Domain", "Type of element that attribute is stored on");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "size", 0, 0, INT_MAX, "Size", "Size of the domain", 0, INT_MAX);
    brna.def_function_return(func, parm);
}

pub fn rna_def_attributes_common(brna: &mut BlenderRna, srna: StructId, type_: i32) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "attributes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_AttributeGroup_iterator_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_AttributeGroup_iterator_get"), Some("rna_AttributeGroup_length"), None, Some("rna_AttributeGroup_lookup_string"), None);
    brna.def_property_struct_type(prop, "Attribute");
    brna.def_property_ui_text(prop, "Attributes", "Geometry attributes");
    match type_ {
        AttributeOwnerType::Mesh => {
            brna.def_property_srna(prop, "AttributeGroupMesh");
        }
        AttributeOwnerType::PointCloud => {
            brna.def_property_srna(prop, "AttributeGroupPointCloud");
        }
        AttributeOwnerType::Curves => {
            brna.def_property_srna(prop, "AttributeGroupCurves");
        }
        AttributeOwnerType::GreasePencil => {
            brna.def_property_srna(prop, "AttributeGroupGreasePencil");
        }
        AttributeOwnerType::GreasePencilDrawing => {
            brna.def_property_srna(prop, "AttributeGroupGreasePencilDrawing");
        }
        _ => {}
    }
    prop = brna.def_property(srna, "color_attributes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_AttributeGroup_color_iterator_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_AttributeGroup_iterator_get"), Some("rna_AttributeGroup_color_length"), None, None, None);
    brna.def_property_struct_type(prop, "Attribute");
    brna.def_property_ui_text(prop, "Color Attributes", "Geometry color attributes");
    match type_ {
        AttributeOwnerType::Mesh => {
            brna.def_property_srna(prop, "AttributeGroupMesh");
        }
        AttributeOwnerType::PointCloud => {
            brna.def_property_srna(prop, "AttributeGroupPointCloud");
        }
        AttributeOwnerType::Curves => {
            brna.def_property_srna(prop, "AttributeGroupCurves");
        }
        AttributeOwnerType::GreasePencil => {
            brna.def_property_srna(prop, "AttributeGroupGreasePencil");
        }
        AttributeOwnerType::GreasePencilDrawing => {
            brna.def_property_srna(prop, "AttributeGroupGreasePencilDrawing");
        }
        _ => {}
    }
}

pub fn def_attribute(brna: &mut BlenderRna) {
    rna_def_attribute(brna);
    rna_def_attribute_group_mesh(brna);
    rna_def_attribute_group_pointcloud(brna);
    rna_def_attribute_group_curves(brna);
    rna_def_attribute_group_grease_pencil(brna);
    rna_def_attribute_group_grease_pencil_drawing(brna);
}
