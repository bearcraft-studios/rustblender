// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_nodetree.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_node_socket_in_out_items: &[EnumPropertyItem] = &[
    item(SOCK_IN, "IN", 0, "Input", ""),
    item(SOCK_OUT, "OUT", 0, "Output", ""),
];

pub static rna_enum_node_socket_data_type_items: &[EnumPropertyItem] = &[
    item(SOCK_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", ""),
    item(SOCK_INT, "INT", ICON_NODE_SOCKET_INT, "Integer", ""),
    item(SOCK_BOOLEAN, "BOOLEAN", ICON_NODE_SOCKET_BOOLEAN, "Boolean", ""),
    item(SOCK_VECTOR, "VECTOR", ICON_NODE_SOCKET_VECTOR, "Vector", ""),
    item(SOCK_RGBA, "RGBA", ICON_NODE_SOCKET_RGBA, "Color", ""),
    item(SOCK_ROTATION, "ROTATION", ICON_NODE_SOCKET_ROTATION, "Rotation", ""),
    item(SOCK_MATRIX, "MATRIX", ICON_NODE_SOCKET_MATRIX, "Matrix", ""),
    item(SOCK_STRING, "STRING", ICON_NODE_SOCKET_STRING, "String", ""),
    item(SOCK_MENU, "MENU", ICON_NODE_SOCKET_MENU, "Menu", ""),
    item(SOCK_SHADER, "SHADER", ICON_NODE_SOCKET_SHADER, "Shader", ""),
    item(SOCK_OBJECT, "OBJECT", ICON_NODE_SOCKET_OBJECT, "Object", ""),
    item(SOCK_IMAGE, "IMAGE", ICON_NODE_SOCKET_IMAGE, "Image", ""),
    item(SOCK_GEOMETRY, "GEOMETRY", ICON_NODE_SOCKET_GEOMETRY, "Geometry", ""),
    item(SOCK_COLLECTION, "COLLECTION", ICON_NODE_SOCKET_COLLECTION, "Collection", ""),
    item(SOCK_TEXTURE, "TEXTURE", ICON_NODE_SOCKET_TEXTURE, "Texture", ""),
    item(SOCK_MATERIAL, "MATERIAL", ICON_NODE_SOCKET_MATERIAL, "Material", ""),
    item(SOCK_BUNDLE, "BUNDLE", ICON_NODE_SOCKET_BUNDLE, "Bundle", ""),
    item(SOCK_CLOSURE, "CLOSURE", ICON_NODE_SOCKET_CLOSURE, "Closure", ""),
    item(SOCK_FONT, "FONT", ICON_NODE_SOCKET_FONT, "Font", ""),
    item(SOCK_SCENE, "SCENE", ICON_NODE_SOCKET_SCENE, "Scene", ""),
    item(SOCK_TEXT_ID, "TEXT", ICON_NODE_SOCKET_TEXT, "Text", ""),
    item(SOCK_MASK, "MASK", ICON_NODE_SOCKET_MASK, "Mask", ""),
    item(SOCK_SOUND, "SOUND", ICON_NODE_SOCKET_SOUND, "Sound", ""),
    item(SOCK_INT_VECTOR, "INT_VECTOR", ICON_NODE_SOCKET_INT_VECTOR, "Integer Vector", ""),
];

pub static rna_enum_node_color_tag_items: &[EnumPropertyItem] = &[
    item(bke::NodeColorTag::None, "NONE", 0, "None", "Default color tag for new nodes and node groups"),
    item(bke::NodeColorTag::Attribute, "ATTRIBUTE", 0, "Attribute", ""),
    item(bke::NodeColorTag::Color, "COLOR", 0, "Color", ""),
    item(bke::NodeColorTag::Converter, "CONVERTER", 0, "Converter", ""),
    item(bke::NodeColorTag::Distort, "DISTORT", 0, "Distort", ""),
    item(bke::NodeColorTag::Filter, "FILTER", 0, "Filter", ""),
    item(bke::NodeColorTag::Geometry, "GEOMETRY", 0, "Geometry", ""),
    item(bke::NodeColorTag::Input, "INPUT", 0, "Input", ""),
    item(bke::NodeColorTag::Matte, "MATTE", 0, "Matte", ""),
    item(bke::NodeColorTag::Output, "OUTPUT", 0, "Output", ""),
    item(bke::NodeColorTag::Script, "SCRIPT", 0, "Script", ""),
    item(bke::NodeColorTag::Shader, "SHADER", 0, "Shader", ""),
    item(bke::NodeColorTag::Texture, "TEXTURE", 0, "Texture", ""),
    item(bke::NodeColorTag::Vector, "VECTOR", 0, "Vector", ""),
    item(bke::NodeColorTag::Pattern, "PATTERN", 0, "Pattern", ""),
    item(bke::NodeColorTag::Interface, "INTERFACE", 0, "Interface", ""),
    item(bke::NodeColorTag::Group, "GROUP", 0, "Group", ""),
];

pub static rna_enum_mapping_type_items: &[EnumPropertyItem] = &[
    item(NODE_MAPPING_TYPE_POINT, "POINT", 0, "Point", "Transform a point"),
    item(NODE_MAPPING_TYPE_TEXTURE, "TEXTURE", 0, "Texture", "Transform a texture by inverse mapping the texture coordinate"),
    item(NODE_MAPPING_TYPE_VECTOR, "VECTOR", 0, "Vector", "Transform a direction vector (Location is ignored)"),
    item(NODE_MAPPING_TYPE_NORMAL, "NORMAL", 0, "Normal", "Transform a unit normal vector (Location is ignored)"),
];

pub(crate) static rna_enum_vector_rotate_type_items: &[EnumPropertyItem] = &[
    item(NODE_VECTOR_ROTATE_TYPE_AXIS, "AXIS_ANGLE", 0, "Axis Angle", "Rotate a point using axis angle"),
    item(NODE_VECTOR_ROTATE_TYPE_AXIS_X, "X_AXIS", 0, "X Axis", "Rotate a point using X axis"),
    item(NODE_VECTOR_ROTATE_TYPE_AXIS_Y, "Y_AXIS", 0, "Y Axis", "Rotate a point using Y axis"),
    item(NODE_VECTOR_ROTATE_TYPE_AXIS_Z, "Z_AXIS", 0, "Z Axis", "Rotate a point using Z axis"),
    item(NODE_VECTOR_ROTATE_TYPE_EULER_XYZ, "EULER_XYZ", 0, "Euler", "Rotate a point using XYZ order"),
];

pub static rna_enum_node_math_items: &[EnumPropertyItem] = &[
    item_opt(0, "", 0, Some("Functions"), None),
    item(NODE_MATH_ADD, "ADD", 0, "Add", "A + B"),
    item(NODE_MATH_SUBTRACT, "SUBTRACT", 0, "Subtract", "A - B"),
    item(NODE_MATH_MULTIPLY, "MULTIPLY", 0, "Multiply", "A * B"),
    item(NODE_MATH_DIVIDE, "DIVIDE", 0, "Divide", "A / B"),
    item(NODE_MATH_MULTIPLY_ADD, "MULTIPLY_ADD", 0, "Multiply Add", "A * B + C"),
    item_opt(0, "", 0, None, None),
    item(NODE_MATH_POWER, "POWER", 0, "Power", "A power B"),
    item(NODE_MATH_LOGARITHM, "LOGARITHM", 0, "Logarithm", "Logarithm A base B"),
    item(NODE_MATH_SQRT, "SQRT", 0, "Square Root", "Square root of A"),
    item(NODE_MATH_INV_SQRT, "INVERSE_SQRT", 0, "Inverse Square Root", "1 / Square root of A"),
    item(NODE_MATH_ABSOLUTE, "ABSOLUTE", 0, "Absolute", "Magnitude of A"),
    item(NODE_MATH_EXPONENT, "EXPONENT", 0, "Exponent", "exp(A)"),
    item_opt(0, "", 0, Some("Comparison"), None),
    item(NODE_MATH_MINIMUM, "MINIMUM", 0, "Minimum", "The minimum from A and B"),
    item(NODE_MATH_MAXIMUM, "MAXIMUM", 0, "Maximum", "The maximum from A and B"),
    item(NODE_MATH_LESS_THAN, "LESS_THAN", 0, "Less Than", "1 if A < B else 0"),
    item(NODE_MATH_GREATER_THAN, "GREATER_THAN", 0, "Greater Than", "1 if A > B else 0"),
    item(NODE_MATH_SIGN, "SIGN", 0, "Sign", "Returns the sign of A"),
    item(NODE_MATH_COMPARE, "COMPARE", 0, "Compare", "1 if (A == B) within tolerance C else 0"),
    item(NODE_MATH_SMOOTH_MIN, "SMOOTH_MIN", 0, "Smooth Minimum", "The minimum from A and B with smoothing C"),
    item(NODE_MATH_SMOOTH_MAX, "SMOOTH_MAX", 0, "Smooth Maximum", "The maximum from A and B with smoothing C"),
    item_opt(0, "", 0, Some("Rounding"), None),
    item(NODE_MATH_ROUND, "ROUND", 0, "Round", "Round A to the nearest integer. Round upward if the fraction part is 0.5"),
    item(NODE_MATH_FLOOR, "FLOOR", 0, "Floor", "The largest integer smaller than or equal A"),
    item(NODE_MATH_CEIL, "CEIL", 0, "Ceil", "The smallest integer greater than or equal A"),
    item(NODE_MATH_TRUNC, "TRUNC", 0, "Truncate", "The integer part of A, removing fractional digits"),
    item_opt(0, "", 0, None, None),
    item(NODE_MATH_FRACTION, "FRACT", 0, "Fraction", "The fraction part of A"),
    item(NODE_MATH_MODULO, "MODULO", 0, "Truncated Modulo", "The remainder of truncated division using fmod(A,B)"),
    item(NODE_MATH_FLOORED_MODULO, "FLOORED_MODULO", 0, "Floored Modulo", "The remainder of floored division"),
    item(NODE_MATH_WRAP, "WRAP", 0, "Wrap", "Wrap value to range, wrap(A,B)"),
    item(NODE_MATH_SNAP, "SNAP", 0, "Snap", "Snap to increment, snap(A,B)"),
    item(NODE_MATH_PINGPONG, "PINGPONG", 0, "Ping-Pong", "Wraps a value and reverses every other cycle (A,B)"),
    item_opt(0, "", 0, Some("Trigonometric"), None),
    item(NODE_MATH_SINE, "SINE", 0, "Sine", "sin(A)"),
    item(NODE_MATH_COSINE, "COSINE", 0, "Cosine", "cos(A)"),
    item(NODE_MATH_TANGENT, "TANGENT", 0, "Tangent", "tan(A)"),
    item_opt(0, "", 0, None, None),
    item(NODE_MATH_ARCSINE, "ARCSINE", 0, "Arcsine", "arcsin(A)"),
    item(NODE_MATH_ARCCOSINE, "ARCCOSINE", 0, "Arccosine", "arccos(A)"),
    item(NODE_MATH_ARCTANGENT, "ARCTANGENT", 0, "Arctangent", "arctan(A)"),
    item(NODE_MATH_ARCTAN2, "ARCTAN2", 0, "Arctan2", "The signed angle arctan(A / B)"),
    item_opt(0, "", 0, None, None),
    item(NODE_MATH_SINH, "SINH", 0, "Hyperbolic Sine", "sinh(A)"),
    item(NODE_MATH_COSH, "COSH", 0, "Hyperbolic Cosine", "cosh(A)"),
    item(NODE_MATH_TANH, "TANH", 0, "Hyperbolic Tangent", "tanh(A)"),
    item_opt(0, "", 0, Some("Conversion"), None),
    item(NODE_MATH_RADIANS, "RADIANS", 0, "To Radians", "Convert from degrees to radians"),
    item(NODE_MATH_DEGREES, "DEGREES", 0, "To Degrees", "Convert from radians to degrees"),
];

pub static rna_enum_node_vec_math_items: &[EnumPropertyItem] = &[
    item(NODE_VECTOR_MATH_ADD, "ADD", 0, "Add", "A + B"),
    item(NODE_VECTOR_MATH_SUBTRACT, "SUBTRACT", 0, "Subtract", "A - B"),
    item(NODE_VECTOR_MATH_MULTIPLY, "MULTIPLY", 0, "Multiply", "Entry-wise multiply"),
    item(NODE_VECTOR_MATH_DIVIDE, "DIVIDE", 0, "Divide", "Entry-wise divide"),
    item(NODE_VECTOR_MATH_MULTIPLY_ADD, "MULTIPLY_ADD", 0, "Multiply Add", "A * B + C"),
    item_opt(0, "", 0, None, None),
    item(NODE_VECTOR_MATH_CROSS_PRODUCT, "CROSS_PRODUCT", 0, "Cross Product", "A cross B"),
    item(NODE_VECTOR_MATH_PROJECT, "PROJECT", 0, "Project", "Project A onto B"),
    item(NODE_VECTOR_MATH_REFLECT, "REFLECT", 0, "Reflect", "Reflect A around the normal B. B does not need to be normalized."),
    item(NODE_VECTOR_MATH_REFRACT, "REFRACT", 0, "Refract", "For a given incident vector A, surface normal B and ratio of indices of refraction, Ior, refract returns the refraction vector, R"),
    item(NODE_VECTOR_MATH_FACEFORWARD, "FACEFORWARD", 0, "Faceforward", "Orients a vector A to point away from a surface B as defined by its normal C. Returns (dot(B, C) < 0) ? A : -A"),
    item(NODE_VECTOR_MATH_DOT_PRODUCT, "DOT_PRODUCT", 0, "Dot Product", "A dot B"),
    item_opt(0, "", 0, None, None),
    item(NODE_VECTOR_MATH_DISTANCE, "DISTANCE", 0, "Distance", "Distance between A and B"),
    item(NODE_VECTOR_MATH_LENGTH, "LENGTH", 0, "Length", "Length of A"),
    item(NODE_VECTOR_MATH_SCALE, "SCALE", 0, "Scale", "A multiplied by Scale"),
    item(NODE_VECTOR_MATH_NORMALIZE, "NORMALIZE", 0, "Normalize", "Normalize A"),
    item_opt(0, "", 0, None, None),
    item(NODE_VECTOR_MATH_ABSOLUTE, "ABSOLUTE", 0, "Absolute", "Entry-wise absolute"),
    item(NODE_VECTOR_MATH_POWER, "POWER", 0, "Power", "Entry-wise power"),
    item(NODE_VECTOR_MATH_SIGN, "SIGN", 0, "Sign", "Entry-wise sign"),
    item(NODE_VECTOR_MATH_MINIMUM, "MINIMUM", 0, "Minimum", "Entry-wise minimum"),
    item(NODE_VECTOR_MATH_MAXIMUM, "MAXIMUM", 0, "Maximum", "Entry-wise maximum"),
    item(NODE_VECTOR_MATH_ROUND, "ROUND", 0, "Round", "Entry-wise round to the nearest integer. Round upward if the fraction part is 0.5"),
    item(NODE_VECTOR_MATH_FLOOR, "FLOOR", 0, "Floor", "Entry-wise floor"),
    item(NODE_VECTOR_MATH_CEIL, "CEIL", 0, "Ceil", "Entry-wise ceil"),
    item(NODE_VECTOR_MATH_FRACTION, "FRACTION", 0, "Fraction", "The fraction part of A entry-wise"),
    item(NODE_VECTOR_MATH_MODULO, "MODULO", 0, "Modulo", "Entry-wise modulo using fmod(A,B)"),
    item(NODE_VECTOR_MATH_WRAP, "WRAP", 0, "Wrap", "Entry-wise wrap(A,B)"),
    item(NODE_VECTOR_MATH_SNAP, "SNAP", 0, "Snap", "Round A to the largest integer multiple of B less than or equal A"),
    item_opt(0, "", 0, None, None),
    item(NODE_VECTOR_MATH_SINE, "SINE", 0, "Sine", "Entry-wise sin(A)"),
    item(NODE_VECTOR_MATH_COSINE, "COSINE", 0, "Cosine", "Entry-wise cos(A)"),
    item(NODE_VECTOR_MATH_TANGENT, "TANGENT", 0, "Tangent", "Entry-wise tan(A)"),
];

pub static rna_enum_node_boolean_math_items: &[EnumPropertyItem] = &[
    item(NODE_BOOLEAN_MATH_AND, "AND", 0, "And", "True when both inputs are true"),
    item(NODE_BOOLEAN_MATH_OR, "OR", 0, "Or", "True when at least one input is true"),
    item(NODE_BOOLEAN_MATH_NOT, "NOT", 0, "Not", "Opposite of the input"),
    item_opt(0, "", 0, None, None),
    item(NODE_BOOLEAN_MATH_NAND, "NAND", 0, "Not And", "True when at least one input is false"),
    item(NODE_BOOLEAN_MATH_NOR, "NOR", 0, "Nor", "True when both inputs are false"),
    item(NODE_BOOLEAN_MATH_XNOR, "XNOR", 0, "Equal", "True when both inputs are equal (exclusive nor)"),
    item(NODE_BOOLEAN_MATH_XOR, "XOR", 0, "Not Equal", "True when both inputs are different (exclusive or)"),
    item_opt(0, "", 0, None, None),
    item(NODE_BOOLEAN_MATH_IMPLY, "IMPLY", 0, "Imply", "True unless the first input is true and the second is false"),
    item(NODE_BOOLEAN_MATH_NIMPLY, "NIMPLY", 0, "Subtract", "True when the first input is true and the second is false (not imply)"),
];

pub static rna_enum_node_integer_math_items: &[EnumPropertyItem] = &[
    item_opt(0, "", 0, Some("Functions"), None),
    item(NODE_INTEGER_MATH_ADD, "ADD", 0, "Add", "A + B"),
    item(NODE_INTEGER_MATH_SUBTRACT, "SUBTRACT", 0, "Subtract", "A - B"),
    item(NODE_INTEGER_MATH_MULTIPLY, "MULTIPLY", 0, "Multiply", "A * B"),
    item(NODE_INTEGER_MATH_DIVIDE, "DIVIDE", 0, "Divide", "A / B"),
    item(NODE_INTEGER_MATH_MULTIPLY_ADD, "MULTIPLY_ADD", 0, "Multiply Add", "A * B + C"),
    item_opt(0, "", 0, None, None),
    item(NODE_INTEGER_MATH_ABSOLUTE, "ABSOLUTE", 0, "Absolute", "Non-negative value of A, abs(A)"),
    item(NODE_INTEGER_MATH_NEGATE, "NEGATE", 0, "Negate", "-A"),
    item(NODE_INTEGER_MATH_POWER, "POWER", 0, "Power", "A power B, pow(A,B)"),
    item_opt(0, "", 0, Some("Comparison"), None),
    item(NODE_INTEGER_MATH_MINIMUM, "MINIMUM", 0, "Minimum", "The minimum value from A and B, min(A,B)"),
    item(NODE_INTEGER_MATH_MAXIMUM, "MAXIMUM", 0, "Maximum", "The maximum value from A and B, max(A,B)"),
    item(NODE_INTEGER_MATH_SIGN, "SIGN", 0, "Sign", "Return the sign of A, sign(A)"),
    item_opt(0, "", 0, Some("Rounding"), None),
    item(NODE_INTEGER_MATH_DIVIDE_ROUND, "DIVIDE_ROUND", 0, "Divide Round", "Divide and round result toward zero"),
    item(NODE_INTEGER_MATH_DIVIDE_FLOOR, "DIVIDE_FLOOR", 0, "Divide Floor", "Divide and floor to the largest integer smaller than or equal to the result"),
    item(NODE_INTEGER_MATH_DIVIDE_CEIL, "DIVIDE_CEIL", 0, "Divide Ceiling", "Divide and ceil to the smallest integer greater than or equal to the result"),
    item_opt(0, "", 0, None, None),
    item(NODE_INTEGER_MATH_FLOORED_MODULO, "FLOORED_MODULO", 0, "Floored Modulo", "Modulo that is periodic for both negative and positive operands"),
    item(NODE_INTEGER_MATH_MODULO, "MODULO", 0, "Modulo", "Modulo which is the remainder of A / B"),
    item_opt(0, "", 0, None, None),
    item(NODE_INTEGER_MATH_GCD, "GCD", 0, "Greatest Common Divisor", "The largest positive integer that divides into each of the values A and B, e.g. GCD(8,12) = 4"),
    item(NODE_INTEGER_MATH_LCM, "LCM", 0, "Least Common Multiple", "The smallest positive integer that is divisible by both A and B, e.g. LCM(6,10) = 30"),
];

pub static rna_enum_node_compare_operation_items: &[EnumPropertyItem] = &[
    item(NODE_COMPARE_LESS_THAN, "LESS_THAN", 0, "Less Than", "True when the first input is smaller than second input"),
    item(NODE_COMPARE_LESS_EQUAL, "LESS_EQUAL", 0, "Less Than or Equal", "True when the first input is smaller than the second input or equal"),
    item(NODE_COMPARE_GREATER_THAN, "GREATER_THAN", 0, "Greater Than", "True when the first input is greater than the second input"),
    item(NODE_COMPARE_GREATER_EQUAL, "GREATER_EQUAL", 0, "Greater Than or Equal", "True when the first input is greater than the second input or equal"),
    item(NODE_COMPARE_EQUAL, "EQUAL", 0, "Equal", "True when both inputs are approximately equal"),
    item(NODE_COMPARE_NOT_EQUAL, "NOT_EQUAL", 0, "Not Equal", "True when both inputs are not approximately equal"),
    item(NODE_COMPARE_COLOR_BRIGHTER, "BRIGHTER", 0, "Brighter", "True when the first input is brighter"),
    item(NODE_COMPARE_COLOR_DARKER, "DARKER", 0, "Darker", "True when the first input is darker"),
];

pub static rna_enum_node_float_to_int_items: &[EnumPropertyItem] = &[
    item(FN_NODE_FLOAT_TO_INT_ROUND, "ROUND", 0, "Round", "Round the float up or down to the nearest integer"),
    item(FN_NODE_FLOAT_TO_INT_FLOOR, "FLOOR", 0, "Floor", "Round the float down to the next smallest integer"),
    item(FN_NODE_FLOAT_TO_INT_CEIL, "CEILING", 0, "Ceiling", "Round the float up to the next largest integer"),
    item(FN_NODE_FLOAT_TO_INT_TRUNCATE, "TRUNCATE", 0, "Truncate", "Round the float to the closest integer in the direction of zero (floor if positive; ceiling if negative)"),
];

pub static rna_enum_node_map_range_items: &[EnumPropertyItem] = &[
    item(NODE_MAP_RANGE_LINEAR, "LINEAR", 0, "Linear", "Linear interpolation between From Min and From Max values"),
    item(NODE_MAP_RANGE_STEPPED, "STEPPED", 0, "Stepped Linear", "Stepped linear interpolation between From Min and From Max values"),
    item(NODE_MAP_RANGE_SMOOTHSTEP, "SMOOTHSTEP", 0, "Smooth Step", "Smooth Hermite edge interpolation between From Min and From Max values"),
    item(NODE_MAP_RANGE_SMOOTHERSTEP, "SMOOTHERSTEP", 0, "Smoother Step", "Smoother Hermite edge interpolation between From Min and From Max values"),
];

pub static rna_enum_node_clamp_items: &[EnumPropertyItem] = &[
    item(NODE_CLAMP_MINMAX, "MINMAX", 0, "Min Max", "Constrain value between min and max"),
    item(NODE_CLAMP_RANGE, "RANGE", 0, "Range", "Constrain value between min and max, swapping arguments when min > max"),
];

pub(crate) static rna_enum_node_tex_dimensions_items: &[EnumPropertyItem] = &[
    item(1, "1D", 0, "1D", "Use the scalar value W as input"),
    item(2, "2D", 0, "2D", "Use the 2D vector (X, Y) as input. The Z component is ignored."),
    item(3, "3D", 0, "3D", "Use the 3D vector (X, Y, Z) as input"),
    item(4, "4D", 0, "4D", "Use the 4D vector (X, Y, Z, W) as input"),
];

pub(crate) static rna_node_geometry_curve_handle_type_items: &[EnumPropertyItem] = &[
    item(GEO_NODE_CURVE_HANDLE_FREE, "FREE", ICON_HANDLE_FREE, "Free", "The handle can be moved anywhere, and does not influence the point's other handle"),
    item(GEO_NODE_CURVE_HANDLE_AUTO, "AUTO", ICON_HANDLE_AUTO, "Auto", "The location is automatically calculated to be smooth"),
    item(GEO_NODE_CURVE_HANDLE_VECTOR, "VECTOR", ICON_HANDLE_VECTOR, "Vector", "The location is calculated to point to the next/previous control point"),
    item(GEO_NODE_CURVE_HANDLE_ALIGN, "ALIGN", ICON_HANDLE_ALIGNED, "Align", "The location is constrained to point in the opposite direction as the other handle"),
];

pub static rna_enum_node_geometry_curve_handle_side_items: &[EnumPropertyItem] = &[
    item(GEO_NODE_CURVE_HANDLE_LEFT, "LEFT", ICON_NONE, "Left", "Use the left handles"),
    item(GEO_NODE_CURVE_HANDLE_RIGHT, "RIGHT", ICON_NONE, "Right", "Use the right handles"),
];

pub static rna_enum_node_combsep_color_items: &[EnumPropertyItem] = &[
    item(NODE_COMBSEP_COLOR_RGB, "RGB", ICON_NONE, "RGB", "Use RGB (Red, Green, Blue) color processing"),
    item(NODE_COMBSEP_COLOR_HSV, "HSV", ICON_NONE, "HSV", "Use HSV (Hue, Saturation, Value) color processing"),
    item(NODE_COMBSEP_COLOR_HSL, "HSL", ICON_NONE, "HSL", "Use HSL (Hue, Saturation, Lightness) color processing"),
];

pub(crate) static rna_enum_mix_data_type_items: &[EnumPropertyItem] = &[
    item(SOCK_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", ""),
    item(SOCK_VECTOR, "VECTOR", ICON_NODE_SOCKET_VECTOR, "Vector", ""),
    item(SOCK_RGBA, "RGBA", ICON_NODE_SOCKET_RGBA, "Color", ""),
    item(SOCK_ROTATION, "ROTATION", ICON_NODE_SOCKET_ROTATION, "Rotation", ""),
];

pub static rna_enum_node_geometry_mesh_circle_fill_type_items: &[EnumPropertyItem] = &[
    item(GEO_NODE_MESH_CIRCLE_FILL_NONE, "NONE", 0, "None", ""),
    item(GEO_NODE_MESH_CIRCLE_FILL_NGON, "NGON", 0, "N-Gon", ""),
    item(GEO_NODE_MESH_CIRCLE_FILL_TRIANGLE_FAN, "TRIANGLE_FAN", 0, "Triangles", ""),
];

pub static rna_enum_geometry_nodes_gizmo_color_items: &[EnumPropertyItem] = &[
    item(GEO_NODE_GIZMO_COLOR_PRIMARY, "PRIMARY", 0, "Primary", ""),
    item(GEO_NODE_GIZMO_COLOR_SECONDARY, "SECONDARY", 0, "Secondary", ""),
    item(GEO_NODE_GIZMO_COLOR_X, "X", 0, "X", ""),
    item(GEO_NODE_GIZMO_COLOR_Y, "Y", 0, "Y", ""),
    item(GEO_NODE_GIZMO_COLOR_Z, "Z", 0, "Z", ""),
];

pub static rna_enum_geometry_nodes_linear_gizmo_draw_style_items: &[EnumPropertyItem] = &[
    item(GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_ARROW, "ARROW", 0, "Arrow", ""),
    item(GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_CROSS, "CROSS", 0, "Cross", ""),
    item(GEO_NODE_LINEAR_GIZMO_DRAW_STYLE_BOX, "BOX", 0, "Box", ""),
];

pub static rna_enum_node_compositor_extension_items: &[EnumPropertyItem] = &[
    item(CMP_NODE_EXTENSION_MODE_CLIP, "CLIP", 0, "Clip", "Areas outside of the image are filled with zero"),
    item(CMP_NODE_EXTENSION_MODE_EXTEND, "EXTEND", 0, "Extend", "Areas outside of the image are filled with the closest boundary pixel in the image"),
    item(CMP_NODE_EXTENSION_MODE_REPEAT, "REPEAT", 0, "Repeat", "Areas outside of the image are filled with repetitions of the image"),
];

pub static rna_enum_node_compositor_interpolation_items: &[EnumPropertyItem] = &[
    item(CMP_NODE_INTERPOLATION_NEAREST, "NEAREST", 0, "Nearest", "Use Nearest interpolation"),
    item(CMP_NODE_INTERPOLATION_BILINEAR, "BILINEAR", 0, "Bilinear", "Use Bilinear interpolation"),
    item(CMP_NODE_INTERPOLATION_BICUBIC, "BICUBIC", 0, "Bicubic", "Use Cubic B-Spline interpolation"),
    item(CMP_NODE_INTERPOLATION_ANISOTROPIC, "ANISOTROPIC", 0, "Anisotropic", "Use Anisotropic interpolation"),
];

pub static rna_enum_node_grease_pencil_merge_mode_items: &[EnumPropertyItem] = &[
    item(GEO_NODE_MERGE_LAYERS_BY_NAME, "MERGE_BY_NAME", 0, "By Name", "Combine all layers which have the same name"),
    item(GEO_NODE_MERGE_LAYERS_BY_ID, "MERGE_BY_ID", 0, "By Group ID", "Provide a custom group ID for each layer and all layers with the same ID will be merged into one"),
];

pub static rna_enum_node_grease_pencil_stroke_type_items: &[EnumPropertyItem] = &[
    item(GEO_NODE_GREASE_PENCIL_STROKE, "STROKE", ICON_GP_DRAW_STROKE, "Stroke", "Set the color and opacity for the points of the stroke"),
    item(GEO_NODE_GREASE_PENCIL_FILL, "FILL", ICON_GP_DRAW_FILL, "Fill", "Set the color and opacity for the stroke fills"),
    item(GEO_NODE_GREASE_PENCIL_BOTH, "BOTH", ICON_GP_DRAW_BOTH, "Both", "Set the color and opacity for stroke points and fills together"),
];

pub(crate) static rna_enum_shader_attribute_type_items: &[EnumPropertyItem] = &[
    item(SHD_ATTRIBUTE_GEOMETRY, "GEOMETRY", 0, "Geometry", "The attribute is associated with the object geometry, and its value varies from vertex to vertex, or within the object volume"),
    item(SHD_ATTRIBUTE_OBJECT, "OBJECT", 0, "Object", "The attribute is associated with the object or mesh data-block itself, and its value is uniform"),
    item(SHD_ATTRIBUTE_INSTANCER, "INSTANCER", 0, "Instancer", "The attribute is associated with the instancer particle system or object, falling back to the Object mode if the attribute isn't found, or the object is not instanced"),
    item(SHD_ATTRIBUTE_VIEW_LAYER, "VIEW_LAYER", 0, "View Layer", "The attribute is associated with the View Layer, Scene or World that is being rendered"),
    item(SHD_ATTRIBUTE_LIGHT, "LIGHT", 0, "Light", "The attribute is associated with the Light that is being rendered"),
];

pub(crate) static rna_enum_shader_vect_transform_space_items: &[EnumPropertyItem] = &[
    item(SHD_VECT_TRANSFORM_SPACE_WORLD, "WORLD", 0, "World", ""),
    item(SHD_VECT_TRANSFORM_SPACE_OBJECT, "OBJECT", 0, "Object", ""),
    item(SHD_VECT_TRANSFORM_SPACE_CAMERA, "CAMERA", 0, "Camera", ""),
    item(SHD_VECT_TRANSFORM_SPACE_LIGHT, "LIGHT", 0, "Light", ""),
];

pub(crate) static prop_shader_output_target_items: &[EnumPropertyItem] = &[
    item(SHD_OUTPUT_ALL, "ALL", 0, "All", "Use shaders for all renderers and viewports, unless there exists a more specific output"),
    item(SHD_OUTPUT_EEVEE, "EEVEE", 0, "EEVEE", "Use shaders for EEVEE renderer"),
    item(SHD_OUTPUT_CYCLES, "CYCLES", 0, "Cycles", "Use shaders for Cycles renderer"),
];

pub(crate) static node_cryptomatte_layer_name_items: &[EnumPropertyItem] = &[
    item(0, "CryptoObject", 0, "Object", "Use Object layer"),
    item(1, "CryptoMaterial", 0, "Material", "Use Material layer"),
    item(2, "CryptoAsset", 0, "Asset", "Use Asset layer"),
];

pub(crate) static prop_image_layer_items: &[EnumPropertyItem] = &[
    item(0, "PLACEHOLDER", 0, "Placeholder", ""),
];

pub(crate) static prop_image_view_items: &[EnumPropertyItem] = &[
    item(0, "ALL", 0, "All", ""),
];

pub(crate) static prop_view_layer_items: &[EnumPropertyItem] = &[
    item(0, "PLACEHOLDER", 0, "Placeholder", ""),
];

pub(crate) static node_ycc_items: &[EnumPropertyItem] = &[
    item(0, "ITUBT601", 0, "ITU 601", ""),
    item(1, "ITUBT709", 0, "ITU 709", ""),
    item(2, "JFIF", 0, "JPEG", ""),
];

pub(crate) static node_metallic_distribution_items: &[EnumPropertyItem] = &[
    item(SHD_GLOSSY_BECKMANN, "BECKMANN", 0, "Beckmann", ""),
    item(SHD_GLOSSY_GGX, "GGX", 0, "GGX", ""),
    item(SHD_GLOSSY_MULTI_GGX, "MULTI_GGX", 0, "Multiscatter GGX", "GGX with additional correction to account for multiple scattering, preserve energy and prevent unexpected darkening at high roughness"),
];

pub(crate) static node_metallic_fresnel_type_items: &[EnumPropertyItem] = &[
    item(SHD_PHYSICAL_CONDUCTOR, "PHYSICAL_CONDUCTOR", 0, "Physical Conductor", "Fresnel conductor based on the complex refractive index per color channel"),
    item(SHD_CONDUCTOR_F82, "F82", 0, "F82 Tint", "An approximation of the Fresnel conductor curve based on the colors at perpendicular and near-grazing (roughly 82°) angles"),
];

pub(crate) static node_glossy_items: &[EnumPropertyItem] = &[
    item(SHD_GLOSSY_BECKMANN, "BECKMANN", 0, "Beckmann", ""),
    item(SHD_GLOSSY_GGX, "GGX", 0, "GGX", ""),
    item(SHD_GLOSSY_ASHIKHMIN_SHIRLEY, "ASHIKHMIN_SHIRLEY", 0, "Ashikhmin-Shirley", ""),
    item(SHD_GLOSSY_MULTI_GGX, "MULTI_GGX", 0, "Multiscatter GGX", "GGX with additional correction to account for multiple scattering, preserve energy and prevent unexpected darkening at high roughness"),
];

pub(crate) static node_glass_items: &[EnumPropertyItem] = &[
    item(SHD_GLOSSY_BECKMANN, "BECKMANN", 0, "Beckmann", ""),
    item(SHD_GLOSSY_GGX, "GGX", 0, "GGX", ""),
    item(SHD_GLOSSY_MULTI_GGX, "MULTI_GGX", 0, "Multiscatter GGX", "GGX with additional correction to account for multiple scattering, preserve energy and prevent unexpected darkening at high roughness"),
];

pub(crate) static node_refraction_items: &[EnumPropertyItem] = &[
    item(SHD_GLOSSY_BECKMANN, "BECKMANN", 0, "Beckmann", ""),
    item(SHD_GLOSSY_GGX, "GGX", 0, "GGX", ""),
];

pub(crate) static node_sheen_items: &[EnumPropertyItem] = &[
    item(SHD_SHEEN_ASHIKHMIN, "ASHIKHMIN", 0, "Ashikhmin", "Classic Ashikhmin velvet (legacy model)"),
    item(SHD_SHEEN_MICROFIBER, "MICROFIBER", 0, "Microfiber", "Microflake-based model of multiple scattering between normal-oriented fibers"),
];

pub(crate) static node_toon_items: &[EnumPropertyItem] = &[
    item(SHD_TOON_DIFFUSE, "DIFFUSE", 0, "Diffuse", "Use diffuse BSDF"),
    item(SHD_TOON_GLOSSY, "GLOSSY", 0, "Glossy", "Use glossy BSDF"),
];

pub(crate) static node_hair_items: &[EnumPropertyItem] = &[
    item(SHD_HAIR_REFLECTION, "Reflection", 0, "Reflection", "The light that bounces off the surface of the hair"),
    item(SHD_HAIR_TRANSMISSION, "Transmission", 0, "Transmission", "The light that passes through the hair and exits on the other side"),
];

pub(crate) static node_principled_hair_model_items: &[EnumPropertyItem] = &[
    item(SHD_PRINCIPLED_HAIR_CHIANG, "CHIANG", 0, "Chiang", "Near-field hair scattering model by Chiang et al. 2016, suitable for close-up looks, but is more noisy when viewing from a distance."),
    item(SHD_PRINCIPLED_HAIR_HUANG, "HUANG", 0, "Huang", "Multi-scale hair scattering model by Huang et al. 2022, suitable for viewing both up close and from a distance, supports elliptical cross-sections and has more precise highlight in forward scattering directions."),
];

pub(crate) static node_principled_hair_parametrization_items: &[EnumPropertyItem] = &[
    item(SHD_PRINCIPLED_HAIR_DIRECT_ABSORPTION, "ABSORPTION", 0, "Absorption Coefficient", "Directly set the absorption coefficient \"sigma_a\" (this is not the most intuitive way to color hair)"),
    item(SHD_PRINCIPLED_HAIR_PIGMENT_CONCENTRATION, "MELANIN", 0, "Melanin Concentration", "Define the melanin concentrations below to get the most realistic-looking hair (you can get the concentrations for different types of hair online)"),
    item(SHD_PRINCIPLED_HAIR_REFLECTANCE, "COLOR", 0, "Direct Coloring", "Choose the color of your preference, and the shader will approximate the absorption coefficient to render lookalike hair"),
];

pub(crate) static node_script_mode_items: &[EnumPropertyItem] = &[
    item(NODE_SCRIPT_INTERNAL, "INTERNAL", 0, "Internal", "Use internal text data-block"),
    item(NODE_SCRIPT_EXTERNAL, "EXTERNAL", 0, "External", "Use external .osl or .oso file"),
];

pub(crate) static node_ies_mode_items: &[EnumPropertyItem] = &[
    item(NODE_IES_INTERNAL, "INTERNAL", 0, "Internal", "Use internal text data-block"),
    item(NODE_IES_EXTERNAL, "EXTERNAL", 0, "External", "Use external .ies file"),
];

pub(crate) static node_principled_distribution_items: &[EnumPropertyItem] = &[
    item(SHD_GLOSSY_GGX, "GGX", 0, "GGX", ""),
    item(SHD_GLOSSY_MULTI_GGX, "MULTI_GGX", 0, "Multiscatter GGX", "GGX with additional correction to account for multiple scattering, preserve energy and prevent unexpected darkening at high roughness"),
];

pub(crate) static node_light_evaluation_mode_items: &[EnumPropertyItem] = &[
    item(SHD_LIGHT_EVAL_DIFFUSE, "DIFFUSE", 0, "Diffuse", ""),
    item(SHD_LIGHT_EVAL_GLOSSY, "GLOSSY", 0, "Glossy", ""),
];

pub(crate) static node_subsurface_method_items: &[EnumPropertyItem] = &[
    item(SHD_SUBSURFACE_BURLEY, "BURLEY", 0, "Christensen-Burley", "Approximation to physically based volume scattering"),
    item(SHD_SUBSURFACE_RANDOM_WALK, "RANDOM_WALK", 0, "Random Walk", "Volumetric approximation to physically based volume scattering, using the scattering radius as specified"),
    item(SHD_SUBSURFACE_RANDOM_WALK_SKIN, "RANDOM_WALK_SKIN", 0, "Random Walk (Skin)", "Volumetric approximation to physically based volume scattering, with scattering radius automatically adjusted to match color textures. Designed for skin shading."),
    item(SHD_SUBSURFACE_RANDOM_WALK_LEGACY, "RANDOM_WALK_LEGACY", 0, "Random Walk (Legacy)", "Volumetric approximation to physically based volume scattering, using the scattering radius as specified"),
];

pub(crate) static prop_image_extension: &[EnumPropertyItem] = &[
    item(SHD_IMAGE_EXTENSION_REPEAT, "REPEAT", 0, "Repeat", "Cause the image to repeat horizontally and vertically"),
    item(SHD_IMAGE_EXTENSION_EXTEND, "EXTEND", 0, "Extend", "Extend by repeating edge pixels of the image"),
    item(SHD_IMAGE_EXTENSION_CLIP, "CLIP", 0, "Clip", "Clip to image size and set exterior pixels as transparent"),
    item(SHD_IMAGE_EXTENSION_MIRROR, "MIRROR", 0, "Mirror", "Repeatedly flip the image horizontally and vertically"),
];

pub(crate) static node_scatter_phase_items: &[EnumPropertyItem] = &[
    item(SHD_PHASE_HENYEY_GREENSTEIN, "HENYEY_GREENSTEIN", 0, "Henyey-Greenstein", "Henyey-Greenstein, default phase function for the scattering of light"),
    item(SHD_PHASE_FOURNIER_FORAND, "FOURNIER_FORAND", 0, "Fournier-Forand", "Fournier-Forand phase function, used for the scattering of light in underwater environments"),
    item(SHD_PHASE_DRAINE, "DRAINE", 0, "Draine", "Draine phase functions, mostly used for the scattering of light in interstellar dust"),
    item(SHD_PHASE_RAYLEIGH, "RAYLEIGH", 0, "Rayleigh", "Rayleigh phase function, mostly used for particles smaller than the wavelength of light, such as scattering of sunlight in earth's atmosphere"),
    item(SHD_PHASE_MIE, "MIE", 0, "Mie", "Approximation of Mie scattering in water droplets, used for scattering in clouds and fog"),
];

fn def_group_input(brna: &mut BlenderRna, _: StructId) {
}

fn def_group_output(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "is_active_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_DO_OUTPUT as i64);
    brna.def_property_ui_text(prop, "Active Output", "True if this node is used as the active group output");
    brna.def_property_boolean_funcs(prop, None, Some("rna_GroupOutput_is_active_output_set"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_group(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "NodeTree");
    brna.def_property_pointer_funcs(prop, None, Some("rna_NodeGroup_node_tree_set"), None, Some("rna_NodeGroup_node_tree_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Node Tree", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeGroup_update"));
}

fn def_custom_group(brna: &mut BlenderRna, struct_name: &'static str, base_name: &'static str, ui_name: &'static str, ui_desc: &'static str, reg_func: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(struct_name, Some(base_name));
    brna.def_struct_ui_text(srna, ui_name, ui_desc);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_register_funcs(srna, Some(reg_func), Some("rna_Node_unregister"), None);
    def_group(brna, srna);
}

fn def_frame(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "text", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Text");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Text", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "NodeFrame", Some("storage"));
    brna.def_struct_translation_context(srna, Some("NodeTree"));
    prop = brna.def_property(srna, "shrink", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_FRAME_SHRINK as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Shrink", "Shrink the frame to minimal bounding box");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "label_size", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("label_size"));
    brna.def_property_range(prop, 8.0, 64.0);
    brna.def_property_int_default(prop, 20);
    brna.def_property_ui_text(prop, "Label Font Size", "Font size to use for displaying the label");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_FrameNode_label_size_update"));
}

fn def_clamp(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "clamp_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_node_clamp_items);
    brna.def_property_ui_text(prop, "Clamp Type", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
}

fn def_map_range(brna: &mut BlenderRna, srna: StructId) {
    static rna_enum_data_type_items: &[EnumPropertyItem] = &[
        item(CD_PROP_FLOAT, "FLOAT", ICON_NODE_SOCKET_FLOAT, "Float", "Floating-point value"),
        item(CD_PROP_FLOAT3, "FLOAT_VECTOR", ICON_NODE_SOCKET_VECTOR, "Vector", "3D vector with floating-point values"),
    ];
    brna.def_struct_sdna_from(srna, "NodeMapRange", Some("storage"));
    let mut prop: PropId;
    prop = brna.def_property(srna, "clamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("clamp"), 1);
    brna.def_property_ui_text(prop, "Clamp", "Clamp the result to the target range [To Min, To Max]");
    brna.def_property_boolean_default(prop, true);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "interpolation_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("interpolation_type"));
    brna.def_property_enum_items(prop, rna_enum_node_map_range_items);
    brna.def_property_ui_text(prop, "Interpolation Type", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("data_type"));
    brna.def_property_enum_items(prop, rna_enum_data_type_items);
    brna.def_property_ui_text(prop, "Data Type", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
}

fn def_math(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "operation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_node_math_items);
    brna.def_property_ui_text(prop, "Operation", "");
    brna.def_property_translation_context(prop, Some("NodeTree"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "use_clamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom2"), SHD_MATH_CLAMP as i64);
    brna.def_property_ui_text(prop, "Clamp", "Clamp result of the node to 0.0 to 1.0 range");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_mix(brna: &mut BlenderRna, srna: StructId) {
    static rna_enum_mix_mode_items: &[EnumPropertyItem] = &[
        item(NODE_MIX_MODE_UNIFORM, "UNIFORM", 0, "Uniform", "Use a single factor for all components"),
        item(NODE_MIX_MODE_NON_UNIFORM, "NON_UNIFORM", 0, "Non-Uniform", "Per component factor"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeShaderMix", Some("storage"));
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_ShaderNodeMix_data_type_itemf"));
    brna.def_property_enum_items(prop, rna_enum_mix_data_type_items);
    brna.def_property_enum_default(prop, SOCK_FLOAT);
    brna.def_property_ui_text(prop, "Data Type", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "factor_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_mix_mode_items);
    brna.def_property_enum_default(prop, NODE_MIX_MODE_UNIFORM);
    brna.def_property_ui_text(prop, "Factor Mode", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "blend_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("blend_type"));
    brna.def_property_enum_items(prop, rna_enum_ramp_blend_items);
    brna.def_property_ui_text(prop, "Blending Mode", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "clamp_factor", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("clamp_factor"), 1);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Clamp Factor", "Clamp the factor to [0,1] range");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "clamp_result", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("clamp_result"), 1);
    brna.def_property_ui_text(prop, "Clamp Result", "Clamp the result to [0,1] range");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_float_to_int(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "rounding_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_node_float_to_int_items);
    brna.def_property_ui_text(prop, "Rounding Mode", "Method used to convert the float to an integer");
    brna.def_property_translation_context(prop, Some("NodeTree"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_vector_math(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "operation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_node_vec_math_items);
    brna.def_property_ui_text(prop, "Operation", "");
    brna.def_property_translation_context(prop, Some("NodeTree"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
}

fn def_rgb_curve(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("storage"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Mapping", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_vector_curve(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("storage"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Mapping", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_float_curve(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("storage"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Mapping", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_time(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "curve", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("storage"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Curve", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_colorramp(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "color_ramp", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("storage"));
    brna.def_property_struct_type(prop, "ColorRamp");
    brna.def_property_ui_text(prop, "Color Ramp", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_mix_rgb(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "blend_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_ramp_blend_items);
    brna.def_property_ui_text(prop, "Blending Mode", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom2"), SHD_MIXRGB_USE_ALPHA as i64);
    brna.def_property_ui_text(prop, "Alpha", "Include alpha of second input in this operation");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_clamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom2"), SHD_MIXRGB_CLAMP as i64);
    brna.def_property_ui_text(prop, "Clamp", "Clamp result of the node to 0.0 to 1.0 range");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_texture(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "texture", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Texture");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Texture", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    prop = brna.def_property(srna, "node_output", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("custom1"));
    brna.def_property_ui_text(prop, "Node Output", "For node-based textures, which output node to use");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_fn_input_color(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeInputColor", Some("storage"));
    prop = brna.def_property(srna, "value", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 4);
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_ui_text(prop, "Color", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_fn_input_bool(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeInputBool", Some("storage"));
    prop = brna.def_property(srna, "boolean", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("boolean"), 1);
    brna.def_property_ui_text(prop, "Boolean", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_fn_input_int(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeInputInt", Some("storage"));
    prop = brna.def_property(srna, "integer", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("integer"));
    brna.def_property_ui_text(prop, "Integer", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_fn_input_menu(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeInputMenu", Some("storage"));
    prop = brna.def_property(srna, "value", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_NULL_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeInputMenu_menu_itemf"));
    brna.def_property_ui_text(prop, "Menu", "Value of the output socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
}

fn def_fn_input_rotation(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeInputRotation", Some("storage"));
    prop = brna.def_property(srna, "rotation_euler", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("rotation_euler"));
    brna.def_property_ui_text(prop, "Rotation", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_fn_input_vector(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeInputVector", Some("storage"));
    prop = brna.def_property(srna, "vector", PROP_FLOAT, PROP_XYZ);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_NodeInputVector_vector_get"), Some("rna_NodeInputVector_vector_set"), None);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_NodeInputVector_vector_get_array_length"));
    brna.def_property_ui_text(prop, "Vector", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "vector_dimensions", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("dimensions"));
    brna.def_property_range(prop, 2.0, 4.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Dimensions", "Dimensions of the vector socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_fn_input_int_vector(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeInputIntVector", Some("storage"));
    prop = brna.def_property(srna, "vector", PROP_INT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_array(prop, 3);
    brna.def_property_int_funcs(prop, Some("rna_NodeInputIntVector_vector_get"), Some("rna_NodeInputIntVector_vector_set"), None);
    brna.def_property_dynamic_array_funcs(prop, Some("rna_NodeInputIntVector_vector_get_array_length"));
    brna.def_property_ui_text(prop, "Vector", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "vector_dimensions", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("dimensions"));
    brna.def_property_range(prop, 2.0, 3.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Dimensions", "Dimensions of the vector socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_fn_input_string(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeInputString", Some("storage"));
    prop = brna.def_property(srna, "string", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "String", "");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "textbox_state", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "TextboxState");
    brna.def_property_pointer_sdna(prop, None, Some("textbox_state"));
}

fn def_sh_output(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "is_active_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_DO_OUTPUT as i64);
    brna.def_property_ui_text(prop, "Active Output", "True if this node is used as the active output");
    brna.def_property_boolean_funcs(prop, None, Some("rna_ShaderNode_is_active_output_set"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "target", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, prop_shader_output_target_items);
    brna.def_property_ui_text(prop, "Target", "Which renderer and viewport shading types to use the shaders for");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_output_linestyle(brna: &mut BlenderRna, srna: StructId) {
    def_sh_output(brna, srna);
    def_mix_rgb(brna, srna);
}

fn def_sh_mapping(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "vector_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_mapping_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of vector that the mapping transforms");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
}

fn def_sh_vector_rotate(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "rotation_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_vector_rotate_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of angle input");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom2"), 0);
    brna.def_property_ui_text(prop, "Invert", "Invert the rotation angle");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_attribute(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeShaderAttribute", Some("storage"));
    prop = brna.def_property(srna, "attribute_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeShaderAttribute_type_itemf"));
    brna.def_property_enum_items(prop, rna_enum_shader_attribute_type_items);
    brna.def_property_ui_text(prop, "Attribute Type", "General type of the attribute");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    prop = brna.def_property(srna, "attribute_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Attribute Name", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
}

fn def_sh_tex(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "texture_mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("base.tex_mapping"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Texture Mapping", "Texture coordinate mapping settings");
    prop = brna.def_property(srna, "color_mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("base.color_mapping"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Color Mapping", "Color mapping settings");
}

fn def_sh_tex_sky(brna: &mut BlenderRna, srna: StructId) {
    static prop_sky_type: &[EnumPropertyItem] = &[
        item(SHD_SKY_SINGLE_SCATTERING, "SINGLE_SCATTERING", 0, "Single Scattering", "Single scattering sky model"),
        item(SHD_SKY_MULTIPLE_SCATTERING, "MULTIPLE_SCATTERING", 0, "Multiple Scattering", "Multiple scattering sky model (more accurate)"),
        item(SHD_SKY_PREETHAM, "PREETHAM", 0, "Preetham", "Preetham 1999 (Legacy)"),
        item(SHD_SKY_HOSEK, "HOSEK_WILKIE", 0, "Hosek / Wilkie", "Hosek / Wilkie 2012 (Legacy)"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeTexSky", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "sky_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("sky_model"));
    brna.def_property_enum_items(prop, prop_sky_type);
    brna.def_property_enum_default(prop, SHD_SKY_MULTIPLE_SCATTERING);
    brna.def_property_ui_text(prop, "Sky Type", "Which sky model should be used");
    brna.def_property_update(prop, 0, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "sun_disc", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Sun Disc", "Include the sun itself in the output");
    brna.def_property_boolean_sdna(prop, None, Some("sun_disc"), 1);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_update(prop, 0, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "sun_size", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_text(prop, "Sun Size", "Size of sun disc");
    brna.def_property_range(prop, 0.0, M_PI_2);
    brna.def_property_float_default(prop, 0.0095120445);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "sun_intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Sun Intensity", "Strength of Sun");
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "sun_elevation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_text(prop, "Sun Elevation", "Sun angle from horizon");
    brna.def_property_float_default(prop, 0.2617994);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "sun_rotation", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_ui_text(prop, "Sun Rotation", "Rotation of sun around zenith");
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "altitude", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_ui_text(prop, "Altitude", "Height from sea level");
    brna.def_property_range(prop, 0.0, 100000.0);
    brna.def_property_ui_range(prop, 0.0, 100000.0, 10.0, 1);
    brna.def_property_float_default(prop, 100.0);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "air_density", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Air", "Density of air molecules.\n0 means no air, 1 means urban city air");
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "aerosol_density", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Aerosols", "Density of dust, pollution and water droplets.\n0 means no aerosols, 1 means urban city aerosols");
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "ozone_density", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Ozone", "Density of ozone layer.\n0 means no ozone, 1 means urban city ozone");
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "sun_direction", PROP_FLOAT, PROP_DIRECTION);
    brna.def_property_ui_text(prop, "Sun Direction", "Direction from where the sun is shining");
    brna.def_property_array(prop, 3);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "turbidity", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 1.0, 10.0);
    brna.def_property_float_default(prop, 2.2);
    brna.def_property_ui_range(prop, 1.0, 10.0, 10.0, 3);
    brna.def_property_ui_text(prop, "Turbidity", "Atmospheric turbidity");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "ground_albedo", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.3);
    brna.def_property_ui_text(prop, "Ground Albedo", "Ground color that is subtly reflected in the sky");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

pub(crate) static sh_tex_prop_interpolation_items: &[EnumPropertyItem] = &[
    item(SHD_INTERP_LINEAR, "Linear", 0, "Linear", "Linear interpolation"),
    item(SHD_INTERP_CLOSEST, "Closest", 0, "Closest", "No interpolation (sample closest texel)"),
    item(SHD_INTERP_CUBIC, "Cubic", 0, "Cubic", "Cubic interpolation"),
    item(SHD_INTERP_SMART, "Smart", 0, "Smart", "Bicubic when magnifying, else bilinear (OSL only)"),
];

fn def_sh_tex_environment(brna: &mut BlenderRna, srna: StructId) {
    static prop_projection_items: &[EnumPropertyItem] = &[
        item(SHD_PROJ_EQUIRECTANGULAR, "EQUIRECTANGULAR", 0, "Equirectangular", "Equirectangular or latitude-longitude projection"),
        item(SHD_PROJ_MIRROR_BALL, "MIRROR_BALL", 0, "Mirror Ball", "Projection from an orthographic photo of a mirror ball"),
    ];
    let mut prop: PropId;
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_tex_image_update"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    brna.def_struct_sdna_from(srna, "NodeTexEnvironment", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "projection", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_projection_items);
    brna.def_property_ui_text(prop, "Projection", "Projection of the input image");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, sh_tex_prop_interpolation_items);
    brna.def_property_ui_text(prop, "Interpolation", "Texture interpolation");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "image_user", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("iuser"));
    brna.def_property_ui_text(prop, "Image User", "Parameters defining which layer, pass and frame of the image is displayed");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_sh_tex_gabor(brna: &mut BlenderRna, srna: StructId) {
    static prop_gabor_types: &[EnumPropertyItem] = &[
        item(SHD_GABOR_TYPE_2D, "2D", 0, "2D", "Use the 2D vector (X, Y) as input. The Z component is ignored."),
        item(SHD_GABOR_TYPE_3D, "3D", 0, "3D", "Use the 3D vector (X, Y, Z) as input"),
    ];
    brna.def_struct_sdna_from(srna, "NodeTexGabor", Some("storage"));
    def_sh_tex(brna, srna);
    let mut prop: PropId;
    prop = brna.def_property(srna, "gabor_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_gabor_types);
    brna.def_property_ui_text(prop, "Type", "The type of Gabor noise to evaluate");
    brna.def_property_update(prop, 0, Some("rna_ShaderNode_socket_update"));
}

fn def_sh_tex_image(brna: &mut BlenderRna, srna: StructId) {
    static prop_projection_items: &[EnumPropertyItem] = &[
        item(SHD_PROJ_FLAT, "FLAT", 0, "Flat", "Image is projected flat using the X and Y coordinates of the texture vector"),
        item(SHD_PROJ_BOX, "BOX", 0, "Box", "Image is projected using different components for each side of the object space bounding box"),
        item(SHD_PROJ_SPHERE, "SPHERE", 0, "Sphere", "Image is projected spherically using the Z axis as central"),
        item(SHD_PROJ_TUBE, "TUBE", 0, "Tube", "Image is projected from the tube using the Z axis as central"),
    ];
    let mut prop: PropId;
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_tex_image_update"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    brna.def_struct_sdna_from(srna, "NodeTexImage", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "projection", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_projection_items);
    brna.def_property_ui_text(prop, "Projection", "Method to project 2D image on object with a 3D texture vector");
    brna.def_property_translation_context(prop, Some("Image"));
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, sh_tex_prop_interpolation_items);
    brna.def_property_ui_text(prop, "Interpolation", "Texture interpolation");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "projection_blend", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_ui_text(prop, "Projection Blend", "For box projection, amount of blend to use between sides");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "extension", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_image_extension);
    brna.def_property_ui_text(prop, "Extension", "How the image is extrapolated past its original bounds");
    brna.def_property_translation_context(prop, Some("Image"));
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "image_user", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("iuser"));
    brna.def_property_ui_text(prop, "Image User", "Parameters defining which layer, pass and frame of the image is displayed");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_tex_combsep_color(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_node_combsep_color_items);
    brna.def_property_ui_text(prop, "Mode", "Mode of color processing");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_geo_image_texture(brna: &mut BlenderRna, srna: StructId) {
    static fn_tex_prop_interpolation_items: &[EnumPropertyItem] = &[
        item(SHD_INTERP_LINEAR, "Linear", 0, "Linear", "Linear interpolation"),
        item(SHD_INTERP_CLOSEST, "Closest", 0, "Closest", "No interpolation (sample closest texel)"),
        item(SHD_INTERP_CUBIC, "Cubic", 0, "Cubic", "Cubic interpolation"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeGeometryImageTexture", Some("storage"));
    prop = brna.def_property(srna, "interpolation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, fn_tex_prop_interpolation_items);
    brna.def_property_ui_text(prop, "Interpolation", "Method for smoothing values between pixels");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "extension", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_image_extension);
    brna.def_property_ui_text(prop, "Extension", "How the image is extrapolated past its original bounds");
    brna.def_property_translation_context(prop, Some("Image"));
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn rna_def_geo_gizmo_transform(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeGeometryTransformGizmo", Some("storage"));
    prop = brna.def_property(srna, "use_translation_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_X as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Translation X", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_translation_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Y as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Translation Y", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_translation_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_TRANSLATION_Z as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Translation Z", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_rotation_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_X as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Rotation X", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_rotation_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Y as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Rotation Y", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_rotation_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_ROTATION_Z as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Rotation Z", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_scale_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_X as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Scale X", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_scale_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Y as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Scale Y", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_scale_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_TRANSFORM_GIZMO_USE_SCALE_Z as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Scale Z", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_sh_tex_gradient(brna: &mut BlenderRna, srna: StructId) {
    static prop_gradient_type: &[EnumPropertyItem] = &[
        item(SHD_BLEND_LINEAR, "LINEAR", 0, "Linear", "Create a linear progression"),
        item(SHD_BLEND_QUADRATIC, "QUADRATIC", 0, "Quadratic", "Create a quadratic progression"),
        item(SHD_BLEND_EASING, "EASING", 0, "Easing", "Create a progression easing from one step to the next"),
        item(SHD_BLEND_DIAGONAL, "DIAGONAL", 0, "Diagonal", "Create a diagonal progression"),
        item(SHD_BLEND_SPHERICAL, "SPHERICAL", 0, "Spherical", "Create a spherical progression"),
        item(SHD_BLEND_QUADRATIC_SPHERE, "QUADRATIC_SPHERE", 0, "Quadratic Sphere", "Create a quadratic progression in the shape of a sphere"),
        item(SHD_BLEND_RADIAL, "RADIAL", 0, "Radial", "Create a radial progression"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeTexGradient", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "gradient_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_gradient_type);
    brna.def_property_ui_text(prop, "Gradient Type", "Style of the color blending");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_sh_tex_noise(brna: &mut BlenderRna, srna: StructId) {
    static prop_noise_type: &[EnumPropertyItem] = &[
        item(SHD_NOISE_MULTIFRACTAL, "MULTIFRACTAL", 0, "Multifractal", "More uneven result (varies with location), more similar to a real terrain"),
        item(SHD_NOISE_RIDGED_MULTIFRACTAL, "RIDGED_MULTIFRACTAL", 0, "Ridged Multifractal", "Create sharp peaks"),
        item(SHD_NOISE_HYBRID_MULTIFRACTAL, "HYBRID_MULTIFRACTAL", 0, "Hybrid Multifractal", "Create peaks and valleys with different roughness values"),
        item(SHD_NOISE_FBM, "FBM", 0, "fBM", "The standard fractal Perlin noise"),
        item(SHD_NOISE_HETERO_TERRAIN, "HETERO_TERRAIN", 0, "Hetero Terrain", "Similar to Hybrid Multifractal creates a heterogeneous terrain, but with the likeness of river channels"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeTexNoise", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "noise_dimensions", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("dimensions"));
    brna.def_property_enum_items(prop, rna_enum_node_tex_dimensions_items);
    brna.def_property_ui_text(prop, "Dimensions", "Number of dimensions to output noise for");
    brna.def_property_translation_context(prop, Some("Texture"));
    brna.def_property_update(prop, 0, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "noise_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_noise_type);
    brna.def_property_enum_default(prop, SHD_NOISE_FBM);
    brna.def_property_ui_text(prop, "Type", "Type of the Noise texture");
    brna.def_property_update(prop, 0, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "normalize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("normalize"), 0);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Normalize", "Normalize outputs to 0.0 to 1.0 range");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_tex_checker(brna: &mut BlenderRna, srna: StructId) {
    brna.def_struct_sdna_from(srna, "NodeTexChecker", Some("storage"));
    def_sh_tex(brna, srna);
}

fn def_sh_tex_brick(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeTexBrick", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "offset_frequency", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("offset_freq"));
    brna.def_property_int_default(prop, 2);
    brna.def_property_range(prop, 1.0, 99.0);
    brna.def_property_ui_text(prop, "Offset Frequency", "How often rows are offset. A value of 2 gives an even/uneven pattern of rows.");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "squash_frequency", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("squash_freq"));
    brna.def_property_int_default(prop, 2);
    brna.def_property_range(prop, 1.0, 99.0);
    brna.def_property_ui_text(prop, "Squash Frequency", "How often rows consist of \"squished\" bricks");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("offset"));
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Offset Amount", "Determines the brick offset of the various rows");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "squash", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("squash"));
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_range(prop, 0.0, 99.0);
    brna.def_property_ui_text(prop, "Squash Amount", "Factor to adjust the brick's width for particular rows determined by the Offset Frequency");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_sh_tex_magic(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeTexMagic", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "turbulence_depth", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("depth"));
    brna.def_property_int_default(prop, 2);
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Depth", "Level of detail in the added turbulent noise");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_sh_tex_voronoi(brna: &mut BlenderRna, srna: StructId) {
    static prop_distance_items: &[EnumPropertyItem] = &[
        item(SHD_VORONOI_EUCLIDEAN, "EUCLIDEAN", 0, "Euclidean", "Euclidean distance"),
        item(SHD_VORONOI_MANHATTAN, "MANHATTAN", 0, "Manhattan", "Manhattan distance"),
        item(SHD_VORONOI_CHEBYCHEV, "CHEBYCHEV", 0, "Chebychev", "Chebychev distance"),
        item(SHD_VORONOI_MINKOWSKI, "MINKOWSKI", 0, "Minkowski", "Minkowski distance"),
    ];
    static prop_feature_items: &[EnumPropertyItem] = &[
        item(SHD_VORONOI_F1, "F1", 0, "F1", "Computes the distance to the closest point as well as its position and color"),
        item(SHD_VORONOI_F2, "F2", 0, "F2", "Computes the distance to the second closest point as well as its position and color"),
        item(SHD_VORONOI_SMOOTH_F1, "SMOOTH_F1", 0, "Smooth F1", "Smoothed version of F1. Weighted sum of neighbor voronoi cells."),
        item(SHD_VORONOI_DISTANCE_TO_EDGE, "DISTANCE_TO_EDGE", 0, "Distance to Edge", "Computes the distance to the edge of the voronoi cell"),
        item(SHD_VORONOI_N_SPHERE_RADIUS, "N_SPHERE_RADIUS", 0, "N-Sphere Radius", "Computes the radius of the n-sphere inscribed in the voronoi cell"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeTexVoronoi", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "voronoi_dimensions", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("dimensions"));
    brna.def_property_enum_items(prop, rna_enum_node_tex_dimensions_items);
    brna.def_property_ui_text(prop, "Dimensions", "Number of dimensions to output noise for");
    brna.def_property_translation_context(prop, Some("Texture"));
    brna.def_property_update(prop, 0, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "distance", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("distance"));
    brna.def_property_enum_items(prop, prop_distance_items);
    brna.def_property_ui_text(prop, "Distance Metric", "The distance metric used to compute the texture");
    brna.def_property_update(prop, 0, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "feature", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("feature"));
    brna.def_property_enum_items(prop, prop_feature_items);
    brna.def_property_ui_text(prop, "Feature Output", "The Voronoi feature that the node will compute");
    brna.def_property_update(prop, 0, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "normalize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("normalize"), 0);
    brna.def_property_ui_text(prop, "Normalize", "Normalize output Distance to 0.0 to 1.0 range");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_tex_wave(brna: &mut BlenderRna, srna: StructId) {
    static prop_wave_type_items: &[EnumPropertyItem] = &[
        item(SHD_WAVE_BANDS, "BANDS", 0, "Bands", "Use standard wave texture in bands"),
        item(SHD_WAVE_RINGS, "RINGS", 0, "Rings", "Use wave texture in rings"),
    ];
    static prop_wave_bands_direction_items: &[EnumPropertyItem] = &[
        item(SHD_WAVE_BANDS_DIRECTION_X, "X", 0, "X", "Bands across X axis"),
        item(SHD_WAVE_BANDS_DIRECTION_Y, "Y", 0, "Y", "Bands across Y axis"),
        item(SHD_WAVE_BANDS_DIRECTION_Z, "Z", 0, "Z", "Bands across Z axis"),
        item(SHD_WAVE_BANDS_DIRECTION_DIAGONAL, "DIAGONAL", 0, "Diagonal", "Bands across diagonal axis"),
    ];
    static prop_wave_rings_direction_items: &[EnumPropertyItem] = &[
        item(SHD_WAVE_RINGS_DIRECTION_X, "X", 0, "X", "Rings along X axis"),
        item(SHD_WAVE_RINGS_DIRECTION_Y, "Y", 0, "Y", "Rings along Y axis"),
        item(SHD_WAVE_RINGS_DIRECTION_Z, "Z", 0, "Z", "Rings along Z axis"),
        item(SHD_WAVE_RINGS_DIRECTION_SPHERICAL, "SPHERICAL", 0, "Spherical", "Rings along spherical distance"),
    ];
    static prop_wave_profile_items: &[EnumPropertyItem] = &[
        item(SHD_WAVE_PROFILE_SIN, "SIN", 0, "Sine", "Use a standard sine profile"),
        item(SHD_WAVE_PROFILE_SAW, "SAW", 0, "Saw", "Use a sawtooth profile"),
        item(SHD_WAVE_PROFILE_TRI, "TRI", 0, "Triangle", "Use a triangle profile"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeTexWave", Some("storage"));
    def_sh_tex(brna, srna);
    prop = brna.def_property(srna, "wave_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("wave_type"));
    brna.def_property_enum_items(prop, prop_wave_type_items);
    brna.def_property_ui_text(prop, "Wave Type", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "bands_direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bands_direction"));
    brna.def_property_enum_items(prop, prop_wave_bands_direction_items);
    brna.def_property_ui_text(prop, "Bands Direction", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "rings_direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("rings_direction"));
    brna.def_property_enum_items(prop, prop_wave_rings_direction_items);
    brna.def_property_ui_text(prop, "Rings Direction", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "wave_profile", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("wave_profile"));
    brna.def_property_enum_items(prop, prop_wave_profile_items);
    brna.def_property_ui_text(prop, "Wave Profile", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_sh_tex_white_noise(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "noise_dimensions", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_enum_node_tex_dimensions_items);
    brna.def_property_ui_text(prop, "Dimensions", "Number of dimensions to output noise for");
    brna.def_property_translation_context(prop, Some("Texture"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
}

fn def_sh_tex_coord(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Object", "Use coordinates from this object (for object texture coordinates output)");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    prop = brna.def_property(srna, "from_instancer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom1"), 1);
    brna.def_property_ui_text(prop, "From Instancer", "Use the parent of the instance object if possible");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_vect_transform(brna: &mut BlenderRna, srna: StructId) {
    static prop_vect_type_items: &[EnumPropertyItem] = &[
        item(SHD_VECT_TRANSFORM_TYPE_POINT, "POINT", 0, "Point", "Transform a point"),
        item(SHD_VECT_TRANSFORM_TYPE_VECTOR, "VECTOR", 0, "Vector", "Transform a direction vector"),
        item(SHD_VECT_TRANSFORM_TYPE_NORMAL, "NORMAL", 0, "Normal", "Transform a normal vector with unit length"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeShaderVectTransform", Some("storage"));
    prop = brna.def_property(srna, "vector_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, prop_vect_type_items);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "convert_from", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_shader_vect_transform_space_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeShaderVectTransform_space_itemf"));
    brna.def_property_ui_text(prop, "Convert From", "Space to convert from");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "convert_to", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_shader_vect_transform_space_items);
    brna.def_property_enum_default(prop, SHD_VECT_TRANSFORM_SPACE_OBJECT);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeShaderVectTransform_space_itemf"));
    brna.def_property_ui_text(prop, "Convert To", "Space to convert to");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_sh_tex_wireframe(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "use_pixel_size", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom1"), 1);
    brna.def_property_ui_text(prop, "Pixel Size", "Use screen pixel size instead of world units");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_metallic(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "distribution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_metallic_distribution_items);
    brna.def_property_enum_default(prop, SHD_GLOSSY_MULTI_GGX);
    brna.def_property_ui_text(prop, "Distribution", "Light scattering distribution on rough surface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "fresnel_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom2"));
    brna.def_property_enum_items(prop, node_metallic_fresnel_type_items);
    brna.def_property_enum_default(prop, SHD_CONDUCTOR_F82);
    brna.def_property_ui_text(prop, "Fresnel Type", "Fresnel method used to tint the metal");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_glossy(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "distribution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_glossy_items);
    brna.def_property_enum_default(prop, SHD_GLOSSY_MULTI_GGX);
    brna.def_property_ui_text(prop, "Distribution", "Light scattering distribution on rough surface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_glass(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "distribution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_glass_items);
    brna.def_property_enum_default(prop, SHD_GLOSSY_MULTI_GGX);
    brna.def_property_ui_text(prop, "Distribution", "Light scattering distribution on rough surface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sheen(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "distribution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_sheen_items);
    brna.def_property_enum_default(prop, SHD_SHEEN_MICROFIBER);
    brna.def_property_ui_text(prop, "Distribution", "Sheen shading model");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_principled(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "distribution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_principled_distribution_items);
    brna.def_property_enum_default(prop, SHD_GLOSSY_MULTI_GGX);
    brna.def_property_ui_text(prop, "Distribution", "Light scattering distribution on rough surface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "subsurface_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom2"));
    brna.def_property_enum_items(prop, node_subsurface_method_items);
    brna.def_property_enum_default(prop, SHD_SUBSURFACE_RANDOM_WALK);
    brna.def_property_ui_text(prop, "Subsurface Method", "Method for rendering subsurface scattering");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
}

fn def_light_evaluation(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_light_evaluation_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Defines parametrization of the light evaluation");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
}

fn def_refraction(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "distribution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_refraction_items);
    brna.def_property_ui_text(prop, "Distribution", "Light scattering distribution on rough surface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_scatter(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "phase", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_scatter_phase_items);
    brna.def_property_ui_text(prop, "Phase", "Phase function for the scattered light");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_volume_coefficients(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "phase", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_scatter_phase_items);
    brna.def_property_ui_text(prop, "Phase", "Phase function for the scattered light");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_toon(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "component", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_toon_items);
    brna.def_property_ui_text(prop, "Component", "Toon BSDF component to use");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_bump(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom1"), 1);
    brna.def_property_ui_text(prop, "Invert", "Invert the bump mapping direction to push into the surface instead of out");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_hair(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "component", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_hair_items);
    brna.def_property_ui_text(prop, "Component", "Hair BSDF component to use");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_hair_principled(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeShaderHairPrincipled", Some("storage"));
    prop = brna.def_property(srna, "model", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("model"));
    brna.def_property_ui_text(prop, "Scattering model", "Select from Chiang or Huang model");
    brna.def_property_enum_items(prop, node_principled_hair_model_items);
    brna.def_property_enum_default(prop, SHD_PRINCIPLED_HAIR_CHIANG);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
    prop = brna.def_property(srna, "parametrization", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("parametrization"));
    brna.def_property_ui_text(prop, "Color Parametrization", "Select the shader's color parametrization");
    brna.def_property_enum_items(prop, node_principled_hair_parametrization_items);
    brna.def_property_enum_default(prop, SHD_PRINCIPLED_HAIR_REFLECTANCE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
}

fn def_sh_uvmap(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "from_instancer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom1"), 1);
    brna.def_property_ui_text(prop, "From Instancer", "Use the parent of the instance object if possible");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "NodeShaderUVMap", Some("storage"));
    prop = brna.def_property(srna, "uv_map", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "UV Map", "UV coordinates to be used for mapping");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_sh_vertex_color(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeShaderVertexColor", Some("storage"));
    prop = brna.def_property(srna, "layer_name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Color Attribute", "Color Attribute");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_sh_uvalongstroke(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "use_tips", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom1"), 1);
    brna.def_property_ui_text(prop, "Use Tips", "Lower half of the texture is for tips of the stroke");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_normal_map(brna: &mut BlenderRna, srna: StructId) {
    static prop_space_items: &[EnumPropertyItem] = &[
        item(SHD_SPACE_TANGENT, "TANGENT", 0, "Tangent Space", "Tangent space normal mapping"),
        item(SHD_SPACE_OBJECT, "OBJECT", 0, "Object Space", "Object space normal mapping"),
        item(SHD_SPACE_WORLD, "WORLD", 0, "World Space", "World space normal mapping"),
        item(SHD_SPACE_BLENDER_OBJECT, "BLENDER_OBJECT", 0, "Blender Object Space", "Object space normal mapping, compatible with Blender render baking"),
        item(SHD_SPACE_BLENDER_WORLD, "BLENDER_WORLD", 0, "Blender World Space", "World space normal mapping, compatible with Blender render baking"),
    ];
    static prop_convention_items: &[EnumPropertyItem] = &[
        item(SHD_NORMAL_MAP_CONVENTION_OPENGL, "OPENGL", 0, "OpenGL", "Normal map uses OpenGL convention, with Y axis in the green channel pointing up"),
        item(SHD_NORMAL_MAP_CONVENTION_DIRECTX, "DIRECTX", 0, "DirectX", "Normal map uses DirectX convention, with Y axis in the green channel pointing down"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeShaderNormalMap", Some("storage"));
    prop = brna.def_property(srna, "space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_space_items);
    brna.def_property_ui_text(prop, "Space", "Space of the input normal");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "uv_map", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "UV Map", "UV Map for tangent space maps");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "convention", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_convention_items);
    brna.def_property_ui_text(prop, "Mode", "OpenGL or DirectX");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    static prop_base_items: &[EnumPropertyItem] = &[
        item(SHD_NORMAL_MAP_BASE_ORIGINAL, "ORIGINAL", 0, "Original Base", "Apply normal map relative to the smooth undisplaced surface, for normal maps that match the displacement map"),
        item(SHD_NORMAL_MAP_BASE_DISPLACED, "DISPLACED", 0, "Displaced Base", "Apply normal map relative to the displaced surface, for normal maps that are to be applied in addition to the displacement map"),
    ];
    prop = brna.def_property(srna, "base", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_base_items);
    brna.def_property_ui_text(prop, "Base", "Base surface that the normal map is applied relative to, when displacement is used");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_sh_radial_tiling(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeRadialTiling", Some("storage"));
    prop = brna.def_property(srna, "normalize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("normalize"), 0);
    brna.def_property_ui_text(prop, "Normalize", "Normalize the X coordinate of the Segment Coordinates output to a [0, 1] interval and offset the Y coordinate into a [0, infinity) interval. When checked, the textures are stretched to fit into each angular segment. When not checked, the parts of the textures that don't fit into each angular segment are cropped");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn rna_def_sh_raycast_sample_attribute_item(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeRaycastSampleAttributeItem", None);
    brna.def_struct_ui_text(srna, "Raycast Sample Attribute Item", "");
    brna.def_struct_sdna(srna, "NodeRaycastSampleAttributeItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "RaycastSampleAttributeItemsAccessor", false, false);
    let mut prop: PropId = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeRaycastSampleAttributeItem_data_type_itemf"));
    brna.def_property_ui_text(prop, "Data Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<RaycastSampleAttributeItemsAccessor>"));
}

fn rna_def_sh_raycast_sample_attribute_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeRaycastSampleAttributeItems", None);
    brna.def_struct_ui_text(srna, "Items", "Collection of capture attribute items");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeRaycastSampleAttributeItem", "RaycastSampleAttributeItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeRaycastSampleAttributeItem", "RaycastSampleAttributeItemsAccessor");
}

fn def_sh_raycast(brna: &mut BlenderRna, srna: StructId) {
    rna_def_sh_raycast_sample_attribute_item(brna);
    rna_def_sh_raycast_sample_attribute_items(brna);
    let mut prop: PropId = brna.def_property(srna, "only_local", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom1"), 0);
    brna.def_property_ui_text(prop, "Only Local", "Only raycast against the object itself");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "NodeShaderRaycast", Some("storage"));
    prop = brna.def_property(srna, "sample_attribute_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("sample_attribute_items"), Some("sample_attribute_items_num"));
    brna.def_property_struct_type(prop, "NodeRaycastSampleAttributeItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeRaycastSampleAttributeItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RepeatItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<RaycastSampleAttributeItemsAccessor>"), Some("rna_Node_ItemArray_active_set<RaycastSampleAttributeItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
}

fn def_sh_displacement(brna: &mut BlenderRna, srna: StructId) {
    static prop_space_items: &[EnumPropertyItem] = &[
        item(SHD_SPACE_OBJECT, "OBJECT", 0, "Object Space", "Displacement is in object space, affected by object scale"),
        item(SHD_SPACE_WORLD, "WORLD", 0, "World Space", "Displacement is in world space, not affected by object scale"),
    ];
    let mut prop: PropId;
    prop = brna.def_property(srna, "space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, prop_space_items);
    brna.def_property_ui_text(prop, "Space", "Space of the input height");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_sh_vector_displacement(brna: &mut BlenderRna, srna: StructId) {
    static prop_space_items: &[EnumPropertyItem] = &[
        item(SHD_SPACE_TANGENT, "TANGENT", 0, "Tangent Space", "Tangent space vector displacement mapping"),
        item(SHD_SPACE_OBJECT, "OBJECT", 0, "Object Space", "Object space vector displacement mapping"),
        item(SHD_SPACE_WORLD, "WORLD", 0, "World Space", "World space vector displacement mapping"),
    ];
    let mut prop: PropId;
    prop = brna.def_property(srna, "space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, prop_space_items);
    brna.def_property_ui_text(prop, "Space", "Space of the input height");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_sh_tangent(brna: &mut BlenderRna, srna: StructId) {
    static prop_direction_type_items: &[EnumPropertyItem] = &[
        item(SHD_TANGENT_RADIAL, "RADIAL", 0, "Radial", "Radial tangent around the X, Y or Z axis"),
        item(SHD_TANGENT_UVMAP, "UV_MAP", 0, "UV Map", "Tangent from UV map"),
    ];
    static prop_axis_items: &[EnumPropertyItem] = &[
        item(SHD_TANGENT_AXIS_X, "X", 0, "X", "X axis"),
        item(SHD_TANGENT_AXIS_Y, "Y", 0, "Y", "Y axis"),
        item(SHD_TANGENT_AXIS_Z, "Z", 0, "Z", "Z axis"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeShaderTangent", Some("storage"));
    prop = brna.def_property(srna, "direction_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_direction_type_items);
    brna.def_property_ui_text(prop, "Direction", "Method to use for the tangent");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_axis_items);
    brna.def_property_enum_default(prop, SHD_TANGENT_AXIS_Z);
    brna.def_property_ui_text(prop, "Axis", "Axis for radial tangents");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "uv_map", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "UV Map", "UV Map for tangent generated from UV");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_sh_bevel(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "samples", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("custom1"));
    brna.def_property_range(prop, 2.0, 128.0);
    brna.def_property_ui_range(prop, 2.0, 16.0, 1.0, 1);
    brna.def_property_int_default(prop, 4);
    brna.def_property_ui_text(prop, "Samples", "Number of rays to trace per shader evaluation");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
}

fn def_sh_ambient_occlusion(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "samples", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("custom1"));
    brna.def_property_range(prop, 1.0, 128.0);
    brna.def_property_int_default(prop, 16);
    brna.def_property_ui_text(prop, "Samples", "Number of rays to trace per shader evaluation");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "inside", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom2"), SHD_AO_INSIDE as i64);
    brna.def_property_ui_text(prop, "Inside", "Trace rays towards the inside of the object");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "only_local", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom2"), SHD_AO_LOCAL as i64);
    brna.def_property_ui_text(prop, "Only Local", "Only consider the object itself when computing AO");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_sh_subsurface(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "falloff", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, node_subsurface_method_items);
    brna.def_property_enum_default(prop, SHD_SUBSURFACE_RANDOM_WALK);
    brna.def_property_ui_text(prop, "Method", "Method for rendering subsurface scattering");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNode_socket_update"));
}

fn def_sh_tex_ies(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "ies", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Text");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "IES Text", "Internal IES file");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "NodeShaderTexIES", Some("storage"));
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "File Path", "IES light path");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, None, Some("rna_ShaderNodeTexIES_mode_set"), None);
    brna.def_property_enum_items(prop, node_ies_mode_items);
    brna.def_property_ui_text(prop, "Source", "Whether the IES file is loaded from disk or from a text data-block");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_sh_output_aov(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeShaderOutputAOV", Some("storage"));
    prop = brna.def_property(srna, "aov_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Name", "Name of the AOV that this output writes to");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_sh_combsep_color(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeCombSepColor", Some("storage"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_combsep_color_items);
    brna.def_property_ui_text(prop, "Mode", "Mode of color processing");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_sh_script(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "script", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Text");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Script", "Internal shader script to define the shader");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNodeScript_update"));
    brna.def_struct_sdna_from(srna, "NodeShaderScript", Some("storage"));
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_ui_text(prop, "File Path", "Shader script path");
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_ShaderNodeScript_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, None, Some("rna_ShaderNodeScript_mode_set"), None);
    brna.def_property_enum_items(prop, node_script_mode_items);
    brna.def_property_ui_text(prop, "Script Source", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_auto_update", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_SCRIPT_AUTO_UPDATE as i64);
    brna.def_property_ui_text(prop, "Auto Update", "Automatically update the shader when the .osl file changes (external scripts only)");
    prop = brna.def_property(srna, "bytecode", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_ShaderNodeScript_bytecode_get"), Some("rna_ShaderNodeScript_bytecode_length"), Some("rna_ShaderNodeScript_bytecode_set"));
    brna.def_property_ui_text(prop, "Bytecode", "Compile bytecode for shader script node");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "bytecode_hash", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Bytecode Hash", "Hash of compile bytecode, for quick equality checking");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_struct_sdna_from(srna, "bNode", None);
}

fn def_node_image_user(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "frame_duration", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("frames"));
    brna.def_property_range(prop, 0.0, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Frames", "Number of images of a movie to use");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "frame_start", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("sfra"));
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Start Frame", "Global starting frame of the movie/sequence, assuming first picture has a #1");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "frame_offset", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("offset"));
    brna.def_property_range(prop, MINAFRAMEF as f64, MAXFRAMEF as f64);
    brna.def_property_ui_text(prop, "Offset", "Offset the number of the frame to use in the animation");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_cyclic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("cycl"), 1);
    brna.def_property_ui_text(prop, "Cyclic", "Cycle the images in the movie");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_auto_refresh", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), IMA_ANIM_ALWAYS as i64);
    brna.def_property_ui_text(prop, "Auto-Refresh", "Always refresh image on frame changes");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "layer", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("layer"));
    brna.def_property_enum_items(prop, prop_image_layer_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_image_layer_itemf"));
    brna.def_property_flag(prop, PROP_ENUM_NO_TRANSLATE);
    brna.def_property_ui_text(prop, "Layer", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_image_layer_view_update"));
    prop = brna.def_property(srna, "has_layers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Node_image_has_layers_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has Layers", "True if this image has any named layer");
    prop = brna.def_property(srna, "view", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("view"));
    brna.def_property_enum_items(prop, prop_image_view_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_image_view_itemf"));
    brna.def_property_flag(prop, PROP_ENUM_NO_TRANSLATE);
    brna.def_property_ui_text(prop, "View", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_image_layer_view_update"));
    prop = brna.def_property(srna, "has_views", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Node_image_has_views_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Has View", "True if this image has multiple views");
}

fn def_cmp_image(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Image_Node_update_id"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    brna.def_struct_sdna_from(srna, "ImageUser", Some("storage"));
    def_node_image_user(brna, srna);
}

fn def_cmp_render_layers(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "scene", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_Node_scene_set"), None, None);
    brna.def_property_struct_type(prop, "Scene");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Scene", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    prop = brna.def_property(srna, "layer", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, prop_view_layer_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_view_layer_itemf"));
    brna.def_property_flag(prop, PROP_ENUM_NO_TRANSLATE);
    brna.def_property_ui_text(prop, "Layer", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
}

fn rna_def_cmp_file_output_item(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeCompositorFileOutputItem", None);
    brna.def_struct_ui_text(srna, "File Output Item", "");
    rna_def_node_item_array_socket_item_common(brna, srna, "FileOutputItemsAccessor", true, true);
    let mut prop: PropId = brna.def_property(srna, "override_node_format", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("override_node_format"), 1);
    brna.def_property_ui_text(prop, "Override Node Format", "Use a different format instead of the node format for this file");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
    prop = brna.def_property(srna, "save_as_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("save_as_render"), 1);
    brna.def_property_ui_text(prop, "Save as Render", "Apply render part of display transform when saving byte image");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
    prop = brna.def_property(srna, "format", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ImageFormatSettings");
}

fn rna_def_cmp_file_output_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeCompositorFileOutputItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of file output items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeCompositorFileOutputItem", "FileOutputItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeCompositorFileOutputItem", "FileOutputItemsAccessor");
}

fn def_cmp_file_output(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_cmp_file_output_item(brna);
    rna_def_cmp_file_output_items(brna);
    brna.def_struct_sdna_from(srna, "NodeCompositorFileOutput", Some("storage"));
    prop = brna.def_property(srna, "file_output_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_count"));
    brna.def_property_struct_type(prop, "NodeCompositorFileOutputItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeCompositorFileOutputItems");
    prop = brna.def_property(srna, "active_item_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_item_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
    prop = brna.def_property(srna, "directory", PROP_STRING, PROP_DIRPATH);
    brna.def_property_string_sdna(prop, None, Some("directory"));
    brna.def_property_ui_text(prop, "Directory", "The directory where the image will be written");
    brna.def_property_flag(prop, PROP_PATH_OUTPUT | PROP_PATH_SUPPORTS_BLEND_RELATIVE | PROP_PATH_SUPPORTS_TEMPLATES);
    brna.def_property_path_template_type(prop, PROP_VARIABLES_RENDER_OUTPUT);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "file_name", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("file_name"));
    brna.def_property_ui_text(prop, "File Name", "The base name of the file. Other information might be included in the final file name depending on the node options");
    brna.def_property_flag(prop, PROP_PATH_OUTPUT | PROP_PATH_SUPPORTS_TEMPLATES);
    brna.def_property_path_template_type(prop, PROP_VARIABLES_RENDER_OUTPUT);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "format", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ImageFormatSettings");
    prop = brna.def_property(srna, "save_as_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("save_as_render"), 1);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Save as Render", "Apply render part of display transform when saving byte image");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
    prop = brna.def_property(srna, "use_file_extension", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_file_extension"), 1);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "File Extensions", "Add the file format extensions to the saved file name (eg: filename + .jpg)");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
}

fn def_cmp_convert_color_space(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeConvertColorSpace", Some("storage"));
    prop = brna.def_property(srna, "from_color_space", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_enum_items(prop, rna_enum_color_space_convert_default_items);
    brna.def_property_enum_funcs(prop, Some("rna_NodeConvertColorSpace_from_color_space_get"), Some("rna_NodeConvertColorSpace_from_color_space_set"), Some("rna_NodeConvertColorSpace_color_space_itemf"));
    brna.def_property_ui_text(prop, "From", "Color space of the input image");
    brna.def_property_translation_context(prop, Some("Color Management"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "from_interop_id", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_enum_items(prop, rna_enum_color_space_interop_id_default_items);
    brna.def_property_enum_funcs(prop, Some("rna_NodeConvertColorSpace_from_interop_id_get"), Some("rna_NodeConvertColorSpace_from_interop_id_set"), Some("rna_NodeConvertColorSpace_interop_id_itemf"));
    brna.def_property_ui_text(prop, "From Interop ID", "Interop ID of the input color space");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "to_color_space", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_enum_items(prop, rna_enum_color_space_convert_default_items);
    brna.def_property_enum_funcs(prop, Some("rna_NodeConvertColorSpace_to_color_space_get"), Some("rna_NodeConvertColorSpace_to_color_space_set"), Some("rna_NodeConvertColorSpace_color_space_itemf"));
    brna.def_property_ui_text(prop, "To", "Color space of the output image");
    brna.def_property_translation_context(prop, Some("Color Management"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "to_interop_id", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_NO_CONTEXT);
    brna.def_property_enum_items(prop, rna_enum_color_space_interop_id_default_items);
    brna.def_property_enum_funcs(prop, Some("rna_NodeConvertColorSpace_to_interop_id_get"), Some("rna_NodeConvertColorSpace_to_interop_id_set"), Some("rna_NodeConvertColorSpace_interop_id_itemf"));
    brna.def_property_ui_text(prop, "To Interop ID", "Interop ID of the output color space");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_cmp_convert_to_display(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeConvertToDisplay", Some("storage"));
    prop = brna.def_property(srna, "view_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("view_settings"));
    brna.def_property_struct_type(prop, "ColorManagedViewSettings");
    brna.def_property_ui_text(prop, "View Settings", "Color management view transform settings");
    prop = brna.def_property(srna, "display_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("display_settings"));
    brna.def_property_struct_type(prop, "ColorManagedDisplaySettings");
    brna.def_property_ui_text(prop, "Display Settings", "Color management display device settings");
}

fn def_cmp_defocus(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    static bokeh_items: &[EnumPropertyItem] = &[
        item(8, "OCTAGON", 0, "Octagonal", "8 sides"),
        item(7, "HEPTAGON", 0, "Heptagonal", "7 sides"),
        item(6, "HEXAGON", 0, "Hexagonal", "6 sides"),
        item(5, "PENTAGON", 0, "Pentagonal", "5 sides"),
        item(4, "SQUARE", 0, "Square", "4 sides"),
        item(3, "TRIANGLE", 0, "Triangular", "3 sides"),
        item(0, "CIRCLE", 0, "Circular", ""),
    ];
    prop = brna.def_property(srna, "scene", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_Node_scene_set"), None, None);
    brna.def_property_struct_type(prop, "Scene");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Scene", "Scene from which to select the active camera (render scene if undefined)");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    brna.def_struct_sdna_from(srna, "NodeDefocus", Some("storage"));
    prop = brna.def_property(srna, "bokeh", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bktype"));
    brna.def_property_enum_items(prop, bokeh_items);
    brna.def_property_ui_text(prop, "Bokeh Type", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_range(prop, 0.0, 1.5707964);
    brna.def_property_ui_text(prop, "Angle", "Bokeh shape rotation offset");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "f_stop", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("fstop"));
    brna.def_property_range(prop, 0.0, 128.0);
    brna.def_property_float_default(prop, 128.0);
    brna.def_property_ui_text(prop, "F-Stop", "Amount of focal blur, 128 (infinity) is perfect focus, half the value doubles the blur radius");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "blur_max", PROP_FLOAT, PROP_PIXEL);
    brna.def_property_float_sdna(prop, None, Some("maxblur"));
    brna.def_property_range(prop, 0.0, 10000.0);
    brna.def_property_float_default(prop, 16.0);
    brna.def_property_ui_text(prop, "Max Blur", "Blur limit, maximum CoC radius");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_zbuffer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("no_zbuf"), 1);
    brna.def_property_ui_text(prop, "Use Z-Buffer", "Disable when using an image as input instead of actual z-buffer (auto enabled if node not image based, eg. time node)");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "z_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Z-Scale", "Scale the Z input when not using a z-buffer, controls maximum blur designated by the color white or input value 1");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_cmp_colorbalance(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "input_whitepoint", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_NodeColorBalance_input_whitepoint_get"), Some("rna_NodeColorBalance_input_whitepoint_set"), None);
    brna.def_property_ui_text(prop, "Input White Point", "The color which gets mapped to white (automatically converted to/from temperature and tint)");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_Node_update"));
    prop = brna.def_property(srna, "output_whitepoint", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_NodeColorBalance_output_whitepoint_get"), Some("rna_NodeColorBalance_output_whitepoint_set"), None);
    brna.def_property_ui_text(prop, "Output White Point", "The color which gets white gets mapped to (automatically converted to/from temperature and tint)");
    brna.def_property_update(prop, NC_WINDOW, Some("rna_Node_update"));
}

fn def_cmp_huecorrect(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "mapping", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("storage"));
    brna.def_property_struct_type(prop, "CurveMapping");
    brna.def_property_ui_text(prop, "Mapping", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_cmp_combsep_color(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(CMP_NODE_COMBSEP_COLOR_RGB, "RGB", ICON_NONE, "RGB", "Use RGB (Red, Green, Blue) color processing"),
        item(CMP_NODE_COMBSEP_COLOR_HSV, "HSV", ICON_NONE, "HSV", "Use HSV (Hue, Saturation, Value) color processing"),
        item(CMP_NODE_COMBSEP_COLOR_HSL, "HSL", ICON_NONE, "HSL", "Use HSL (Hue, Saturation, Lightness) color processing"),
        item(CMP_NODE_COMBSEP_COLOR_YCC, "YCC", ICON_NONE, "YCbCr", "Use YCbCr (Y - luma, Cb - blue-difference chroma, Cr - red-difference chroma) color processing"),
        item(CMP_NODE_COMBSEP_COLOR_YUV, "YUV", ICON_NONE, "YUV", "Use YUV (Y - luma, U V - chroma) color processing"),
    ];
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeCMPCombSepColor", Some("storage"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, mode_items);
    brna.def_property_ui_text(prop, "Mode", "Mode of color processing");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "ycc_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, node_ycc_items);
    brna.def_property_enum_default(prop, 1);
    brna.def_property_ui_text(prop, "Color Space", "Color space used for YCbCrA processing");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_cmp_movieclip(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "MovieClip");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Movie Clip", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    brna.def_struct_sdna_from(srna, "MovieClipUser", Some("storage"));
}

fn def_cmp_stabilize2d(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "MovieClip");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Movie Clip", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
}

fn def_cmp_moviedistortion(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "MovieClip");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Movie Clip", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
}

fn def_cmp_mask(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "mask", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Mask");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Mask", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
}

fn def_cmp_viewer(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId = brna.def_property(srna, "ui_shortcut", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("custom1"));
    brna.def_property_int_funcs(prop, None, Some("rna_Node_Viewer_shortcut_node_set"), None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_int_default(prop, NODE_VIEWER_SHORTCUT_NONE);
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
}

fn def_cmp_keyingscreen(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "MovieClip");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Movie Clip", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    brna.def_struct_sdna_from(srna, "NodeKeyingScreenData", Some("storage"));
    prop = brna.def_property(srna, "tracking_object", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("tracking_object"));
    brna.def_property_ui_text(prop, "Tracking Object", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_cmp_trackpos(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "MovieClip");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Movie Clip", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    brna.def_struct_sdna_from(srna, "NodeTrackPosData", Some("storage"));
    prop = brna.def_property(srna, "tracking_object", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("tracking_object"));
    brna.def_property_ui_text(prop, "Tracking Object", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "track_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("track_name"));
    brna.def_property_ui_text(prop, "Track", "");
    brna.def_property_translation_context(prop, Some("MovieClip"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_cmp_planetrackdeform(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "clip", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "MovieClip");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Movie Clip", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    brna.def_struct_sdna_from(srna, "NodePlaneTrackDeformData", Some("storage"));
    prop = brna.def_property(srna, "tracking_object", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("tracking_object"));
    brna.def_property_ui_text(prop, "Tracking Object", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "plane_track_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("plane_track_name"));
    brna.def_property_ui_text(prop, "Plane Track", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_cmp_cryptomatte_entry(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CryptomatteEntry", None);
    brna.def_struct_sdna(srna, "CryptomatteEntry");
    prop = brna.def_property(srna, "encoded_hash", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_sdna(prop, None, Some("encoded_hash"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
}

fn def_cmp_cryptomatte_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "matte_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeCryptomatte_matte_get"), Some("rna_NodeCryptomatte_matte_length"), Some("rna_NodeCryptomatte_matte_set"));
    brna.def_property_ui_text(prop, "Matte Objects", "List of object and material crypto IDs to include in matte");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "add", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("runtime.add"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Add", "Add object or material to matte, by picking a color from the Pick output");
    brna.def_property_translation_context(prop, Some("Operator"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeCryptomatte_update_add"));
    prop = brna.def_property(srna, "remove", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("runtime.remove"));
    brna.def_property_range(prop, -FLT_MAX, FLT_MAX);
    brna.def_property_ui_text(prop, "Remove", "Remove object or material from matte, by picking a color from the Pick output");
    brna.def_property_translation_context(prop, Some("Operator"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeCryptomatte_update_remove"));
}

fn def_cmp_cryptomatte_legacy(brna: &mut BlenderRna, srna: StructId) {
    brna.def_struct_sdna_from(srna, "NodeCryptomatte", Some("storage"));
    def_cmp_cryptomatte_common(brna, srna);
}

fn def_cmp_cryptomatte(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    static cryptomatte_source_items: &[EnumPropertyItem] = &[
        item(CMP_NODE_CRYPTOMATTE_SOURCE_RENDER, "RENDER", 0, "Render", "Use Cryptomatte passes from a render"),
        item(CMP_NODE_CRYPTOMATTE_SOURCE_IMAGE, "IMAGE", 0, "Image", "Use Cryptomatte passes from an image"),
    ];
    prop = brna.def_property(srna, "source", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, cryptomatte_source_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_NodeCryptomatte_source_set"), None);
    brna.def_property_ui_text(prop, "Source", "Where the Cryptomatte passes are loaded from");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    prop = brna.def_property(srna, "scene", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, Some("rna_NodeCryptomatte_scene_get"), Some("rna_NodeCryptomatte_scene_set"), None, None);
    brna.def_property_struct_type(prop, "Scene");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Scene", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, Some("rna_NodeCryptomatte_image_get"), Some("rna_NodeCryptomatte_image_set"), None, Some("rna_NodeCryptomatte_image_poll"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update_relations"));
    brna.def_struct_sdna_from(srna, "NodeCryptomatte", Some("storage"));
    def_cmp_cryptomatte_common(brna, srna);
    prop = brna.def_property(srna, "layer_name", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, node_cryptomatte_layer_name_items);
    brna.def_property_enum_funcs(prop, Some("rna_NodeCryptomatte_layer_name_get"), Some("rna_NodeCryptomatte_layer_name_set"), Some("rna_NodeCryptomatte_layer_name_itemf"));
    brna.def_property_ui_text(prop, "Cryptomatte Layer", "What Cryptomatte layer is used");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "entries", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("entries"), None);
    brna.def_property_struct_type(prop, "CryptomatteEntry");
    brna.def_property_ui_text(prop, "Mattes", "");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_struct_sdna_from(srna, "ImageUser", Some("storage"));
    def_node_image_user(brna, srna);
}

fn def_tex_output(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "TexNodeOutput", Some("storage"));
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Output Name", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_tex_image(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    prop = brna.def_property(srna, "image_user", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("storage"));
    brna.def_property_struct_type(prop, "ImageUser");
    brna.def_property_ui_text(prop, "Image User", "Parameters defining the image duration, offset and related settings");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_tex_bricks(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("custom3"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_float_default(prop, 0.5);
    brna.def_property_ui_text(prop, "Offset Amount", "Determines the brick offset of the various rows");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "offset_frequency", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("custom1"));
    brna.def_property_range(prop, 2.0, 99.0);
    brna.def_property_ui_text(prop, "Offset Frequency", "Offset every N rows");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "squash", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("custom4"));
    brna.def_property_range(prop, 0.0, 99.0);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Squash Amount", "Factor to adjust the brick's width for particular rows determined by the Offset Frequency");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "squash_frequency", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("custom2"));
    brna.def_property_range(prop, 2.0, 99.0);
    brna.def_property_ui_text(prop, "Squash Frequency", "Squash every N rows");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_geo_curve_sample(brna: &mut BlenderRna, srna: StructId) {
    static mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_CURVE_SAMPLE_FACTOR, "FACTOR", 0, "Factor", "Find sample positions on the curve using a factor of its total length"),
        item(GEO_NODE_CURVE_SAMPLE_LENGTH, "LENGTH", 0, "Length", "Find sample positions on the curve using a distance from its beginning"),
    ];
    brna.def_struct_sdna_from(srna, "NodeGeometryCurveSample", Some("storage"));
    let mut prop: PropId;
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, mode_items);
    brna.def_property_ui_text(prop, "Mode", "Method for sampling input");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "use_all_curves", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "All Curves", "Sample lengths based on the total length of all curves, rather than using a length inside each selected curve");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_GeometryNodeAttributeType_type_with_socket_itemf"));
    brna.def_property_enum_default(prop, CD_PROP_FLOAT);
    brna.def_property_ui_text(prop, "Data Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_fn_random_value(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeRandomValue", Some("storage"));
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("data_type"));
    brna.def_property_enum_items(prop, rna_enum_attribute_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_FunctionNodeRandomValue_type_itemf"));
    brna.def_property_enum_default(prop, CD_PROP_FLOAT);
    brna.def_property_ui_text(prop, "Data Type", "Type of data stored in attribute");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_geo_distribute_points_on_faces(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    static rna_node_geometry_distribute_points_on_faces_mode_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_RANDOM, "RANDOM", 0, "Random", "Distribute points randomly on the surface"),
        item(GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_POISSON, "POISSON", 0, "Poisson Disk", "Distribute the points randomly on the surface while taking a minimum distance between points into account"),
    ];
    prop = brna.def_property(srna, "distribute_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, rna_node_geometry_distribute_points_on_faces_mode_items);
    brna.def_property_enum_default(prop, GEO_NODE_POINT_DISTRIBUTE_POINTS_ON_FACES_RANDOM);
    brna.def_property_ui_text(prop, "Distribution Method", "Method to use for scattering points");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "use_legacy_normal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom2"), 1);
    brna.def_property_ui_text(prop, "Legacy Normal", "Output the normal and rotation values that have been output before the node started taking smooth normals into account");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_geo_curve_set_handle_type(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeGeometryCurveSetHandles", Some("storage"));
    prop = brna.def_property(srna, "handle_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("handle_type"));
    brna.def_property_ui_text(prop, "Handle Type", "");
    brna.def_property_enum_items(prop, rna_node_geometry_curve_handle_type_items);
    brna.def_property_enum_default(prop, GEO_NODE_CURVE_HANDLE_AUTO);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_enum_items(prop, rna_enum_node_geometry_curve_handle_side_items);
    brna.def_property_enum_default(prop, GEO_NODE_CURVE_HANDLE_LEFT | GEO_NODE_CURVE_HANDLE_RIGHT);
    brna.def_property_ui_text(prop, "Mode", "Whether to update left and right handles");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_common_zone_input(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    prop = brna.def_property(srna, "paired_output", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, Some("rna_Node_paired_output_get"), None, None, None);
    brna.def_property_ui_text(prop, "Paired Output", "Zone output node that this input node is paired with");
    func = brna.def_function(srna, "pair_with_output", Some("rna_Node_pair_with_output"));
    brna.def_function_ui_description(func, "Pair a zone input node with an output node.");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS | FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "output_node", "NodeInternal", "Output Node", "Zone output node to pair with");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Result", "True if pairing the node was successful");
    brna.def_function_return(func, parm);
}

fn def_geo_simulation_input(brna: &mut BlenderRna, srna: StructId) {
    brna.def_struct_sdna_from(srna, "NodeGeometrySimulationInput", Some("storage"));
    def_common_zone_input(brna, srna);
}

fn def_geo_repeat_input(brna: &mut BlenderRna, srna: StructId) {
    brna.def_struct_sdna_from(srna, "NodeGeometryRepeatInput", Some("storage"));
    def_common_zone_input(brna, srna);
}

fn def_geo_foreach_geometry_element_input(brna: &mut BlenderRna, srna: StructId) {
    brna.def_struct_sdna_from(srna, "NodeGeometryForeachGeometryElementInput", Some("storage"));
    def_common_zone_input(brna, srna);
}

fn def_closure_input(brna: &mut BlenderRna, srna: StructId) {
    brna.def_struct_sdna_from(srna, "NodeClosureInput", Some("storage"));
    def_common_zone_input(brna, srna);
}

fn rna_def_geo_simulation_state_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("SimulationStateItem", None);
    brna.def_struct_ui_text(srna, "Simulation Item", "");
    brna.def_struct_sdna(srna, "NodeSimulationItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "SimulationItemsAccessor", true, false);
    prop = brna.def_property(srna, "attribute_domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_GeometryNodeAttributeDomain_attribute_domain_itemf"));
    brna.def_property_ui_text(prop, "Attribute Domain", "Domain where the field is captured if it is not already an attribute-field");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<SimulationItemsAccessor>"));
}

fn rna_def_geo_simulation_state_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeGeometrySimulationOutputItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of simulation items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "SimulationStateItem", "SimulationItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "SimulationStateItem", "SimulationItemsAccessor");
}

fn def_geo_simulation_output(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_simulation_state_item(brna);
    rna_def_geo_simulation_state_items(brna);
    brna.def_struct_sdna_from(srna, "NodeGeometrySimulationOutput", Some("storage"));
    prop = brna.def_property(srna, "state_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "SimulationStateItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeGeometrySimulationOutputItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "SimulationStateItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<SimulationItemsAccessor>"), Some("rna_Node_ItemArray_active_set<SimulationItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
}

fn def_geo_merge_layers(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_grease_pencil_merge_mode_items);
    brna.def_property_ui_text(prop, "Mode", "Determines how to choose which layers are merged");
    brna.def_property_enum_funcs(prop, Some("rna_MergeLayers_mode_get"), Some("rna_MergeLayers_mode_set"), None);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_property_deprecated(prop, "Replaced by '.inputs[\"Mode\"]'.", 503, 600);
}

fn def_geo_set_grease_pencil_color(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_grease_pencil_stroke_type_items);
    brna.def_property_ui_text(prop, "Mode", "Set the color and opacity for strokes or fills");
    brna.def_property_enum_funcs(prop, Some("rna_SetGreasePencilColor_mode_get"), Some("rna_SetGreasePencilColor_mode_set"), None);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_property_deprecated(prop, "Replaced by '.inputs[\"Mode\"]'.", 503, 600);
}

fn def_geo_set_grease_pencil_depth(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId = brna.def_property(srna, "depth_order", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_stroke_depth_order_items);
    brna.def_property_ui_text(prop, "Depth Order", "");
    brna.def_property_enum_funcs(prop, Some("rna_SetGreasePencilDepth_depth_order_get"), Some("rna_SetGreasePencilDepth_depth_order_set"), None);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_property_deprecated(prop, "Replaced by '.inputs[\"Depth Order\"]'.", 503, 600);
}

fn rna_def_geo_repeat_item(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("RepeatItem", None);
    brna.def_struct_ui_text(srna, "Repeat Item", "");
    brna.def_struct_sdna(srna, "NodeRepeatItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "RepeatItemsAccessor", true, false);
}

fn rna_def_geo_repeat_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeGeometryRepeatOutputItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of repeat items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "RepeatItem", "RepeatItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "RepeatItem", "RepeatItemsAccessor");
}

fn def_geo_repeat_output(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_repeat_item(brna);
    rna_def_geo_repeat_items(brna);
    brna.def_struct_sdna_from(srna, "NodeGeometryRepeatOutput", Some("storage"));
    prop = brna.def_property(srna, "repeat_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "RepeatItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeGeometryRepeatOutputItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RepeatItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<RepeatItemsAccessor>"), Some("rna_Node_ItemArray_active_set<RepeatItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "inspection_index", PROP_INT, PROP_NONE);
    brna.def_property_ui_range(prop, 0.0, INT32_MAX as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Inspection Index", "Iteration index that is used by inspection features like the viewer node or socket inspection");
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_geo_viewer_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("NodeGeometryViewerItem", None);
    brna.def_struct_ui_text(srna, "Viewer Item", "");
    brna.def_struct_sdna(srna, "NodeGeometryViewerItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "GeoViewerItemsAccessor", true, false);
    prop = brna.def_property(srna, "auto_remove", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_GEO_VIEWER_ITEM_FLAG_AUTO_REMOVE as i64);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Auto Remove", "Remove the item automatically when it is unlinked");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<GeoViewerItemsAccessor>"));
}

fn rna_def_geo_viewer_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeGeometryViewerItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of viewer items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeGeometryViewerItem", "GeoViewerItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeGeometryViewerItem", "GeoViewerItemsAccessor");
}

fn rna_def_geo_viewer(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_viewer_item(brna);
    rna_def_geo_viewer_items(brna);
    prop = brna.def_property(srna, "ui_shortcut", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("custom1"));
    brna.def_property_int_funcs(prop, None, Some("rna_Node_Viewer_shortcut_node_set"), None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_int_default(prop, NODE_VIEWER_SHORTCUT_NONE);
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    brna.def_struct_sdna_from(srna, "NodeGeometryViewer", Some("storage"));
    prop = brna.def_property(srna, "viewer_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "NodeGeometryViewerItem");
    brna.def_property_ui_text(prop, "Viewer Items", "");
    brna.def_property_srna(prop, "NodeGeometryViewerItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeGeometryViewerItem");
    brna.def_property_ui_text(prop, "Active Item", "");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<GeoViewerItemsAccessor>"), Some("rna_Node_ItemArray_active_set<GeoViewerItemsAccessor>"), None, None);
    prop = brna.def_property(srna, "domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_with_auto_items);
    brna.def_property_enum_default(prop, bke::AttrDomainSelection::Auto);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Domain", "Domain to evaluate fields on");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn rna_def_geo_foreach_geometry_element_input_item(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("ForeachGeometryElementInputItem", None);
    brna.def_struct_ui_text(srna, "For Each Geometry Element Item", "");
    brna.def_struct_sdna(srna, "NodeForeachGeometryElementInputItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "ForeachGeometryElementInputItemsAccessor", true, false);
}

fn rna_def_geo_foreach_geometry_element_input_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeGeometryForeachGeometryElementInputItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Input Items", "Collection of input items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "ForeachGeometryElementInputItem", "ForeachGeometryElementInputItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "ForeachGeometryElementInputItem", "ForeachGeometryElementInputItemsAccessor");
}

fn rna_def_geo_foreach_geometry_element_main_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("ForeachGeometryElementMainItem", None);
    brna.def_struct_ui_text(srna, "For Each Geometry Element Item", "");
    brna.def_struct_sdna(srna, "NodeForeachGeometryElementMainItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "ForeachGeometryElementMainItemsAccessor", true, false);
}

fn rna_def_geo_foreach_geometry_element_main_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeGeometryForeachGeometryElementMainItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Main Items", "Collection of main items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "ForeachGeometryElementMainItem", "ForeachGeometryElementMainItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "ForeachGeometryElementMainItem", "ForeachGeometryElementMainItemsAccessor");
}

fn rna_def_geo_foreach_geometry_element_generation_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ForeachGeometryElementGenerationItem", None);
    brna.def_struct_ui_text(srna, "For Each Geometry Element Item", "");
    brna.def_struct_sdna(srna, "NodeForeachGeometryElementGenerationItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "ForeachGeometryElementGenerationItemsAccessor", true, false);
    prop = brna.def_property(srna, "domain", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(prop, "Domain", "Domain that the field is evaluated on");
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<ForeachGeometryElementGenerationItemsAccessor>"));
}

fn rna_def_geo_foreach_geometry_element_generation_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeGeometryForeachGeometryElementGenerationItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Generation Items", "Collection of generation items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "ForeachGeometryElementGenerationItem", "ForeachGeometryElementGenerationItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "ForeachGeometryElementGenerationItem", "ForeachGeometryElementGenerationItemsAccessor");
}

fn def_geo_foreach_geometry_element_output(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_foreach_geometry_element_input_item(brna);
    rna_def_geo_foreach_geometry_element_input_items(brna);
    rna_def_geo_foreach_geometry_element_main_item(brna);
    rna_def_geo_foreach_geometry_element_main_items(brna);
    rna_def_geo_foreach_geometry_element_generation_items(brna);
    rna_def_geo_foreach_geometry_element_generation_item(brna);
    brna.def_struct_sdna_from(srna, "NodeGeometryForeachGeometryElementOutput", Some("storage"));
    prop = brna.def_property(srna, "input_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("input_items.items"), Some("input_items.items_num"));
    brna.def_property_struct_type(prop, "ForeachGeometryElementInputItem");
    brna.def_property_srna(prop, "NodeGeometryForeachGeometryElementInputItems");
    prop = brna.def_property(srna, "main_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("main_items.items"), Some("main_items.items_num"));
    brna.def_property_struct_type(prop, "ForeachGeometryElementMainItem");
    brna.def_property_srna(prop, "NodeGeometryForeachGeometryElementMainItems");
    prop = brna.def_property(srna, "generation_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("generation_items.items"), Some("generation_items.items_num"));
    brna.def_property_struct_type(prop, "ForeachGeometryElementGenerationItem");
    brna.def_property_srna(prop, "NodeGeometryForeachGeometryElementGenerationItems");
    prop = brna.def_property(srna, "active_input_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("input_items.active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_generation_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("generation_items.active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_main_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("main_items.active_index"));
    brna.def_property_ui_text(prop, "Active Main Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "domain", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(prop, "Domain", "Geometry domain that is iterated over");
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "inspection_index", PROP_INT, PROP_NONE);
    brna.def_property_ui_range(prop, 0.0, INT32_MAX as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Inspection Index", "Iteration index that is used by inspection features like the viewer node or socket inspection");
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_closure_input_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodeClosureInputItem", None);
    brna.def_struct_ui_text(srna, "Closure Input Item", "");
    brna.def_struct_sdna(srna, "NodeClosureInputItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "ClosureInputItemsAccessor", true, false);
    prop = brna.def_property(srna, "structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_ItemArray_structure_type_itemf<ClosureInputItemsAccessor>"));
    brna.def_property_ui_text(prop, "Structure Type", "What kind of higher order types are expected to flow through this socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<ClosureInputItemsAccessor>"));
}

fn rna_def_closure_input_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeClosureInputItems", None);
    brna.def_struct_ui_text(srna, "Closure Input Items", "");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeClosureInputItem", "ClosureInputItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeClosureInputItem", "ClosureInputItemsAccessor");
}

fn rna_def_closure_output_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("NodeClosureOutputItem", None);
    brna.def_struct_ui_text(srna, "Closure Output Item", "");
    brna.def_struct_sdna(srna, "NodeClosureOutputItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "ClosureOutputItemsAccessor", true, false);
    prop = brna.def_property(srna, "structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_ItemArray_structure_type_itemf<ClosureOutputItemsAccessor>"));
    brna.def_property_ui_text(prop, "Structure Type", "What kind of higher order types are expected to flow through this socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<ClosureOutputItemsAccessor>"));
}

fn rna_def_closure_output_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeClosureOutputItems", None);
    brna.def_struct_ui_text(srna, "Closure Output Items", "");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeClosureOutputItem", "ClosureOutputItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeClosureOutputItem", "ClosureOutputItemsAccessor");
}

fn def_closure_output(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_closure_input_item(brna);
    rna_def_closure_input_items(brna);
    rna_def_closure_output_item(brna);
    rna_def_closure_output_items(brna);
    brna.def_struct_sdna_from(srna, "NodeClosureOutput", Some("storage"));
    prop = brna.def_property(srna, "input_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("input_items.items"), Some("input_items.items_num"));
    brna.def_property_struct_type(prop, "NodeClosureInputItem");
    brna.def_property_srna(prop, "NodeClosureInputItems");
    prop = brna.def_property(srna, "output_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("output_items.items"), Some("output_items.items_num"));
    brna.def_property_struct_type(prop, "NodeClosureOutputItem");
    brna.def_property_srna(prop, "NodeClosureOutputItems");
    prop = brna.def_property(srna, "active_input_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("input_items.active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_output_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("output_items.active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "define_signature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_CLOSURE_FLAG_DEFINE_SIGNATURE as i64);
    brna.def_property_ui_text(prop, "Define Signature", "This zone defines a closure signature that should be used by other nodes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_geo_capture_attribute_item(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeGeometryCaptureAttributeItem", None);
    brna.def_struct_ui_text(srna, "Capture Attribute Item", "");
    brna.def_struct_sdna(srna, "NodeGeometryAttributeCaptureItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "CaptureAttributeItemsAccessor", false, false);
    let mut prop: PropId = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeGeometryCaptureAttributeItem_data_type_itemf"));
    brna.def_property_ui_text(prop, "Data Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<CaptureAttributeItemsAccessor>"));
}

fn rna_def_geo_capture_attribute_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeGeometryCaptureAttributeItems", None);
    brna.def_struct_ui_text(srna, "Items", "Collection of capture attribute items");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeGeometryCaptureAttributeItem", "CaptureAttributeItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeGeometryCaptureAttributeItem", "CaptureAttributeItemsAccessor");
}

fn rna_def_geo_capture_attribute(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_capture_attribute_item(brna);
    rna_def_geo_capture_attribute_items(brna);
    brna.def_struct_sdna_from(srna, "NodeGeometryAttributeCapture", Some("storage"));
    prop = brna.def_property(srna, "capture_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("capture_items"), Some("capture_items_num"));
    brna.def_property_struct_type(prop, "NodeGeometryCaptureAttributeItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeGeometryCaptureAttributeItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RepeatItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<CaptureAttributeItemsAccessor>"), Some("rna_Node_ItemArray_active_set<CaptureAttributeItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "domain", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(prop, "Domain", "Which domain to store the data in");
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_GeometryNodeAttributeDomain_attribute_domain_itemf"));
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_evaluate_closure_input_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodeEvaluateClosureInputItem", None);
    brna.def_struct_ui_text(srna, "Input Item", "");
    rna_def_node_item_array_socket_item_common(brna, srna, "EvaluateClosureInputItemsAccessor", true, false);
    prop = brna.def_property(srna, "structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_ItemArray_structure_type_itemf<EvaluateClosureInputItemsAccessor>"));
    brna.def_property_ui_text(prop, "Structure Type", "What kind of higher order types are expected to flow through this socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<EvaluateClosureInputItemsAccessor>"));
}

fn rna_def_evaluate_closure_input_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeEvaluateClosureInputItems", None);
    brna.def_struct_ui_text(srna, "Input Items", "");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeEvaluateClosureInputItem", "EvaluateClosureInputItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeEvaluateClosureInputItem", "EvaluateClosureInputItemsAccessor");
}

fn rna_def_evaluate_closure_output_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodeEvaluateClosureOutputItem", None);
    brna.def_struct_ui_text(srna, "Output Item", "");
    rna_def_node_item_array_socket_item_common(brna, srna, "EvaluateClosureOutputItemsAccessor", true, false);
    prop = brna.def_property(srna, "structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_ItemArray_structure_type_itemf<EvaluateClosureOutputItemsAccessor>"));
    brna.def_property_ui_text(prop, "Structure Type", "What kind of higher order types are expected to flow through this socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<EvaluateClosureOutputItemsAccessor>"));
}

fn rna_def_evaluate_closure_output_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeEvaluateClosureOutputItems", None);
    brna.def_struct_ui_text(srna, "Output Items", "");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeEvaluateClosureOutputItem", "EvaluateClosureOutputItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeEvaluateClosureOutputItem", "EvaluateClosureOutputItemsAccessor");
}

fn def_evaluate_closure(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_evaluate_closure_input_item(brna);
    rna_def_evaluate_closure_input_items(brna);
    rna_def_evaluate_closure_output_item(brna);
    rna_def_evaluate_closure_output_items(brna);
    brna.def_struct_sdna_from(srna, "NodeEvaluateClosure", Some("storage"));
    prop = brna.def_property(srna, "input_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("input_items.items"), Some("input_items.items_num"));
    brna.def_property_struct_type(prop, "NodeEvaluateClosureInputItem");
    brna.def_property_ui_text(prop, "Input Items", "");
    brna.def_property_srna(prop, "NodeEvaluateClosureInputItems");
    prop = brna.def_property(srna, "output_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("output_items.items"), Some("output_items.items_num"));
    brna.def_property_struct_type(prop, "NodeEvaluateClosureOutputItem");
    brna.def_property_ui_text(prop, "Output Items", "");
    brna.def_property_srna(prop, "NodeEvaluateClosureOutputItems");
    prop = brna.def_property(srna, "active_input_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("input_items.active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_output_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("output_items.active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "define_signature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_EVALUATE_CLOSURE_FLAG_DEFINE_SIGNATURE as i64);
    brna.def_property_ui_text(prop, "Define Signature", "This node defines a closure signature that should be used by other nodes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_geo_bake_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("NodeGeometryBakeItem", None);
    brna.def_struct_ui_text(srna, "Bake Item", "");
    rna_def_node_item_array_socket_item_common(brna, srna, "BakeItemsAccessor", true, false);
    prop = brna.def_property(srna, "attribute_domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_GeometryNodeAttributeDomain_attribute_domain_itemf"));
    brna.def_property_ui_text(prop, "Attribute Domain", "Domain where the field is captured if it is not already an attribute-field");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<BakeItemsAccessor>"));
    prop = brna.def_property(srna, "is_attribute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GEO_NODE_BAKE_ITEM_IS_ATTRIBUTE as i64);
    brna.def_property_ui_text(prop, "Is Attribute", "Bake item is an attribute stored on a geometry");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<BakeItemsAccessor>"));
}

fn rna_def_geo_bake_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeGeometryBakeItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of bake items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeGeometryBakeItem", "BakeItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeGeometryBakeItem", "BakeItemsAccessor");
}

fn rna_def_geo_bake(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_bake_item(brna);
    rna_def_geo_bake_items(brna);
    brna.def_struct_sdna_from(srna, "NodeGeometryBake", Some("storage"));
    prop = brna.def_property(srna, "bake_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "NodeGeometryBakeItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeGeometryBakeItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RepeatItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<BakeItemsAccessor>"), Some("rna_Node_ItemArray_active_set<BakeItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
}

fn rna_def_rasterize_points_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static type_items: &[EnumPropertyItem] = &[
        item(GEO_NODE_RASTERIZE_POINTS_ITEM_TYPE_SCALAR, "SCALAR", 0, "Scalar", "Rasterize a scalar attribute"),
        item(GEO_NODE_RASTERIZE_POINTS_ITEM_TYPE_VECTOR, "VECTOR", 0, "Vector", "Rasterize a vector attribute"),
    ];
    srna = brna.def_struct("NodeGeometryRasterizePointsItem", None);
    brna.def_struct_ui_text(srna, "Rasterize Points Item", "");
    brna.def_struct_sdna(srna, "NodeGeometryRasterizePointsItem");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Node_ItemArray_item_name_set<RasterizePointsItemsAccessor>"));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<RasterizePointsItemsAccessor>"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, type_items);
    brna.def_property_ui_text(prop, "Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<RasterizePointsItemsAccessor>"));
}

fn rna_def_geo_rasterize_points_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("NodeGeometryRasterizePointsItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of grid items");
    func = brna.def_function(srna, "new", Some("rna_NodeGeometryRasterizePointsItems_new"));
    brna.def_function_ui_description(func, "Add an a new point attribute item");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "item", "NodeGeometryRasterizePointsItem", "Item", "New item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    rna_def_node_item_array_common_functions(brna, srna, "NodeGeometryRasterizePointsItem", "RasterizePointsItemsAccessor");
}

fn def_geo_rasterize_points(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_rasterize_points_item(brna);
    rna_def_geo_rasterize_points_items(brna);
    brna.def_struct_sdna_from(srna, "NodeGeometryRasterizePoints", Some("storage"));
    prop = brna.def_property(srna, "rasterize_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "NodeGeometryRasterizePointsItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeGeometryRasterizePointsItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeGeometryRasterizePointsItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<RasterizePointsItemsAccessor>"), Some("rna_Node_ItemArray_active_set<RasterizePointsItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
}

fn rna_def_combine_bundle_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("NodeCombineBundleItem", None);
    brna.def_struct_ui_text(srna, "Combine Bundle Item", "");
    rna_def_node_item_array_socket_item_common(brna, srna, "CombineBundleItemsAccessor", true, false);
    prop = brna.def_property(srna, "structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_ItemArray_structure_type_itemf<CombineBundleItemsAccessor>"));
    brna.def_property_ui_text(prop, "Structure Type", "What kind of higher order types are expected to flow through this socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<CombineBundleItemsAccessor>"));
}

fn rna_def_combine_bundle_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeCombineBundleItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of combine bundle items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeCombineBundleItem", "CombineBundleItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeCombineBundleItem", "CombineBundleItemsAccessor");
}

fn def_combine_bundle(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_combine_bundle_item(brna);
    rna_def_combine_bundle_items(brna);
    brna.def_struct_sdna_from(srna, "NodeCombineBundle", Some("storage"));
    prop = brna.def_property(srna, "bundle_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "NodeCombineBundleItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeCombineBundleItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "define_signature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_COMBINE_BUNDLE_FLAG_DEFINE_SIGNATURE as i64);
    brna.def_property_ui_text(prop, "Define Signature", "This node defines a bundle signature that should be used by other nodes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_separate_bundle_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("NodeSeparateBundleItem", None);
    brna.def_struct_ui_text(srna, "Separate Bundle Item", "");
    rna_def_node_item_array_socket_item_common(brna, srna, "SeparateBundleItemsAccessor", true, false);
    prop = brna.def_property(srna, "structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Node_ItemArray_structure_type_itemf<SeparateBundleItemsAccessor>"));
    brna.def_property_ui_text(prop, "Structure Type", "What kind of higher order types are expected to flow through this socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<SeparateBundleItemsAccessor>"));
}

fn rna_def_separate_bundle_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("NodeSeparateBundleItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of separate bundle items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeSeparateBundleItem", "SeparateBundleItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeSeparateBundleItem", "SeparateBundleItemsAccessor");
}

fn def_separate_bundle(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_separate_bundle_item(brna);
    rna_def_separate_bundle_items(brna);
    brna.def_struct_sdna_from(srna, "NodeSeparateBundle", Some("storage"));
    prop = brna.def_property(srna, "bundle_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "NodeSeparateBundleItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeSeparateBundleItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "define_signature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_SEPARATE_BUNDLE_FLAG_DEFINE_SIGNATURE as i64);
    brna.def_property_ui_text(prop, "Define Signature", "This node defines a bundle signature that should be used by other nodes");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_index_switch_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("IndexSwitchItem", None);
    brna.def_struct_ui_text(srna, "Index Switch Item", "");
    brna.def_struct_sdna(srna, "IndexSwitchItem");
    prop = brna.def_property(srna, "identifier", PROP_INT, PROP_NONE);
    brna.def_property_ui_range(prop, 0.0, INT32_MAX as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Identifier", "Consistent identifier used for the item");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_geo_index_switch_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("NodeIndexSwitchItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of index_switch items");
    func = brna.def_function(srna, "new", Some("rna_NodeIndexSwitchItems_new"));
    brna.def_function_ui_description(func, "Add an item at the end");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "item", "IndexSwitchItem", "Item", "New item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    rna_def_node_item_array_common_functions(brna, srna, "IndexSwitchItem", "IndexSwitchItemsAccessor");
}

fn def_geo_index_switch(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_index_switch_item(brna);
    rna_def_geo_index_switch_items(brna);
    brna.def_struct_sdna_from(srna, "NodeIndexSwitch", Some("storage"));
    prop = brna.def_property(srna, "index_switch_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "IndexSwitchItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeIndexSwitchItems");
}

fn rna_def_combine_list_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("CombineListItem", None);
    brna.def_struct_ui_text(srna, "Combine List Item", "");
    brna.def_struct_sdna(srna, "CombineListItem");
    prop = brna.def_property(srna, "identifier", PROP_INT, PROP_NONE);
    brna.def_property_ui_range(prop, 0.0, INT32_MAX as f64, 1.0, -1);
    brna.def_property_ui_text(prop, "Identifier", "Consistent identifier used for the item");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
}

fn rna_def_geo_combine_list_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("NodeCombineListItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of combine list items");
    func = brna.def_function(srna, "new", Some("rna_NodeCombineListItems_new"));
    brna.def_function_ui_description(func, "Add an item at the end");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "item", "CombineListItem", "Item", "New item");
    brna.def_function_return(func, parm);
    rna_def_node_item_array_common_functions(brna, srna, "CombineListItem", "CombineListItemsAccessor");
}

fn def_geo_combine_list(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_combine_list_item(brna);
    rna_def_geo_combine_list_items(brna);
    brna.def_struct_sdna_from(srna, "NodeCombineList", Some("storage"));
    prop = brna.def_property(srna, "combine_list_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "CombineListItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeCombineListItems");
}

fn rna_def_geo_field_to_grid_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("GeometryNodeFieldToGridItem", None);
    brna.def_struct_ui_text(srna, "Field to Grid Item", "");
    brna.def_struct_sdna(srna, "GeometryNodeFieldToGridItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "FieldToGridItemsAccessor", false, false);
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_data_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeFieldToGridItem_data_type_itemf"));
    brna.def_property_ui_text(prop, "Data Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<FieldToGridItemsAccessor>"));
    prop = brna.def_property(srna, "identifier", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_geo_field_to_grid_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("GeometryNodeFieldToGridItems", None);
    brna.def_struct_ui_text(srna, "Items", "Collection of field to grid items");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "GeometryNodeFieldToGridItem", "FieldToGridItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "GeometryNodeFieldToGridItem", "FieldToGridItemsAccessor");
}

fn rna_def_geo_closure_to_list_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("GeometryNodeClosureToListItem", None);
    brna.def_struct_ui_text(srna, "Closure to List Item", "");
    brna.def_struct_sdna(srna, "GeometryNodeClosureToListItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "ClosureToListItemsAccessor", true, false);
    prop = brna.def_property(srna, "structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_GeometryNodeClosureToListItem_structure_type_itemf"));
    prop = brna.def_property(srna, "identifier", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_geo_closure_to_list_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("GeometryNodeClosureToListItems", None);
    brna.def_struct_ui_text(srna, "Items", "Collection of closure to list items");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "GeometryNodeClosureToListItem", "ClosureToListItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "GeometryNodeClosureToListItem", "ClosureToListItemsAccessor");
}

fn def_geo_closure_to_list(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_closure_to_list_item(brna);
    rna_def_geo_closure_to_list_items(brna);
    brna.def_struct_sdna_from(srna, "GeometryNodeClosureToList", Some("storage"));
    prop = brna.def_property(srna, "list_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "GeometryNodeClosureToListItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "GeometryNodeClosureToListItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RepeatItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<ClosureToListItemsAccessor>"), Some("rna_Node_ItemArray_active_set<ClosureToListItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
}

fn def_geo_field_to_grid(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_field_to_grid_item(brna);
    rna_def_geo_field_to_grid_items(brna);
    brna.def_struct_sdna_from(srna, "GeometryNodeFieldToGrid", Some("storage"));
    prop = brna.def_property(srna, "grid_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "GeometryNodeFieldToGridItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "GeometryNodeFieldToGridItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "RepeatItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<FieldToGridItemsAccessor>"), Some("rna_Node_ItemArray_active_set<FieldToGridItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_data_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeFieldToGridItem_data_type_itemf"));
    brna.def_property_ui_text(prop, "Data Type", "Data type for topology grid");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn rna_def_geo_field_to_list_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("GeometryNodeFieldToListItem", None);
    brna.def_struct_ui_text(srna, "Field to List Item", "");
    brna.def_struct_sdna(srna, "GeometryNodeFieldToListItem");
    rna_def_node_item_array_socket_item_common(brna, srna, "FieldToListItemsAccessor", true, false);
    prop = brna.def_property(srna, "identifier", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_geo_field_to_list_items(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("GeometryNodeFieldToListItems", None);
    brna.def_struct_ui_text(srna, "Items", "Collection of field to list items");
    brna.def_struct_sdna(srna, "bNode");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "GeometryNodeFieldToListItem", "FieldToListItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "GeometryNodeFieldToListItem", "FieldToListItemsAccessor");
}

fn def_geo_field_to_list(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_field_to_list_item(brna);
    rna_def_geo_field_to_list_items(brna);
    brna.def_struct_sdna_from(srna, "GeometryNodeFieldToList", Some("storage"));
    prop = brna.def_property(srna, "list_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "GeometryNodeFieldToListItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "GeometryNodeFieldToListItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "GeometryNodeFieldToListItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<FieldToListItemsAccessor>"), Some("rna_Node_ItemArray_active_set<FieldToListItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NO_DEG_UPDATE);
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_update(prop, NC_NODE, None);
}

fn rna_def_fn_format_string_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeFunctionFormatStringItem", None);
    brna.def_struct_ui_text(srna, "Format String Item", "");
    rna_def_node_item_array_socket_item_common(brna, srna, "FormatStringItemsAccessor", true, false);
}

fn rna_def_fn_format_string_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("NodeFunctionFormatStringItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Items", "Collection of format string items");
    rna_def_node_item_array_new_with_socket_and_name(brna, srna, "NodeFunctionFormatStringItem", "FormatStringItemsAccessor");
    rna_def_node_item_array_common_functions(brna, srna, "NodeFunctionFormatStringItem", "FormatStringItemsAccessor");
}

fn def_fn_format_string(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_fn_format_string_item(brna);
    rna_def_fn_format_string_items(brna);
    brna.def_struct_sdna_from(srna, "NodeFunctionFormatString", Some("storage"));
    prop = brna.def_property(srna, "format_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), Some("items_num"));
    brna.def_property_struct_type(prop, "NodeFunctionFormatStringItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeFunctionFormatStringItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE, None);
}

fn def_geo_curve_handle_type_selection(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeGeometryCurveSelectHandles", Some("storage"));
    prop = brna.def_property(srna, "handle_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("handle_type"));
    brna.def_property_ui_text(prop, "Handle Type", "");
    brna.def_property_enum_items(prop, rna_node_geometry_curve_handle_type_items);
    brna.def_property_enum_default(prop, GEO_NODE_CURVE_HANDLE_AUTO);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_ENUM_FLAG);
    brna.def_property_enum_items(prop, rna_enum_node_geometry_curve_handle_side_items);
    brna.def_property_enum_default(prop, GEO_NODE_CURVE_HANDLE_LEFT | GEO_NODE_CURVE_HANDLE_RIGHT);
    brna.def_property_ui_text(prop, "Mode", "Whether to check the type of left and right handles");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_fn_rotate_euler(brna: &mut BlenderRna, srna: StructId) {
    static type_items: &[EnumPropertyItem] = &[
        item(FN_NODE_ROTATE_EULER_TYPE_AXIS_ANGLE, "AXIS_ANGLE", ICON_NONE, "Axis Angle", "Rotate around an axis by an angle"),
        item(FN_NODE_ROTATE_EULER_TYPE_EULER, "EULER", ICON_NONE, "Euler", "Rotate around the X, Y, and Z axes"),
    ];
    static space_items: &[EnumPropertyItem] = &[
        item(FN_NODE_ROTATE_EULER_SPACE_OBJECT, "OBJECT", ICON_NONE, "Object", "Rotate the input rotation in the local space of the object"),
        item(FN_NODE_ROTATE_EULER_SPACE_LOCAL, "LOCAL", ICON_NONE, "Local", "Rotate the input rotation in its local space"),
    ];
    let mut prop: PropId;
    prop = brna.def_property(srna, "rotation_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom1"));
    brna.def_property_enum_items(prop, type_items);
    brna.def_property_ui_text(prop, "Type", "Method used to describe the rotation");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "space", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("custom2"));
    brna.def_property_enum_items(prop, space_items);
    brna.def_property_ui_text(prop, "Space", "Base orientation for rotation");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_geo_sample_index(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeGeometrySampleIndex", Some("storage"));
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_type_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_GeometryNodeAttributeType_type_with_socket_itemf"));
    brna.def_property_enum_default(prop, CD_PROP_FLOAT);
    brna.def_property_ui_text(prop, "Data Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_GeometryNodeAttributeDomain_attribute_domain_itemf"));
    brna.def_property_enum_default(prop, bke::AttrDomain::Point);
    brna.def_property_ui_text(prop, "Domain", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "clamp", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Clamp", "Clamp the indices to the size of the attribute domain instead of outputting a default value for invalid indices");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_geo_input_material(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "material", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Material", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_geo_input_collection(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "collection", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Collection", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_geo_input_font(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "font", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "VectorFont");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Font", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_geo_input_normal(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId = brna.def_property(srna, "legacy_corner_normals", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("custom1"), 1);
    brna.def_property_ui_text(prop, "Flat Corner Normals", "Always use face normals for the face corner domain, matching old behavior of the node");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_geo_input_object(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Object", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
}

fn def_geo_image(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "image", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("id"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_ui_text(prop, "Image", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
}

fn rna_def_geo_menu_switch_item(brna: &mut BlenderRna) {
    let mut prop: PropId;
    let mut srna: StructId = brna.def_struct("NodeEnumItem", None);
    brna.def_struct_ui_text(srna, "Enum Item", "");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Node_ItemArray_item_name_set<MenuSwitchItemsAccessor>"));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<MenuSwitchItemsAccessor>"));
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("description"));
    brna.def_property_ui_text(prop, "Description", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_ItemArray_item_update<MenuSwitchItemsAccessor>"));
}

fn rna_def_geo_menu_switch_items(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("NodeMenuSwitchItems", None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, "Enum Definition Items", "Collection of items that make up an enum");
    func = brna.def_function(srna, "new", Some("rna_NodeMenuSwitchItems_new"));
    brna.def_function_ui_description(func, "Add an a new enum item");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "item", "NodeEnumItem", "Item", "New item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    rna_def_node_item_array_common_functions(brna, srna, "NodeEnumItem", "MenuSwitchItemsAccessor");
}

fn def_geo_menu_switch(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    rna_def_geo_menu_switch_item(brna);
    rna_def_geo_menu_switch_items(brna);
    brna.def_struct_sdna_from(srna, "NodeMenuSwitch", Some("storage"));
    prop = brna.def_property(srna, "enum_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("enum_definition.items_array"), Some("enum_definition.items_num"));
    brna.def_property_struct_type(prop, "NodeEnumItem");
    brna.def_property_ui_text(prop, "Items", "");
    brna.def_property_srna(prop, "NodeMenuSwitchItems");
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("enum_definition.active_index"));
    brna.def_property_ui_text(prop, "Active Item Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active_item", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeEnumItem");
    brna.def_property_pointer_funcs(prop, Some("rna_Node_ItemArray_active_get<MenuSwitchItemsAccessor>"), Some("rna_Node_ItemArray_active_set<MenuSwitchItemsAccessor>"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Item", "Active item");
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "enum_definition", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_pointer_funcs(prop, Some("rna_NodeMenuSwitch_enum_definition_get"), None, None, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Enum Definition (deprecated)", "The enum definition can now be accessed directly on the node. This exists for backward compatibility.");
}

fn rna_def_shader_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("ShaderNode", Some("NodeInternal"));
    brna.def_struct_ui_text(srna, "Shader Node", "Material shader node");
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_register_funcs(srna, Some("rna_ShaderNode_register"), Some("rna_Node_unregister"), None);
}

fn rna_def_compositor_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("CompositorNode", Some("NodeInternal"));
    brna.def_struct_ui_text(srna, "Compositor Node", "");
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_register_funcs(srna, Some("rna_CompositorNode_register"), Some("rna_Node_unregister"), None);
    def_cmp_cryptomatte_entry(brna);
}

fn rna_def_texture_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("TextureNode", Some("NodeInternal"));
    brna.def_struct_ui_text(srna, "Texture Node", "");
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_register_funcs(srna, Some("rna_TextureNode_register"), Some("rna_Node_unregister"), None);
}

fn rna_def_geometry_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("GeometryNode", Some("NodeInternal"));
    brna.def_struct_ui_text(srna, "Geometry Node", "");
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_register_funcs(srna, Some("rna_GeometryNode_register"), Some("rna_Node_unregister"), None);
}

fn rna_def_function_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("FunctionNode", Some("NodeInternal"));
    brna.def_struct_ui_text(srna, "Function Node", "");
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_register_funcs(srna, Some("rna_FunctionNode_register"), Some("rna_Node_unregister"), None);
}

fn def_reroute(brna: &mut BlenderRna, srna: StructId) {
    brna.def_struct_sdna_from(srna, "NodeReroute", Some("storage"));
    let mut prop: PropId = brna.def_property(srna, "socket_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type_idname"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_reroute_node_socket_type_set"));
    brna.def_property_ui_text(prop, "Type of socket", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_implicit_conversion(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeImplicitConversion", Some("storage"));
    prop = brna.def_property(srna, "socket_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type_idname"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_implicit_conversion_node_socket_type_set"));
    brna.def_property_ui_text(prop, "Type of socket", "");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
    prop = brna.def_property(srna, "data_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_data_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_NodeImplicitConversion_data_type_get"), Some("rna_NodeImplicitConversion_data_type_set"), Some("rna_NodeImplicitConversion_data_type_itemf"));
    brna.def_property_enum_default(prop, SOCK_RGBA);
    brna.def_property_ui_text(prop, "Data Type", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_socket_update"));
}

fn def_comment(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    brna.def_struct_sdna_from(srna, "NodeComment", Some("storage"));
    prop = brna.def_property(srna, "text", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Text", "Text to show in the node");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
}

fn rna_def_internal_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("NodeInternalSocketTemplate", None);
    brna.def_struct_ui_text(srna, "Socket Template", "Type and default value of a node socket");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeInternalSocketTemplate_name_get"), Some("rna_NodeInternalSocketTemplate_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Name of the socket");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "identifier", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeInternalSocketTemplate_identifier_get"), Some("rna_NodeInternalSocketTemplate_identifier_length"), None);
    brna.def_property_ui_text(prop, "Identifier", "Identifier of the socket");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, Some("rna_NodeInternalSocketTemplate_type_get"), None, None);
    brna.def_property_enum_items(prop, rna_enum_node_socket_type_items);
    brna.def_property_ui_text(prop, "Type", "Data type of the socket");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    srna = brna.def_struct("NodeInternal", Some("Node"));
    brna.def_struct_sdna(srna, "bNode");
    func = brna.def_function(srna, "poll", Some("rna_NodeInternal_poll"));
    brna.def_function_ui_description(func, "If non-null output is returned, the node type can be added to the tree");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_TYPE);
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "node_tree", "NodeTree", "Node Tree", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "poll_instance", Some("rna_NodeInternal_poll_instance"));
    brna.def_function_ui_description(func, "If non-null output is returned, the node can be added to the tree");
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "node_tree", "NodeTree", "Node Tree", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "update", Some("rna_NodeInternal_update"));
    brna.def_function_ui_description(func, "Update on node graph topology changes (adding or removing nodes and links)");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_ALLOW_WRITE);
    func = brna.def_function(srna, "draw_buttons", Some("rna_NodeInternal_draw_buttons"));
    brna.def_function_ui_description(func, "Draw node buttons");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "UILayout");
    brna.def_property_ui_text(parm, "Layout", "Layout in the UI");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "draw_buttons_ext", Some("rna_NodeInternal_draw_buttons_ext"));
    brna.def_function_ui_description(func, "Draw node buttons in the sidebar");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "UILayout");
    brna.def_property_ui_text(parm, "Layout", "Layout in the UI");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
}

fn rna_def_node_sockets_api(brna: &mut BlenderRna, cprop: PropId, in_out: i32) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    let mut structtype: Option<&'static str> = if in_out == SOCK_IN { Some("NodeInputs") } else { Some("NodeOutputs") };
    let mut uiname: Option<&'static str> = if in_out == SOCK_IN { Some("Node Inputs") } else { Some("Node Outputs") };
    let mut newfunc: Option<&'static str> = if in_out == SOCK_IN { Some("rna_Node_inputs_new") } else { Some("rna_Node_outputs_new") };
    let mut clearfunc: Option<&'static str> = if in_out == SOCK_IN { Some("rna_Node_inputs_clear") } else { Some("rna_Node_outputs_clear") };
    let mut movefunc: Option<&'static str> = if in_out == SOCK_IN { Some("rna_Node_inputs_move") } else { Some("rna_Node_outputs_move") };
    brna.def_property_srna(cprop, structtype.unwrap_or(""));
    srna = brna.def_struct(structtype.unwrap_or(""), None);
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_text(srna, uiname.unwrap_or(""), "Collection of Node Sockets");
    func = brna.def_function(srna, "new", newfunc);
    brna.def_function_ui_description(func, "Add a socket to this node");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "type", None, MAX_NAME, "Type", "Data type");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "identifier", None, MAX_NAME, "Identifier", "Unique socket identifier");
    brna.def_boolean(func, "use_multi_input", false, "", "Make the socket multi-input (valid for inputs only)");
    parm = brna.def_pointer(func, "socket", "NodeSocket", "", "New socket");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Node_socket_remove"));
    brna.def_function_ui_description(func, "Remove a socket from this node");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "socket", "NodeSocket", "", "The socket to remove");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "clear", clearfunc);
    brna.def_function_ui_description(func, "Remove all sockets from this node");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    func = brna.def_function(srna, "move", movefunc);
    brna.def_function_ui_description(func, "Move a socket to another position");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_int(func, "from_index", -1, 0, INT_MAX, "From Index", "Index of the socket to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_index", -1, 0, INT_MAX, "To Index", "Target index for the socket", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_node_panel_state(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodePanelState", None);
    brna.def_struct_sdna(srna, "bNodePanelState");
    brna.def_struct_ui_text(srna, "Node Panel State", "Expansion state of a panel in a node");
    prop = brna.def_property(srna, "identifier", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("identifier"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Identifier", "Unique identifier matching the panel's persistent_uid");
    prop = brna.def_property(srna, "is_collapsed", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_PANEL_COLLAPSED as i64);
    brna.def_property_ui_text(prop, "Is Collapsed", "Whether the panel is collapsed");
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
}

fn rna_def_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static warning_propagation_items: &[EnumPropertyItem] = &[
        item(NODE_WARNING_PROPAGATION_ALL, "ALL", 0, "All Messages", "Propagate every info, error, and warning message upstream"),
        item(NODE_WARNING_PROPAGATION_ONLY_ERRORS_AND_WARNINGS, "ERRORS_AND_WARNINGS", 0, "Errors and Warnings", "Propagate only error and warning messages upstream"),
        item(NODE_WARNING_PROPAGATION_ONLY_ERRORS, "ERRORS", 0, "Errors", "Propagate only error messages upstream"),
        item(NODE_WARNING_PROPAGATION_NONE, "NONE", 0, "None", "Do not propagate any messages upstream"),
    ];
    srna = brna.def_struct("Node", None);
    brna.def_struct_ui_text(srna, "Node", "Node in a node tree");
    brna.def_struct_sdna(srna, "bNode");
    brna.def_struct_ui_icon(srna, ICON_NODE);
    brna.def_struct_refine_func(srna, Some("rna_Node_refine"));
    brna.def_struct_path_func(srna, Some("rna_Node_path"));
    brna.def_struct_register_funcs(srna, Some("rna_Node_register"), Some("rna_Node_unregister"), None);
    brna.def_struct_idprops_func(srna, Some("rna_Node_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_Node_system_idprops"));
    prop = brna.def_property(srna, "type", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_node_type_get"), Some("rna_node_type_length"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Type", "Legacy unique node type identifier, redundant with bl_idname property");
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_Node_location_get"), Some("rna_Node_location_set"), None);
    brna.def_property_range(prop, -1000000.0, 1000000.0);
    brna.def_property_ui_text(prop, "Location", "Location of the node within its parent frame");
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
    prop = brna.def_property(srna, "location_absolute", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("location"));
    brna.def_property_array(prop, 2);
    brna.def_property_range(prop, -1000000.0, 1000000.0);
    brna.def_property_ui_text(prop, "Absolute Location", "Location of the node in the entire canvas");
    brna.def_property_update(prop, NC_NODE, Some("rna_Node_update"));
    prop = brna.def_property(srna, "width", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("width"));
    brna.def_property_float_funcs(prop, None, None, Some("rna_Node_width_range"));
    brna.def_property_ui_text(prop, "Width", "Width of the node");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "height", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("height"));
    brna.def_property_float_funcs(prop, None, None, Some("rna_Node_height_range"));
    brna.def_property_ui_text(prop, "Height", "Height of the node. This property holds true data only under certain circumstances, e.g. for a Frame node after the node graph was displayed. For most types of nodes, the displayed height is based on the node's contents and not reflected in this property.");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "dimensions", PROP_FLOAT, PROP_XYZ_LENGTH);
    brna.def_property_array(prop, 2);
    brna.def_property_float_funcs(prop, Some("rna_Node_dimensions_get"), None, None);
    brna.def_property_ui_text(prop, "Dimensions", "Absolute bounding box dimensions of the node after it was displayed");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Unique node identifier");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Node_name_set"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_Node_update"));
    prop = brna.def_property(srna, "label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("label"));
    brna.def_property_ui_text(prop, "Label", "Optional custom node label");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "inputs", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("inputs"), None);
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, Some("rna_NodeInputs_lookup_string"), None);
    brna.def_property_struct_type(prop, "NodeSocket");
    brna.def_property_flag_hide_from_ui_workaround(prop);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Inputs", "");
    rna_def_node_sockets_api(brna, prop, SOCK_IN);
    prop = brna.def_property(srna, "outputs", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("outputs"), None);
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, Some("rna_NodeOutputs_lookup_string"), None);
    brna.def_property_struct_type(prop, "NodeSocket");
    brna.def_property_flag_hide_from_ui_workaround(prop);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Outputs", "");
    rna_def_node_sockets_api(brna, prop, SOCK_OUT);
    prop = brna.def_property(srna, "panel_states", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("panel_states_array"), Some("num_panel_states"));
    brna.def_property_struct_type(prop, "NodePanelState");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Panel States", "Expansion state of each panel in the node");
    prop = brna.def_property(srna, "internal_links", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Node_internal_links_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "NodeInternalLink");
    brna.def_property_ui_text(prop, "Internal Links", "Internal input-to-output connections for muting");
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("parent"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_Node_parent_set"), None, Some("rna_Node_parent_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_ui_text(prop, "Parent", "Parent this node is attached to, e.g. a Frame node");
    prop = brna.def_property(srna, "warning_propagation", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, warning_propagation_items);
    brna.def_property_ui_text(prop, "Warning Propagation", "The kinds of messages that should be propagated from this node to the parent group node");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "use_custom_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_CUSTOM_COLOR as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Custom Color", "Use custom color for the node");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Color", "Custom color of the node body");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "color_tag", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_color_tag_items);
    brna.def_property_enum_funcs(prop, Some("rna_Node_color_tag_get"), None, None);
    brna.def_property_ui_text(prop, "Color Tag", "Node header color tag");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SELECT as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Node_select_set"));
    brna.def_property_ui_text(prop, "Select", "Node selection state");
    brna.def_property_update(prop, NC_NODE | NA_SELECTED, None);
    prop = brna.def_property(srna, "show_options", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_OPTIONS as i64);
    brna.def_property_ui_text(prop, "Show Options", "Whether the node options are visible, e.g. the selected data-block of a node group node");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "show_preview", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_PREVIEW as i64);
    brna.def_property_ui_text(prop, "Show Preview", "");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_COLLAPSED as i64);
    brna.def_property_ui_text(prop, "Collapse", "Node collapsed state");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "mute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_MUTED as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Node_mute_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Mute", "");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    prop = brna.def_property(srna, "show_texture", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_ACTIVE_TEXTURE as i64);
    brna.def_property_ui_text(prop, "Show Texture", "Display node in viewport textured shading mode");
    brna.def_property_update(prop, 0, Some("rna_Node_update"));
    func = brna.def_function(srna, "socket_value_update", Some("rna_Node_socket_value_update"));
    brna.def_function_ui_description(func, "Update after property changes");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "is_registered_node_type", Some("rna_Node_is_registered_node_type"));
    brna.def_function_ui_description(func, "True if a registered node type");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_TYPE);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_Node_bl_idname_get"), Some("rna_Node_bl_idname_length"), Some("rna_Node_bl_idname_set"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_Node_bl_label_get"), Some("rna_Node_bl_label_length"), Some("rna_Node_bl_label_set"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Label", "The node label");
    prop = brna.def_property(srna, "bl_description", PROP_STRING, PROP_TRANSLATION);
    brna.def_property_string_funcs(prop, Some("rna_Node_bl_description_get"), Some("rna_Node_bl_description_length"), Some("rna_Node_bl_description_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    prop = brna.def_property(srna, "bl_icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("typeinfo->ui_icon"));
    brna.def_property_enum_items(prop, rna_enum_icon_items);
    brna.def_property_enum_default(prop, ICON_NODE);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Icon", "The node icon");
    prop = brna.def_property(srna, "bl_static_type", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_node_type_get"), Some("rna_node_type_length"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Static Type", "Legacy unique node type identifier, redundant with bl_idname property");
    prop = brna.def_property(srna, "bl_width_default", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("typeinfo->default_width"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Default Width", "Default width of the node when it is created");
    prop = brna.def_property(srna, "bl_width_min", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("typeinfo->minwidth"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Minimum Width", "When changing the node's size, it has at least this width");
    prop = brna.def_property(srna, "bl_width_max", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("typeinfo->maxwidth"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Maximum Width", "When changing the node's size, it can have at most this width");
    prop = brna.def_property(srna, "bl_height_default", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("typeinfo->height"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Default Height", "Default height of the node when it is created (mostly unused, see Height)");
    prop = brna.def_property(srna, "bl_height_min", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("typeinfo->minheight"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Minimum Height", "When changing the node's size, it has at least this height (mostly unused, see Height)");
    prop = brna.def_property(srna, "bl_height_max", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_sdna(prop, None, Some("typeinfo->maxheight"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Maximum Height", "When changing the node's size, it can have at most this height (mostly unused, see Height)");
    func = brna.def_function(srna, "poll", None);
    brna.def_function_ui_description(func, "If non-null output is returned, the node type can be added to the tree");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER);
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "node_tree", "NodeTree", "Node Tree", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "poll_instance", None);
    brna.def_function_ui_description(func, "If non-null output is returned, the node can be added to the tree");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "node_tree", "NodeTree", "Node Tree", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "update", None);
    brna.def_function_ui_description(func, "Update on node graph topology changes (adding or removing nodes and links)");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    func = brna.def_function(srna, "insert_link", None);
    brna.def_function_ui_description(func, "Handle creation of a link to or from the node");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "link", "NodeLink", "Link", "Node link that will be inserted");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "init", None);
    brna.def_function_ui_description(func, "Initialize a new instance of this node");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "copy", None);
    brna.def_function_ui_description(func, "Initialize a new instance of this node from an existing node");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "node", "Node", "Node", "Existing node to copy");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "free", None);
    brna.def_function_ui_description(func, "Clean up node on removal");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    func = brna.def_function(srna, "draw_buttons", None);
    brna.def_function_ui_description(func, "Draw node buttons");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "UILayout");
    brna.def_property_ui_text(parm, "Layout", "Layout in the UI");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "draw_buttons_ext", None);
    brna.def_function_ui_description(func, "Draw node buttons in the sidebar");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "UILayout");
    brna.def_property_ui_text(parm, "Layout", "Layout in the UI");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "draw_label", None);
    brna.def_function_ui_description(func, "Returns a dynamic label string");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_string(func, "label", None, MAX_NAME, "Label", "");
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "debug_zone_body_lazy_function_graph", Some("rna_NodeTree_debug_zone_body_lazy_function_graph"));
    brna.def_function_ui_description(func, "Get the internal lazy-function graph for the body of this zone");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "dot_graph", None, INT32_MAX, "Dot Graph", "Graph in dot format");
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    brna.def_parameter_clear_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "debug_zone_lazy_function_graph", Some("rna_NodeTree_debug_zone_lazy_function_graph"));
    brna.def_function_ui_description(func, "Get the internal lazy-function graph for this zone");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "dot_graph", None, INT32_MAX, "Dot Graph", "Graph in dot format");
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    brna.def_parameter_clear_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_output(func, parm);
}

fn rna_def_node_internal_link(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodeInternalLink", None);
    brna.def_struct_ui_text(srna, "Node Internal Link", "Internal link used by muted nodes to connect input to output sockets");
    prop = brna.def_property(srna, "from_socket", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeSocket");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_pointer_funcs(prop, Some("rna_NodeInternalLink_from_socket_get"), None, None, None);
    brna.def_property_ui_text(prop, "From Socket", "");
    prop = brna.def_property(srna, "to_socket", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeSocket");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_pointer_funcs(prop, Some("rna_NodeInternalLink_to_socket_get"), None, None, None);
    brna.def_property_ui_text(prop, "To Socket", "");
}

fn rna_def_node_link(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("NodeLink", None);
    brna.def_struct_ui_text(srna, "NodeLink", "Link between nodes in a node tree");
    brna.def_struct_sdna(srna, "bNodeLink");
    brna.def_struct_ui_icon(srna, ICON_NODE);
    prop = brna.def_property(srna, "is_valid", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_LINK_VALID as i64);
    brna.def_property_ui_text(prop, "Valid", "Link is valid");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
    prop = brna.def_property(srna, "is_muted", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_LINK_MUTED as i64);
    brna.def_property_ui_text(prop, "Muted", "Link is muted and can be ignored");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
    prop = brna.def_property(srna, "from_node", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("fromnode"));
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "From node", "");
    prop = brna.def_property(srna, "to_node", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tonode"));
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "To node", "");
    prop = brna.def_property(srna, "from_socket", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("fromsock"));
    brna.def_property_struct_type(prop, "NodeSocket");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "From socket", "");
    prop = brna.def_property(srna, "to_socket", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tosock"));
    brna.def_property_struct_type(prop, "NodeSocket");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "To socket", "");
    prop = brna.def_property(srna, "is_hidden", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_NodeLink_is_hidden_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Is Hidden", "Link is hidden due to invisible sockets");
    prop = brna.def_property(srna, "multi_input_sort_id", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Multi Input Sort ID", "Used to sort multiple links coming into the same input. The highest ID is at the top.");
    func = brna.def_function(srna, "swap_multi_input_sort_id", Some("rna_NodeLink_swap_multi_input_sort_id"));
    brna.def_function_ui_description(func, "Swap the order of two links connected to the same multi-input socket");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "other", "NodeLink", "Other", "The other link. Must link to the same multi-input socket.");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
}

fn rna_def_nodetree_nodes_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut prop: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "Nodes");
    srna = brna.def_struct("Nodes", None);
    brna.def_struct_sdna(srna, "bNodeTree");
    brna.def_struct_ui_text(srna, "Nodes", "Collection of Nodes");
    func = brna.def_function(srna, "new", Some("rna_NodeTree_node_new"));
    brna.def_function_ui_description(func, "Add a node to this node tree");
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "type", None, MAX_NAME, "Type", "Type of node to add (Warning: should be same as node.bl_idname, not node.type!)");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "node", "Node", "", "New node");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_NodeTree_node_remove"));
    brna.def_function_ui_description(func, "Remove a node from this node tree");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "node", "Node", "", "The node to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_NodeTree_node_clear"));
    brna.def_function_ui_description(func, "Remove all nodes from this node tree");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_pointer_funcs(prop, Some("rna_NodeTree_active_node_get"), Some("rna_NodeTree_active_node_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Node", "Active node in this tree");
    brna.def_property_update(prop, NC_SCENE | ND_OB_ACTIVE, Some("rna_NodeTree_update"));
}

fn rna_def_nodetree_link_api(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "NodeLinks");
    srna = brna.def_struct("NodeLinks", None);
    brna.def_struct_sdna(srna, "bNodeTree");
    brna.def_struct_ui_text(srna, "Node Links", "Collection of Node Links");
    func = brna.def_function(srna, "new", Some("rna_NodeTree_link_new"));
    brna.def_function_ui_description(func, "Add a node link to this node tree");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "input", "NodeSocket", "", "The input socket");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "output", "NodeSocket", "", "The output socket");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_boolean(func, "verify_limits", true, "Verify Limits", "Remove existing links if connection limit is exceeded");
    brna.def_boolean(func, "handle_dynamic_sockets", false, "Handle Dynamic Sockets", "Handle node specific features like virtual sockets");
    parm = brna.def_pointer(func, "link", "NodeLink", "", "New node link");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_NodeTree_link_remove"));
    brna.def_function_ui_description(func, "remove a node link from the node tree");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "link", "NodeLink", "", "The node link to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_NodeTree_link_clear"));
    brna.def_function_ui_description(func, "remove all node links from the node tree");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
}

fn rna_def_nodetree(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static static_type_items: &[EnumPropertyItem] = &[
        item(NTREE_UNDEFINED, "UNDEFINED", ICON_QUESTION, "Undefined", "Undefined type of nodes (can happen e.g. when a linked node tree goes missing)"),
        item(NTREE_CUSTOM, "CUSTOM", ICON_NONE, "Custom", "Custom nodes"),
        item(NTREE_SHADER, "SHADER", ICON_MATERIAL, "Shader", "Shader nodes"),
        item(NTREE_TEXTURE, "TEXTURE", ICON_TEXTURE, "Texture", "Texture nodes"),
        item(NTREE_COMPOSIT, "COMPOSITING", ICON_RENDERLAYERS, "Compositing", "Compositing nodes"),
        item(NTREE_GEOMETRY, "GEOMETRY", ICON_GEOMETRY_NODES, "Geometry", "Geometry nodes"),
    ];
    srna = brna.def_struct("NodeTree", Some("ID"));
    brna.def_struct_ui_text(srna, "Node Tree", "Node tree consisting of linked nodes used for shading, textures and compositing");
    brna.def_struct_sdna(srna, "bNodeTree");
    brna.def_struct_ui_icon(srna, ICON_NODETREE);
    brna.def_struct_refine_func(srna, Some("rna_NodeTree_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_NodeTree_register"), Some("rna_NodeTree_unregister"), None);
    prop = brna.def_property(srna, "color_tag", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_color_tag_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeTree_color_tag_itemf"));
    brna.def_property_ui_text(prop, "Color Tag", "Color tag of the node group which influences the header color");
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "default_group_node_width", PROP_INT, PROP_NONE);
    brna.def_property_int_default(prop, bke::NodeWidth::Default);
    brna.def_property_range(prop, bke::NodeWidth::GroupMin as f64, bke::NodeWidth::DefaultMax as f64);
    brna.def_property_ui_text(prop, "Default Group Node Width", "The width for newly created group nodes");
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "view_center", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 2);
    brna.def_property_float_sdna(prop, None, Some("view_center"));
    brna.def_property_ui_text(prop, "View Center", "The current location (offset) of the view for this Node Tree");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Description", "Description of the node tree");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    rna_def_animdata_common(brna, srna);
    prop = brna.def_property(srna, "nodes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("nodes"), None);
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Nodes", "");
    rna_def_nodetree_nodes_api(brna, prop);
    prop = brna.def_property(srna, "links", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("links"), None);
    brna.def_property_struct_type(prop, "NodeLink");
    brna.def_property_ui_text(prop, "Links", "");
    rna_def_nodetree_link_api(brna, prop);
    prop = brna.def_property(srna, "annotation", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("gpd"));
    brna.def_property_struct_type(prop, "Annotation");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_GPencil_datablocks_annotations_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Annotation", "Annotation data");
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, static_type_items);
    brna.def_property_ui_text(prop, "Type", "Node Tree type (deprecated, bl_idname is the actual node tree type identifier)");
    prop = brna.def_property(srna, "interface", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("tree_interface"));
    brna.def_property_struct_type(prop, "NodeTreeInterface");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Interface", "Interface declaration for this node tree");
    func = brna.def_function(srna, "interface_update", Some("rna_NodeTree_interface_update"));
    brna.def_function_ui_description(func, "Updated node group interface");
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "contains_tree", Some("rna_NodeTree_contains_tree"));
    brna.def_function_ui_description(func, "Check if the node tree contains another. Used to avoid creating recursive node groups.");
    parm = brna.def_pointer(func, "sub_tree", "NodeTree", "Node Tree", "Node tree for recursive check");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "contained", PROP_BOOLEAN, PROP_NONE);
    brna.def_function_return(func, parm);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeTree_bl_idname_get"), Some("rna_NodeTree_bl_idname_length"), Some("rna_NodeTree_bl_idname_set"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeTree_bl_label_get"), Some("rna_NodeTree_bl_label_length"), Some("rna_NodeTree_bl_label_set"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Label", "The node tree label");
    prop = brna.def_property(srna, "bl_description", PROP_STRING, PROP_TRANSLATION);
    brna.def_property_string_funcs(prop, Some("rna_NodeTree_bl_description_get"), Some("rna_NodeTree_bl_description_length"), Some("rna_NodeTree_bl_description_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    prop = brna.def_property(srna, "bl_icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("typeinfo->ui_icon"));
    brna.def_property_enum_items(prop, rna_enum_icon_items);
    brna.def_property_enum_default(prop, ICON_NODETREE);
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Icon", "The node tree icon");
    prop = brna.def_property(srna, "bl_use_group_interface", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("typeinfo->no_group_interface"), 1);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Use Group Interface", "Determines the visibility of some UI elements related to node groups");
    func = brna.def_function(srna, "poll", None);
    brna.def_function_ui_description(func, "Check visibility in the editor");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    func = brna.def_function(srna, "update", None);
    brna.def_function_ui_description(func, "Update on editor changes");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    func = brna.def_function(srna, "get_from_context", None);
    brna.def_function_ui_description(func, "Get a node tree from the context");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result_1", "NodeTree", "Node Tree", "Active node tree from context");
    brna.def_function_output(func, parm);
    parm = brna.def_pointer(func, "result_2", "ID", "Owner ID", "ID data-block that owns the node tree");
    brna.def_function_output(func, parm);
    parm = brna.def_pointer(func, "result_3", "ID", "From ID", "Original ID data-block selected from the context");
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "valid_socket_type", None);
    brna.def_function_ui_description(func, "Check if the socket type is valid for the node tree");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    parm = brna.def_string(func, "idname", Some("NodeSocket"), MAX_NAME, "Socket Type", "Identifier of the socket type");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL | PROP_THICK_WRAP, PARM_REQUIRED);
    let ret = brna.def_boolean(func, "valid", false, "", "");
    brna.def_function_return(func, ret);
    func = brna.def_function(srna, "debug_lazy_function_graph", Some("rna_NodeTree_debug_lazy_function_graph"));
    brna.def_function_ui_description(func, "Get the internal lazy-function graph for this node tree");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "dot_graph", None, INT32_MAX, "Dot Graph", "Graph in dot format");
    brna.def_parameter_flags(parm, PROP_DYNAMIC, 0);
    brna.def_parameter_clear_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_output(func, parm);
}

fn rna_def_composite_nodetree(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("CompositorNodeTree", Some("NodeTree"));
    brna.def_struct_ui_text(srna, "Compositor Node Tree", "Node tree consisting of linked nodes used for compositing");
    brna.def_struct_sdna(srna, "bNodeTree");
    brna.def_struct_ui_icon(srna, ICON_RENDERLAYERS);
    prop = brna.def_property(srna, "use_viewer_border", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NTREE_VIEWER_BORDER as i64);
    brna.def_property_ui_text(prop, "Viewer Region", "Unused but kept for compatibility reasons. Use boundaries for viewer nodes and composite backdrop");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update"));
    prop = brna.def_property(srna, "is_strip_modifier", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Strip Modifier", "The node group is used as a sequencer strip modifier");
    brna.def_property_boolean_funcs(prop, Some("rna_CompositorNodeTree_is_strip_modifier_get"), Some("rna_CompositorNodeTree_is_strip_modifier_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "allow_usage_in_scene_compositor_effect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Scene Effect", "The node group can be used as a scene compositor effect");
    brna.def_property_boolean_funcs(prop, Some("rna_CompositorNodeTree_allow_usage_in_scene_compositor_effect_get"), Some("rna_CompositorNodeTree_allow_usage_in_scene_compositor_effect_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
}

fn rna_def_shader_nodetree(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("ShaderNodeTree", Some("NodeTree"));
    brna.def_struct_ui_text(srna, "Shader Node Tree", "Node tree consisting of linked nodes used for materials (and other shading data-blocks)");
    brna.def_struct_sdna(srna, "bNodeTree");
    brna.def_struct_ui_icon(srna, ICON_MATERIAL);
    func = brna.def_function(srna, "get_output_node", Some("ntreeShaderOutputNode"));
    brna.def_function_ui_description(func, "Return active shader output node for the specified target");
    parm = brna.def_enum(func, "target", prop_shader_output_target_items, SHD_OUTPUT_ALL, "Target", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "node", "ShaderNode", "Node", "");
    brna.def_function_return(func, parm);
}

fn rna_def_texture_nodetree(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("TextureNodeTree", Some("NodeTree"));
    brna.def_struct_ui_text(srna, "Texture Node Tree", "Node tree consisting of linked nodes used for textures");
    brna.def_struct_sdna(srna, "bNodeTree");
    brna.def_struct_ui_icon(srna, ICON_TEXTURE);
}

fn rna_def_geometry_nodetree(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GeometryNodeTree", Some("NodeTree"));
    brna.def_struct_ui_text(srna, "Geometry Node Tree", "Node tree consisting of linked nodes used for geometries");
    brna.def_struct_sdna(srna, "bNodeTree");
    brna.def_struct_ui_icon(srna, ICON_NODETREE);
    prop = brna.def_property(srna, "is_tool", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Tool", "The node group is used as a tool");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_tool_get"), Some("rna_GeometryNodeTree_is_tool_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "node_tool_idname", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Node Tool Identifier", "Unique operator identifier for the node tool");
    brna.def_property_string_funcs(prop, Some("rna_GeometryNodeTree_node_tool_idname_get"), Some("rna_GeometryNodeTree_node_tool_idname_length"), Some("rna_GeometryNodeTree_node_tool_idname_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_modifier", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Modifier", "The node group is used as a geometry modifier");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_modifier_get"), Some("rna_GeometryNodeTree_is_modifier_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_mode_object", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Edit", "The node group is used in object mode");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_mode_object_get"), Some("rna_GeometryNodeTree_is_mode_object_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_mode_edit", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Edit", "The node group is used in edit mode");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_mode_edit_get"), Some("rna_GeometryNodeTree_is_mode_edit_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_mode_sculpt", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Sculpt", "The node group is used in sculpt mode");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_mode_sculpt_get"), Some("rna_GeometryNodeTree_is_mode_sculpt_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_mode_paint", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Paint", "The node group is used in paint mode");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_mode_paint_get"), Some("rna_GeometryNodeTree_is_mode_paint_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_type_mesh", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Mesh", "The node group is used for meshes");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_type_mesh_get"), Some("rna_GeometryNodeTree_is_type_mesh_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_type_curve", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Curves", "The node group is used for curves");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_type_curve_get"), Some("rna_GeometryNodeTree_is_type_curve_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_type_pointcloud", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Point Cloud", "The node group is used for point clouds");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_type_pointcloud_get"), Some("rna_GeometryNodeTree_is_type_pointcloud_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "use_wait_for_click", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Wait for Click", "Wait for mouse click input before running the operator from a menu");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_use_wait_for_click_get"), Some("rna_GeometryNodeTree_use_wait_for_click_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "is_type_grease_pencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Grease Pencil", "The node group is used for Grease Pencil");
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_is_type_grease_pencil_get"), Some("rna_GeometryNodeTree_is_type_grease_pencil_set"));
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update_asset"));
    prop = brna.def_property(srna, "show_modifier_manage_panel", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_GeometryNodeTree_modifier_manage_panel_get"), Some("rna_GeometryNodeTree_modifier_manage_panel_set"));
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), 0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Show Manage Panel", "Turn on the option to display the manage panel when creating a modifier");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeTree_update"));
}

fn define_specific_node(brna: &mut BlenderRna, struct_name: &'static str, base_name: &'static str) -> StructId {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct(struct_name, Some(base_name));
    brna.def_struct_sdna(srna, "bNode");
    func = brna.def_function(srna, "is_registered_node_type", Some("rna_Node_is_registered_node_type"));
    brna.def_function_ui_description(func, "True if a registered node type");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_TYPE);
    parm = brna.def_boolean(func, "result", false, "Result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "input_template", Some("rna_NodeInternal_input_template"));
    brna.def_function_ui_description(func, "Input socket template");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_TYPE);
    parm = brna.def_property(func, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Index", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "result", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "NodeInternalSocketTemplate");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "output_template", Some("rna_NodeInternal_output_template"));
    brna.def_function_ui_description(func, "Output socket template");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_TYPE);
    parm = brna.def_property(func, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "Index", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "result", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "NodeInternalSocketTemplate");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    srna
}

fn rna_def_nodes(brna: &mut BlenderRna) {
    define_node(brna, "NodeInternal", "NodeFrame", Some(def_frame));
    define_node(brna, "NodeInternal", "NodeGroup", Some(def_group));
    define_node(brna, "NodeInternal", "NodeGroupInput", Some(def_group_input));
    define_node(brna, "NodeInternal", "NodeGroupOutput", Some(def_group_output));
    define_node(brna, "NodeInternal", "NodeReroute", Some(def_reroute));
    define_node(brna, "NodeInternal", "NodeImplicitConversion", Some(def_implicit_conversion));
    define_node(brna, "NodeInternal", "NodeComment", Some(def_comment));
    define_node(brna, "NodeInternal", "NodeClosureInput", Some(def_closure_input));
    define_node(brna, "NodeInternal", "NodeClosureOutput", Some(def_closure_output));
    define_node(brna, "NodeInternal", "NodeCombineBundle", Some(def_combine_bundle));
    define_node(brna, "NodeInternal", "NodeEnableOutput", None);
    define_node(brna, "NodeInternal", "NodeEvaluateClosure", Some(def_evaluate_closure));
    define_node(brna, "NodeInternal", "NodeGetBundleItem", None);
    define_node(brna, "NodeInternal", "NodeGetNestedBundlePaths", None);
    define_node(brna, "NodeInternal", "NodeJoinBundle", None);
    define_node(brna, "NodeInternal", "NodeSeparateBundle", Some(def_separate_bundle));
    define_node(brna, "NodeInternal", "NodeStoreBundleItem", None);
    define_node(brna, "ShaderNode", "ShaderNodeAddShader", None);
    define_node(brna, "ShaderNode", "ShaderNodeAmbientOcclusion", Some(def_sh_ambient_occlusion));
    define_node(brna, "ShaderNode", "ShaderNodeAttribute", Some(def_sh_attribute));
    define_node(brna, "ShaderNode", "ShaderNodeBackground", None);
    define_node(brna, "ShaderNode", "ShaderNodeBevel", Some(def_sh_bevel));
    define_node(brna, "ShaderNode", "ShaderNodeBlackbody", None);
    define_node(brna, "ShaderNode", "ShaderNodeBrightContrast", None);
    define_node(brna, "ShaderNode", "ShaderNodeBsdfAnisotropic", Some(def_glossy));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfDiffuse", None);
    define_node(brna, "ShaderNode", "ShaderNodeBsdfGlass", Some(def_glass));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfHair", Some(def_hair));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfHairPrincipled", Some(def_hair_principled));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfMetallic", Some(def_metallic));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfPrincipled", Some(def_principled));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfRayPortal", None);
    define_node(brna, "ShaderNode", "ShaderNodeBsdfRefraction", Some(def_refraction));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfSheen", Some(def_sheen));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfToon", Some(def_toon));
    define_node(brna, "ShaderNode", "ShaderNodeBsdfTranslucent", None);
    define_node(brna, "ShaderNode", "ShaderNodeBsdfTransparent", None);
    define_node(brna, "ShaderNode", "ShaderNodeBump", Some(def_sh_bump));
    define_node(brna, "ShaderNode", "ShaderNodeCameraData", None);
    define_node(brna, "ShaderNode", "ShaderNodeClamp", Some(def_clamp));
    define_node(brna, "ShaderNode", "ShaderNodeCombineColor", Some(def_sh_combsep_color));
    define_node(brna, "ShaderNode", "ShaderNodeCombineXYZ", None);
    define_node(brna, "ShaderNode", "ShaderNodeDisplacement", Some(def_sh_displacement));
    define_node(brna, "ShaderNode", "ShaderNodeEeveeSpecular", None);
    define_node(brna, "ShaderNode", "ShaderNodeEmission", None);
    define_node(brna, "ShaderNode", "ShaderNodeFloatCurve", Some(def_float_curve));
    define_node(brna, "ShaderNode", "ShaderNodeFresnel", None);
    define_node(brna, "ShaderNode", "ShaderNodeGamma", None);
    define_node(brna, "ShaderNode", "ShaderNodeHairInfo", None);
    define_node(brna, "ShaderNode", "ShaderNodeHoldout", None);
    define_node(brna, "ShaderNode", "ShaderNodeHueSaturation", None);
    define_node(brna, "ShaderNode", "ShaderNodeInvert", None);
    define_node(brna, "ShaderNode", "ShaderNodeLayerWeight", None);
    define_node(brna, "ShaderNode", "ShaderNodeLightAccumulation", None);
    define_node(brna, "ShaderNode", "ShaderNodeLightEvaluation", Some(def_light_evaluation));
    define_node(brna, "ShaderNode", "ShaderNodeLightFalloff", None);
    define_node(brna, "ShaderNode", "ShaderNodeLightInfo", None);
    define_node(brna, "ShaderNode", "ShaderNodeLightIterInternalInput", None);
    define_node(brna, "ShaderNode", "ShaderNodeLightIterInternalOutput", None);
    define_node(brna, "ShaderNode", "ShaderNodeLightPath", None);
    define_node(brna, "ShaderNode", "ShaderNodeMapping", Some(def_sh_mapping));
    define_node(brna, "ShaderNode", "ShaderNodeMapRange", Some(def_map_range));
    define_node(brna, "ShaderNode", "ShaderNodeMath", Some(def_math));
    define_node(brna, "ShaderNode", "ShaderNodeMix", Some(def_sh_mix));
    define_node(brna, "ShaderNode", "ShaderNodeMixRGB", Some(def_mix_rgb));
    define_node(brna, "ShaderNode", "ShaderNodeMixShader", None);
    define_node(brna, "ShaderNode", "ShaderNodeNewGeometry", None);
    define_node(brna, "ShaderNode", "ShaderNodeNormal", None);
    define_node(brna, "ShaderNode", "ShaderNodeNormalMap", Some(def_sh_normal_map));
    define_node(brna, "ShaderNode", "ShaderNodeObjectInfo", None);
    define_node(brna, "ShaderNode", "ShaderNodeOutputAOV", Some(def_sh_output_aov));
    define_node(brna, "ShaderNode", "ShaderNodeOutputLight", Some(def_sh_output));
    define_node(brna, "ShaderNode", "ShaderNodeOutputLineStyle", Some(def_sh_output_linestyle));
    define_node(brna, "ShaderNode", "ShaderNodeOutputMaterial", Some(def_sh_output));
    define_node(brna, "ShaderNode", "ShaderNodeOutputWorld", Some(def_sh_output));
    define_node(brna, "ShaderNode", "ShaderNodeParticleInfo", None);
    define_node(brna, "ShaderNode", "ShaderNodePointInfo", None);
    define_node(brna, "ShaderNode", "ShaderNodeRadialTiling", Some(def_sh_radial_tiling));
    define_node(brna, "ShaderNode", "ShaderNodeRaycast", Some(def_sh_raycast));
    define_node(brna, "ShaderNode", "ShaderNodeRGB", None);
    define_node(brna, "ShaderNode", "ShaderNodeRGBCurve", Some(def_rgb_curve));
    define_node(brna, "ShaderNode", "ShaderNodeRGBToBW", None);
    define_node(brna, "ShaderNode", "ShaderNodeScript", Some(def_sh_script));
    define_node(brna, "ShaderNode", "ShaderNodeSeparateColor", Some(def_sh_combsep_color));
    define_node(brna, "ShaderNode", "ShaderNodeSeparateXYZ", None);
    define_node(brna, "ShaderNode", "ShaderNodeShaderToRGB", None);
    define_node(brna, "ShaderNode", "ShaderNodeShadowRaycast", None);
    define_node(brna, "ShaderNode", "ShaderNodeSqueeze", None);
    define_node(brna, "ShaderNode", "ShaderNodeSubsurfaceScattering", Some(def_sh_subsurface));
    define_node(brna, "ShaderNode", "ShaderNodeTangent", Some(def_sh_tangent));
    define_node(brna, "ShaderNode", "ShaderNodeTexBrick", Some(def_sh_tex_brick));
    define_node(brna, "ShaderNode", "ShaderNodeTexChecker", Some(def_sh_tex_checker));
    define_node(brna, "ShaderNode", "ShaderNodeTexCoord", Some(def_sh_tex_coord));
    define_node(brna, "ShaderNode", "ShaderNodeTexEnvironment", Some(def_sh_tex_environment));
    define_node(brna, "ShaderNode", "ShaderNodeTexGabor", Some(def_sh_tex_gabor));
    define_node(brna, "ShaderNode", "ShaderNodeTexGradient", Some(def_sh_tex_gradient));
    define_node(brna, "ShaderNode", "ShaderNodeTexIES", Some(def_sh_tex_ies));
    define_node(brna, "ShaderNode", "ShaderNodeTexImage", Some(def_sh_tex_image));
    define_node(brna, "ShaderNode", "ShaderNodeTexMagic", Some(def_sh_tex_magic));
    define_node(brna, "ShaderNode", "ShaderNodeTexNoise", Some(def_sh_tex_noise));
    define_node(brna, "ShaderNode", "ShaderNodeTexSky", Some(def_sh_tex_sky));
    define_node(brna, "ShaderNode", "ShaderNodeTexVoronoi", Some(def_sh_tex_voronoi));
    define_node(brna, "ShaderNode", "ShaderNodeTexWave", Some(def_sh_tex_wave));
    define_node(brna, "ShaderNode", "ShaderNodeTexWhiteNoise", Some(def_sh_tex_white_noise));
    define_node(brna, "ShaderNode", "ShaderNodeUVAlongStroke", Some(def_sh_uvalongstroke));
    define_node(brna, "ShaderNode", "ShaderNodeUVMap", Some(def_sh_uvmap));
    define_node(brna, "ShaderNode", "ShaderNodeValToRGB", Some(def_colorramp));
    define_node(brna, "ShaderNode", "ShaderNodeValue", None);
    define_node(brna, "ShaderNode", "ShaderNodeVectorCurve", Some(def_vector_curve));
    define_node(brna, "ShaderNode", "ShaderNodeVectorDisplacement", Some(def_sh_vector_displacement));
    define_node(brna, "ShaderNode", "ShaderNodeVectorMath", Some(def_vector_math));
    define_node(brna, "ShaderNode", "ShaderNodeVectorRotate", Some(def_sh_vector_rotate));
    define_node(brna, "ShaderNode", "ShaderNodeVectorTransform", Some(def_sh_vect_transform));
    define_node(brna, "ShaderNode", "ShaderNodeVertexColor", Some(def_sh_vertex_color));
    define_node(brna, "ShaderNode", "ShaderNodeVolumeAbsorption", None);
    define_node(brna, "ShaderNode", "ShaderNodeVolumeInfo", None);
    define_node(brna, "ShaderNode", "ShaderNodeVolumePrincipled", None);
    define_node(brna, "ShaderNode", "ShaderNodeVolumeScatter", Some(def_scatter));
    define_node(brna, "ShaderNode", "ShaderNodeVolumeCoefficients", Some(def_volume_coefficients));
    define_node(brna, "ShaderNode", "ShaderNodeWavelength", None);
    define_node(brna, "ShaderNode", "ShaderNodeWireframe", Some(def_sh_tex_wireframe));
    define_node(brna, "CompositorNode", "CompositorNodeAlphaOver", None);
    define_node(brna, "CompositorNode", "CompositorNodeAntiAliasing", None);
    define_node(brna, "CompositorNode", "CompositorNodeBilateralblur", None);
    define_node(brna, "CompositorNode", "CompositorNodeBlankImage", None);
    define_node(brna, "CompositorNode", "CompositorNodeBlur", None);
    define_node(brna, "CompositorNode", "CompositorNodeBokehBlur", None);
    define_node(brna, "CompositorNode", "CompositorNodeBokehImage", None);
    define_node(brna, "CompositorNode", "CompositorNodeBoxMask", None);
    define_node(brna, "CompositorNode", "CompositorNodeBrightContrast", None);
    define_node(brna, "CompositorNode", "CompositorNodeChannelMatte", None);
    define_node(brna, "CompositorNode", "CompositorNodeChromaMatte", None);
    define_node(brna, "CompositorNode", "CompositorNodeColorBalance", Some(def_cmp_colorbalance));
    define_node(brna, "CompositorNode", "CompositorNodeColorCorrection", None);
    define_node(brna, "CompositorNode", "CompositorNodeColorMatte", None);
    define_node(brna, "CompositorNode", "CompositorNodeColorSpill", None);
    define_node(brna, "CompositorNode", "CompositorNodeConvolve", None);
    define_node(brna, "CompositorNode", "CompositorNodeCombineColor", Some(def_cmp_combsep_color));
    define_node(brna, "CompositorNode", "CompositorNodeConvertColorSpace", Some(def_cmp_convert_color_space));
    define_node(brna, "CompositorNode", "CompositorNodeConvertToDisplay", Some(def_cmp_convert_to_display));
    define_node(brna, "CompositorNode", "CompositorNodeCornerPin", None);
    define_node(brna, "CompositorNode", "CompositorNodeCrop", None);
    define_node(brna, "CompositorNode", "CompositorNodeCryptomatte", Some(def_cmp_cryptomatte_legacy));
    define_node(brna, "CompositorNode", "CompositorNodeCryptomatteV2", Some(def_cmp_cryptomatte));
    define_node(brna, "CompositorNode", "CompositorNodeCurveRGB", Some(def_rgb_curve));
    define_node(brna, "CompositorNode", "CompositorNodeDBlur", None);
    define_node(brna, "CompositorNode", "CompositorNodeDefocus", Some(def_cmp_defocus));
    define_node(brna, "CompositorNode", "CompositorNodeDenoise", None);
    define_node(brna, "CompositorNode", "CompositorNodeDespeckle", None);
    define_node(brna, "CompositorNode", "CompositorNodeDiffMatte", None);
    define_node(brna, "CompositorNode", "CompositorNodeDilateErode", None);
    define_node(brna, "CompositorNode", "CompositorNodeDisplace", None);
    define_node(brna, "CompositorNode", "CompositorNodeDistanceMatte", None);
    define_node(brna, "CompositorNode", "CompositorNodeDoubleEdgeMask", None);
    define_node(brna, "CompositorNode", "CompositorNodeEllipseMask", None);
    define_node(brna, "CompositorNode", "CompositorNodeExposure", None);
    define_node(brna, "CompositorNode", "CompositorNodeFilter", None);
    define_node(brna, "CompositorNode", "CompositorNodeFlip", None);
    define_node(brna, "CompositorNode", "CompositorNodeGamma", None);
    define_node(brna, "CompositorNode", "CompositorNodeGlare", None);
    define_node(brna, "CompositorNode", "CompositorNodeHueCorrect", Some(def_cmp_huecorrect));
    define_node(brna, "CompositorNode", "CompositorNodeHueSat", None);
    define_node(brna, "CompositorNode", "CompositorNodeIDMask", None);
    define_node(brna, "CompositorNode", "CompositorNodeImage", Some(def_cmp_image));
    define_node(brna, "CompositorNode", "CompositorNodeImageCoordinates", None);
    define_node(brna, "CompositorNode", "CompositorNodeImageInfo", None);
    define_node(brna, "CompositorNode", "CompositorNodeInpaint", None);
    define_node(brna, "CompositorNode", "CompositorNodeInvert", None);
    define_node(brna, "CompositorNode", "CompositorNodeKeying", None);
    define_node(brna, "CompositorNode", "CompositorNodeKeyingScreen", Some(def_cmp_keyingscreen));
    define_node(brna, "CompositorNode", "CompositorNodeKuwahara", None);
    define_node(brna, "CompositorNode", "CompositorNodeLensdist", None);
    define_node(brna, "CompositorNode", "CompositorNodeLevels", None);
    define_node(brna, "CompositorNode", "CompositorNodeLumaMatte", None);
    define_node(brna, "CompositorNode", "CompositorNodeMapUV", None);
    define_node(brna, "CompositorNode", "CompositorNodeMask", Some(def_cmp_mask));
    define_node(brna, "CompositorNode", "CompositorNodeMovieClip", Some(def_cmp_movieclip));
    define_node(brna, "CompositorNode", "CompositorNodeMovieDistortion", Some(def_cmp_moviedistortion));
    define_node(brna, "CompositorNode", "CompositorNodeNormal", None);
    define_node(brna, "CompositorNode", "CompositorNodeNormalize", None);
    define_node(brna, "CompositorNode", "CompositorNodeOutputFile", Some(def_cmp_file_output));
    define_node(brna, "CompositorNode", "CompositorNodePixelate", None);
    define_node(brna, "CompositorNode", "CompositorNodePlaneTrackDeform", Some(def_cmp_planetrackdeform));
    define_node(brna, "CompositorNode", "CompositorNodePosterize", None);
    define_node(brna, "CompositorNode", "CompositorNodePremulKey", None);
    define_node(brna, "CompositorNode", "CompositorNodeRelativeToPixel", None);
    define_node(brna, "CompositorNode", "CompositorNodeRGB", None);
    define_node(brna, "CompositorNode", "CompositorNodeRGBToBW", None);
    define_node(brna, "CompositorNode", "CompositorNodeRLayers", Some(def_cmp_render_layers));
    define_node(brna, "CompositorNode", "CompositorNodeRotate", None);
    define_node(brna, "CompositorNode", "CompositorNodeScale", None);
    define_node(brna, "CompositorNode", "CompositorNodeSceneTime", None);
    define_node(brna, "CompositorNode", "CompositorNodeSeparateColor", Some(def_cmp_combsep_color));
    define_node(brna, "CompositorNode", "CompositorNodeSetAlpha", None);
    define_node(brna, "CompositorNode", "CompositorNodeMaskToSDF", None);
    define_node(brna, "CompositorNode", "CompositorNodeSplit", None);
    define_node(brna, "CompositorNode", "CompositorNodeStabilize", Some(def_cmp_stabilize2d));
    define_node(brna, "CompositorNode", "CompositorNodeSequencerStripInfo", None);
    define_node(brna, "CompositorNode", "CompositorNodeStringToImage", None);
    define_node(brna, "CompositorNode", "CompositorNodeSwitch", None);
    define_node(brna, "CompositorNode", "CompositorNodeSwitchView", None);
    define_node(brna, "CompositorNode", "CompositorNodeTime", Some(def_time));
    define_node(brna, "CompositorNode", "CompositorNodeTonemap", None);
    define_node(brna, "CompositorNode", "CompositorNodeTrackPos", Some(def_cmp_trackpos));
    define_node(brna, "CompositorNode", "CompositorNodeTransform", None);
    define_node(brna, "CompositorNode", "CompositorNodeTranslate", None);
    define_node(brna, "CompositorNode", "CompositorNodeVecBlur", None);
    define_node(brna, "CompositorNode", "CompositorNodeViewer", Some(def_cmp_viewer));
    define_node(brna, "CompositorNode", "CompositorNodeZcombine", None);
    define_node(brna, "TextureNode", "TextureNodeAt", None);
    define_node(brna, "TextureNode", "TextureNodeBricks", Some(def_tex_bricks));
    define_node(brna, "TextureNode", "TextureNodeChecker", None);
    define_node(brna, "TextureNode", "TextureNodeCombineColor", Some(def_tex_combsep_color));
    define_node(brna, "TextureNode", "TextureNodeCompose", None);
    define_node(brna, "TextureNode", "TextureNodeCoordinates", None);
    define_node(brna, "TextureNode", "TextureNodeCurveRGB", Some(def_rgb_curve));
    define_node(brna, "TextureNode", "TextureNodeCurveTime", Some(def_time));
    define_node(brna, "TextureNode", "TextureNodeDecompose", None);
    define_node(brna, "TextureNode", "TextureNodeDistance", None);
    define_node(brna, "TextureNode", "TextureNodeHueSaturation", None);
    define_node(brna, "TextureNode", "TextureNodeImage", Some(def_tex_image));
    define_node(brna, "TextureNode", "TextureNodeInvert", None);
    define_node(brna, "TextureNode", "TextureNodeMath", Some(def_math));
    define_node(brna, "TextureNode", "TextureNodeMixRGB", Some(def_mix_rgb));
    define_node(brna, "TextureNode", "TextureNodeOutput", Some(def_tex_output));
    define_node(brna, "TextureNode", "TextureNodeRGBToBW", None);
    define_node(brna, "TextureNode", "TextureNodeRotate", None);
    define_node(brna, "TextureNode", "TextureNodeScale", None);
    define_node(brna, "TextureNode", "TextureNodeSeparateColor", Some(def_tex_combsep_color));
    define_node(brna, "TextureNode", "TextureNodeTexBlend", None);
    define_node(brna, "TextureNode", "TextureNodeTexClouds", None);
    define_node(brna, "TextureNode", "TextureNodeTexDistNoise", None);
    define_node(brna, "TextureNode", "TextureNodeTexMagic", None);
    define_node(brna, "TextureNode", "TextureNodeTexMarble", None);
    define_node(brna, "TextureNode", "TextureNodeTexMusgrave", None);
    define_node(brna, "TextureNode", "TextureNodeTexNoise", None);
    define_node(brna, "TextureNode", "TextureNodeTexStucci", None);
    define_node(brna, "TextureNode", "TextureNodeTexture", Some(def_texture));
    define_node(brna, "TextureNode", "TextureNodeTexVoronoi", None);
    define_node(brna, "TextureNode", "TextureNodeTexWood", None);
    define_node(brna, "TextureNode", "TextureNodeTranslate", None);
    define_node(brna, "TextureNode", "TextureNodeValToNor", None);
    define_node(brna, "TextureNode", "TextureNodeValToRGB", Some(def_colorramp));
    define_node(brna, "TextureNode", "TextureNodeViewer", None);
    define_node(brna, "FunctionNode", "FunctionNodeAlignEulerToVector", None);
    define_node(brna, "FunctionNode", "FunctionNodeAlignRotationToVector", None);
    define_node(brna, "FunctionNode", "FunctionNodeAxesToRotation", None);
    define_node(brna, "FunctionNode", "FunctionNodeAxisAngleToRotation", None);
    define_node(brna, "FunctionNode", "FunctionNodeBitMath", None);
    define_node(brna, "FunctionNode", "FunctionNodeBooleanMath", None);
    define_node(brna, "FunctionNode", "FunctionNodeCombineColor", None);
    define_node(brna, "FunctionNode", "FunctionNodeCombineMatrix", None);
    define_node(brna, "FunctionNode", "FunctionNodeCombineTransform", None);
    define_node(brna, "FunctionNode", "FunctionNodeCompare", None);
    define_node(brna, "FunctionNode", "FunctionNodeEulerToRotation", None);
    define_node(brna, "FunctionNode", "FunctionNodeFindInString", None);
    define_node(brna, "FunctionNode", "FunctionNodeFloatToInt", Some(def_float_to_int));
    define_node(brna, "FunctionNode", "FunctionNodeFormatString", Some(def_fn_format_string));
    define_node(brna, "FunctionNode", "FunctionNodeGetVectorComponent", None);
    define_node(brna, "FunctionNode", "FunctionNodeHashValue", None);
    define_node(brna, "FunctionNode", "FunctionNodeInputBool", Some(def_fn_input_bool));
    define_node(brna, "FunctionNode", "FunctionNodeInputColor", Some(def_fn_input_color));
    define_node(brna, "FunctionNode", "FunctionNodeInputInt", Some(def_fn_input_int));
    define_node(brna, "FunctionNode", "FunctionNodeInputIntVector", Some(def_fn_input_int_vector));
    define_node(brna, "FunctionNode", "FunctionNodeInputMenu", Some(def_fn_input_menu));
    define_node(brna, "FunctionNode", "FunctionNodeInputRotation", Some(def_fn_input_rotation));
    define_node(brna, "FunctionNode", "FunctionNodeInputSpecialCharacters", None);
    define_node(brna, "FunctionNode", "FunctionNodeInputString", Some(def_fn_input_string));
    define_node(brna, "FunctionNode", "FunctionNodeInputVector", Some(def_fn_input_vector));
    define_node(brna, "FunctionNode", "FunctionNodeIntegerMath", None);
    define_node(brna, "FunctionNode", "FunctionNodeInvertMatrix", None);
    define_node(brna, "FunctionNode", "FunctionNodeInvertRotation", None);
    define_node(brna, "FunctionNode", "FunctionNodeMatchString", None);
    define_node(brna, "FunctionNode", "FunctionNodeMatrixDeterminant", None);
    define_node(brna, "FunctionNode", "FunctionNodeMatrixMultiply", None);
    define_node(brna, "FunctionNode", "FunctionNodeMatrixSVD", None);
    define_node(brna, "FunctionNode", "FunctionNodeProjectPoint", None);
    define_node(brna, "FunctionNode", "FunctionNodeQuaternionToRotation", None);
    define_node(brna, "FunctionNode", "FunctionNodeRandomValue", Some(def_fn_random_value));
    define_node(brna, "FunctionNode", "FunctionNodeReplaceString", None);
    define_node(brna, "FunctionNode", "FunctionNodeReverseString", None);
    define_node(brna, "FunctionNode", "FunctionNodeRotateEuler", Some(def_fn_rotate_euler));
    define_node(brna, "FunctionNode", "FunctionNodeRotateRotation", None);
    define_node(brna, "FunctionNode", "FunctionNodeRotateVector", None);
    define_node(brna, "FunctionNode", "FunctionNodeRotationToAxisAngle", None);
    define_node(brna, "FunctionNode", "FunctionNodeRotationToEuler", None);
    define_node(brna, "FunctionNode", "FunctionNodeRotationToQuaternion", None);
    define_node(brna, "FunctionNode", "FunctionNodeSeparateColor", None);
    define_node(brna, "FunctionNode", "FunctionNodeSeparateMatrix", None);
    define_node(brna, "FunctionNode", "FunctionNodeSeparateTransform", None);
    define_node(brna, "FunctionNode", "FunctionNodeSetStringCase", None);
    define_node(brna, "FunctionNode", "FunctionNodeSliceString", None);
    define_node(brna, "FunctionNode", "FunctionNodeSplitString", None);
    define_node(brna, "FunctionNode", "FunctionNodeStringLength", None);
    define_node(brna, "FunctionNode", "FunctionNodeStringToValue", None);
    define_node(brna, "FunctionNode", "FunctionNodeTransformDirection", None);
    define_node(brna, "FunctionNode", "FunctionNodeTransformPoint", None);
    define_node(brna, "FunctionNode", "FunctionNodeTransposeMatrix", None);
    define_node(brna, "FunctionNode", "FunctionNodeTrimString", None);
    define_node(brna, "FunctionNode", "FunctionNodeValueToString", None);
    define_node(brna, "GeometryNode", "GeometryNodeAccumulateField", None);
    define_node(brna, "GeometryNode", "GeometryNodeApplySimulatedData", None);
    define_node(brna, "GeometryNode", "GeometryNodeAttributeDomainSize", None);
    define_node(brna, "GeometryNode", "GeometryNodeAttributeStatistic", None);
    define_node(brna, "GeometryNode", "GeometryNodeBake", Some(rna_def_geo_bake));
    define_node(brna, "GeometryNode", "GeometryNodeBlurAttribute", None);
    define_node(brna, "GeometryNode", "GeometryNodeBoneInfo", None);
    define_node(brna, "GeometryNode", "GeometryNodeBoundBox", None);
    define_node(brna, "GeometryNode", "GeometryNodeCameraInfo", None);
    define_node(brna, "GeometryNode", "GeometryNodeCaptureAttribute", Some(rna_def_geo_capture_attribute));
    define_node(brna, "GeometryNode", "GeometryNodeClosureToList", Some(def_geo_closure_to_list));
    define_node(brna, "GeometryNode", "GeometryNodeClusterByConnected", None);
    define_node(brna, "GeometryNode", "GeometryNodeClusterByDistance", None);
    define_node(brna, "GeometryNode", "GeometryNodeCollectionChildren", None);
    define_node(brna, "GeometryNode", "GeometryNodeCollectionInfo", None);
    define_node(brna, "GeometryNode", "GeometryNodeConstructCurves", None);
    define_node(brna, "GeometryNode", "GeometryNodeConvexHull", None);
    define_node(brna, "GeometryNode", "GeometryNodeCornersOfEdge", None);
    define_node(brna, "GeometryNode", "GeometryNodeCornersOfFace", None);
    define_node(brna, "GeometryNode", "GeometryNodeCornersOfVertex", None);
    define_node(brna, "GeometryNode", "GeometryNodeCubeGridTopology", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveArc", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveEndpointSelection", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveHandleTypeSelection", Some(def_geo_curve_handle_type_selection));
    define_node(brna, "GeometryNode", "GeometryNodeCurveLength", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveOfPoint", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurvePrimitiveBezierSegment", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurvePrimitiveCircle", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurvePrimitiveLine", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurvePrimitiveQuadrilateral", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveQuadraticBezier", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveSetHandles", Some(def_geo_curve_set_handle_type));
    define_node(brna, "GeometryNode", "GeometryNodeCurveSpiral", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveSplineType", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveStar", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurvesToGreasePencil", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveToMesh", None);
    define_node(brna, "GeometryNode", "GeometryNodeCurveToPoints", None);
    define_node(brna, "GeometryNode", "GeometryNodeDeformCurvesOnSurface", None);
    define_node(brna, "GeometryNode", "GeometryNodeDeleteGeometry", None);
    define_node(brna, "GeometryNode", "GeometryNodeDistributePointsInGrid", None);
    define_node(brna, "GeometryNode", "GeometryNodeDistributePointsInVolume", None);
    define_node(brna, "GeometryNode", "GeometryNodeDistributePointsOnFaces", Some(def_geo_distribute_points_on_faces));
    define_node(brna, "GeometryNode", "GeometryNodeDualMesh", None);
    define_node(brna, "GeometryNode", "GeometryNodeDuplicateElements", None);
    define_node(brna, "GeometryNode", "GeometryNodeEdgePathsToCurves", None);
    define_node(brna, "GeometryNode", "GeometryNodeEdgePathsToSelection", None);
    define_node(brna, "GeometryNode", "GeometryNodeEdgesOfCorner", None);
    define_node(brna, "GeometryNode", "GeometryNodeEdgesOfVertex", None);
    define_node(brna, "GeometryNode", "GeometryNodeEdgesToFaceGroups", None);
    define_node(brna, "GeometryNode", "GeometryNodeExtrudeMesh", None);
    define_node(brna, "GeometryNode", "GeometryNodeFaceOfCorner", None);
    define_node(brna, "GeometryNode", "GeometryNodeFieldAtIndex", None);
    define_node(brna, "GeometryNode", "GeometryNodeFieldAverage", None);
    define_node(brna, "GeometryNode", "GeometryNodeFieldMinAndMax", None);
    define_node(brna, "GeometryNode", "GeometryNodeFieldOnDomain", None);
    define_node(brna, "GeometryNode", "GeometryNodeFieldToGrid", Some(def_geo_field_to_grid));
    define_node(brna, "GeometryNode", "GeometryNodeFieldToList", Some(def_geo_field_to_list));
    define_node(brna, "GeometryNode", "GeometryNodeFieldVariance", None);
    define_node(brna, "GeometryNode", "GeometryNodeFillCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodeFilletCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodeFilterList", None);
    define_node(brna, "GeometryNode", "GeometryNodeFlipFaces", None);
    define_node(brna, "GeometryNode", "GeometryNodeForeachGeometryElementInput", Some(def_geo_foreach_geometry_element_input));
    define_node(brna, "GeometryNode", "GeometryNodeForeachGeometryElementOutput", Some(def_geo_foreach_geometry_element_output));
    define_node(brna, "GeometryNode", "GeometryNodeGeometryToInstance", None);
    define_node(brna, "GeometryNode", "GeometryNodeGetAttributeNames", None);
    define_node(brna, "GeometryNode", "GeometryNodeGetGeometryBundle", None);
    define_node(brna, "GeometryNode", "GeometryNodeGetGeometryComponent", None);
    define_node(brna, "GeometryNode", "GeometryNodeGetGridNames", None);
    define_node(brna, "GeometryNode", "GeometryNodeGetNamedGrid", None);
    define_node(brna, "GeometryNode", "GeometryNodeGizmoDial", None);
    define_node(brna, "GeometryNode", "GeometryNodeGizmoLinear", None);
    define_node(brna, "GeometryNode", "GeometryNodeGizmoTransform", Some(rna_def_geo_gizmo_transform));
    define_node(brna, "GeometryNode", "GeometryNodeGreasePencilColor", None);
    define_node(brna, "GeometryNode", "GeometryNodeGreasePencilDrawTime", None);
    define_node(brna, "GeometryNode", "GeometryNodeGreasePencilFillID", None);
    define_node(brna, "GeometryNode", "GeometryNodeGreasePencilOpacity", None);
    define_node(brna, "GeometryNode", "GeometryNodeGreasePencilStrokeSoftness", None);
    define_node(brna, "GeometryNode", "GeometryNodeGreasePencilStrokeVisibility", None);
    define_node(brna, "GeometryNode", "GeometryNodeGreasePencilToCurves", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridAdvect", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridCurl", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridDeactivateVoxels", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridDilateAndErode", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridDivergence", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridGradient", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridInfo", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridLaplacian", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridMean", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridMedian", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridPrune", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridClip", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridSolvePoisson", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridToMesh", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridToPoints", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridTopologyBoolean", None);
    define_node(brna, "GeometryNode", "GeometryNodeGridVoxelize", None);
    define_node(brna, "GeometryNode", "GeometryNodeImageInfo", None);
    define_node(brna, "GeometryNode", "GeometryNodeImageTexture", Some(def_geo_image_texture));
    define_node(brna, "GeometryNode", "GeometryNodeImportCSV", None);
    define_node(brna, "GeometryNode", "GeometryNodeImportOBJ", None);
    define_node(brna, "GeometryNode", "GeometryNodeImportPLY", None);
    define_node(brna, "GeometryNode", "GeometryNodeImportSPZ", None);
    define_node(brna, "GeometryNode", "GeometryNodeImportSTL", None);
    define_node(brna, "GeometryNode", "GeometryNodeImportText", None);
    define_node(brna, "GeometryNode", "GeometryNodeImportVDB", None);
    define_node(brna, "GeometryNode", "GeometryNodeIndexOfNearest", None);
    define_node(brna, "GeometryNode", "GeometryNodeCombineList", Some(def_geo_combine_list));
    define_node(brna, "GeometryNode", "GeometryNodeIndexSwitch", Some(def_geo_index_switch));
    define_node(brna, "GeometryNode", "GeometryNodeInputActiveCamera", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputCollection", Some(def_geo_input_collection));
    define_node(brna, "GeometryNode", "GeometryNodeInputCurveHandlePositions", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputCurveTilt", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputEdgeSmooth", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputFont", Some(def_geo_input_font));
    define_node(brna, "GeometryNode", "GeometryNodeInputID", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputImage", Some(def_geo_image));
    define_node(brna, "GeometryNode", "GeometryNodeInputIndex", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputInstanceBounds", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputInstanceReference", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputInstanceRotation", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputInstanceScale", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMaterial", Some(def_geo_input_material));
    define_node(brna, "GeometryNode", "GeometryNodeInputMaterialIndex", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMeshEdgeAngle", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMeshEdgeNeighbors", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMeshEdgeVertices", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMeshFaceArea", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMeshFaceIsPlanar", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMeshFaceNeighbors", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMeshIsland", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputMeshVertexNeighbors", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputNamedAttribute", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputNamedLayerSelection", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputNormal", Some(def_geo_input_normal));
    define_node(brna, "GeometryNode", "GeometryNodeInputObject", Some(def_geo_input_object));
    define_node(brna, "GeometryNode", "GeometryNodeInputPosition", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputRadius", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputSceneTime", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputShadeSmooth", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputShortestEdgePaths", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputSplineCyclic", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputSplineResolution", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputTangent", None);
    define_node(brna, "GeometryNode", "GeometryNodeInputVoxelIndex", None);
    define_node(brna, "GeometryNode", "GeometryNodeInstanceOnPoints", None);
    define_node(brna, "GeometryNode", "GeometryNodeInstancesToPoints", None);
    define_node(brna, "GeometryNode", "GeometryNodeInstanceTransform", None);
    define_node(brna, "GeometryNode", "GeometryNodeInterpolateCurves", None);
    define_node(brna, "GeometryNode", "GeometryNodeIsViewport", None);
    define_node(brna, "GeometryNode", "GeometryNodeJoinGeometry", None);
    define_node(brna, "GeometryNode", "GeometryNodeListGetItem", None);
    define_node(brna, "GeometryNode", "GeometryNodeListLength", None);
    define_node(brna, "GeometryNode", "GeometryNodeGeometryMaterials", None);
    define_node(brna, "GeometryNode", "GeometryNodeMaterialSelection", None);
    define_node(brna, "GeometryNode", "GeometryNodeMenuSwitch", Some(def_geo_menu_switch));
    define_node(brna, "GeometryNode", "GeometryNodeMergeByDistance", None);
    define_node(brna, "GeometryNode", "GeometryNodeMergeLayers", Some(def_geo_merge_layers));
    define_node(brna, "GeometryNode", "GeometryNodeMergePoints", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshBevel", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshBoolean", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshCircle", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshCone", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshCube", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshCylinder", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshFaceSetBoundaries", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshGrid", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshIcoSphere", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshLine", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshToCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshToDensityGrid", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshToPoints", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshToSDFGrid", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshToVolume", None);
    define_node(brna, "GeometryNode", "GeometryNodeMeshUVSphere", None);
    define_node(brna, "GeometryNode", "GeometryNodeNURBSOrder", None);
    define_node(brna, "GeometryNode", "GeometryNodeNURBSWeight", None);
    define_node(brna, "GeometryNode", "GeometryNodeObjectInfo", None);
    define_node(brna, "GeometryNode", "GeometryNodeOffsetCornerInFace", None);
    define_node(brna, "GeometryNode", "GeometryNodeOffsetPointInCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodePoints", None);
    define_node(brna, "GeometryNode", "GeometryNodePointsOfCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodePointsSetType", None);
    define_node(brna, "GeometryNode", "GeometryNodePointsToCurves", None);
    define_node(brna, "GeometryNode", "GeometryNodePointsToSDFGrid", None);
    define_node(brna, "GeometryNode", "GeometryNodePointsToVertices", None);
    define_node(brna, "GeometryNode", "GeometryNodePointsToVolume", None);
    define_node(brna, "GeometryNode", "GeometryNodeProximity", None);
    define_node(brna, "GeometryNode", "GeometryNodeRasterizePoints", Some(def_geo_rasterize_points));
    define_node(brna, "GeometryNode", "GeometryNodeRaycast", None);
    define_node(brna, "GeometryNode", "GeometryNodeRealizeInstances", None);
    define_node(brna, "GeometryNode", "GeometryNodeRemoveAttribute", None);
    define_node(brna, "GeometryNode", "GeometryNodeRenameAttribute", None);
    define_node(brna, "GeometryNode", "GeometryNodeRepeatInput", Some(def_geo_repeat_input));
    define_node(brna, "GeometryNode", "GeometryNodeRepeatOutput", Some(def_geo_repeat_output));
    define_node(brna, "GeometryNode", "GeometryNodeReplaceMaterial", None);
    define_node(brna, "GeometryNode", "GeometryNodeResampleCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodeReverseCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodeRotateInstances", None);
    define_node(brna, "GeometryNode", "GeometryNodeSampleCurve", Some(def_geo_curve_sample));
    define_node(brna, "GeometryNode", "GeometryNodeSampleGrid", None);
    define_node(brna, "GeometryNode", "GeometryNodeSampleGridIndex", None);
    define_node(brna, "GeometryNode", "GeometryNodeSampleIndex", Some(def_geo_sample_index));
    define_node(brna, "GeometryNode", "GeometryNodeSampleNearest", None);
    define_node(brna, "GeometryNode", "GeometryNodeSampleNearestSurface", None);
    define_node(brna, "GeometryNode", "GeometryNodeSampleSoundFrequencies", None);
    define_node(brna, "GeometryNode", "GeometryNodeSampleUVSurface", None);
    define_node(brna, "GeometryNode", "GeometryNodeScaleElements", None);
    define_node(brna, "GeometryNode", "GeometryNodeScaleInstances", None);
    define_node(brna, "GeometryNode", "GeometryNodeSDFGridBoolean", None);
    define_node(brna, "GeometryNode", "GeometryNodeSDFGridFillet", None);
    define_node(brna, "GeometryNode", "GeometryNodeSDFGridLaplacian", None);
    define_node(brna, "GeometryNode", "GeometryNodeSDFGridMean", None);
    define_node(brna, "GeometryNode", "GeometryNodeSDFGridMeanCurvature", None);
    define_node(brna, "GeometryNode", "GeometryNodeSDFGridMedian", None);
    define_node(brna, "GeometryNode", "GeometryNodeSDFGridOffset", None);
    define_node(brna, "GeometryNode", "GeometryNodeSelfObject", None);
    define_node(brna, "GeometryNode", "GeometryNodeSeparateComponents", None);
    define_node(brna, "GeometryNode", "GeometryNodeSeparateGeometry", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetCurveHandlePositions", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetCurveNormal", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetCurveRadius", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetCurveTilt", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetGeometryBundle", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetGeometryName", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetGreasePencilColor", Some(def_geo_set_grease_pencil_color));
    define_node(brna, "GeometryNode", "GeometryNodeSetGreasePencilDepth", Some(def_geo_set_grease_pencil_depth));
    define_node(brna, "GeometryNode", "GeometryNodeSetGreasePencilSoftness", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetGridBackground", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetGridTransform", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetID", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetInstanceTransform", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetMaterial", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetMaterialIndex", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetMeshNormal", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetNURBSOrder", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetNURBSWeight", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetPointRadius", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetPosition", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetShadeSmooth", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetSplineCyclic", None);
    define_node(brna, "GeometryNode", "GeometryNodeSetSplineResolution", None);
    define_node(brna, "GeometryNode", "GeometryNodeSimulationInput", Some(def_geo_simulation_input));
    define_node(brna, "GeometryNode", "GeometryNodeSimulationOutput", Some(def_geo_simulation_output));
    define_node(brna, "GeometryNode", "GeometryNodeSortElements", None);
    define_node(brna, "GeometryNode", "GeometryNodeSortList", None);
    define_node(brna, "GeometryNode", "GeometryNodeSplineLength", None);
    define_node(brna, "GeometryNode", "GeometryNodeSplineParameter", None);
    define_node(brna, "GeometryNode", "GeometryNodeSplitEdges", None);
    define_node(brna, "GeometryNode", "GeometryNodeSplitToInstances", None);
    define_node(brna, "GeometryNode", "GeometryNodeStoreNamedAttribute", None);
    define_node(brna, "GeometryNode", "GeometryNodeStoreNamedGrid", None);
    define_node(brna, "GeometryNode", "GeometryNodeStringJoin", None);
    define_node(brna, "GeometryNode", "GeometryNodeStringToCurves", None);
    define_node(brna, "GeometryNode", "GeometryNodeSubdivideCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodeSubdivideMesh", None);
    define_node(brna, "GeometryNode", "GeometryNodeSubdivisionSurface", None);
    define_node(brna, "GeometryNode", "GeometryNodeSwitch", None);
    define_node(brna, "GeometryNode", "GeometryNodeTagFilter", None);
    define_node(brna, "GeometryNode", "GeometryNodeTool3DCursor", None);
    define_node(brna, "GeometryNode", "GeometryNodeToolActiveElement", None);
    define_node(brna, "GeometryNode", "GeometryNodeToolFaceSet", None);
    define_node(brna, "GeometryNode", "GeometryNodeToolMousePosition", None);
    define_node(brna, "GeometryNode", "GeometryNodeToolSelection", None);
    define_node(brna, "GeometryNode", "GeometryNodeToolSetFaceSet", None);
    define_node(brna, "GeometryNode", "GeometryNodeToolSetSelection", None);
    define_node(brna, "GeometryNode", "GeometryNodeTransform", None);
    define_node(brna, "GeometryNode", "GeometryNodeTranslateInstances", None);
    define_node(brna, "GeometryNode", "GeometryNodeTransferAttributes", None);
    define_node(brna, "GeometryNode", "GeometryNodeTriangulate", None);
    define_node(brna, "GeometryNode", "GeometryNodeTrimCurve", None);
    define_node(brna, "GeometryNode", "GeometryNodeUVPackIslands", None);
    define_node(brna, "GeometryNode", "GeometryNodeUVTangent", None);
    define_node(brna, "GeometryNode", "GeometryNodeUVUnwrap", None);
    define_node(brna, "GeometryNode", "GeometryNodeVertexOfCorner", None);
    define_node(brna, "GeometryNode", "GeometryNodeViewer", Some(rna_def_geo_viewer));
    define_node(brna, "GeometryNode", "GeometryNodeViewportTransform", None);
    define_node(brna, "GeometryNode", "GeometryNodeVolumeCube", None);
    define_node(brna, "GeometryNode", "GeometryNodeVolumeToMesh", None);
    define_node(brna, "GeometryNode", "GeometryNodeWarning", None);
    define_node(brna, "GeometryNode", "GeometryNodeXPBDSolver", None);
    define_node(brna, "ShaderNode", "ShaderNodeGroup", Some(def_group));
    define_node(brna, "CompositorNode", "CompositorNodeGroup", Some(def_group));
    define_node(brna, "TextureNode", "TextureNodeGroup", Some(def_group));
    define_node(brna, "GeometryNode", "GeometryNodeGroup", Some(def_group));
}

pub fn def_nodetree(brna: &mut BlenderRna) {
    rna_def_node_panel_state(brna);
    rna_def_node(brna);
    rna_def_node_internal_link(brna);
    rna_def_node_link(brna);
    rna_def_internal_node(brna);
    rna_def_shader_node(brna);
    rna_def_compositor_node(brna);
    rna_def_texture_node(brna);
    rna_def_geometry_node(brna);
    rna_def_function_node(brna);
    rna_def_nodetree(brna);
    rna_def_composite_nodetree(brna);
    rna_def_shader_nodetree(brna);
    rna_def_texture_nodetree(brna);
    rna_def_geometry_nodetree(brna);
    rna_def_nodes(brna);
    def_custom_group(brna, "ShaderNodeCustomGroup", "ShaderNode", "Shader Custom Group", "Custom Shader Group Node for Python nodes", "rna_ShaderNodeCustomGroup_register");
    def_custom_group(brna, "CompositorNodeCustomGroup", "CompositorNode", "Compositor Custom Group", "Custom Compositor Group Node for Python nodes", "rna_CompositorNodeCustomGroup_register");
    def_custom_group(brna, "NodeCustomGroup", "Node", "Custom Group", "Base node type for custom registered node group types", "rna_NodeCustomGroup_register");
    def_custom_group(brna, "GeometryNodeCustomGroup", "GeometryNode", "Geometry Custom Group", "Custom Geometry Group Node for Python nodes", "rna_GeometryNodeCustomGroup_register");
}

// By hand (tools/by_hand).

/// One node type of `rna_def_nodes`, with the function defining its own properties.
fn define_node(
    brna: &mut BlenderRna,
    base_name: &'static str,
    struct_name: &'static str,
    func: Option<fn(&mut BlenderRna, StructId)>,
) {
    let srna = define_specific_node(brna, struct_name, base_name);
    if let Some(func) = func {
        func(brna, srna);
    }
}

/// The name of a callback the original makes from a template for each kind of item array.
fn item_array_func(name: &str, accessor: &str) -> Option<&'static str> {
    Some(static_str(format!("rna_Node_ItemArray_{name}<{accessor}>")))
}

fn rna_def_node_item_array_socket_item_common(
    brna: &mut BlenderRna,
    srna: StructId,
    accessor: &'static str,
    add_socket_type: bool,
    add_vector_socket_dimensions: bool,
) {
    let item_update_func = item_array_func("item_update", accessor);
    let prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, item_array_func("item_name_set", accessor));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, item_update_func);

    if add_socket_type {
        let prop = brna.def_property(srna, "socket_type", PROP_ENUM, PROP_NONE);
        brna.def_property_enum_items(prop, rna_enum_node_socket_data_type_items);
        brna.def_property_enum_funcs(prop, None, None, item_array_func("socket_type_itemf", accessor));
        brna.def_property_ui_text(prop, "Socket Type", "");
        brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
        brna.def_property_update(prop, NC_NODE | NA_EDITED, item_update_func);
        if add_vector_socket_dimensions {
            let prop = brna.def_property(srna, "vector_socket_dimensions", PROP_INT, PROP_NONE);
            brna.def_property_int_sdna(prop, None, Some("vector_socket_dimensions"));
            brna.def_property_range(prop, 2.0, 4.0);
            brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
            brna.def_property_ui_text(prop, "Dimensions", "Dimensions of the vector socket");
            brna.def_property_update(prop, NC_NODE | NA_EDITED, item_update_func);
        }
    }

    let prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, item_array_func("item_color_get", accessor), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Color", "Color of the corresponding socket type in the node editor");
}

fn rna_def_node_item_array_common_functions(
    brna: &mut BlenderRna,
    srna: StructId,
    item_name: &'static str,
    accessor_name: &'static str,
) {
    let func = brna.def_function(srna, "remove", item_array_func("remove", accessor_name));
    brna.def_function_ui_description(func, "Remove an item");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    let parm = brna.def_pointer(func, "item", item_name, "Item", "The item to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);

    let func = brna.def_function(srna, "clear", item_array_func("clear", accessor_name));
    brna.def_function_ui_description(func, "Remove all items");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);

    let func = brna.def_function(srna, "move", item_array_func("move", accessor_name));
    brna.def_function_ui_description(func, "Move an item to another position");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    let parm =
        brna.def_int(func, "from_index", -1, 0, i32::MAX, "From Index", "Index of the item to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    let parm = brna.def_int(func, "to_index", -1, 0, i32::MAX, "To Index", "Target index for the item", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_node_item_array_new_with_socket_and_name(
    brna: &mut BlenderRna,
    srna: StructId,
    item_name: &'static str,
    accessor_name: &'static str,
) {
    let func = brna.def_function(srna, "new", item_array_func("new_with_socket_and_name", accessor_name));
    brna.def_function_ui_description(func, "Add an item at the end");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    let parm = brna.def_enum(
        func,
        "socket_type",
        rna_enum_node_socket_data_type_items,
        SOCK_GEOMETRY,
        "Socket Type",
        "Socket type of the item",
    );
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    let parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    let parm = brna.def_pointer(func, "item", item_name, "Item", "New item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
}
