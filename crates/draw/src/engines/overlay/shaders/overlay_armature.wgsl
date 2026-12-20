// SPDX-FileCopyrightText: 2019-2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_armature.bsl.hh (v5.3.1): bones
// of every kind. Spheres are discs that find their surface pixel by pixel.
//
// What is drawn comes from a shape of the engine's own (`shape_verts`), one with normals
// (SHADED_SHAPE) or an object's mesh (MESH_SHAPE, for bones with a shape of their own).
#include "overlay_common.wgsl"

const WIRE_WIDTH_COMPRESSION = 16.0;

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
}

struct LineOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) edge_start: vec2<f32>,
    @location(2) @interpolate(linear) edge_pos: vec2<f32>,
}

// A line between two points in clip space, as a quad.
fn line_out(a: vec4<f32>, b: vec4<f32>, color: vec4<f32>, corner: u32) -> LineOut {
    var v_out: LineOut;
    let c = line_corner_get(a, b, corner);
    v_out.position = clip_position(c.position);
    v_out.final_color = color;
    v_out.edge_start = screen_position(b);
    v_out.edge_pos = mix(screen_position(a), v_out.edge_start, c.t);
    return v_out;
}

@fragment
fn wire_frag(v_in: LineOut) -> FragOut {
    return FragOut(v_in.final_color, pack_line_data(v_in.position.xy, v_in.edge_start, v_in.edge_pos));
}

struct BoneMatrix {
    model: mat4x4<f32>,
    state_color: vec4<f32>,
    bone_color: vec4<f32>,
}

// `extract_matrix_packed_data`: two colours are in the last row, two bytes to a number.
fn extract_matrix_packed_data(mat: mat4x4<f32>) -> BoneMatrix {
    var m: BoneMatrix;
    let p = vec4<i32>(vec4<f32>(mat[0][3], mat[1][3], mat[2][3], mat[3][3]));
    let div = 1.0 / 255.0;
    m.state_color = vec4<f32>(vec4<i32>(p.x & 0xFF, p.x >> 8u, p.y & 0xFF, p.y >> 8u)) * div;
    m.bone_color = vec4<f32>(vec4<i32>(p.z & 0xFF, p.z >> 8u, p.w & 0xFF, p.w >> 8u)) * div;
    m.model = mat;
    m.model[0][3] = 0.0;
    m.model[1][3] = 0.0;
    m.model[2][3] = 0.0;
    m.model[3][3] = 1.0;
    return m;
}

fn inverse3(m: mat3x3<f32>) -> mat3x3<f32> {
    let r0 = cross(m[1], m[2]);
    let r1 = cross(m[2], m[0]);
    let r2 = cross(m[0], m[1]);
    return transpose(mat3x3<f32>(r0, r1, r2)) * (1.0 / dot(r2, m[2]));
}

// The inverse of a matrix without projection.
fn inverse_affine(m: mat4x4<f32>) -> mat4x4<f32> {
    let i = inverse3(mat3x3<f32>(m[0].xyz, m[1].xyz, m[2].xyz));
    return mat4x4<f32>(vec4<f32>(i[0], 0.0), vec4<f32>(i[1], 0.0), vec4<f32>(i[2], 0.0), vec4<f32>(-(i * m[3].xyz), 1.0));
}

fn safe_rcp(a: f32) -> f32 {
    return select(0.0, 1.0 / a, a != 0.0);
}

// How much a surface is lit by the light that bones are shown with, squared.
fn bone_shade(n: f32) -> f32 {
    let fac = clamp(n * 0.8 + 0.2, 0.0, 1.0);
    return fac * fac;
}

// ---- The vertices of shapes ----

#ifdef SHADED_SHAPE
fn shape_pos(v: u32) -> vec3<f32> {
    return shape_verts[v * 2u].xyz;
}
fn shape_nor(v: u32) -> vec3<f32> {
    return shape_verts[v * 2u + 1u].xyz;
}
#endif
#ifdef MESH_SHAPE
fn shape_pos(v: u32) -> vec3<f32> {
    return vec3<f32>(shape_verts[v * 3u], shape_verts[v * 3u + 1u], shape_verts[v * 3u + 2u]);
}
fn shape_nor(v: u32) -> vec3<f32> {
    return normal_unpack_i10(shape_normals[v]);
}
#endif

