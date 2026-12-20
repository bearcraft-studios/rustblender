// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later
//
// Puts a depth texture into a frame buffer of the same size, texel by texel.
#include "gpu_shader_fullscreen.wgsl"

@fragment
fn depth_copy(@builtin(position) frag_co: vec4<f32>) -> @builtin(frag_depth) f32 {
    return textureLoad(depth_tx, vec2<i32>(frag_co.xy), 0).r;
}
