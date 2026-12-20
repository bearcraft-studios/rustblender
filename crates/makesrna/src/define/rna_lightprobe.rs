// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_lightprobe.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static parallax_type_items: &[EnumPropertyItem] = &[
    item(LIGHTPROBE_SHAPE_ELLIPSOID, "ELIPSOID", ICON_NONE, "Sphere", ""),
    item(LIGHTPROBE_SHAPE_BOX, "BOX", ICON_NONE, "Box", ""),
];

pub(crate) static lightprobe_type_items: &[EnumPropertyItem] = &[
    item(LIGHTPROBE_TYPE_SPHERE, "SPHERE", ICON_LIGHTPROBE_SPHERE, "Sphere", "Light probe that captures precise lighting from all directions at a single point in space"),
    item(LIGHTPROBE_TYPE_PLANE, "PLANE", ICON_LIGHTPROBE_PLANE, "Plane", "Light probe that captures incoming light from a single direction on a plane"),
    item(LIGHTPROBE_TYPE_VOLUME, "VOLUME", ICON_LIGHTPROBE_VOLUME, "Volume", "Light probe that captures low frequency lighting inside a volume"),
];

fn rna_def_lightprobe(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LightProbe", Some("ID"));
    brna.def_struct_refine_func(srna, Some("rna_LightProbe_refine"));
    brna.def_struct_ui_text(srna, "LightProbe", "Light Probe data-block for lighting capture objects");
    brna.def_struct_ui_icon(srna, ICON_OUTLINER_DATA_LIGHTPROBE);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, lightprobe_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of light probe");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "clip_start", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("clipsta"));
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Clip Start", "Probe clip start, below which objects will not appear in reflections");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "show_clip", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIGHTPROBE_FLAG_SHOW_CLIP_DIST as i64);
    brna.def_property_ui_text(prop, "Clipping", "Show the clipping distances in the 3D view");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "show_influence", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIGHTPROBE_FLAG_SHOW_INFLUENCE as i64);
    brna.def_property_ui_text(prop, "Influence", "Show the influence volume in the 3D view");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "influence_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("distinf"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Influence Distance", "Influence distance of the probe");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "visibility_buffer_bias", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("vis_bias"));
    brna.def_property_range(prop, 0.001, 9999.0);
    brna.def_property_ui_range(prop, 0.001, 5.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Visibility Bias", "Bias for reducing self shadowing (Deprecated)");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "visibility_bleed_bias", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("vis_bleedbias"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Visibility Bleed Bias", "Bias for reducing light-bleed on variance shadow maps (Deprecated)");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "visibility_blur", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("vis_blur"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Visibility Blur", "Filter size of the visibility blur (Deprecated)");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "visibility_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_pointer_sdna(prop, None, Some("visibility_grp"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Visibility Collection", "Restrict objects visible for this probe (Deprecated)");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "invert_visibility_collection", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIGHTPROBE_FLAG_INVERT_GROUP as i64);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Invert Collection", "Invert visibility collection (Deprecated)");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "show_data", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIGHTPROBE_FLAG_SHOW_DATA as i64);
    brna.def_property_ui_icon(prop, ICON_HIDE_ON, 1);
    brna.def_property_ui_text(prop, "Display Data (Deprecated)", "Deprecated, use use_data_display instead");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "use_data_display", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIGHTPROBE_FLAG_SHOW_DATA as i64);
    brna.def_property_ui_text(prop, "Display Data", "Display sampled data in the viewport to debug captured light");
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "data_display_size", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("data_display_size"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.01, 1.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Display Data Size", "Viewport display size of the sampled data");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    rna_def_animdata_common(brna, srna);
}

fn rna_def_lightprobe_plane(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LightProbePlane", Some("LightProbe"));
    brna.def_struct_sdna(srna, "LightProbe");
    brna.def_struct_ui_text(srna, "Planar Probe", "Light probe that captures incoming light from a single direction on a plane");
    brna.def_struct_ui_icon(srna, ICON_LIGHTPROBE_PLANE);
    prop = brna.def_property(srna, "parallax_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("distpar"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Parallax Radius", "Amount of parallax to use for reflections on Blended materials or Shader To RGB evaluation");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
}

fn rna_def_lightprobe_sphere(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LightProbeSphere", Some("LightProbe"));
    brna.def_struct_sdna(srna, "LightProbe");
    brna.def_struct_ui_text(srna, "Spherical Probe", "Light probe that captures precise lighting from all directions at a single point in space");
    brna.def_struct_ui_icon(srna, ICON_LIGHTPROBE_SPHERE);
    prop = brna.def_property(srna, "influence_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("attenuation_type"));
    brna.def_property_enum_items(prop, parallax_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of influence volume");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "falloff", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Falloff", "Control how fast the probe influence decreases");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "clip_end", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("clipend"));
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 3);
    brna.def_property_ui_text(prop, "Clip End", "Probe clip end, beyond which objects will not appear in reflections");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "use_custom_parallax", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIGHTPROBE_FLAG_CUSTOM_PARALLAX as i64);
    brna.def_property_ui_text(prop, "Use Custom Parallax", "Enable custom settings for the parallax correction volume");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "show_parallax", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIGHTPROBE_FLAG_SHOW_PARALLAX as i64);
    brna.def_property_ui_text(prop, "Parallax", "Show the parallax correction volume in the 3D view");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "parallax_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, parallax_type_items);
    brna.def_property_ui_text(prop, "Type", "Type of parallax volume");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "parallax_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("distpar"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Parallax Radius", "Lowest corner of the parallax bounding box");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
}