#ifdef DEGREES_OF_FREEDOM
// How far a joint may turn, on a part of a sphere.
fn sphere_project(ax: f32, az: f32) -> vec3<f32> {
    let sine = 1.0 - ax * ax - az * az;
    let q3 = sqrt(max(0.0, sine));
    return vec3<f32>(-az * q3, 0.5 - sine, ax * q3) * 2.0;
}

fn dof_vertex(vert_id: u32, inst_id: u32) -> vec4<f32> {
    let inst = data_buf[inst_id].object_to_world;
    var model = inst;
    model[0][3] = 0.0;
    model[1][3] = 0.0;
    model[2][3] = 0.0;
    model[3][3] = 1.0;
    let amin = vec2<f32>(inst[0][3], inst[1][3]);
    let amax = vec2<f32>(inst[2][3], inst[3][3]);
    let pos = shape_verts[vert_id].xy;
    let a = pos * abs(select(amin, amax, pos > vec2<f32>(0.0)));
    return view_point_world_to_homogenous(view_buf[0], (model * vec4<f32>(sphere_project(a.x, a.y), 1.0)).xyz);
}

fn dof_color(inst_id: u32) -> vec4<f32> {
    let color = data_buf[inst_id].color_;
    return vec4<f32>(color.rgb, color.a * push.alpha);
}

@vertex
fn vert_tris(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> LineOut {
    var v_out: LineOut;
    v_out.position = clip_position(dof_vertex(vert_id, inst_id));
    v_out.final_color = dof_color(inst_id);
    return v_out;
}

@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> LineOut {
    let line = vert_id / 6u;
    return line_out(dof_vertex(line * 2u, inst_id), dof_vertex(line * 2u + 1u, inst_id), dof_color(inst_id), vert_id % 6u);
}

@fragment
fn frag_main(v_in: LineOut) -> FragOut {
    return FragOut(v_in.final_color, vec4<f32>(0.0));
}
#endif

#ifdef ENVELOPE
struct BoneEnvelopeData {
    head_sphere: vec4<f32>,
    tail_sphere: vec4<f32>,
    bone_color_and_wire_width: vec4<f32>,
    state_color: vec4<f32>,
    x_axis: vec4<f32>,
}

#ifdef ENVELOPE_OUTLINE
// A disc that covers a sphere seen from the view: its axes, and how far it is from the middle.
struct Disc {
    mat: mat3x3<f32>,
    z_ofs: f32,
}

fn compute_mat(view: ViewMatrices, sphere: vec4<f32>, bone_vec: vec3<f32>) -> Disc {
    let is_persp = view_is_perspective(view);
    let cam_ray = select(-view.viewinv[2].xyz, sphere.xyz - view.viewinv[3].xyz, is_persp);
    let cam_dist = length(cam_ray);
    let z_axis = cam_ray / cam_dist;
    var x_axis = normalize(cross(bone_vec, z_axis));
    var y_axis = cross(z_axis, x_axis);
    var z_ofs = 0.0;
    if (is_persp) {
        let a = 3.1415926 * 0.5 - asin(sphere.w / cam_dist);
        let cos_b = cos(a);
        let sin_b = sqrt(clamp(1.0 - cos_b * cos_b, 0.0, 1.0));
        x_axis *= sin_b;
        y_axis *= sin_b;
        z_ofs = -sphere.w * cos_b;
    }
    return Disc(mat3x3<f32>(x_axis, y_axis, z_axis), z_ofs);
}

// A point of the outline: on the near sphere, or on the far one where the cone between starts.
fn outline_vertex(vert_id: u32, inst_id: u32) -> vec4<f32> {
    let view = view_buf[0];
    let data = data_buf[inst_id];
    let dst_head = distance(data.head_sphere.xyz, view.viewinv[3].xyz);
    let dst_tail = distance(data.tail_sphere.xyz, view.viewinv[3].xyz);
    let tail_near = dst_head > dst_tail && view_is_perspective(view);
    let near = select(data.head_sphere, data.tail_sphere, tail_near);
    let far = select(data.tail_sphere, data.head_sphere, tail_near);
    let bone_vec = (far.xyz - near.xyz) + 1e-8;
    let len_rcp = 1.0 / max(1e-8, sqrt(dot(bone_vec, bone_vec)));
    let sinb = (far.w - near.w) * len_rcp * near.w;
    let direction = bone_vec * len_rcp;
    let disc_near = compute_mat(view, near, bone_vec);
    let disc_far = compute_mat(view, far, bone_vec);
    var p: array<vec4<f32>, 3>;
    for (var i = 0; i < 3; i++) {
        let pos = outline_verts[vert_id][i];
        var wpos = disc_near.mat * vec3<f32>(pos * near.w, disc_near.z_ofs);
        if (dot(wpos, direction) > -sinb) {
            wpos = far.xyz + disc_far.mat * vec3<f32>(pos * far.w, disc_far.z_ofs);
        } else {
            wpos += near.xyz;
        }
        p[i] = view_point_world_to_homogenous(view, wpos);
    }
    // Half a pixel out, across the line from the point before to the one after.
    let dir = normalize(screen_position(p[2]) - screen_position(p[0]));
    let ofs_dir = vec2<f32>(dir.y, -dir.x);
    return vec4<f32>(p[1].xy + ofs_dir * uniform_buf.size_viewport_inv * p[1].w, p[1].zw);
}

@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> LineOut {
    let line = vert_id / 6u;
    let color = vec4<f32>(data_buf[inst_id].bone_color_and_wire_width.rgb, push.alpha);
    return line_out(outline_vertex(line * 2u, inst_id), outline_vertex(line * 2u + 1u, inst_id), color, vert_id % 6u);
}
#else
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) state_color: vec3<f32>,
    @location(1) @interpolate(flat, either) bone_color: vec3<f32>,
    @location(2) view_normal: vec3<f32>,
}

