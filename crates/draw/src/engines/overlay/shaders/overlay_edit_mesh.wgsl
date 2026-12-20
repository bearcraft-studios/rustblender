// SPDX-FileCopyrightText: 2016-2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_edit_mesh_lib.glsl,
// overlay_edit_mesh_common_lib.glsl, overlay_edit_mesh_vert.glsl, overlay_edit_mesh_edge_vert.glsl,
// overlay_edit_mesh_facedot_vert.glsl, overlay_edit_mesh_normal_vert.glsl,
// overlay_edit_mesh_frag.glsl and overlay_point_varying_color_frag.glsl (v5.3.1): vertices, edges,
// faces and normals of a mesh in edit mode.
//
// `edit_data` has four bytes for each vertex: bits of its face, bits of its edge and of itself,
// creases and bevel weight (`EditLoopData` in extract_mesh_vbo_edit_data.rs).
#include "overlay_common.wgsl"

const VERT_ACTIVE = 1u << 0u;
const VERT_SELECTED = 1u << 1u;
const EDGE_ACTIVE = 1u << 3u;
const EDGE_SELECTED = 1u << 4u;
const EDGE_SEAM = 1u << 5u;
const EDGE_SHARP = 1u << 6u;
const EDGE_FREESTYLE = 1u << 7u;
const FACE_ACTIVE = 1u << 0u;
const FACE_SELECTED = 1u << 1u;
const FACE_FREESTYLE = 1u << 2u;

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
}

#ifdef PULL_VERTICES
fn edit_pos(v: u32) -> vec3<f32> {
    return vec3<f32>(edit_pos_buf[v * 3u], edit_pos_buf[v * 3u + 1u], edit_pos_buf[v * 3u + 2u]);
}
#endif

// The surfaces' depth with X-ray, and else a texture of one texel that hides nothing.
fn depth_at(texel: vec2<i32>) -> f32 {
    let size = vec2<i32>(textureDimensions(depth_tx));
    return textureLoad(depth_tx, clamp(texel, vec2<i32>(0), size - 1), 0).r;
}

// Whether something is in front of a vertex.
fn test_occlusion(position: vec4<f32>, bias: f32) -> bool {
    let ndc = (position.xyz / position.w) * 0.5 + 0.5;
    return ndc.z - bias > depth_at(vec2<i32>(floor(ndc.xy * uniform_buf.size_viewport)));
}

// The same for vertices, which are hidden only where all four texels around them are in front.
fn test_vertex_occlusion(position: vec4<f32>) -> bool {
    let ndc = (position.xyz / position.w) * 0.5 + 0.5;
    let base = vec2<i32>(floor(ndc.xy * uniform_buf.size_viewport - 0.5));
    let depths = vec4<f32>(
        depth_at(base), depth_at(base + vec2<i32>(1, 0)), depth_at(base + vec2<i32>(0, 1)),
        depth_at(base + vec2<i32>(1, 1)));
    return all(vec4<f32>(ndc.z) > depths);
}

fn non_linear_blend_color(col1: vec3<f32>, col2: vec3<f32>, fac: f32) -> vec3<f32> {
    let g = vec3<f32>(1.0 / 2.2);
    return pow(mix(pow(col1, g), pow(col2, g), fac), vec3<f32>(2.2));
}

struct EditVert {
    position: vec4<f32>,
    view_pos: vec3<f32>,
}

fn edit_position(lP: vec3<f32>, resource_id: u32) -> EditVert {
    let view = view_buf[0];
    let world_pos = model_point_object_to_world(matrix_buf[resource_id], lP);
    var v: EditVert;
    v.view_pos = (view.viewmat * vec4<f32>(world_pos, 1.0)).xyz;
    v.position = view_point_world_to_homogenous(view, world_pos);
    if (push.retopology_offset != 0.0) {
        v.position.z += get_homogenous_z_offset(view.winmat, v.view_pos.z, v.position.w, push.retopology_offset);
    }
    return v;
}

// Colours turn towards the middle one where a surface faces the view, if the preferences say so.
fn fresnel(color: vec3<f32>, lN: vec3<f32>, view_pos: vec3<f32>, resource_id: u32) -> vec3<f32> {
    let view = view_buf[0];
    let view_normal = normalize(model_normal_object_to_view(matrix_buf[resource_id], view, lN) + 1e-4);
    let view_vec = select(vec3<f32>(0.0, 0.0, 1.0), normalize(view_pos), view_is_perspective(view));
    let facing = 1.0 - abs(dot(view_vec, view_normal)) * 0.2;
    let middle = uniform_buf.colors.edit_mesh_middle.rgb;
    return mix(color, non_linear_blend_color(middle, color, facing), uniform_buf.fresnel_mix_edit);
}