fn rna_def_lightprobe_volume(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LightProbeVolume", Some("LightProbe"));
    brna.def_struct_sdna(srna, "LightProbe");
    brna.def_struct_ui_text(srna, "Volume Probe", "Light probe that captures low frequency lighting inside a volume");
    brna.def_struct_ui_icon(srna, ICON_LIGHTPROBE_VOLUME);
    prop = brna.def_property(srna, "intensity", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("intensity"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 3.0, 1.0, 3);
    brna.def_property_ui_text(prop, "Intensity", "Modify the intensity of the lighting captured by this probe");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "resolution_x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("grid_resolution_x"));
    brna.def_property_range(prop, 1.0, 256.0);
    brna.def_property_ui_text(prop, "Resolution X", "Number of samples along the x axis of the volume");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "resolution_y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("grid_resolution_y"));
    brna.def_property_range(prop, 1.0, 256.0);
    brna.def_property_ui_text(prop, "Resolution Y", "Number of samples along the y axis of the volume");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "resolution_z", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("grid_resolution_z"));
    brna.def_property_range(prop, 1.0, 256.0);
    brna.def_property_ui_text(prop, "Resolution Z", "Number of samples along the z axis of the volume");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "capture_distance", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("clipend"));
    brna.def_property_range(prop, 1e-6, FLT_MAX);
    brna.def_property_ui_range(prop, 0.001, FLT_MAX, 10.0, 1);
    brna.def_property_ui_text(prop, "Capture Distance", "Distance around the probe volume that will be considered during the bake");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "normal_bias", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_normal_bias"));
    brna.def_property_ui_text(prop, "Normal Bias", "Offset sampling of the irradiance grid in the surface normal direction to reduce light bleeding");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "view_bias", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_view_bias"));
    brna.def_property_ui_text(prop, "View Bias", "Offset sampling of the irradiance grid in the viewing direction to reduce light bleeding");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "facing_bias", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_facing_bias"));
    brna.def_property_ui_text(prop, "Facing Bias", "Smoother irradiance interpolation but introduce light bleeding");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "bake_samples", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("grid_bake_samples"));
    brna.def_property_ui_text(prop, "Bake Samples", "Number of ray directions to evaluate when baking");
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "surface_bias", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_surface_bias"));
    brna.def_property_ui_text(prop, "Surface Offset", "Moves capture points away from surfaces to prevent artifacts");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "escape_bias", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_escape_bias"));
    brna.def_property_ui_text(prop, "Search Distance", "Distance to search for valid capture positions to prevent lighting artifacts");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "surfel_density", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("grid_surfel_density"));
    brna.def_property_range(prop, 1.0, f64::from(i32::MAX));
    brna.def_property_ui_text(prop, "Surfel Resolution", "Number of surfels to spawn in one local unit distance (higher values improve quality)");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "validity_threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_validity_threshold"));
    brna.def_property_ui_text(prop, "Validity Threshold", "Ratio of front-facing surface hits under which a grid sample will not be considered for lighting");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "dilation_threshold", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_dilation_threshold"));
    brna.def_property_ui_text(prop, "Dilation Threshold", "Ratio of front-facing surface hits under which a grid sample will reuse neighbors grid sample lighting");
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "dilation_radius", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("grid_dilation_radius"));
    brna.def_property_ui_text(prop, "Dilation Radius", "Radius in grid sample to search valid grid samples to copy into invalid grid samples");
    brna.def_property_range(prop, 1.0, 5.0);
    brna.def_property_ui_range(prop, 1.0, 5.0, 1.0, 2);
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "capture_world", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("grid_flag"), LIGHTPROBE_GRID_CAPTURE_WORLD as i64);
    brna.def_property_ui_text(prop, "Capture World", "Bake incoming light from the world instead of just the visibility for more accurate lighting, but lose correct blending to surrounding irradiance volumes");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "capture_indirect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("grid_flag"), LIGHTPROBE_GRID_CAPTURE_INDIRECT as i64);
    brna.def_property_ui_text(prop, "Capture Indirect", "Bake light bounces from light sources for more accurate lighting");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "capture_emission", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("grid_flag"), LIGHTPROBE_GRID_CAPTURE_EMISSION as i64);
    brna.def_property_ui_text(prop, "Capture Emission", "Bake emissive surfaces for more accurate lighting");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, None);
    prop = brna.def_property(srna, "clamp_direct", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("grid_clamp_direct"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, 2);
    brna.def_property_ui_text(prop, "Clamp Direct", "Clamp the direct lighting intensity to reduce noise (0 to disable)");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
    prop = brna.def_property(srna, "clamp_indirect", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("grid_clamp_indirect"));
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, 2);
    brna.def_property_ui_text(prop, "Clamp Indirect", "Clamp the indirect lighting intensity to reduce noise (0 to disable)");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING, Some("rna_LightProbe_recalc"));
}

pub fn def_lightprobe(brna: &mut BlenderRna) {
    rna_def_lightprobe(brna);
    rna_def_lightprobe_plane(brna);
    rna_def_lightprobe_sphere(brna);
    rna_def_lightprobe_volume(brna);
}
