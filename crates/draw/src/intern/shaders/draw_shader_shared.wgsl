// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_shader_shared.hh and draw_command_shared.hh
// (v5.3.1). The Rust side of these structs is in ../draw_shader_shared.rs.
#include "gpu_shader_compat.wgsl"

const DRW_VIEW_MAX: u32 = 64u;

struct ViewMatrices {
    viewmat: mat4x4<f32>,
    viewinv: mat4x4<f32>,
    winmat: mat4x4<f32>,
    wininv: mat4x4<f32>,
};

struct ViewCullingData {
    // Corners, planes (left, bottom, far, top, near, right) and bounding sphere, world space.
    frustum_corners: array<vec4<f32>, 8>,
    frustum_planes: array<vec4<f32>, 6>,
    bound_sphere: vec4<f32>,
};

struct ObjectMatrices {
    model: mat4x4<f32>,
    model_inverse: mat4x4<f32>,
};

const OBJECT_SELECTED: u32 = 1u << 0u;
const OBJECT_FROM_DUPLI: u32 = 1u << 1u;
const OBJECT_FROM_SET: u32 = 1u << 2u;
const OBJECT_ACTIVE: u32 = 1u << 3u;
const OBJECT_NEGATIVE_SCALE: u32 = 1u << 4u;
const OBJECT_HOLDOUT: u32 = 1u << 5u;
const OBJECT_ACTIVE_EDIT_MODE: u32 = 1u << 6u;

struct ObjectInfos {
    orco_add: vec3<f32>,
    object_attrs_offset: u32,
    orco_mul: vec3<f32>,
    object_attrs_len: u32,
    ob_color: vec4<f32>,
    index: u32,
    light_and_shadow_set_membership: u32,
    random: f32,
    flag: u32,
    shadow_terminator_normal_offset: f32,
    shadow_terminator_geometry_offset: f32,
    _pad1: f32,
    _pad2: f32,
};

struct ObjectBounds {
    // Four corners until `draw_resource_finalize` turns them into an origin and three sides in
    // world space; the fourth's w then holds the radius of the sphere inside.
    bounding_corners: array<vec4<f32>, 4>,
    // w is -1 without bounds, -2 when culling is bypassed.
    bounding_sphere: vec4<f32>,
};

fn drw_bounds_corners_are_valid(bounds: ObjectBounds) -> bool {
    return bounds.bounding_sphere.w != -1.0;
}

fn drw_bounds_are_valid(bounds: ObjectBounds) -> bool {
    return bounds.bounding_sphere.w >= 0.0;
}

// ---- ViewMatrices methods ----

fn view_is_perspective(v: ViewMatrices) -> bool {
    return v.winmat[3][3] == 0.0;
}

fn view_forward(v: ViewMatrices) -> vec3<f32> {
    return v.viewinv[2].xyz;
}

fn view_position(v: ViewMatrices) -> vec3<f32> {
    return v.viewinv[3].xyz;
}

// Where the far plane is in view space, so below zero.
fn view_far(v: ViewMatrices) -> f32 {
    if (view_is_perspective(v)) {
        return -v.winmat[3][2] / (v.winmat[2][2] + 1.0);
    }
    return -(v.winmat[3][2] - 1.0) / v.winmat[2][2];
}

fn view_world_incident_vector(v: ViewMatrices, P: vec3<f32>) -> vec3<f32> {
    if (view_is_perspective(v)) {
        return normalize(view_position(v) - P);
    }
    return view_forward(v);
}

fn view_incident_vector(v: ViewMatrices, vP: vec3<f32>) -> vec3<f32> {
    if (view_is_perspective(v)) {
        return normalize(-vP);
    }
    return vec3<f32>(0.0, 0.0, 1.0);
}

fn view_normal_world_to_view(v: ViewMatrices, N: vec3<f32>) -> vec3<f32> {
    return to_mat3x3(v.viewmat) * N;
}

fn view_point_world_to_homogenous(v: ViewMatrices, P: vec3<f32>) -> vec4<f32> {
    return v.winmat * (v.viewmat * vec4<f32>(P, 1.0));
}

fn view_point_ndc_to_view(v: ViewMatrices, P: vec3<f32>) -> vec3<f32> {
    let p = v.wininv * vec4<f32>(P, 1.0);
    return p.xyz / p.w;
}

fn view_point_screen_to_view(v: ViewMatrices, ssP: vec3<f32>) -> vec3<f32> {
    return view_point_ndc_to_view(v, ssP * 2.0 - 1.0);
}

fn view_depth_screen_to_view(v: ViewMatrices, ss_depth: f32) -> f32 {
    return view_point_screen_to_view(v, vec3<f32>(0.0, 0.0, ss_depth)).z;
}

// ---- ObjectMatrices methods ----

fn model_point_object_to_world(m: ObjectMatrices, lP: vec3<f32>) -> vec3<f32> {
    return (m.model * vec4<f32>(lP, 1.0)).xyz;
}

// The inverse transpose of the model matrix, without its scale being divided out.
fn model_normal_object_to_world(m: ObjectMatrices, lN: vec3<f32>) -> vec3<f32> {
    return lN * to_mat3x3(m.model_inverse);
}

fn model_normal_world_to_object(m: ObjectMatrices, N: vec3<f32>) -> vec3<f32> {
    return N * to_mat3x3(m.model);
}

fn model_normal_object_to_view(m: ObjectMatrices, v: ViewMatrices, lN: vec3<f32>) -> vec3<f32> {
    return view_normal_world_to_view(v, model_normal_object_to_world(m, lN));
}