@vertex
fn vert_tris(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let view = view_buf[0];
    let data = data_buf[inst_id];
    let bone_vec = data.tail_sphere.xyz - data.head_sphere.xyz;
    let bone_len = max(1e-8, sqrt(dot(bone_vec, bone_vec)));
    let y_axis = bone_vec / bone_len;
    let z_axis = normalize(cross(data.x_axis.xyz, -y_axis));
    let x_axis = cross(y_axis, z_axis);
    let nor = shape_verts[vert_id].xyz;
    // The lower half of the sphere is at the head, the other at the tail.
    let is_head = nor.z < 0.0;
    var sp = nor * select(data.tail_sphere.w, data.head_sphere.w, is_head);
    sp.z += select(bone_len, 0.0, is_head);
    let bone_mat = mat3x3<f32>(x_axis, y_axis, z_axis);
    sp = bone_mat * sp.xzy + data.head_sphere.xyz;
    v_out.view_normal = view_normal_world_to_view(view, bone_mat * nor.xzy);
    v_out.state_color = data.state_color.xyz;
    v_out.bone_color = data.bone_color_and_wire_width.xyz;
    v_out.position = clip_position(view_point_world_to_homogenous(view, sp));
    return v_out;
}

@fragment
fn frag_main(v_in: VertOut) -> FragOut {
    let n = normalize(v_in.view_normal).z;
    if (push.is_distance != 0) {
        return FragOut(vec4<f32>(1.0, 1.0, 1.0, 0.33 * push.alpha) * (1.0 - clamp(-n, 0.0, 1.0)), vec4<f32>(0.0));
    }
    return FragOut(vec4<f32>(mix(v_in.state_color, v_in.bone_color, bone_shade(n)), push.alpha), vec4<f32>(0.0));
}
#endif
#endif

