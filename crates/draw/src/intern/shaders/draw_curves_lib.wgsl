// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/shaders/draw_curves.bsl.hh (v5.3.1): the vertices of
// curves, drawn as one long strip with an end mark after each curve. The original ends a strip
// with a vertex at no number; WebGPU does not promise what that draws, so here each triangle or
// line of the strip is drawn on its own, and those with an end mark in them are left out.

// Values of the strip's points that are not how far they are from the curve's first.
const CYCLIC_ENDPOINT_PIVOT = 1073741823;
const END_OF_CURVE = 2147483647;

#ifdef CURVES_VERTEX
struct CurvesPoint {
    P: vec3<f32>,
    radius: f32,
    // Along the curve.
    T: vec3<f32>,
    // Across it, -1..1.
    azimuthal_offset: f32,
    curve_id: i32,
    // The strip ends here.
    is_restart: bool,
}

// The strip's vertex a corner of its triangle `i` (or line) is at. Every other triangle of a strip
// is turned round.
fn curves_strip_vertex(i: u32, corner: u32) -> u32 {
#ifdef CURVES_STRAND
    return i + corner;
#else
    return i + select(corner, select(corner, 1u - corner, corner < 2u), (i & 1u) != 0u);
#endif
}

fn curves_point_get(vertex_id: u32) -> CurvesPoint {
    var pt: CurvesPoint;
    // `segment_get`
    let segment = vertex_id / CURVES_VERTEX_PER_SEGMENT;
    var v_idx = vertex_id % CURVES_VERTEX_PER_SEGMENT;
    var is_restart = segment >= arrayLength(&curves_indirection);
#ifdef CURVES_CYLINDER
    let is_end_of_segment = v_idx == CURVES_VERTEX_PER_SEGMENT - 1u;
    is_restart = is_restart || is_end_of_segment;
    if (!is_end_of_segment && (segment & 1u) == 0u) {
        v_idx ^= 1u;
    }
#endif

    // `indirection_get`
    var curve_segment = 0;
    var is_cyclic_point = false;
    let value = curves_indirection[segment];
    pt.curve_id = 0;
    if (value == END_OF_CURVE) {
        is_restart = true;
    } else if (value >= 0) {
        pt.curve_id = value;
    } else if (value <= -CYCLIC_ENDPOINT_PIVOT) {
        curve_segment = -value - CYCLIC_ENDPOINT_PIVOT;
        is_cyclic_point = true;
    } else {
        curve_segment = -value;
    }
    if (curve_segment != 0) {
        pt.curve_id = curves_indirection[i32(segment) - curve_segment];
    }

#ifdef CURVES_CYLINDER
    let end = i32(v_idx & 1u);
    curve_segment += end;
    is_cyclic_point = is_cyclic_point && end != 0;
    let point_id = i32(segment) + pt.curve_id + end;
    pt.azimuthal_offset = f32(v_idx >> 1u) / f32(CURVES_FACES) * 2.0 - 1.0;
#else
    let point_id = i32(segment) - pt.curve_id;
#ifdef CURVES_STRAND
    pt.azimuthal_offset = 0.0;
#else
    pt.azimuthal_offset = f32(v_idx) * 2.0 - 1.0;
#endif
#endif

    let pos_rad = curves_pos_rad[point_id];
    pt.P = pos_rad.xyz;
    pt.radius = pos_rad.w;
    if (curve_segment == 0) {
        pt.T = curves_pos_rad[point_id + 1].xyz - pt.P;
    } else if (is_cyclic_point) {
        pt.T = curves_pos_rad[point_id - curve_segment + 1].xyz - pt.P;
    } else {
        pt.T = pt.P - curves_pos_rad[point_id - 1].xyz;
    }
    pt.is_restart = is_restart;
    return pt;
}

// The point corner `vert_id` of the triangles (or lines) made of the strip is at. `is_restart` is
// set for all corners of one that has an end mark in it.
fn curves_corner_get(vert_id: u32) -> CurvesPoint {
    let prim = vert_id / CURVES_CORNERS;
    var pt: CurvesPoint;
    var is_cut = false;
    for (var corner = 0u; corner < CURVES_CORNERS; corner++) {
        let p = curves_point_get(curves_strip_vertex(prim, corner));
        is_cut = is_cut || p.is_restart;
        if (corner == vert_id % CURVES_CORNERS) {
            pt = p;
        }
    }
    pt.is_restart = is_cut;
    return pt;
}

fn sin_from_cos(c: f32) -> f32 {
    return sqrt(max(0.0, 1.0 - c * c));
}

// A point of the surface around a curve, in world space.
struct CurvesShapePoint {
    P: vec3<f32>,
    N: vec3<f32>,
    // The curve's own directions: along it, across it and towards the view.
    T: vec3<f32>,
    curve_B: vec3<f32>,
    curve_N: vec3<f32>,
}

// `object_to_world` and `shape_point_get`, with a radius of at least `min_radius` in the world.
fn curves_shape_point_get(
    view: ViewMatrices, obj: ObjectMatrices, pt: CurvesPoint, min_radius: f32
) -> CurvesShapePoint {
    var shape: CurvesShapePoint;
    shape.P = model_point_object_to_world(obj, pt.P);
    shape.T = normalize((obj.model * vec4<f32>(pt.T, 0.0)).xyz);
    shape.curve_B = normalize(cross(shape.T, view_world_incident_vector(view, shape.P)));
    shape.curve_N = cross(shape.curve_B, shape.T);
    shape.N = shape.curve_B * pt.azimuthal_offset + shape.curve_N * sin_from_cos(abs(pt.azimuthal_offset));
#ifndef CURVES_STRAND
    let scale = vec3<f32>(length(obj.model[0].xyz), length(obj.model[1].xyz), length(obj.model[2].xyz));
    shape.P += shape.N * max(pt.radius * length(scale) * 0.57735026918962576451, min_radius);
#endif
    return shape;
}
#endif
