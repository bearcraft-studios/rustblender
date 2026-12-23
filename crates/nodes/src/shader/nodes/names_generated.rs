// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Written by tools/shader_node_names.py from Blender v5.3.1: do not edit.

//! The names of the GPU functions by a node's modes, and the numbers of DNA enums.

pub const SHD_AO_INSIDE: i32 = 1;
pub const SHD_ATTRIBUTE_GEOMETRY: i32 = 0;
pub const SHD_ATTRIBUTE_OBJECT: i32 = 1;
pub const SHD_ATTRIBUTE_INSTANCER: i32 = 2;
pub const SHD_ATTRIBUTE_VIEW_LAYER: i32 = 3;
pub const SHD_ATTRIBUTE_LIGHT: i32 = 4;
pub const SHD_GLOSSY_MULTI_GGX: i32 = 4;
pub const SHD_PHYSICAL_CONDUCTOR: i32 = 0;
pub const SHD_SUBSURFACE_RANDOM_WALK: i32 = 6;
pub const NODE_CLAMP_MINMAX: i32 = 0;
pub const COLBAND_BLEND_RGB: i32 = 0;
pub const COLBAND_BLEND_HSV: i32 = 1;
pub const COLBAND_BLEND_HSL: i32 = 2;
pub const COLBAND_INTERP_LINEAR: i32 = 0;
pub const COLBAND_INTERP_EASE: i32 = 1;
pub const COLBAND_INTERP_B_SPLINE: i32 = 2;
pub const COLBAND_INTERP_CARDINAL: i32 = 3;
pub const COLBAND_INTERP_CONSTANT: i32 = 4;
pub const SHD_SPACE_TANGENT: i32 = 0;
pub const SHD_SPACE_OBJECT: i32 = 1;
pub const SHD_SPACE_WORLD: i32 = 2;
pub const SHD_SPACE_BLENDER_OBJECT: i32 = 3;
pub const SHD_SPACE_BLENDER_WORLD: i32 = 4;
pub const SHD_LIGHT_EVAL_GLOSSY: i32 = 1;
pub const CD_PROP_FLOAT3: i32 = 48;
pub const CD_PROP_COLOR: i32 = 47;
pub const NODE_MAP_RANGE_SMOOTHSTEP: i32 = 2;
pub const NODE_MAP_RANGE_SMOOTHERSTEP: i32 = 3;
pub const SHD_MATH_CLAMP: i32 = 1;
pub const SHD_MIXRGB_CLAMP: i32 = 2;
pub const SHD_NORMAL_MAP_CONVENTION_DIRECTX: i32 = 1;
pub const SHD_NORMAL_MAP_BASE_DISPLACED: i32 = 1;
pub const SHD_TANGENT_UVMAP: i32 = 1;
pub const SHD_TANGENT_AXIS_X: i32 = 0;
pub const SHD_TANGENT_AXIS_Y: i32 = 1;
pub const SHD_PROJ_EQUIRECTANGULAR: i32 = 0;
pub const SHD_INTERP_LINEAR: i32 = 0;
pub const SHD_INTERP_CLOSEST: i32 = 1;
pub const SHD_INTERP_CUBIC: i32 = 2;
pub const SHD_INTERP_SMART: i32 = 3;
pub const IMA_ALPHA_IGNORE: i32 = 3;
pub const IMA_ALPHA_CHANNEL_PACKED: i32 = 2;
pub const IMA_ALPHA_PREMUL: i32 = 1;
pub const SHD_IMAGE_EXTENSION_EXTEND: i32 = 1;
pub const SHD_IMAGE_EXTENSION_REPEAT: i32 = 0;
pub const SHD_IMAGE_EXTENSION_CLIP: i32 = 2;
pub const SHD_IMAGE_EXTENSION_MIRROR: i32 = 3;
pub const SHD_PROJ_FLAT: i32 = 0;
pub const SHD_PROJ_BOX: i32 = 1;
pub const SHD_PROJ_SPHERE: i32 = 2;
pub const SHD_PROJ_TUBE: i32 = 3;
pub const SHD_SKY_PREETHAM: i32 = 0;
pub const SHD_SKY_HOSEK: i32 = 1;
pub const SHD_SKY_SINGLE_SCATTERING: i32 = 2;
pub const NODE_VECTOR_MATH_DIVIDE: i32 = 3;
pub const NODE_VECTOR_MATH_SNAP: i32 = 12;
pub const SHD_VECT_TRANSFORM_SPACE_CAMERA: i32 = 2;
pub const SHD_VECT_TRANSFORM_SPACE_WORLD: i32 = 0;
pub const SHD_VECT_TRANSFORM_SPACE_OBJECT: i32 = 1;
pub const SHD_VECT_TRANSFORM_SPACE_LIGHT: i32 = 3;
pub const SHD_VECT_TRANSFORM_TYPE_NORMAL: i32 = 2;
pub const SHD_VECT_TRANSFORM_TYPE_VECTOR: i32 = 0;
pub const SHD_VECT_TRANSFORM_TYPE_POINT: i32 = 1;
pub const NODE_MIX_MODE_NON_UNIFORM: i32 = 1;
pub const IMA_SRC_TILED: i32 = 6;