#ifdef SHAPE_OUTLINE
struct OutlineVert {
    vs_P: vec3<f32>,
    hs_P: vec4<f32>,
    ss_P: vec2<f32>,
}

// The edges of a shape between a face seen from the front and one from behind, a pixel outside it.
@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> LineOut {
    var v_out: LineOut;
    v_out.position = CLIP_DISCARD;
    let view = view_buf[0];
    let inst = extract_matrix_packed_data(data_buf[inst_id]);
    let first = (vert_id / 6u) * 4u;
    var v: array<OutlineVert, 4>;
    for (var i = 0u; i < 4u; i++) {
        let ws_P = (inst.model * vec4<f32>(shape_pos(shape_index[first + i]), 1.0)).xyz;
        v[i].vs_P = (view.viewmat * vec4<f32>(ws_P, 1.0)).xyz;
        v[i].hs_P = view.winmat * vec4<f32>(v[i].vs_P, 1.0);
        v[i].ss_P = v[i].hs_P.xy / v[i].hs_P.w * uniform_buf.size_viewport;
    }
    let m = inst.model;
    let is_inverted = dot(cross(m[0].xyz, m[1].xyz), m[2].xyz) < 0.0;
    let is_persp = view_is_perspective(view);
    let view_vec = select(vec3<f32>(0.0, 0.0, -1.0), normalize(v[1].vs_P), is_persp);
    let v10 = v[0].vs_P - v[1].vs_P;
    let v12 = v[2].vs_P - v[1].vs_P;
    let v13 = v[3].vs_P - v[1].vs_P;
    var n0 = cross(v12, v10);
    n0 *= safe_rcp(length(n0));
    var n3 = cross(v13, v12);
    n3 *= safe_rcp(length(n3));
    let fac0 = dot(view_vec, n0);
    let fac3 = dot(view_vec, n3);
    if (abs(fac0) > 1e-5 && abs(fac3) > 1e-5 && sign(fac0) == sign(fac3)) {
        return v_out;
    }
    n0 = select(n0, -n0, is_inverted);
    // Not where the shape is hollow, or lines would be drawn inside of it.
    if (dot(n0, v13) > 0.0001) {
        return v_out;
    }
    let perp = normalize(v[2].ss_P - v[1].ss_P);
    var edge_dir = vec2<f32>(-perp.y, perp.x);
    var hidden_point: vec2<f32>;
    if (v[0].vs_P.z < v[3].vs_P.z) {
        hidden_point = select(v[3].ss_P, v[0].ss_P, abs(fac0) > 1e-5);
    } else {
        hidden_point = select(v[0].ss_P, v[3].ss_P, abs(fac3) > 1e-5);
    }
    let hidden_dir = normalize(hidden_point - v[1].ss_P);
    edge_dir *= select(1.0, -1.0, dot(-hidden_dir, edge_dir) < 0.0);
    let bias = select(1e-6, 1e-4, is_persp);
    var a = v[1].hs_P;
    var b = v[2].hs_P;
    let pixel = uniform_buf.size_viewport_inv;
    a = vec4<f32>(a.xy + (edge_dir - perp) * pixel * a.w, a.z - bias, a.w);
    b = vec4<f32>(b.xy + (edge_dir + perp) * pixel * b.w, b.z - bias, b.w);
    return line_out(a, b, vec4<f32>(inst.bone_color.rgb, push.alpha), vert_id % 6u);
}
#endif

#ifdef SHAPE_SOLID
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) inverted: u32,
}

@vertex
fn vert_tris(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let view = view_buf[0];
#ifdef MESH_SHAPE
    let v = shape_index[vert_id];
#else
    let v = vert_id;
#endif
    let inst = extract_matrix_packed_data(data_buf[inst_id]);
    let m = inst.model;
    let normal_mat = transpose(inverse3(mat3x3<f32>(m[0].xyz, m[1].xyz, m[2].xyz)));
    let normal = normalize(view_normal_world_to_view(view, normal_mat * shape_nor(v)));
    v_out.inverted = u32(dot(cross(m[0].xyz, m[1].xyz), m[2].xyz) < 0.0);
    let n = dot(normal, vec3<f32>(0.1, 0.1, 0.8));
    v_out.final_color = vec4<f32>(mix(inst.state_color.rgb, inst.bone_color.rgb, bone_shade(n)), push.alpha);
    v_out.position = clip_position(view_point_world_to_homogenous(view, (m * vec4<f32>(shape_pos(v), 1.0)).xyz));
    return v_out;
}