#ifdef EDGE
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) final_color_outer: vec4<f32>,
    @location(2) @interpolate(linear) edge_coord: f32,
}

struct EdgeEnd {
    position: vec4<f32>,
    color: vec4<f32>,
    color_outer: vec4<f32>,
    select_override: bool,
}

fn edge_color_outer(edge_flag: u32, crease: f32, bweight: f32) -> vec4<f32> {
    let colors = uniform_buf.colors;
    var color = vec4<f32>(0.0);
    color = select(color, colors.edge_freestyle, (edge_flag & EDGE_FREESTYLE) != 0u);
    color = select(color, colors.edge_sharp, (edge_flag & EDGE_SHARP) != 0u);
    color = select(color, vec4<f32>(colors.edge_crease.rgb, crease), crease > 0.0);
    color = select(color, vec4<f32>(colors.edge_bweight.rgb, bweight), bweight > 0.0);
    return select(color, colors.edge_seam, (edge_flag & EDGE_SEAM) != 0u);
}

fn edge_end(v: u32, resource_id: u32) -> EdgeEnd {
    let colors = uniform_buf.colors;
    let m_data = unpack4xU8(edit_data[v]) & unpack4xU8(push.data_mask);
    let vert = edit_position(edit_pos(v), resource_id);
    let selected = select(colors.edge_select, colors.edge_mode_select, push.select_edge != 0);
    var end: EdgeEnd;
    end.position = vert.position;
    if (push.use_vertex_selection != 0) {
        // `EDIT_MESH_edge_vertex_color`
        end.color = select(colors.wire_edit, selected, (m_data.y & (VERT_ACTIVE | VERT_SELECTED)) != 0u);
        end.select_override = (m_data.y & EDGE_SELECTED) != 0u;
    } else {
        // `EDIT_MESH_edge_color_inner`
        end.color = select(colors.wire_edit, selected, (m_data.y & EDGE_SELECTED) != 0u);
        end.color = select(end.color, colors.edit_mesh_active, (m_data.y & EDGE_ACTIVE) != 0u);
        end.select_override = true;
    }
    end.color.a = 1.0;
    let crease = f32(m_data.z & 0xFu) / 15.0;
    end.color_outer = edge_color_outer(m_data.y, crease, f32(m_data.w) / 255.0);
    if (end.color_outer.a > 0.0) {
        end.position.z -= 5e-7 * abs(end.position.w);
    }
    end.color = vec4<f32>(
        fresnel(end.color.rgb, normal_unpack_i10(edit_nor[v]), vert.view_pos, resource_id), end.color.a);
    end.position.z -= push.ndc_offset_factor * push.ndc_offset;
    return end;
}

@vertex
fn vert_edges(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    v_out.position = CLIP_DISCARD;
    let resource_id = resource_id_buf[inst_id];
    let edge = vert_id / 6u;
    let a = edge_end(edit_index[edge * 2u], resource_id);
    let b = edge_end(edit_index[edge * 2u + 1u], resource_id);

    // Cut at the near plane by hand, to find the line's direction on the screen.
    var pos0 = a.position;
    var pos1 = b.position;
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
    let on_screen = abs(pos0.xy / pos0.w - pos1.xy / pos1.w) * uniform_buf.size_viewport;
    let is_horizontal = on_screen.x > on_screen.y;

    v_out.final_color_outer = a.color_outer;
    let size = uniform_buf.sizes.edge;
    var half_size = size + select(0.0, max(size, 1.0), a.color_outer.a > 0.0);
    if (push.do_smooth_wire != 0) {
        // A pixel more to fade out.
        half_size += 0.5;
    }
    let edge_ofs = select(vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0), is_horizontal) * half_size *
        uniform_buf.size_viewport_inv;

    // Corners 0 to 3 of a strip of two triangles.
    let triangle = (vert_id / 3u) % 2u;
    let strip = select(vert_id % 3u, 2u - vert_id % 3u, triangle == 1u) + triangle;
    let side = select(-1.0, 1.0, (strip & 1u) == 0u);
    var p = select(pos0, pos1, strip >= 2u);
    p = vec4<f32>(p.xy + edge_ofs * side * 2.0 * p.w, p.zw);
    v_out.position = clip_position(p);
    // A selected edge has one colour all along.
    let color2 = select(b.color, a.color, a.select_override);
    v_out.final_color = select(a.color, color2, strip >= 2u);
    v_out.edge_coord = half_size * side;
    return v_out;
}

