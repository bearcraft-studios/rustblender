// SPDX-FileCopyrightText: 2017-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_outline_prepass_vert.glsl,
// overlay_outline_prepass_wire_vert.glsl, overlay_outline_prepass_frag.glsl and
// overlay_outline_detect_frag.glsl (v5.3.1): outlines of selected objects. First every one of them
// writes its number into a picture, then lines are drawn where the numbers change.
#ifdef OUTLINE_DETECT
#include "gpu_shader_fullscreen.wgsl"
#endif
#include "overlay_common.wgsl"

#ifdef OUTLINE_PREPASS
struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) ob_id: u32,
}

// `outline_id_pack`: the colour's number above the object's.
fn outline_ob_id(resource_id: u32) -> u32 {
    let is_active = (infos_buf[resource_id].flag & OBJECT_ACTIVE) != 0u;
    var color_id = select(1u, 3u, is_active);
    if (push.is_transform != 0) {
        color_id = 0u;
    }
    return (color_id << 14u) | ((resource_id + 1u) & 0x3FFFu);
}

@fragment
fn prepass_frag(v_in: VertOut) -> @location(0) u32 {
    return v_in.ob_id;
}

#ifdef GEOMETRY_MESH
@vertex
fn vert_mesh(v_in: VertexIn, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let resource_id = resource_id_buf[inst_id];
    let world_pos = model_point_object_to_world(matrix_buf[resource_id], v_in.pos);
    var p = view_point_world_to_homogenous(view_buf[0], world_pos);
    // Nearer, so that the surface itself does not hide it.
    p.z -= 1e-3;
    v_out.position = clip_position(p);
    v_out.ob_id = outline_ob_id(resource_id);
    return v_out;
}
#endif

#ifdef GEOMETRY_POINTCLOUD
#include "draw_pointcloud_lib.wgsl"

@vertex
fn vert_pointcloud(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let resource_id = resource_id_buf[inst_id];
    let is_mirrored = (infos_buf[resource_id].flag & OBJECT_NEGATIVE_SCALE) != 0u;
    let pt = pointcloud_shape_point_get(view_buf[0], matrix_buf[resource_id], is_mirrored, vert_id);
    var p = view_point_world_to_homogenous(view_buf[0], pt.P);
    p.z -= 1e-3;
    v_out.position = clip_position(p);
    v_out.ob_id = outline_ob_id(resource_id);
    return v_out;
}
#endif

#ifdef CURVES_VERTEX
#include "draw_curves_lib.wgsl"

// A point of a curve in clip space.
fn curves_position(pt: CurvesPoint, resource_id: u32) -> vec4<f32> {
    let view = view_buf[0];
    let obj = matrix_buf[resource_id];
    // Wide enough to cover a pixel, or thin hair would have an outline full of holes.
    let depth = view_point_world_to_homogenous(view, model_point_object_to_world(obj, pt.P)).w;
    let min_radius = depth * 1.25 * uniform_buf.size_viewport_inv.y * view.wininv[1][1];
    let shape = curves_shape_point_get(view, obj, pt, min_radius);
    var p = view_point_world_to_homogenous(view, shape.P);
    p.z -= 1e-3;
    return p;
}

@vertex
fn vert_curves(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    let resource_id = resource_id_buf[inst_id];
#ifdef CURVES_STRAND_QUADS
    let pa = curves_point_get(vert_id / 6u);
    let pb = curves_point_get(vert_id / 6u + 1u);
    let is_cut = pa.is_restart || pb.is_restart;
    let a = curves_position(pa, resource_id);
    let b = curves_position(pb, resource_id);
    v_out.position = clip_position(line_corner_get(a, b, vert_id % 6u).position);
#else
    let pt = curves_corner_get(vert_id);
    let is_cut = pt.is_restart;
    v_out.position = clip_position(curves_position(pt, resource_id));
#endif
    v_out.ob_id = outline_ob_id(resource_id);
    if (is_cut) {
        v_out.position = CLIP_DISCARD;
    }
    return v_out;
}
#endif