@fragment
fn frag_main(v_in: VertOut, @builtin(front_facing) facing: bool) -> FragOut {
    // The backs of faces, by hand, as each bone may be mirrored.
    if ((v_in.inverted == 1u) == facing) {
        discard;
    }
    return FragOut(v_in.final_color, vec4<f32>(0.0));
}
#endif

#ifdef SHAPE_WIRE
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) wire_width: f32,
    @location(2) @interpolate(linear) edge_coord: f32,
}

// Lines of a shape, of any width.
fn wire_position(v: vec4<f32>, m: mat4x4<f32>) -> vec4<f32> {
    let view = view_buf[0];
    var world_pos = (m * vec4<f32>(v.xyz, 1.0)).xyz;
    if (push.use_arrow_drawing != 0) {
        // As `VCLASS_EMPTY_AXES` in overlay_extra.wgsl.
        var vofs = vec3<f32>(0.0);
        let axis = i32(v.z);
        if (v.z > 0.0) {
            vofs[axis] = 1.0 + fract(v.z);
        }
        let vpos = v.xyz * length(m[axis].xyz);
        world_pos = (m * vec4<f32>(vofs, 1.0)).xyz + view.viewinv[0].xyz * vpos.x + view.viewinv[1].xyz * vpos.y;
    }
    return view_point_world_to_homogenous(view, world_pos);
}

@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    v_out.position = CLIP_DISCARD;
    let inst = extract_matrix_packed_data(data_buf[inst_id]);
    let line = vert_id / 6u;
#ifdef MESH_SHAPE
    // Three numbers to a line (see overlay_wireframe.wgsl).
    let a = vec4<f32>(shape_pos(shape_index[line * 3u]), 0.0);
    let b = vec4<f32>(shape_pos(shape_index[line * 3u + 1u]), 0.0);
#else
    let a = shape_verts[line * 2u];
    let b = shape_verts[line * 2u + 1u];
#endif
    var pos0 = wire_position(a, inst.model);
    var pos1 = wire_position(b, inst.model);
    let pz_ndc = vec2<f32>(pos0.z / pos0.w, pos1.z / pos1.w);
    let clipped = pz_ndc < vec2<f32>(-1.0);
    if (all(clipped)) {
        return v_out;
    }
    let pos01 = pos0 - pos1;
    let ofs = abs((pz_ndc.y + 1.0) / (pz_ndc.x - pz_ndc.y));
    if (clipped.y) {
        pos1 += pos01 * ofs;
    } else if (clipped.x) {
        pos0 -= pos01 * (1.0 - ofs);
    }
    v_out.final_color = vec4<f32>(mix(inst.state_color.rgb, inst.bone_color.rgb, 0.5), push.alpha);
    v_out.wire_width = inst.bone_color.a * WIRE_WIDTH_COMPRESSION * (uniform_buf.sizes.edge * 2.0);
    let half_size = max(v_out.wire_width / 2.0, 0.5) + select(0.0, 0.5, push.do_smooth_wire != 0);
    let line_dir = (pos0.xy / pos0.w - pos1.xy / pos1.w) * uniform_buf.size_viewport;
    let edge_ofs = half_size * normalize(vec2<f32>(line_dir.y, -line_dir.x)) * uniform_buf.size_viewport_inv;

    let triangle = (vert_id / 3u) % 2u;
    let strip = select(vert_id % 3u, 2u - vert_id % 3u, triangle == 1u) + triangle;
    let side = select(-1.0, 1.0, (strip & 1u) == 0u);
    var p = select(pos0, pos1, strip >= 2u);
    p = vec4<f32>(p.xy + edge_ofs * side * 2.0 * p.w, p.zw);
    v_out.position = clip_position(p);
    v_out.edge_coord = half_size * side;
    return v_out;
}

