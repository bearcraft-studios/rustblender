// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench (v5.3.1): the engine of the solid and
// wireframe modes. One file here for each there. Not ported yet: volumes (workbench_volume.cc),
// which need volume data, and the ray traced shadow option.

pub mod workbench_effect_antialiasing;
pub mod workbench_effect_dof;
pub mod workbench_engine;
pub mod workbench_materials;
pub mod workbench_mesh_passes;
pub mod workbench_resources;
pub mod workbench_shader_cache;
pub mod workbench_shader_shared;
pub mod workbench_shadow;
pub mod workbench_state;

pub use workbench_engine::{Instance, ViewportTextures, WorkbenchScene};
pub use workbench_state::{CameraDof, ColorType, DrawInput, SceneDisplay, ViewShading, shading_flag};

/// The shader sources of the draw manager and this engine.
pub const SOURCES: &[(&str, &str)] = &[
    ("draw_shader_shared.wgsl", include_str!("../../intern/shaders/draw_shader_shared.wgsl")),
    ("draw_command_shared.wgsl", include_str!("../../intern/shaders/draw_command_shared.wgsl")),
    ("draw_intersect.wgsl", include_str!("../../intern/shaders/draw_intersect.wgsl")),
    ("draw_visibility.wgsl", include_str!("../../intern/shaders/draw_visibility.wgsl")),
    ("draw_curves_interpolation.wgsl", include_str!("../../intern/shaders/draw_curves_interpolation.wgsl")),
    ("draw_depth_copy.wgsl", include_str!("../../intern/shaders/draw_depth_copy.wgsl")),
    ("draw_line_lib.wgsl", include_str!("../../intern/shaders/draw_line_lib.wgsl")),
    ("draw_pointcloud_lib.wgsl", include_str!("../../intern/shaders/draw_pointcloud_lib.wgsl")),
    ("draw_curves_lib.wgsl", include_str!("../../intern/shaders/draw_curves_lib.wgsl")),
    ("draw_command_generate.wgsl", include_str!("../../intern/shaders/draw_command_generate.wgsl")),
    ("draw_resource_finalize.wgsl", include_str!("../../intern/shaders/draw_resource_finalize.wgsl")),
    ("workbench_common.wgsl", include_str!("shaders/workbench_common.wgsl")),
    ("workbench_world_light.wgsl", include_str!("shaders/workbench_world_light.wgsl")),
    ("workbench_prepass.wgsl", include_str!("shaders/workbench_prepass.wgsl")),
    ("workbench_composite.wgsl", include_str!("shaders/workbench_composite.wgsl")),
    ("workbench_effects.wgsl", include_str!("shaders/workbench_effects.wgsl")),
    ("workbench_effect_smaa.wgsl", include_str!("shaders/workbench_effect_smaa.wgsl")),
    ("workbench_shadow.wgsl", include_str!("shaders/workbench_shadow.wgsl")),
    ("workbench_shadow_visibility.wgsl", include_str!("shaders/workbench_shadow_visibility.wgsl")),
    ("workbench_fx_dof.wgsl", include_str!("shaders/workbench_fx_dof.wgsl")),
];
