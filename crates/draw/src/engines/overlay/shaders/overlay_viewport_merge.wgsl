// SPDX-FileCopyrightText: 2013-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/imbuf/opencolorio/shaders/gpu_shader_display_transform_frag.glsl
// (v5.3.1), as `GPU_viewport` uses it: turns the engines' picture into display values, by the
// "Standard" view transform until colour management is ported, and puts the overlays over it.
#include "gpu_shader_fullscreen.wgsl"

fn linear_to_srgb(c: vec3<f32>) -> vec3<f32> {
    let v = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return select(1.055 * pow(v, vec3<f32>(1.0 / 2.4)) - 0.055, v * 12.92, v < vec3<f32>(0.0031308));
}

fn srgb_to_linear(c: vec3<f32>) -> vec3<f32> {
    let v = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return select(pow((v + 0.055) / 1.055, vec3<f32>(2.4)), v / 12.92, v < vec3<f32>(0.04045));
}

@fragment
fn merge_frag(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(image_texture));
    // A window's first row is its top one, a picture's its bottom one.
    let texel = vec2<i32>(i32(frag_co.x), size.y - 1 - i32(frag_co.y));
    let image = textureLoad(image_texture, texel, 0);
    var col = linear_to_srgb(image.rgb);
    if (push.overlay != 0) {
        // Overlays are mixed in a space with a plain gamma of 2.2.
        let over = textureLoad(overlay_texture, texel, 0);
        col = pow(col, vec3<f32>(2.2)) * (1.0 - over.a) + over.rgb;
        col = pow(col, vec3<f32>(1.0 / 2.2));
    }
    if (push.to_linear != 0) {
        // The target turns it into display values again.
        col = srgb_to_linear(col);
    }
    return vec4<f32>(col, 1.0);
}