const DISC_RADIUS = 0.5641895835477563 * 1.05;

@fragment
fn frag_main(v_in: VertOut) -> FragOut {
    let is_smooth = push.do_smooth_wire != 0;
    let half_size = select(v_in.wire_width, v_in.wire_width - 0.5, is_smooth) / 2.0;
    let dist = abs(v_in.edge_coord) - half_size;
    let mix_w = saturate(select(step(0.5, dist), smoothstep(0.5 - DISC_RADIUS, 0.5 + DISC_RADIUS, dist), is_smooth));
    var color = mix(v_in.final_color, vec4<f32>(0.0), mix_w);
    color.a *= 1.0 - mix_w;
    return FragOut(color, vec4<f32>(0.0));
}
#endif

#ifdef SPHERE
const SPHERE_RADIUS = 0.05;

// A disc that covers a bone's end: its axes and how far from the view, in the sphere's own space.
struct SphereDisc {
    model_view: mat4x4<f32>,
    sphere: mat4x4<f32>,
    x_axis: vec3<f32>,
    y_axis: vec3<f32>,
    z_axis: vec3<f32>,
    cam_dist: f32,
    // Of the angle between the view and the disc's rim.
    cos_b: f32,
}

fn sphere_disc(view: ViewMatrices, model: mat4x4<f32>) -> SphereDisc {
    var d: SphereDisc;
    d.model_view = view.viewmat * model;
    d.sphere = inverse_affine(d.model_view);
    let is_persp = view_is_perspective(view);
    var cam_ray = select(vec3<f32>(0.0, 0.0, -1.0), d.model_view[3].xyz, is_persp);
    cam_ray = to_mat3x3(d.sphere) * cam_ray;
    d.cam_dist = length(cam_ray);
    d.z_axis = cam_ray / d.cam_dist;
    d.x_axis = normalize(cross(d.sphere[1].xyz, d.z_axis));
    d.y_axis = cross(d.z_axis, d.x_axis);
    d.cos_b = cos(3.1415926 * 0.5 - asin(SPHERE_RADIUS / d.cam_dist));
    return d;
}

#ifdef SPHERE_OUTLINE
fn outline_vertex(vert_id: u32, model: mat4x4<f32>) -> vec4<f32> {
    let view = view_buf[0];
    let d = sphere_disc(view, model);
    var scale = 1.0;
    var z_ofs = 0.0;
    if (view_is_perspective(view)) {
        scale = sqrt(clamp(1.0 - d.cos_b * d.cos_b, 0.0, 1.0));
        z_ofs = -SPHERE_RADIUS * d.cos_b;
    }
    let pos = shape_verts[vert_id].xy * scale;
    let p = d.x_axis * pos.x + d.y_axis * pos.y + d.z_axis * z_ofs;
    var position = view.winmat * (d.model_view * vec4<f32>(p, 1.0));
    let center = view.winmat * vec4<f32>(d.model_view[3].xyz, 1.0);
    // Half a pixel away from the middle.
    let ofs_dir = normalize(screen_position(position) - screen_position(center));
    position = vec4<f32>(position.xy + ofs_dir * uniform_buf.size_viewport_inv * position.w, position.zw);
    return position;
}

@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> LineOut {
    let inst = extract_matrix_packed_data(data_buf[inst_id]);
    let line = vert_id / 6u;
    let color = vec4<f32>(inst.bone_color.rgb, push.alpha);
    return line_out(
        outline_vertex(line * 2u, inst.model), outline_vertex(line * 2u + 1u, inst.model), color, vert_id % 6u);
}
#else
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) state_color: vec3<f32>,
    @location(1) @interpolate(flat, either) bone_color: vec3<f32>,
    @location(2) @interpolate(flat, either) sphere_matrix0: vec4<f32>,
    @location(3) @interpolate(flat, either) sphere_matrix1: vec4<f32>,
    @location(4) @interpolate(flat, either) sphere_matrix2: vec4<f32>,
    @location(5) @interpolate(flat, either) sphere_matrix3: vec4<f32>,
    @location(6) view_position: vec3<f32>,
}

