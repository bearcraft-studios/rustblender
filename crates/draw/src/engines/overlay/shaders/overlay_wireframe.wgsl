// SPDX-FileCopyrightText: 2019-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_wireframe_vert.glsl and
// overlay_wireframe_frag.glsl (v5.3.1): the edges of meshes, and points of what has no edges.
//
// Edges are read from the mesh's buffers: each line is three numbers, its two vertices and how
// sharp the edges at both are (see extract_mesh_ibo_lines.rs). They are drawn as quads that cover
// the pixels the original's lines do, or with NATIVE_LINES as the GPU's own lines.
#include "overlay_common.wgsl"

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
#ifdef CUSTOM_DEPTH_BIAS
    @builtin(frag_depth) depth: f32,
#endif
}

// V3D_SHADING_*_COLOR
const COLOR_RANDOM = 1;
const COLOR_SINGLE = 2;
const COLOR_OBJECT = 4;

struct WireColors {
    rim: vec3<f32>,
    wire: vec3<f32>,
}

fn hsv_to_rgb(hsv: vec3<f32>) -> vec3<f32> {
    var nrgb = abs(hsv.x * 6.0 - vec3<f32>(3.0, 2.0, 4.0)) * vec3<f32>(1.0, -1.0, -1.0) + vec3<f32>(-1.0, 2.0, 2.0);
    nrgb = saturate(nrgb);
    return ((nrgb - 1.0) * hsv.y + 1.0) * hsv.z;
}

// The colour at the rim of a surface and the one in its middle.
fn wire_colors_get(info: ObjectInfos) -> WireColors {
    let colors = uniform_buf.colors;
    let is_coloured = (info.flag & OBJECT_SELECTED) != 0u && push.use_coloring != 0;
    var c: WireColors;
    if (push.color_type == COLOR_OBJECT || push.color_type == COLOR_RANDOM) {
        // `wire_object_color_get`
        var base = info.ob_color.rgb * 0.5;
        if (push.color_type == COLOR_RANDOM) {
            base = hsv_to_rgb(vec3<f32>(info.random, 0.75, 0.8));
        }
        c = WireColors(base, base);
        if (is_coloured) {
            // "Normalize" the colour, and nearly white at the rim.
            c.wire += 1e-4;
            c.wire *= 0.5 / max(c.wire.x, max(c.wire.y, c.wire.z));
            c.rim += 0.75;
        } else {
            c.rim *= 0.5;
            c.wire += 0.5;
        }
        return c;
    }
    if ((info.flag & OBJECT_FROM_SET) != 0u) {
        return WireColors(colors.wire.rgb, colors.wire.rgb);
    }
    if (is_coloured) {
        c.rim = select(colors.object_select.rgb, colors.active_object.rgb, (info.flag & OBJECT_ACTIVE) != 0u);
        if (push.is_transform != 0) {
            c.rim = colors.transform.rgb;
        }
        c.wire = colors.wire.rgb;
        return c;
    }
    return WireColors(colors.wire.rgb, colors.background.rgb);
}

#ifdef WIRE_POINTS
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) coord: vec2<f32>,
    @location(1) @interpolate(flat, either) final_color: vec4<f32>,
    @location(2) @interpolate(flat, either) final_color_inner: vec4<f32>,
}

@vertex
fn vert_points(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let resource_id = resource_id_buf[inst_id];
    let obj = matrix_buf[resource_id];
    let view = view_buf[0];
    let point = vert_id / 6u;
#ifdef WITH_RADIUS
    let pos_rad = wire_pos[point];
    var world_pos = model_point_object_to_world(obj, pos_rad.xyz);
    world_pos += view_world_incident_vector(view, world_pos) * pos_rad.w;
#else
    let at = point * 3u;
    let world_pos = model_point_object_to_world(obj, vec3<f32>(wire_pos[at], wire_pos[at + 1u], wire_pos[at + 2u]));
#endif
    var center = view_point_world_to_homogenous(view, world_pos);
    center.z -= push.ndc_offset_factor * 0.5;
    var coord: vec2<f32>;
    v_out.position = clip_position(point_corner(center, uniform_buf.sizes.vert * 2.0, vert_id % 6u, &coord));
    v_out.coord = coord;
    let c = wire_colors_get(infos_buf[resource_id]);
    v_out.final_color = vec4<f32>(c.wire * push.wire_opacity, push.wire_opacity);
    v_out.final_color_inner = vec4<f32>(c.rim * push.wire_opacity, push.wire_opacity);
    return v_out;
}

@fragment
fn frag_main(v_in: VertOut) -> FragOut {
    var out: FragOut;
    let centered = abs(v_in.coord - 0.5);
    let dist = max(centered.x, centered.y);
    let fac = dist * dist * 4.0;
    // Mixed in a way that is not linear.
    let rim_col = sqrt(v_in.final_color_inner.rgb);
    let wire_col = sqrt(v_in.final_color.rgb);
    let color = mix(mix(rim_col, wire_col, 0.35), rim_col, saturate(fac));
    out.color = vec4<f32>(color * color, v_in.final_color.a);
    out.line_output = vec4<f32>(0.0);
    return out;
}
#else
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) edge_start: vec2<f32>,
    @location(2) @interpolate(linear) edge_pos: vec2<f32>,
}

