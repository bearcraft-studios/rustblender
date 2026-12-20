// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// What the ported shaders expect of their language (after source/blender/gpu/shaders/
// gpu_shader_compat.hh, v5.3.1), and the one place where its clip space becomes wgpu's.

const M_PI: f32 = 3.14159265358979323846;

// Clip space with Y up and depth -1..1 to wgpu's, with row 0 of the target at the bottom of the
// picture (see lib.rs). Every vertex shader returns its position through this.
fn clip_position(p: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(p.x, -p.y, (p.z + p.w) * 0.5, p.w);
}

// Outside the view: a triangle with all corners here is not drawn (the original writes NaN).
const CLIP_DISCARD: vec4<f32> = vec4<f32>(2.0, 2.0, 2.0, 1.0);

// The SNORM_10_10_10_2 normal of `normal_convert_i10`, decoded as a vertex fetch would.
fn normal_unpack_i10(p: u32) -> vec3<f32> {
    let v = vec3<i32>(
        extractBits(bitcast<i32>(p), 0u, 10u),
        extractBits(bitcast<i32>(p), 10u, 10u),
        extractBits(bitcast<i32>(p), 20u, 10u));
    return max(vec3<f32>(v) / 511.0, vec3<f32>(-1.0));
}

fn to_mat3x3(m: mat4x4<f32>) -> mat3x3<f32> {
    return mat3x3<f32>(m[0].xyz, m[1].xyz, m[2].xyz);
}

// An integer texture has no sampler: the texel `uv` falls in, at the edge when outside.
fn texel_of(uv: vec2<f32>, size: vec2<u32>) -> vec2<i32> {
    return clamp(vec2<i32>(floor(uv * vec2<f32>(size))), vec2<i32>(0), vec2<i32>(size) - 1);
}