struct SphereOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

@vertex
fn vert_tris(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let view = view_buf[0];
    let inst = extract_matrix_packed_data(data_buf[inst_id]);
    let d = sphere_disc(view, inst.model);
    v_out.sphere_matrix0 = d.sphere[0];
    v_out.sphere_matrix1 = d.sphere[1];
    v_out.sphere_matrix2 = d.sphere[2];
    v_out.sphere_matrix3 = d.sphere[3];
    // In front of the sphere, where it is as large as the sphere looks.
    var scale = 1.0;
    if (view_is_perspective(view)) {
        let minor = d.cam_dist - SPHERE_RADIUS;
        let major = d.cam_dist - d.cos_b * SPHERE_RADIUS;
        scale = sqrt(clamp(1.0 - d.cos_b * d.cos_b, 0.0, 1.0)) * (minor / major);
    }
    let pos = shape_verts[vert_id].xy * scale;
    let p = d.x_axis * pos.x + d.y_axis * pos.y + d.z_axis * (-SPHERE_RADIUS - 1e-8);
    let V = d.model_view * vec4<f32>(p, 1.0);
    v_out.position = clip_position(view.winmat * V);
    v_out.view_position = V.xyz;
    v_out.state_color = inst.state_color.xyz;
    v_out.bone_color = inst.bone_color.xyz;
    return v_out;
}

@fragment
fn frag_main(v_in: VertOut) -> SphereOut {
    let view = view_buf[0];
    let sphere = mat4x4<f32>(v_in.sphere_matrix0, v_in.sphere_matrix1, v_in.sphere_matrix2, v_in.sphere_matrix3);
    let is_persp = view_is_perspective(view);
    let ray_ori_view = select(v_in.view_position, vec3<f32>(0.0), is_persp);
    let ray_dir_view = select(vec3<f32>(0.0, 0.0, -1.0), v_in.view_position, is_persp);
    let mul_vec = select(vec4<f32>(ray_ori_view, 1.0), vec4<f32>(ray_dir_view, 0.0), is_persp);
    let mul_res = (sphere * mul_vec).xyz;
    let ray_ori = select(mul_res, sphere[3].xyz, is_persp);
    var ray_dir = select(-sphere[2].xyz, mul_res, is_persp);
    let ray_len = length(ray_dir);
    ray_dir /= ray_len;

    // Where the ray meets the sphere, or comes nearest to it.
    let b = dot(ray_ori, ray_dir);
    let c = dot(ray_ori, ray_ori) - SPHERE_RADIUS * SPHERE_RADIUS;
    var t = -sqrt(max(0.0, b * b - c)) - b;
    let n = normalize(ray_dir * t + ray_ori);
    let l = normalize(sphere[2].xyz);
    var color = mix(v_in.state_color, v_in.bone_color, bone_shade(dot(n, l)));
    // Less than a step of 8 bits, against bands.
    let px = vec2<f32>(vec2<i32>(v_in.position.xy) & vec2<i32>(1));
    color += (0.5 + dot(px, vec2<f32>(1.0, 2.0))) * 0.25 * (1.0 / 255.0);
    var out: SphereOut;
    out.color = vec4<f32>(color, push.alpha);
    out.line_output = vec4<f32>(0.0);
    t /= ray_len;
    // `depth_view_to_screen`
    let p = view.winmat * vec4<f32>(0.0, 0.0, ray_dir_view.z * t + ray_ori_view.z, 1.0);
    out.depth = (p.z / p.w) * 0.5 + 0.5;
    return out;
}
#endif
#endif

#ifdef STICK
// `StickBoneFlag`
const COL_WIRE = 1u << 0u;
const COL_HEAD = 1u << 1u;
const COL_TAIL = 1u << 2u;
const COL_BONE = 1u << 3u;
const POS_HEAD = 1u << 4u;
const POS_BONE = 1u << 6u;

