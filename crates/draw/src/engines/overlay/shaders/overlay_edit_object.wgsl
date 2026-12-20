// SPDX-FileCopyrightText: 2017-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from overlay_edit_lattice_wire_vert.glsl, overlay_edit_lattice_point_vert.glsl,
// overlay_edit_pointcloud_vert.glsl, overlay_edit_mesh_skin_root_vert.glsl,
// overlay_extra_wire_vert.glsl (OBJECT_WIRE), overlay_varying_color.glsl and
// overlay_point_varying_color_frag.glsl (v5.3.1): lattices, points of point clouds in edit mode, and
// the roots of skins.
#include "overlay_common.wgsl"

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
}

#ifdef EDIT_LINES
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) edge_start: vec2<f32>,
    @location(2) @interpolate(linear) edge_pos: vec2<f32>,
}

fn edit_line(a: vec4<f32>, b: vec4<f32>, color_a: vec4<f32>, color_b: vec4<f32>, corner_id: u32) -> VertOut {
    var v_out: VertOut;
    let corner = line_corner_get(a, b, corner_id);
    v_out.position = clip_position(corner.position);
    v_out.final_color = mix(color_a, color_b, corner.t_smooth);
    v_out.edge_start = screen_position(b);
    v_out.edge_pos = mix(screen_position(a), v_out.edge_start, corner.t);
    return v_out;
}

#ifdef LATTICE_WIRE
const NO_ACTIVE_WEIGHT = 666.0;

fn weight_to_rgb(t: f32) -> vec4<f32> {
    if (t == NO_ACTIVE_WEIGHT) {
        return vec4<f32>(uniform_buf.colors.wire.rgb, 1.0);
    }
    if (t > 1.0 || t < 0.0) {
        // What should not be.
        return vec4<f32>(1.0, 0.0, 1.0, 1.0);
    }
    return vec4<f32>(textureSampleLevel(weight_tx, weight_tx_samp, vec2<f32>(t, 0.5), 0.0).rgb, 1.0);
}
#endif

#ifdef SKIN_ROOT
const CIRCLE_VERTS = 30u;
const M_TAU = 6.283185307179586;

// A dashed circle facing the view: every other piece of it is drawn.
@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    let view = view_buf[0];
    let obj = matrix_buf[resource_id_buf[inst_id]];
    let line = vert_id / 6u;
    let root = edit_pos_buf[line / (CIRCLE_VERTS / 2u)];
    let first = (line % (CIRCLE_VERTS / 2u)) * 2u;
    let right = normalize((obj.model_inverse * vec4<f32>(view.viewinv[0].xyz, 0.0)).xyz);
    let up = normalize((obj.model_inverse * vec4<f32>(view.viewinv[1].xyz, 0.0)).xyz);
    var ends: array<vec4<f32>, 2>;
    for (var i = 0u; i < 2u; i++) {
        let theta = M_TAU * (f32(first + i) / f32(CIRCLE_VERTS));
        let offset = (right * cos(theta) + up * sin(theta)) * root.w;
        ends[i] = view_point_world_to_homogenous(view, model_point_object_to_world(obj, root.xyz + offset));
    }
    let color = uniform_buf.colors.skinroot;
    return edit_line(ends[0], ends[1], color, color, vert_id % 6u);
}
#else
@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32) -> VertOut {
    let view = view_buf[0];
    let line = vert_id / 6u;
    let start = data_buf[line * 2u];
    let end = data_buf[line * 2u + 1u];
    let a = view_point_world_to_homogenous(view, start.pos_.xyz);
    let b = view_point_world_to_homogenous(view, end.pos_.xyz);
#ifdef LATTICE_WIRE
    return edit_line(a, b, weight_to_rgb(start.color_.x), weight_to_rgb(end.color_.x), vert_id % 6u);
#else
    return edit_line(a, b, start.color_, end.color_, vert_id % 6u);
#endif
}
#endif

@fragment
fn frag_lines(v_in: VertOut) -> FragOut {
#ifdef LATTICE_WIRE
    return FragOut(v_in.final_color, vec4<f32>(0.0));
#else
    return FragOut(v_in.final_color, pack_line_data(v_in.position.xy, v_in.edge_start, v_in.edge_pos));
#endif
}
#endif

#ifdef EDIT_OBJECT_POINTS
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
    @location(1) coord: vec2<f32>,
}

@vertex
fn vert_points(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    let view = view_buf[0];
    let colors = uniform_buf.colors;
    var v_out: VertOut;
#ifdef POINTCLOUD
    let pos_rad = edit_pos_buf[edit_index[vert_id / 6u]];
    var world_pos = model_point_object_to_world(matrix_buf[resource_id_buf[inst_id]], pos_rad.xyz);
    // In front of the point, however big that is.
    world_pos += view_world_incident_vector(view, world_pos) * pos_rad.w;
    v_out.final_color = colors.vert_select;
#else
    let data = data_buf[vert_id / 6u];
    let world_pos = data.pos_.xyz;
    // 1 for a selected point, 2 for the active one.
    v_out.final_color = select(colors.vert, colors.vert_select, data.color_.x == 1.0);
    v_out.final_color = select(v_out.final_color, colors.edit_mesh_active, data.color_.x == 2.0);
#endif
    var p = view_point_world_to_homogenous(view, world_pos);
    p.z -= 3e-4;
    var coord: vec2<f32>;
    v_out.position = clip_position(point_corner(p, uniform_buf.sizes.vert * 2.0, vert_id % 6u, &coord));
    v_out.coord = coord;
    return v_out;
}

@fragment
fn frag_points(v_in: VertOut) -> FragOut {
    let centered = v_in.coord - 0.5;
    if (dot(centered, centered) > 0.25) {
        discard;
    }
    return FragOut(v_in.final_color, vec4<f32>(0.0));
}
#endif