/// `gpu_shader_get_name` of node_shader_mapping.cc.
#[must_use]
pub fn mapping(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "mapping_point",
        1 => "mapping_texture",
        2 => "mapping_vector",
        3 => "mapping_normal",
        _ => return None,
    })
}

/// `gpu_shader_get_name` of node_shader_mix_rgb.cc.
#[must_use]
pub fn mix_rgb(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "mix_blend",
        1 => "mix_add",
        2 => "mix_mult",
        3 => "mix_sub",
        4 => "mix_screen",
        5 => "mix_div_fallback",
        6 => "mix_diff",
        7 => "mix_dark",
        8 => "mix_light",
        9 => "mix_overlay",
        10 => "mix_dodge",
        11 => "mix_burn",
        12 => "mix_hue",
        13 => "mix_sat",
        14 => "mix_val",
        15 => "mix_color",
        16 => "mix_soft",
        17 => "mix_linear",
        18 => "mix_exclusion",
        _ => return None,
    })
}

/// `gpu_shader_get_name` of node_shader_sepcomb_color.cc.
#[must_use]
pub fn separate_color(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "separate_color_rgb",
        1 => "separate_color_hsv",
        2 => "separate_color_hsl",
        _ => return None,
    })
}

/// `gpu_shader_get_name` of node_shader_sepcomb_color.cc.
#[must_use]
pub fn combine_color(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "combine_color_rgb",
        1 => "combine_color_hsv",
        2 => "combine_color_hsl",
        _ => return None,
    })
}

/// `gpu_shader_get_name` of node_shader_vector_math.cc.
#[must_use]
pub fn vector_math(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "vector_math_add",
        1 => "vector_math_subtract",
        2 => "vector_math_multiply",
        3 => "vector_math_divide",
        4 => "vector_math_cross",
        5 => "vector_math_project",
        6 => "vector_math_reflect",
        7 => "vector_math_dot",
        8 => "vector_math_distance",
        9 => "vector_math_length",
        10 => "vector_math_scale",
        11 => "vector_math_normalize",
        12 => "vector_math_snap",
        13 => "vector_math_floor",
        14 => "vector_math_ceil",
        15 => "vector_math_modulo",
        16 => "vector_math_fraction",
        17 => "vector_math_absolute",
        18 => "vector_math_minimum",
        19 => "vector_math_maximum",
        20 => "vector_math_wrap",
        21 => "vector_math_sine",
        22 => "vector_math_cosine",
        23 => "vector_math_tangent",
        24 => "vector_math_refract",
        25 => "vector_math_faceforward",
        26 => "vector_math_multiply_add",
        27 => "vector_math_power",
        28 => "vector_math_sign",
        29 => "vector_math_round",
        _ => return None,
    })
}