struct BoneStickData {
    bone_start: vec4<f32>,
    bone_end: vec4<f32>,
    wire_color: vec4<f32>,
    bone_color: vec4<f32>,
    head_color: vec4<f32>,
    tail_color: vec4<f32>,
}

struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(linear) color_fac: f32,
    @location(1) @interpolate(flat, either) final_wire_color: vec4<f32>,
    @location(2) @interpolate(flat, either) final_inner_color: vec4<f32>,
}

@vertex
fn vert_tris(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let view = view_buf[0];
    let data = data_buf[inst_id];
    let flag = bitcast<u32>(shape_verts[vert_id].w);
    var inner = select(data.tail_color, data.head_color, (flag & COL_HEAD) != 0u);
    inner = select(inner, data.bone_color, (flag & COL_BONE) != 0u);
    v_out.final_inner_color = inner;
    let has_wire = data.wire_color.a > 0.0;
    v_out.final_wire_color = select(inner, data.wire_color, has_wire);
    v_out.color_fac = select(select(2.0, 1.0, (flag & COL_BONE) != 0u), 0.0, (flag & COL_WIRE) != 0u);

    var v0 = view.viewmat * vec4<f32>(data.bone_start.xyz, 1.0);
    var v1 = view.viewmat * vec4<f32>(data.bone_end.xyz, 1.0);
    // Cut off what is behind the view.
    let is_persp = view_is_perspective(view);
    let clip_dist = select(1e20, -1e-7, is_persp);
    let bvec = v1.xyz - v0.xyz;
    let clip_pt = v0.xyz + bvec * ((v0.z - clip_dist) / -bvec.z);
    if (v0.z > clip_dist) {
        v0 = vec4<f32>(clip_pt, v0.w);
    } else if (v1.z > clip_dist) {
        v1 = vec4<f32>(clip_pt, v1.w);
    }
    let p0 = view.winmat * v0;
    let p1 = view.winmat * v1;
    let is_head = (flag & POS_HEAD) != 0u;
    let x_screen = normalize(screen_position(p1) - screen_position(p0) + 1e-8);
    let y_screen = vec2<f32>(x_screen.y, -x_screen.x);
    let corner = shape_verts[vert_id].xy;
    var vpos = corner.x * x_screen + corner.y * y_screen;
    vpos *= select(1.0, select(p1.w, p0.w, is_head), is_persp);
    vpos *= select(0.5, 1.0, has_wire);
    var p = select(p1, p0, is_head);
    let stick_size = uniform_buf.sizes.pixel * 5.0;
    p = vec4<f32>(
        p.xy + stick_size * (vpos * uniform_buf.size_viewport_inv),
        p.z + select(1e-6, 0.0, (flag & POS_BONE) != 0u), p.w);
    v_out.position = clip_position(p);
    if (!(inner.a > 0.0)) {
        v_out.position = CLIP_DISCARD;
    }
    return v_out;
}

@fragment
fn frag_main(v_in: VertOut) -> FragOut {
    // `smoothstep(1.0, 0.2, color_fac)`, which is not defined with the larger edge first.
    let x = saturate((v_in.color_fac - 1.0) / (0.2 - 1.0));
    let fac = x * x * (3.0 - 2.0 * x);
    let color = mix(v_in.final_inner_color.rgb, v_in.final_wire_color.rgb, fac);
    return FragOut(vec4<f32>(color, push.alpha), vec4<f32>(0.0));
}
#endif

#ifdef WIRE_BONE
@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32) -> LineOut {
    let view = view_buf[0];
    let a = data_buf[(vert_id / 6u) * 2u];
    let b = data_buf[(vert_id / 6u) * 2u + 1u];
    return line_out(
        view_point_world_to_homogenous(view, a.pos_.xyz), view_point_world_to_homogenous(view, b.pos_.xyz),
        vec4<f32>(b.color_.rgb, push.alpha), vert_id % 6u);
}
#endif
