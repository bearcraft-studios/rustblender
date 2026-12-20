// SPDX-FileCopyrightText: 2019-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_image_vert.glsl and
// overlay_image_frag.glsl (v5.3.1): pictures in empties.
#include "overlay_common.wgsl"

struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uvs: vec2<f32>,
}

@vertex
fn vert_main(@builtin(vertex_index) vert_id: u32) -> VertOut {
    var v_out: VertOut;
    let pos = vec2<f32>(
        select(-1.0, 1.0, vert_id == 1u || vert_id == 2u || vert_id == 4u),
        select(-1.0, 1.0, vert_id == 2u || vert_id == 4u || vert_id == 5u));
    let world_pos = push.model_matrix * vec4<f32>(pos, 0.0, 1.0);
    // A camera's pictures are placed in its view.
    let is_camera = push.is_camera_background != 0;
    var p = push.image_winmat * select(view_buf[0].viewmat * world_pos, world_pos, is_camera);
    if (push.depth_set != 0) {
        // On the far plane, nearly.
        p.z = p.w - 2.4e-7;
    }
    v_out.position = clip_position(p);
    v_out.uvs = pos * 0.5 + 0.5;
    return v_out;
}

@fragment
fn frag_main(v_in: VertOut) -> @location(0) vec4<f32> {
    // The image's colours come out of the texture linear.
    var tex_color = textureSampleLevel(img_tx, img_tx_samp, clamp(v_in.uvs, vec2<f32>(0.0), vec2<f32>(1.0)), 0.0);
    if (push.img_premultiplied != 0 && !(tex_color.a == 0.0 || tex_color.a == 1.0)) {
        tex_color = vec4<f32>(tex_color.rgb / tex_color.a, tex_color.a);
    }
    var color = tex_color * push.ucolor;
    if (push.img_alpha_blend == 0) {
        if (tex_color.a < 0.05) {
            discard;
        }
        color.a = 1.0;
    }
    return vec4<f32>(color.rgb * color.a, color.a);
}