const M_1_SQRTPI = 0.5641895835477563;
const DISC_RADIUS = M_1_SQRTPI * 1.05;

fn edge_step(dist: f32) -> f32 {
    if (push.do_smooth_wire != 0) {
        return smoothstep(0.5 - DISC_RADIUS, 0.5 + DISC_RADIUS, dist);
    }
    return step(0.5, dist);
}

@fragment
fn frag_edges(v_in: VertOut) -> FragOut {
    let size = uniform_buf.sizes.edge;
    let dist = abs(v_in.edge_coord) - max(size - 0.5, 0.0);
    let mix_w = edge_step(dist);
    let mix_w_outer = edge_step(dist - max(size, 1.0));
    let outer = v_in.final_color_outer;
    var color = mix(outer, v_in.final_color, 1.0 - mix_w * outer.a);
    color.a *= 1.0 - select(mix_w, mix_w_outer, outer.a > 0.0);
    if (v_in.position.z > depth_at(vec2<i32>(v_in.position.xy))) {
        color.a *= push.alpha;
    }
    // These lines are smooth already.
    return FragOut(color, pack_line_data_no_aa());
}
#endif

#ifdef FACE
struct VertOut {
    // The same depth as the surface below, to be equal to it.
    @invariant @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
}

// `EDIT_MESH_face_color`
fn face_color(face_flag: u32) -> vec4<f32> {
    let colors = uniform_buf.colors;
    let freestyle = (face_flag & FACE_FREESTYLE) != 0u;
    let selected = (face_flag & FACE_SELECTED) != 0u;
    let is_active = (face_flag & FACE_ACTIVE) != 0u;
    let retopo = push.retopology_offset > 0.0;
    let selected_col = select(colors.face_select, colors.face_mode_select, push.select_face != 0);
    var color = select(colors.face, colors.face_retopology, retopo);
    color = select(color, colors.face_freestyle, freestyle);
    color = select(color, selected_col, selected);
    if (push.select_face != 0 && is_active) {
        color = vec4<f32>(mix(selected_col, colors.edit_mesh_active, 0.5).rgb, selected_col.a);
    }
    if (push.wire_shading != 0) {
        color.a *= select(1.0, 0.6, selected);
    } else if (!(push.select_face != 0 || selected || is_active || freestyle || retopo)) {
        // Only what stands out is shown over a solid surface.
        color.a = 0.0;
    }
    return color;
}

@vertex
fn vert_faces(v_in: VertexIn, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let vert = edit_position(v_in.pos, resource_id_buf[inst_id]);
    let m_data = unpack4xU8(v_in.data) & unpack4xU8(push.data_mask);
    v_out.final_color = face_color(m_data.x);
    v_out.final_color.a *= push.alpha;
    var p = vert.position;
    // Only the faces of a cage are moved. The others keep the very depth of the surface below them.
    if (push.ndc_offset != 0.0) {
        p.z -= push.ndc_offset_factor * push.ndc_offset;
    }
    v_out.position = clip_position(p);
    return v_out;
}

@fragment
fn frag_faces(v_in: VertOut) -> FragOut {
    return FragOut(v_in.final_color, vec4<f32>(0.0));
}
#endif

#ifdef EDIT_POINTS
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) vertex_crease: f32,
    @location(2) coord: vec2<f32>,
}

