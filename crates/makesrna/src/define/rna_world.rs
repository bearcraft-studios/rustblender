// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_world.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static world_probe_resolution_items: &[EnumPropertyItem] = &[
    item(LIGHT_PROBE_RESOLUTION_128, "128", 0, "128", ""),
    item(LIGHT_PROBE_RESOLUTION_256, "256", 0, "256", ""),
    item(LIGHT_PROBE_RESOLUTION_512, "512", 0, "512", ""),
    item(LIGHT_PROBE_RESOLUTION_1024, "1024", 0, "1024", ""),
    item(LIGHT_PROBE_RESOLUTION_2048, "2048", 0, "2048", ""),
    item(LIGHT_PROBE_RESOLUTION_4096, "4096", 0, "4096", ""),
];

fn rna_def_lighting(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WorldLighting", None);
    brna.def_struct_sdna(srna, "World");
    brna.def_struct_nested(srna, "World");
    brna.def_struct_ui_text(srna, "Lighting", "Lighting for a World data-block");
    prop = brna.def_property(srna, "ao_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("aoenergy"));
    brna.def_property_range(prop, 0.0, f64::from(i32::MAX));
    brna.def_property_ui_range(prop, 0.0, 1.0, 0.1, 2);
    brna.def_property_ui_text(prop, "Factor", "Factor for ambient occlusion blending");
    brna.def_property_update(prop, 0, Some("rna_World_update"));
    prop = brna.def_property(srna, "distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("aodist"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Distance", "Length of rays, defines how far away other faces give occlusion effect");
    brna.def_property_update(prop, 0, Some("rna_World_update"));
}

fn rna_def_world_mist(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static falloff_items: &[EnumPropertyItem] = &[
        item(WO_MIST_QUADRATIC, "QUADRATIC", 0, "Quadratic", "Use quadratic progression"),
        item(WO_MIST_LINEAR, "LINEAR", 0, "Linear", "Use linear progression"),
        item(WO_MIST_INVERSE_QUADRATIC, "INVERSE_QUADRATIC", 0, "Inverse Quadratic", "Use inverse quadratic progression"),
    ];
    srna = brna.def_struct("WorldMistSettings", None);
    brna.def_struct_sdna(srna, "World");
    brna.def_struct_nested(srna, "World");
    brna.def_struct_ui_text(srna, "World Mist", "Mist settings for a World data-block");
    prop = brna.def_property(srna, "use_mist", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("mode"), WO_MIST as i64);
    brna.def_property_ui_text(prop, "Use Mist", "Occlude objects with the environment color as they are further away");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("misi"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Minimum", "Overall minimum intensity of the mist effect");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "start", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("miststa"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10000.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Start", "Starting distance of the mist, measured from the camera");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "depth", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("mistdist"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10000.0, 10.0, 2);
    brna.def_property_ui_text(prop, "Depth", "Distance over which the mist effect fades in");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "height", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("misthi"));
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_text(prop, "Height", "Control how much mist density decreases with height");
    brna.def_property_update(prop, 0, Some("rna_World_update"));
    prop = brna.def_property(srna, "falloff", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mistype"));
    brna.def_property_enum_items(prop, falloff_items);
    brna.def_property_ui_text(prop, "Falloff", "Type of transition used to fade mist");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
}

pub fn def_world(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static default_world_color: &[f32] = &[0.05, 0.05, 0.05];
    srna = brna.def_struct("World", Some("ID"));
    brna.def_struct_ui_text(srna, "World", "World data-block describing the environment and ambient lighting of a scene");
    brna.def_struct_ui_icon(srna, ICON_WORLD_DATA);
    rna_def_animdata_common(brna, srna);
    prop = brna.def_property(srna, "use_eevee_finite_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), WO_USE_EEVEE_FINITE_VOLUME as i64);
    brna.def_property_ui_text(prop, "Finite Volume", "The world's volume used to be rendered by EEVEE Legacy. Conversion is needed for it to render properly.");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("horr"));
    brna.def_property_array(prop, 3);
    brna.def_property_float_array_default(prop, default_world_color);
    brna.def_property_ui_text(prop, "Color", "Color of the background");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "light_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "WorldLighting");
    brna.def_property_pointer_funcs(prop, Some("rna_World_lighting_get"), None, None, None);
    brna.def_property_ui_text(prop, "Lighting", "World lighting settings");
    prop = brna.def_property(srna, "mist_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "WorldMistSettings");
    brna.def_property_pointer_funcs(prop, Some("rna_World_mist_get"), None, None, None);
    brna.def_property_ui_text(prop, "Mist", "World mist settings");
    prop = brna.def_property(srna, "node_tree", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("nodetree"));
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Node Tree", "Node tree for node based worlds");
    prop = brna.def_property(srna, "use_nodes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("use_nodes"), 1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_ui_text(prop, "Use Nodes", "Use shader nodes to render the world");
    brna.def_property_boolean_funcs(prop, Some("rna_World_use_nodes_get"), Some("rna_World_use_nodes_set"));
    brna.def_property_deprecated(prop, "Unused but kept for compatibility reasons. Setting the property has no effect, and getting it always returns True.", 500, 600);
    prop = brna.def_property(srna, "lightgroup", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_World_lightgroup_get"), Some("rna_World_lightgroup_length"), Some("rna_World_lightgroup_set"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Lightgroup", "Lightgroup that the world belongs to");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "probe_resolution", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("probe_resolution"));
    brna.def_property_enum_items(prop, world_probe_resolution_items);
    brna.def_property_ui_text(prop, "Resolution", "Resolution when baked to a texture");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "sun_threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(prop, "Sun Threshold", "If non-zero, the maximum value for world contribution that will be recorded inside the world light probe. The excess contribution is converted to a sun light. This reduces the light bleeding caused by very bright light sources.");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "sun_angle", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, 3.1415927);
    brna.def_property_ui_text(prop, "Sun Angle", "Angular diameter of the Sun as seen from the Earth");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "use_sun_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), WO_USE_SUN_SHADOW as i64);
    brna.def_property_ui_text(prop, "Use Shadow", "Enable sun shadow casting");
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "sun_shadow_maximum_resolution", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0001, 0.02, 0.05, 4);
    brna.def_property_ui_text(prop, "Shadows Resolution Limit", "Maximum size of a shadow map pixel. Higher values use less memory at the cost of shadow quality.");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "sun_shadow_filter_radius", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 5.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Shadow Filter Radius", "Blur shadow aliasing using Percentage Closer Filtering");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "use_sun_shadow_jitter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), WO_USE_SUN_SHADOW_JITTER as i64);
    brna.def_property_ui_text(prop, "Shadow Jitter", "Enable jittered soft shadows to increase shadow precision (disabled in viewport unless enabled in the render settings). Has a high performance impact.");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    prop = brna.def_property(srna, "sun_shadow_jitter_overblur", PROP_FLOAT, PROP_PERCENTAGE);
    brna.def_property_range(prop, 0.0, 100.0);
    brna.def_property_ui_range(prop, 0.0, 20.0, 10.0, 0);
    brna.def_property_ui_text(prop, "Shadow Jitter Overblur", "Apply shadow tracing to each jittered sample to reduce under-sampling artifacts");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, 0, Some("rna_World_draw_update"));
    rna_def_lighting(brna);
    rna_def_world_mist(brna);
}
