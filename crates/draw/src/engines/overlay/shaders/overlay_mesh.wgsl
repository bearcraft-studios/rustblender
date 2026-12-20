// SPDX-FileCopyrightText: 2016-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_facing_vert.glsl,
// overlay_facing_frag.glsl, overlay_depth_only_vert.glsl, overlay_depth_only_frag.glsl and
// overlay_uniform_color_frag.glsl (v5.3.1): surfaces of meshes in plain colours, or as depth only.
#include "overlay_common.wgsl"

struct VertOut {
    // The same depth as the engine's, to be equal to it.
    @invariant @builtin(position) position: vec4<f32>,
}

@vertex
fn vert_surface(v_in: VertexIn, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let world_pos = model_point_object_to_world(matrix_buf[resource_id_buf[inst_id]], v_in.pos);
#ifdef RETOPOLOGY_OFFSET
    let view = view_buf[0];
    let view_pos = (view.viewmat * vec4<f32>(world_pos, 1.0)).xyz;
    var p = view.winmat * vec4<f32>(view_pos, 1.0);
    p.z += get_homogenous_z_offset(view.winmat, view_pos.z, p.w, push.retopology_offset);
    v_out.position = clip_position(p);
#else
    v_out.position = clip_position(view_point_world_to_homogenous(view_buf[0], world_pos));
#endif
    return v_out;
}

#ifdef FACING
@fragment
fn facing_frag(@builtin(front_facing) is_front: bool) -> @location(0) vec4<f32> {
    let colors = uniform_buf.colors;
    let color = select(colors.face_back, colors.face_front, is_front);
    // Nothing is blended, so it is multiplied here.
    return vec4<f32>(color.rgb * color.a, color.a);
}
#endif

#ifdef DEPTH
@fragment
fn depth_frag() {
}
#endif

#ifdef UNIFORM_COLOR
@fragment
fn uniform_color_frag() -> @location(0) vec4<f32> {
    return push.ucolor;
}
#endif
