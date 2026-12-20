// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_light.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_light_api(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId = brna.def_function(srna, "area", Some("rna_Light_area"));
    brna.def_function_ui_description(func, "Compute light area based on type and shape. The normalize option divides light intensity by this area");
    let mut parm: PropId = brna.def_property(func, "matrix_world", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(parm, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(parm, "", "Object to world space transformation matrix");
    parm = brna.def_property(func, "area", PROP_FLOAT, PROP_NONE);
    brna.def_function_return(func, parm);
}

fn rna_def_light(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static default_color: &[f32] = &[1.0, 1.0, 1.0, 1.0];
    srna = brna.def_struct("Light", Some("ID"));
    brna.def_struct_sdna(srna, "Light");
    brna.def_struct_refine_func(srna, Some("rna_Light_refine"));
    brna.def_struct_ui_text(srna, "Light", "Light data-block for lighting a scene");
    brna.def_struct_translation_context(srna, Some("Light"));
    brna.def_struct_ui_icon(srna, ICON_LIGHT_DATA);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_light_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of light");
    brna.def_property_translation_context(prop, Some("Light"));
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_temperature", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_USE_TEMPERATURE as i64);
    brna.def_property_ui_text(prop, "Use Temperature", "Use blackbody temperature to define a natural light color");
    brna.def_property_translation_context(prop, Some("Light"));
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("r"));
    brna.def_property_array(prop, 3);
    brna.def_property_float_array_default(prop, default_color);
    brna.def_property_ui_text(prop, "Color", "Light color");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "temperature", PROP_FLOAT, PROP_COLOR_TEMPERATURE);
    brna.def_property_float_sdna(prop, None, Some("temperature"));
    brna.def_property_range(prop, 800.0, 20000.0);
    brna.def_property_ui_range(prop, 800.0, 20000.0, 400.0, 1);
    brna.def_property_ui_text(prop, "Temperature", "Light color temperature in Kelvin");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    brna.define_lib_overridable(false);
    prop = brna.def_property(srna, "temperature_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_Light_temperature_color_get"), None, None);
    brna.def_property_ui_text(prop, "Temperature Color", "Color from Temperature");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "specular_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("spec_fac"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 2);
    brna.def_property_ui_text(prop, "Specular Factor", "Specular reflection multiplier");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "diffuse_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("diff_fac"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 2);
    brna.def_property_ui_text(prop, "Diffuse Factor", "Diffuse reflection multiplier");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "transmission_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("transmission_fac"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 2);
    brna.def_property_ui_text(prop, "Transmission Factor", "Transmission light multiplier");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "volume_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("volume_fac"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.01, 2);
    brna.def_property_ui_text(prop, "Volume Factor", "Volume light multiplier");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "use_custom_distance", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_CUSTOM_ATTENUATION as i64);
    brna.def_property_ui_text(prop, "Custom Attenuation", "Use custom attenuation distance instead of global light threshold");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "cutoff_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("att_dist"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.01, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Cutoff Distance", "Distance at which the light influence will be set to 0");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "use_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_SHADOW as i64);
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "exposure", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_default(prop, 0.0);
    brna.def_property_range(prop, -32.0, 32.0);
    brna.def_property_ui_range(prop, -10.0, 10.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Exposure", "Scales the power of the light exponentially, multiplying the intensity by 2^exposure");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "normalize", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("mode"), LA_UNNORMALIZED as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Normalize", "Normalize intensity by light area, for consistent total light output regardless of size and shape");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    brna.define_lib_overridable(false);
    prop = brna.def_property(srna, "node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("nodetree"));
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Node Tree", "Node tree for node based lights");
    prop = brna.def_property(srna, "use_nodes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_nodes"), 1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Use Nodes", "Use shader nodes to render the light");
    brna.def_property_boolean_funcs(prop, Some("rna_Light_use_nodes_get"), Some("rna_Light_use_nodes_set"));
    brna.def_property_deprecated(prop, "Unused but kept for compatibility reasons. Setting the property has no effect, and getting it always returns True.", 501, 600);
    rna_def_animdata_common(brna, srna);
    rna_def_light_api(brna, srna);
}