/// `gpu_shader_get_name` of node_shader_vector_rotate.cc.
#[must_use]
pub fn vector_rotate(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "node_vector_rotate_axis_angle",
        1 => "node_vector_rotate_axis_x",
        2 => "node_vector_rotate_axis_y",
        3 => "node_vector_rotate_axis_z",
        4 => "node_vector_rotate_euler_xyz",
        _ => return None,
    })
}

/// `gpu_shader_get_name` of node_fn_boolean_math.cc.
#[must_use]
pub fn boolean_math(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "boolean_math_and",
        1 => "boolean_math_or",
        2 => "boolean_math_not",
        3 => "boolean_math_nand",
        4 => "boolean_math_nor",
        5 => "boolean_math_xnor",
        6 => "boolean_math_xor",
        7 => "boolean_math_imply",
        8 => "boolean_math_nimply",
        _ => return None,
    })
}

/// `gpu_shader_get_name` of node_fn_integer_math.cc.
#[must_use]
pub fn integer_math(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "integer_math_add",
        1 => "integer_math_subtract",
        2 => "integer_math_multiply",
        3 => "integer_math_divide",
        4 => "integer_math_multiply_add",
        5 => "integer_math_power",
        6 => "integer_math_floored_modulo",
        7 => "integer_math_absolute",
        8 => "integer_math_minimum",
        9 => "integer_math_maximum",
        10 => "integer_math_gcd",
        11 => "integer_math_lcm",
        12 => "integer_math_negate",
        13 => "integer_math_sign",
        14 => "integer_math_divide_floor",
        15 => "integer_math_divide_ceil",
        16 => "integer_math_divide_round",
        17 => "integer_math_modulo",
        _ => return None,
    })
}

/// Of node_shader_map_range.cc, for vectors.
#[must_use]
pub fn map_range_vector(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "vector_map_range_linear",
        1 => "vector_map_range_stepped",
        2 => "vector_map_range_smoothstep",
        3 => "vector_map_range_smootherstep",
        _ => return None,
    })
}

/// Of node_shader_map_range.cc, for numbers.
#[must_use]
pub fn map_range(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "map_range_linear",
        1 => "map_range_stepped",
        2 => "map_range_smoothstep",
        3 => "map_range_smootherstep",
        _ => return None,
    })
}

/// Of node_shader_mix.cc, for colors.
#[must_use]
pub fn mix_color(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "node_mix_blend",
        1 => "node_mix_add",
        2 => "node_mix_mult",
        3 => "node_mix_sub",
        4 => "node_mix_screen",
        5 => "node_mix_div_fallback",
        6 => "node_mix_diff",
        7 => "node_mix_dark",
        8 => "node_mix_light",
        9 => "node_mix_overlay",
        10 => "node_mix_dodge",
        11 => "node_mix_burn",
        12 => "node_mix_hue",
        13 => "node_mix_sat",
        14 => "node_mix_val",
        15 => "node_mix_color",
        16 => "node_mix_soft",
        17 => "node_mix_linear",
        18 => "node_mix_exclusion",
        _ => return None,
    })
}

