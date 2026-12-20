// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shaders/gpu_shader_fullscreen.bsl.hh (v5.3.1): one triangle over
// the whole target.
#include "gpu_shader_compat.wgsl"

@vertex
fn fullscreen_vertex(@builtin(vertex_index) vert_id: u32) -> @builtin(position) vec4<f32> {
    let v = i32(vert_id % 3u);
    let x = -1.0 + f32((v & 1) << 2u);
    let y = -1.0 + f32((v & 2) << 1u);
    return clip_position(vec4<f32>(x, y, 1.0, 1.0));
}