#ifdef OUTLINE_WIRE
fn wire_world_pos(i: u32, obj: ObjectMatrices) -> vec3<f32> {
    let v = wire_index[i] * 3u;
    return model_point_object_to_world(obj, vec3<f32>(wire_pos[v], wire_pos[v + 1u], wire_pos[v + 2u]));
}

fn safe_normalize(v: vec3<f32>) -> vec3<f32> {
    let len = length(v);
    return v * select(0.0, 1.0 / len, len != 0.0);
}

// The edges of a mesh that are on its outline: those between a face that looks here and one that
// looks away. Each edge comes with the corners across it.
@vertex
fn vert_wire(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertOut {
    var v_out: VertOut;
    v_out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    let resource_id = resource_id_buf[inst_id];
    let obj = matrix_buf[resource_id];
    let view = view_buf[0];
    let edge = vert_id / 6u;
    let w0 = wire_world_pos(edge * 4u, obj);
    let w1 = wire_world_pos(edge * 4u + 1u, obj);
    let w2 = wire_world_pos(edge * 4u + 2u, obj);
    let w3 = wire_world_pos(edge * 4u + 3u, obj);
    let v1 = (view.viewmat * vec4<f32>(w1, 1.0)).xyz;
    let to_view = mat3x3<f32>(view.viewmat[0].xyz, view.viewmat[1].xyz, view.viewmat[2].xyz);
    let v12 = to_view * (w2 - w1);
    let n0 = safe_normalize(cross(v12, to_view * (w0 - w1)));
    let n3 = safe_normalize(cross(to_view * (w3 - w1), v12));
    let view_vec = -view_incident_vector(view, v1);
    let fac0 = dot(view_vec, n0);
    let fac3 = dot(view_vec, n3);
    // Faces seen edge on count as outline.
    if (abs(fac0) > 1e-5 && abs(fac3) > 1e-5 && sign(fac0) == sign(fac3)) {
        return v_out;
    }
    var a = view_point_world_to_homogenous(view, w1);
    var b = view_point_world_to_homogenous(view, w2);
    a.z -= 1e-3;
    b.z -= 1e-3;
    v_out.position = clip_position(line_corner_get(a, b, vert_id % 6u).position);
    v_out.ob_id = outline_ob_id(resource_id);
    return v_out;
}
#endif
#endif

#ifdef OUTLINE_DETECT
const XPOS = 1;
const XNEG = 2;
const YPOS = 4;
const YNEG = 8;
const ALL = 15;

fn id_at(texel: vec2<i32>) -> u32 {
    let size = vec2<i32>(textureDimensions(outline_id_tx));
    return textureLoad(outline_id_tx, clamp(texel, vec2<i32>(0), size - 1), 0).r;
}

// Which of four pixels around a corner are of another object, in the order of `textureGather`;
// `base` is the lower left one.
fn gather_edges(base: vec2<i32>, ref_id: u32) -> vec4<bool> {
    let ids = vec4<u32>(
        id_at(base + vec2<i32>(0, 1)), id_at(base + vec2<i32>(1, 1)), id_at(base + vec2<i32>(1, 0)), id_at(base));
    return ids != vec4<u32>(ref_id);
}

// Turn clockwise.
fn turn(v: vec2<f32>, quarters: i32) -> vec2<f32> {
    switch (quarters) {
        case 1: { return vec2<f32>(v.y, -v.x); }
        case 2: { return -v; }
        case 3: { return vec2<f32>(-v.y, v.x); }
        default: { return v; }
    }
}

fn turn_edges(v: vec4<bool>, quarters: i32) -> vec4<bool> {
    switch (quarters) {
        case 1: { return v.yzwx; }
        case 2: { return v.zwxy; }
        case 3: { return v.wxyz; }
        default: { return v; }
    }
}

const PROXIMITY_OFS = -0.35;

struct LineOffset {
    point: vec2<f32>,
    more: bool,
}

fn line_offset(edges: vec2<bool>, ofs: vec2<f32>, point: vec2<f32>) -> LineOffset {
    if (edges.x && edges.y) {
        return LineOffset(point - vec2<f32>(0.0, ofs.y), false);
    }
    if (!edges.x) {
        return LineOffset(point + vec2<f32>(0.0, ofs.y), false);
    }
    // The line goes on past this pixel.
    return LineOffset(point + vec2<f32>(ofs.x, 0.0), true);
}

// Where a nearly level line starts and ends, from the pixels on both sides. Returns start, end.
fn straight_line_dir(edges1: vec4<bool>, edges2: vec4<bool>) -> vec4<f32> {
    let end = vec2<f32>(1.5, 0.5 + PROXIMITY_OFS);
    var e = line_offset(edges1.xw, vec2<f32>(1.0, 0.5), end);
    if (e.more) {
        e = line_offset(edges1.yz, vec2<f32>(1.0, 0.5), e.point);
    }
    var s = line_offset(edges2.yz, vec2<f32>(-1.0, 0.5), vec2<f32>(-end.x, end.y));
    if (s.more) {
        s = line_offset(edges2.xw, vec2<f32>(-1.0, 0.5), s.point);
    }
    return vec4<f32>(s.point, e.point);
}

fn diag_offset(edges: vec4<bool>) -> vec2<f32> {
    if (edges.w && edges.z) {
        return vec2<f32>(2.5, 0.5);
    }
    if (!edges.x && !edges.w) {
        return vec2<f32>(0.5, 2.5);
    }
    if (edges.w) {
        return vec2<f32>(2.5, 0.5);
    }
    return vec2<f32>(0.5, 2.5);
}

fn diag_dir(edges1: vec4<bool>, edges2: vec4<bool>) -> vec4<f32> {
    var end = diag_offset(edges1) + diag_offset(turn_edges(!edges2, 2));
    var start = vec2<f32>(-PROXIMITY_OFS, 0.0);
    if (end.x == end.y) {
        start = vec2<f32>(-1.0, 1.0) * PROXIMITY_OFS * 0.4;
    } else if (end.x > end.y) {
        start = vec2<f32>(0.0, PROXIMITY_OFS);
    }
    end += start;
    return vec4<f32>(start, end);
}

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
}

