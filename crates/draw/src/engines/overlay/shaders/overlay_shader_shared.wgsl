// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_shader_shared.hh (v5.3.1). The structs
// are those of overlay_shader_shared.rs, field for field.

struct ThemeColors {
    wire: vec4<f32>,
    wire_edit: vec4<f32>,
    active_object: vec4<f32>,
    object_select: vec4<f32>,
    library_select: vec4<f32>,
    library: vec4<f32>,
    transform: vec4<f32>,
    light: vec4<f32>,
    speaker: vec4<f32>,
    camera: vec4<f32>,
    camera_path: vec4<f32>,
    empty: vec4<f32>,
    vert: vec4<f32>,
    vert_select: vec4<f32>,
    vert_unreferenced: vec4<f32>,
    vert_missing_data: vec4<f32>,
    edit_mesh_active: vec4<f32>,
    edge_select: vec4<f32>,
    edge_mode_select: vec4<f32>,
    edge_seam: vec4<f32>,
    edge_sharp: vec4<f32>,
    edge_crease: vec4<f32>,
    edge_bweight: vec4<f32>,
    edge_face_select: vec4<f32>,
    edge_freestyle: vec4<f32>,
    face: vec4<f32>,
    face_select: vec4<f32>,
    face_mode_select: vec4<f32>,
    face_retopology: vec4<f32>,
    face_freestyle: vec4<f32>,
    gpencil_wire_edit: vec4<f32>,
    gpencil_vertex: vec4<f32>,
    gpencil_vertex_select: vec4<f32>,
    normal: vec4<f32>,
    vnormal: vec4<f32>,
    lnormal: vec4<f32>,
    facedot: vec4<f32>,
    skinroot: vec4<f32>,
    deselect: vec4<f32>,
    outline: vec4<f32>,
    light_no_alpha: vec4<f32>,
    background: vec4<f32>,
    background_gradient: vec4<f32>,
    checker_primary: vec4<f32>,
    checker_secondary: vec4<f32>,
    clipping_border: vec4<f32>,
    edit_mesh_middle: vec4<f32>,
    handle_free: vec4<f32>,
    handle_auto: vec4<f32>,
    handle_vect: vec4<f32>,
    handle_align: vec4<f32>,
    handle_autoclamp: vec4<f32>,
    handle_sel_free: vec4<f32>,
    handle_sel_auto: vec4<f32>,
    handle_sel_vect: vec4<f32>,
    handle_sel_align: vec4<f32>,
    handle_sel_autoclamp: vec4<f32>,
    nurb_uline: vec4<f32>,
    nurb_vline: vec4<f32>,
    nurb_sel_uline: vec4<f32>,
    nurb_sel_vline: vec4<f32>,
    bone_pose: vec4<f32>,
    bone_pose_active: vec4<f32>,
    bone_pose_active_unsel: vec4<f32>,
    bone_pose_constraint: vec4<f32>,
    bone_pose_ik: vec4<f32>,
    bone_pose_spline_ik: vec4<f32>,
    bone_pose_no_target: vec4<f32>,
    bone_solid: vec4<f32>,
    bone_locked: vec4<f32>,
    bone_active: vec4<f32>,
    bone_active_unsel: vec4<f32>,
    bone_select: vec4<f32>,
    bone_ik_line: vec4<f32>,
    bone_ik_line_no_target: vec4<f32>,
    bone_ik_line_spline: vec4<f32>,
    text: vec4<f32>,
    text_hi: vec4<f32>,
    bundle_solid: vec4<f32>,
    mball_radius: vec4<f32>,
    mball_radius_select: vec4<f32>,
    mball_stiffness: vec4<f32>,
    mball_stiffness_select: vec4<f32>,
    current_frame: vec4<f32>,
    before_frame: vec4<f32>,
    after_frame: vec4<f32>,
    grid: vec4<f32>,
    grid_emphasis: vec4<f32>,
    grid_axis_x: vec4<f32>,
    grid_axis_y: vec4<f32>,
    grid_axis_z: vec4<f32>,
    face_back: vec4<f32>,
    face_front: vec4<f32>,
    uv_shadow: vec4<f32>,
}

struct ThemeSizes {
    pixel: f32,
    object_center: f32,
    light_center: f32,
    light_circle: f32,
    light_circle_shadow: f32,
    vert: f32,
    edge: f32,
    face_dot: f32,
    checker: f32,
    vertex_gpencil: f32,
    _pad1: f32,
    _pad2: f32,
}

struct UniformData {
    colors: ThemeColors,
    sizes: ThemeSizes,
    size_viewport: vec2<f32>,
    size_viewport_inv: vec2<f32>,
    fresnel_mix_edit: f32,
    pixel_fac: f32,
    backface_culling: u32,
    _pad1: f32,
}

struct ExtraInstanceData {
    color_: vec4<f32>,
    object_to_world: mat4x4<f32>,
}

struct VertexData {
    pos_: vec4<f32>,
    color_: vec4<f32>,
}

// Where a vertex of a shape goes, besides its place (`VertexClass`).
const VCLASS_LIGHT_AREA_SHAPE = 1u << 0u;
const VCLASS_LIGHT_SPOT_SHAPE = 1u << 1u;
const VCLASS_LIGHT_SPOT_BLEND = 1u << 2u;
const VCLASS_LIGHT_SPOT_CONE = 1u << 3u;
const VCLASS_LIGHT_DIST = 1u << 4u;
const VCLASS_CAMERA_FRAME = 1u << 5u;
const VCLASS_CAMERA_DIST = 1u << 6u;
const VCLASS_CAMERA_VOLUME = 1u << 7u;
const VCLASS_SCREENSPACE = 1u << 8u;
const VCLASS_SCREENALIGNED = 1u << 9u;
const VCLASS_EMPTY_SCALED = 1u << 10u;
const VCLASS_EMPTY_AXES = 1u << 11u;
const VCLASS_EMPTY_AXES_NAME = 1u << 12u;
const VCLASS_EMPTY_AXES_SHADOW = 1u << 13u;
const VCLASS_EMPTY_SIZE = 1u << 14u;