struct WireVert {
    position: vec4<f32>,
    color: vec3<f32>,
}

// Lines that belong to no face have no normals.
const LOOSE_EDGE = 0xFFFFFFFFu;

fn wire_vertex(vert: u32, wd: f32, no_attr: bool, obj: ObjectMatrices, view: ViewMatrices, c: WireColors) -> WireVert {
    let at = vert * 3u;
    let world_pos = model_point_object_to_world(obj, vec3<f32>(wire_pos[at], wire_pos[at + 1u], wire_pos[at + 2u]));
    // Keeps the contrast between selected objects and others, and that of object colours.
    var facing = select(0.5, 0.0, push.color_type == COLOR_SINGLE);
    var N = vec3<f32>(0.0);
    if (!no_attr) {
        N = model_normal_object_to_world(obj, normal_unpack_i10(wire_nor[vert]));
        let len = length(N);
        N = select(vec3<f32>(0.0), N / len, len > 0.0);
        facing = dot(N, view_world_incident_vector(view, world_pos));
    }
    var v: WireVert;
    v.position = view_point_world_to_homogenous(view, world_pos);
#ifndef CUSTOM_DEPTH_BIAS
    // Moved out of the surface instead: up to a pixel at its rim, more where it is sharp.
    let facing_ratio = clamp(1.0 - facing * facing, 0.0, 1.0);
    let curvature = 1.0 - wd * 0.75;
    let wofs = view_normal_world_to_view(view, N * (facing_ratio * curvature * sign(facing)));
    v.position = vec4<f32>(
        v.position.xy + wofs.xy * uniform_buf.size_viewport_inv * v.position.w,
        v.position.z - facing_ratio * curvature * 1.0e-6 * v.position.w, v.position.w);
#endif
    v.position.z -= push.ndc_offset_factor * 0.5;

    facing = clamp(abs(facing), 0.0, 1.0);
    // Mixed in display space.
    let rim_col = pow(c.rim, vec3<f32>(1.0 / 2.2));
    let wire_col = pow(c.wire, vec3<f32>(1.0 / 2.2));
    v.color = pow(mix(rim_col, mix(rim_col, wire_col, 0.35), facing), vec3<f32>(2.2));
    return v;
}

@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    v_out.position = CLIP_DISCARD;
#ifdef NATIVE_LINES
    let line = (vert_id / 2u) * 3u;
#else
    let line = (vert_id / 6u) * 3u;
#endif
    let packed = wire_index[line + 2u];
    let no_attr = packed == LOOSE_EDGE;
    let wd = vec2<f32>(f32(packed & 0xFFFFu), f32(packed >> 16u)) / 65535.0;
    // `is_edge_sharpness_visible`
    if (!no_attr && wd.x > push.wire_step_param) {
        return v_out;
    }
    let resource_id = resource_id_buf[inst_id];
    let obj = matrix_buf[resource_id];
    let view = view_buf[0];
    let c = wire_colors_get(infos_buf[resource_id]);
    let a = wire_vertex(wire_index[line], wd.x, no_attr, obj, view, c);
    let b = wire_vertex(wire_index[line + 1u], wd.y, no_attr, obj, view, c);
    let start = screen_position(a.position);
    let end = screen_position(b.position);
#ifdef NATIVE_LINES
    let t = f32(vert_id % 2u);
    v_out.position = clip_position(mix(a.position, b.position, t));
    v_out.edge_pos = mix(start, end, t);
    let color = mix(a.color, b.color, t);
#else
    let corner = line_corner_get(a.position, b.position, vert_id % 6u);
    v_out.position = clip_position(corner.position);
    v_out.edge_pos = mix(start, end, corner.t);
    let color = mix(a.color, b.color, saturate(corner.t_smooth));
#endif
    v_out.edge_start = start;
    v_out.final_color = vec4<f32>(color * push.wire_opacity, push.wire_opacity);
    return v_out;
}

#ifdef CUSTOM_DEPTH_BIAS
fn depth_at(texel: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth_tx));
    return textureLoad(depth_tx, clamp(texel, vec2<i32>(0), size - 1), 0).r;
}
#endif

@fragment
fn frag_main(v_in: VertOut) -> FragOut {
    var out: FragOut;
    out.color = v_in.final_color;
    out.line_output = pack_line_data(v_in.position.xy, v_in.edge_start, v_in.edge_pos);
#ifdef CUSTOM_DEPTH_BIAS
    out.depth = v_in.position.z;
    // `unpack_line_data`: the direction across the line.
    let sin_theta = (out.line_output.x - 0.5) * 2.0;
    let dir = vec2<f32>(sin_theta, sqrt(max(0.0, 1.0 - sin_theta * sin_theta)));
    let offset = select(vec2<i32>(0, 1), vec2<i32>(1, 0), abs(dir.x) > abs(dir.y));
    // A line that is hidden by the surface it is on, by no more than that surface's slope, is put
    // on the surface.
    let texel = vec2<i32>(v_in.position.xy);
    let depth_occluder = depth_at(texel);
    let depth_min = min(depth_occluder, min(depth_at(texel - offset), depth_at(texel + offset)));
    let delta = abs(depth_occluder - depth_min);
    if (v_in.position.z < depth_occluder + delta && v_in.position.z > depth_occluder) {
        out.depth = depth_occluder;
    }
#endif
    return out;
}
#endif