@fragment
fn detect_frag(@builtin(position) frag_co: vec4<f32>) -> FragOut {
    var out: FragOut;
    let texel = vec2<i32>(frag_co.xy);
    let ref_id = id_at(texel);
    let offsets = array<vec2<i32>, 4>(vec2<i32>(1, 0), vec2<i32>(-1, 0), vec2<i32>(0, 1), vec2<i32>(0, -1));

    // The object the line belongs to: this one, or where there is none the first beside.
    var ref_col = ref_id;
    var depth_at = texel;
    var has_edge = vec4<bool>(false);
    for (var i = 0; i < 4; i++) {
        let at = texel + offsets[i];
        let id = id_at(at);
        if (ref_col == 0u) {
            ref_col = id;
            depth_at = at;
        }
        has_edge[i] = id != ref_id;
    }
    if (push.do_thick_outlines != 0 && !any(has_edge)) {
        for (var i = 0; i < 4; i++) {
            let at = texel + offsets[i] * 2;
            let id = id_at(at);
            if (ref_col == 0u) {
                ref_col = id;
                depth_at = at;
            }
            has_edge[i] = id != ref_id;
        }
    }
    if (push.is_xray_wires != 0) {
        // The numbers are drawn as lines then; two pixels of line are enough.
        has_edge.y = false;
        has_edge.w = false;
    }

    let edge_case = dot(select(vec4<i32>(0), vec4<i32>(XPOS, XNEG, YPOS, YNEG), has_edge), vec4<i32>(1));
    if (edge_case == ALL || edge_case == 0) {
        discard;
    }

    let colors = uniform_buf.colors;
    var color = vec4<f32>(0.0);
    switch (ref_col >> 14u) {
        case 0u: { color = colors.transform; }
        case 1u: { color = colors.object_select; }
        case 3u: { color = colors.active_object; }
        default: { color = colors.transform; }
    }
    if (ref_col == 0u) {
        color = vec4<f32>(0.0);
    }
    let size = vec2<i32>(textureDimensions(outline_id_tx));
    let at = clamp(depth_at, vec2<i32>(0), size - 1);
    let ref_depth = textureLoad(outline_depth_tx, at, 0).r;
    let scene_depth = textureLoad(scene_depth_tx, at, 0).r;
    // A little more than the steps of a 24 bit depth.
    let occluded = ref_depth > scene_depth + 3.0 / 8388608.0;
    // Not quite opaque, which tells the smoothing to blend it.
    out.color = color * select(1.0, push.alpha_occlu, occluded) * (254.0 / 255.0);

    if (push.do_anti_aliasing == 0) {
        out.line_output = vec4<f32>(0.0);
        return out;
    }

    // `.xy` is where the line starts, `.zw` where it ends, from the pixel's centre.
    var line = vec4<f32>(0.0);
    var quarters = 0;
    switch (edge_case) {
        case YPOS: {
            line = straight_line_dir(
                gather_edges(texel + vec2<i32>(2, 0), ref_id), gather_edges(texel + vec2<i32>(-3, 0), ref_id));
        }
        case YNEG: {
            quarters = 2;
            line = straight_line_dir(
                turn_edges(gather_edges(texel + vec2<i32>(-3, -1), ref_id), 2),
                turn_edges(gather_edges(texel + vec2<i32>(2, -1), ref_id), 2));
        }
        case XPOS: {
            quarters = 1;
            line = straight_line_dir(
                turn_edges(gather_edges(texel + vec2<i32>(0, 2), ref_id), 1),
                turn_edges(gather_edges(texel + vec2<i32>(0, -3), ref_id), 1));
        }
        case XNEG: {
            quarters = 3;
            line = straight_line_dir(
                turn_edges(gather_edges(texel + vec2<i32>(-1, 2), ref_id), 3),
                turn_edges(gather_edges(texel + vec2<i32>(-1, -3), ref_id), 3));
        }
        case 6: {
            // XNEG and YPOS
            line = diag_dir(
                gather_edges(texel + vec2<i32>(1, 1), ref_id), gather_edges(texel + vec2<i32>(-2, -2), ref_id));
        }
        case 9: {
            // XPOS and YNEG
            quarters = 2;
            line = diag_dir(
                turn_edges(gather_edges(texel + vec2<i32>(-2, -2), ref_id), 2),
                turn_edges(gather_edges(texel + vec2<i32>(1, 1), ref_id), 2));
        }
        case 5: {
            // XPOS and YPOS
            quarters = 1;
            line = diag_dir(
                turn_edges(gather_edges(texel + vec2<i32>(1, -2), ref_id), 1),
                turn_edges(gather_edges(texel + vec2<i32>(-2, 1), ref_id), 1));
        }
        case 10: {
            // XNEG and YNEG
            quarters = 3;
            line = diag_dir(
                turn_edges(gather_edges(texel + vec2<i32>(-2, 1), ref_id), 3),
                turn_edges(gather_edges(texel + vec2<i32>(1, -2), ref_id), 3));
        }
        case 14, 13: {
            // All but one of the sides: the tip of something.
            line = vec4<f32>(-0.5, 0.0, 0.5, 0.0);
        }
        case 11, 7: {
            line = vec4<f32>(0.0, -0.5, 0.0, 0.5);
        }
        default: {}
    }
    out.line_output = pack_line_data(vec2<f32>(0.0), turn(line.xy, quarters), turn(line.zw, quarters));
    return out;
}
#endif