fn rna_def_light_energy(brna: &mut BlenderRna, srna: StructId, light_type: i32) {
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    match light_type {
        LA_SUN => {
            prop = brna.def_property(srna, "energy", PROP_FLOAT, PROP_NONE);
            brna.def_property_ui_range(prop, 0.0, 10.0, 1.0, 3);
            brna.def_property_ui_text(prop, "Strength", "Sunlight strength in watts per meter squared (W/m²)");
            brna.def_property_translation_context(prop, Some("Light"));
            brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
        }
        LA_SPOT => {
            prop = brna.def_property(srna, "energy", PROP_FLOAT, PROP_NONE);
            brna.def_property_ui_range(prop, 0.0, 1000000.0, 10.0, 3);
            brna.def_property_ui_text(prop, "Power", "The energy this light would emit over its entire area if it wasn't limited by the spot angle, in units of radiant power (W)");
            brna.def_property_translation_context(prop, Some("Light"));
            brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
        }
        _ => {
            prop = brna.def_property(srna, "energy", PROP_FLOAT, PROP_NONE);
            brna.def_property_ui_range(prop, 0.0, 1000000.0, 10.0, 3);
            brna.def_property_ui_text(prop, "Power", "Light energy emitted over the entire area of the light in all directions, in units of radiant power (W)");
            brna.def_property_translation_context(prop, Some("Light"));
            brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
        }
    }
    brna.define_lib_overridable(false);
}

fn rna_def_light_shadow(brna: &mut BlenderRna, srna: StructId, sun: bool) {
    let mut prop: PropId;
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "shadow_buffer_clip_start", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("clipsta"));
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Shadow Buffer Clip Start", "Shadow map clip start, below which objects will not generate shadows");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "shadow_soft_size", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("radius"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Shadow Soft Size", "Light size for ray shadow sampling (Raytraced shadows)");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "shadow_filter_radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Shadow Filter Radius", "Blur shadow aliasing using Percentage Closer Filtering");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "shadow_maximum_resolution", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 0.02, 0.05, 4);
    brna.def_property_ui_text(prop, "Shadows Resolution Limit", "Minimum size of a shadow map pixel. Higher values use less memory at the cost of shadow quality.");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "use_shadow_jitter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_SHADOW_JITTER as i64);
    brna.def_property_ui_text(prop, "Shadow Jitter", "Enable jittered soft shadows to increase shadow precision (disabled in viewport unless enabled in the render settings). Has a high performance impact.");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    prop = brna.def_property(srna, "shadow_jitter_overblur", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 20.0, 10.0, 0);
    brna.def_property_ui_text(prop, "Shadow Jitter Overblur", "Apply shadow tracing to each jittered sample to reduce under-sampling artifacts");
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    if sun {
        prop = brna.def_property(srna, "shadow_cascade_max_distance", PROP_FLOAT, PROP_DISTANCE);
        brna.def_property_float_sdna(prop, None, Some("cascade_max_dist"));
        brna.def_property_range(prop, 0.0, FLT_MAX);
        brna.def_property_ui_text(prop, "Cascade Max Distance", "End distance of the cascaded shadow map (only in perspective view)");
        brna.def_property_update(prop, 0, Some("rna_Light_update"));
        prop = brna.def_property(srna, "shadow_cascade_count", PROP_INT, PROP_NONE);
        brna.def_property_int_sdna(prop, None, Some("cascade_count"));
        brna.def_property_range(prop, 1.0, 4.0);
        brna.def_property_ui_text(prop, "Cascade Count", "Number of texture used by the cascaded shadow map");
        brna.def_property_update(prop, 0, Some("rna_Light_update"));
        prop = brna.def_property(srna, "shadow_cascade_exponent", PROP_FLOAT, PROP_FACTOR);
        brna.def_property_float_sdna(prop, None, Some("cascade_exponent"));
        brna.def_property_range(prop, 0.0, 1.0);
        brna.def_property_ui_text(prop, "Exponential Distribution", "Higher value increase resolution towards the viewpoint");
        brna.def_property_update(prop, 0, Some("rna_Light_update"));
        prop = brna.def_property(srna, "shadow_cascade_fade", PROP_FLOAT, PROP_FACTOR);
        brna.def_property_float_sdna(prop, None, Some("cascade_fade"));
        brna.def_property_range(prop, 0.0, 1.0);
        brna.def_property_ui_text(prop, "Cascade Fade", "How smooth is the transition between each cascade");
        brna.def_property_update(prop, 0, Some("rna_Light_update"));
    } else {
        prop = brna.def_property(srna, "use_absolute_resolution", PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_SHAD_RES_ABSOLUTE as i64);
        brna.def_property_ui_text(prop, "Absolute Resolution Limit", "Limit the resolution at 1 unit from the light origin instead of relative to the shadowed pixel");
        brna.def_property_update(prop, 0, Some("rna_Light_update"));
    }
    brna.define_lib_overridable(false);
}