/// Of node_shader_tex_noise.cc, by eight times the type and the dimensions.
#[must_use]
pub fn tex_noise(mode: i32) -> Option<&'static str> {
    Some(match mode {
        1 => "node_noise_tex_multi_fractal_1d",
        2 => "node_noise_tex_multi_fractal_2d",
        3 => "node_noise_tex_multi_fractal_3d",
        4 => "node_noise_tex_multi_fractal_4d",
        9 => "node_noise_tex_fbm_1d",
        10 => "node_noise_tex_fbm_2d",
        11 => "node_noise_tex_fbm_3d",
        12 => "node_noise_tex_fbm_4d",
        17 => "node_noise_tex_hybrid_multi_fractal_1d",
        18 => "node_noise_tex_hybrid_multi_fractal_2d",
        19 => "node_noise_tex_hybrid_multi_fractal_3d",
        20 => "node_noise_tex_hybrid_multi_fractal_4d",
        25 => "node_noise_tex_ridged_multi_fractal_1d",
        26 => "node_noise_tex_ridged_multi_fractal_2d",
        27 => "node_noise_tex_ridged_multi_fractal_3d",
        28 => "node_noise_tex_ridged_multi_fractal_4d",
        33 => "node_noise_tex_hetero_terrain_1d",
        34 => "node_noise_tex_hetero_terrain_2d",
        35 => "node_noise_tex_hetero_terrain_3d",
        36 => "node_noise_tex_hetero_terrain_4d",
        _ => return None,
    })
}

/// Of node_shader_tex_voronoi.cc, by eight times the type and the dimensions.
#[must_use]
pub fn tex_voronoi(mode: i32) -> Option<&'static str> {
    Some(match mode {
        1 => "node_tex_voronoi_f1_1d",
        2 => "node_tex_voronoi_f1_2d",
        3 => "node_tex_voronoi_f1_3d",
        4 => "node_tex_voronoi_f1_4d",
        9 => "node_tex_voronoi_f2_1d",
        10 => "node_tex_voronoi_f2_2d",
        11 => "node_tex_voronoi_f2_3d",
        12 => "node_tex_voronoi_f2_4d",
        17 => "node_tex_voronoi_smooth_f1_1d",
        18 => "node_tex_voronoi_smooth_f1_2d",
        19 => "node_tex_voronoi_smooth_f1_3d",
        20 => "node_tex_voronoi_smooth_f1_4d",
        25 => "node_tex_voronoi_distance_to_edge_1d",
        26 => "node_tex_voronoi_distance_to_edge_2d",
        27 => "node_tex_voronoi_distance_to_edge_3d",
        28 => "node_tex_voronoi_distance_to_edge_4d",
        33 => "node_tex_voronoi_n_sphere_radius_1d",
        34 => "node_tex_voronoi_n_sphere_radius_2d",
        35 => "node_tex_voronoi_n_sphere_radius_3d",
        36 => "node_tex_voronoi_n_sphere_radius_4d",
        _ => return None,
    })
}

/// `FloatMathOperationInfo::shader_name`.
#[must_use]
pub fn math(mode: i32) -> Option<&'static str> {
    Some(match mode {
        0 => "math_add",
        1 => "math_subtract",
        2 => "math_multiply",
        3 => "math_divide",
        4 => "math_sine",
        5 => "math_cosine",
        6 => "math_tangent",
        7 => "math_arcsine",
        8 => "math_arccosine",
        9 => "math_arctangent",
        10 => "math_power",
        11 => "math_logarithm",
        12 => "math_minimum",
        13 => "math_maximum",
        14 => "math_round",
        15 => "math_less_than",
        16 => "math_greater_than",
        17 => "math_modulo",
        18 => "math_absolute",
        19 => "math_arctan2",
        20 => "math_floor",
        21 => "math_ceil",
        22 => "math_fraction",
        23 => "math_sqrt",
        24 => "math_inversesqrt",
        25 => "math_sign",
        26 => "math_exponent",
        27 => "math_radians",
        28 => "math_degrees",
        29 => "math_sinh",
        30 => "math_cosh",
        31 => "math_tanh",
        32 => "math_trunc",
        33 => "math_snap",
        34 => "math_wrap",
        35 => "math_compare",
        36 => "math_multiply_add",
        37 => "math_pingpong",
        38 => "math_smoothmin",
        39 => "math_smoothmax",
        40 => "math_floored_modulo",
        _ => return None,
    })
}