@vertex
fn vert_points(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let colors = uniform_buf.colors;
    let resource_id = resource_id_buf[inst_id];
#ifdef FACEDOT
    let v = vert_id / 6u;
    let nor_flag = edit_nor_flag[v];
    let vert = edit_position(edit_pos(v), resource_id);
    var p = vert.position;
    // `EDIT_MESH_facedot_color`
    var color = select(colors.vert, colors.facedot, nor_flag.w > 0.0);
    color = select(color, vec4<f32>(colors.edit_mesh_active.rgb, 1.0), nor_flag.w < 0.0);
    // Over the edges and vertices around it.
    p.z -= select(1e-6, 0.00035, view_is_perspective(view_buf[0]));
    let size = uniform_buf.sizes.face_dot;
    let lN = nor_flag.xyz;
    let is_occluded = test_occlusion(p, 0.0);
#else
    let v = edit_index[vert_id / 6u];
    let data = unpack4xU8(edit_data[v]);
    let m_data = data & unpack4xU8(push.data_mask);
    let vert = edit_position(edit_pos(v), resource_id);
    var p = vert.position;
    let crease = f32(m_data.z >> 4u) / 15.0;
    v_out.vertex_crease = crease;
    // `EDIT_MESH_vertex_color`
    var color = colors.vert;
    if ((m_data.y & VERT_ACTIVE) != 0u) {
        color = vec4<f32>(colors.edit_mesh_active.rgb, 1.0);
    } else if ((m_data.y & VERT_SELECTED) != 0u) {
        color = colors.vert_select;
    } else if (crease > 0.0) {
        color = mix(colors.vert, colors.edge_crease, crease);
    }
    let size = uniform_buf.sizes.vert * select(2.0, 3.0, crease > 0.0);
    if ((data.x & VERT_SELECTED) != 0u) {
        p.z -= 5e-7 * abs(p.w);
    }
    if ((data.x & VERT_ACTIVE) != 0u) {
        p.z -= 5e-7 * abs(p.w);
    }
    let lN = normal_unpack_i10(edit_nor[v]);
    let is_occluded = test_vertex_occlusion(p);
#endif
    color.a *= select(1.0, push.alpha, is_occluded);
    v_out.final_color = vec4<f32>(fresnel(color.rgb, lN, vert.view_pos, resource_id), color.a);
    p.z -= push.ndc_offset_factor * push.ndc_offset;
    var coord: vec2<f32>;
    v_out.position = clip_position(point_corner(p, size, vert_id % 6u, &coord));
    v_out.coord = coord;
    return v_out;
}

@fragment
fn frag_points(v_in: VertOut) -> FragOut {
    let centered = v_in.coord - 0.5;
    let dist_squared = dot(centered, centered);
    if (dist_squared > 0.25) {
        discard;
    }
    var color = v_in.final_color;
#ifndef FACEDOT
    // A ring for a vertex with a crease.
    if (v_in.vertex_crease > 0.0 && dist_squared > 0.125) {
        color = vec4<f32>(mix(color.rgb, uniform_buf.colors.edge_crease.rgb, v_in.vertex_crease), color.a);
    }
#endif
    return FragOut(color, vec4<f32>(0.0));
}
#endif

#ifdef EDIT_NORMALS
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) edge_start: vec2<f32>,
    @location(2) @interpolate(linear) edge_pos: vec2<f32>,
}

@vertex
fn vert_normals(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    v_out.position = CLIP_DISCARD;
    let view = view_buf[0];
    let obj = matrix_buf[resource_id_buf[inst_id]];
    let item = vert_id / 6u;
#ifdef FACE_NORMAL
    let v = item;
    let nor = edit_nor_flag[v].xyz;
    var color = uniform_buf.colors.normal;
#else
    let v = edit_index[item];
    let nor = normal_unpack_i10(edit_nor[v]);
#ifdef VERT_NORMAL
    var color = uniform_buf.colors.vnormal;
#else
    var color = uniform_buf.colors.lnormal;
#endif
#endif
    let n = normalize(model_normal_object_to_world(obj, nor));
    let start = model_point_object_to_world(obj, edit_pos(v));
    var reach = push.normal_size;
    if (push.is_constant_screen_size_normals != 0) {
        if (view_is_perspective(view)) {
            let dist_fac = length(view_position(view) - start);
            let cos_fac = dot(view_forward(view), view_world_incident_vector(view, start));
            reach = push.normal_screen_size * dist_fac * cos_fac * uniform_buf.pixel_fac * uniform_buf.sizes.pixel;
        } else {
            reach = push.normal_screen_size * mul_project_m4_v3_zfac(view, uniform_buf.pixel_fac, n) *
                uniform_buf.sizes.pixel;
        }
    }
    // From the normal's tip to the surface.
    let a = view_point_world_to_homogenous(view, start + n * reach);
    let b = view_point_world_to_homogenous(view, start);
    let corner = line_corner_get(a, b, vert_id % 6u);
    v_out.position = clip_position(corner.position);
    let alpha_a = select(1.0, push.alpha, test_occlusion(a, 0.00035));
    let alpha_b = select(1.0, push.alpha, test_occlusion(b, 0.00035));
    v_out.final_color = vec4<f32>(color.rgb, color.a * mix(alpha_a, alpha_b, corner.t_smooth));
    v_out.edge_start = screen_position(b);
    v_out.edge_pos = mix(screen_position(a), v_out.edge_start, corner.t);
    return v_out;
}

@fragment
fn frag_normals(v_in: VertOut) -> FragOut {
    return FragOut(v_in.final_color, pack_line_data(v_in.position.xy, v_in.edge_start, v_in.edge_pos));
}
#endif