fn rna_def_point_light(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("PointLight", Some("Light"));
    brna.def_struct_sdna(srna, "Light");
    brna.def_struct_ui_text(srna, "Point Light", "Omnidirectional point Light");
    brna.def_struct_ui_icon(srna, ICON_LIGHT_POINT);
    let mut prop: PropId;
    prop = brna.def_property(srna, "use_soft_falloff", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_USE_SOFT_FALLOFF as i64);
    brna.def_property_ui_text(prop, "Soft Falloff", "Apply falloff to avoid sharp edges when the light geometry intersects with other objects");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    rna_def_light_energy(brna, srna, LA_LOCAL);
    rna_def_light_shadow(brna, srna, false);
}

fn rna_def_area_light(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_areashape_items: &[EnumPropertyItem] = &[
        item(LA_AREA_SQUARE, "SQUARE", 0, "Square", ""),
        item(LA_AREA_RECT, "RECTANGLE", 0, "Rectangle", ""),
        item(LA_AREA_DISK, "DISK", 0, "Disk", ""),
        item(LA_AREA_ELLIPSE, "ELLIPSE", 0, "Ellipse", ""),
    ];
    srna = brna.def_struct("AreaLight", Some("Light"));
    brna.def_struct_sdna(srna, "Light");
    brna.def_struct_ui_text(srna, "Area Light", "Directional area Light");
    brna.def_struct_ui_icon(srna, ICON_LIGHT_AREA);
    rna_def_light_energy(brna, srna, LA_AREA);
    rna_def_light_shadow(brna, srna, false);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "shape", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("area_shape"));
    brna.def_property_enum_items(prop, prop_areashape_items);
    brna.def_property_ui_text(prop, "Shape", "Shape of the area Light");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "size", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("area_size"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Size", "Size of the area of the area light, X direction size for rectangle shapes");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "size_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("area_sizey"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Size Y", "Size of the area of the area light in the Y direction for rectangle shapes");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "spread", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("area_spread"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_text(prop, "Spread", "How widely the emitted light fans out, as in the case of a gridded softbox");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_spot_light(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SpotLight", Some("Light"));
    brna.def_struct_sdna(srna, "Light");
    brna.def_struct_ui_text(srna, "Spot Light", "Directional cone Light");
    brna.def_struct_ui_icon(srna, ICON_LIGHT_SPOT);
    rna_def_light_energy(brna, srna, LA_SPOT);
    rna_def_light_shadow(brna, srna, false);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "use_square", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_SQUARE as i64);
    brna.def_property_ui_text(prop, "Square", "Cast a square spot light shape");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "spot_blend", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("spotblend"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Spot Blend", "The softness of the spotlight edge");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "spot_size", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("spotsize"));
    brna.def_property_range(prop, 0.017453292, 3.1415927);
    brna.def_property_ui_text(prop, "Beam Angle", "Angular diameter of the spotlight beam");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "show_cone", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_SHOW_CONE as i64);
    brna.def_property_ui_text(prop, "Show Cone", "Display transparent cone in 3D view to visualize which objects are contained in it");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    prop = brna.def_property(srna, "use_soft_falloff", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), LA_USE_SOFT_FALLOFF as i64);
    brna.def_property_ui_text(prop, "Soft Falloff", "Apply falloff to avoid sharp edges when the light geometry intersects with other objects");
    brna.def_property_update(prop, 0, Some("rna_Light_draw_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_sun_light(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("SunLight", Some("Light"));
    brna.def_struct_sdna(srna, "Light");
    brna.def_struct_ui_text(srna, "Sun Light", "Constant direction parallel ray Light");
    brna.def_struct_ui_icon(srna, ICON_LIGHT_SUN);
    prop = brna.def_property(srna, "angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("sun_angle"));
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_text(prop, "Angle", "Angular diameter of the Sun as seen from the Earth");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_Light_update"));
    rna_def_light_energy(brna, srna, LA_SUN);
    rna_def_light_shadow(brna, srna, true);
}

pub fn def_light(brna: &mut BlenderRna) {
    rna_def_light(brna);
    rna_def_point_light(brna);
    rna_def_area_light(brna);
    rna_def_spot_light(brna);
    rna_def_sun_light(brna);
}

// By hand (tools/by_hand).

/// The program has the list of object_add.cc, with icons, not the one of rna_light.cc that only its
/// build uses.
pub static rna_enum_light_type_items: &[EnumPropertyItem] = &[
    item(LA_LOCAL, "POINT", ICON_LIGHT_POINT, "Point", "Omnidirectional point light source"),
    item(LA_SUN, "SUN", ICON_LIGHT_SUN, "Sun", "Constant direction parallel ray light source"),
    item(LA_SPOT, "SPOT", ICON_LIGHT_SPOT, "Spot", "Directional cone light source"),
    item(LA_AREA, "AREA", ICON_LIGHT_AREA, "Area", "Directional area light source"),
];
