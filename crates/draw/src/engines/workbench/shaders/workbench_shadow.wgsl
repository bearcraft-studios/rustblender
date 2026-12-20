// SPDX-FileCopyrightText: 2022-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/shaders/workbench_shadow.bsl.hh (v5.3.1).
//
// Extrudes shadow casters along their silhouette. Manifold meshes make one quad per silhouette
// edge; others make one quad on their open edges and two on silhouette edges with two faces.
// Each vertex shader run reads a whole line with adjacency (or a triangle, for the caps) and makes
// one vertex of what a geometry shader would have made of it.
//
// The front ends lie in the surface itself, so their depth has to be the very one of the surface:
// positions are invariant here and in workbench_prepass.wgsl.
#include "draw_shader_shared.wgsl"

struct ShadowPassData {
    far_plane: vec4<f32>,
    light_direction_ws: vec3<f32>,
    pixel_size: f32,
};

struct ShadowVert {
    // Local position, and where its front and extruded ends are drawn.
    lP: vec3<f32>,
    front: vec4<f32>,
    back: vec4<f32>,
};

fn shadow_vertex(index: u32, obj: ObjectMatrices) -> ShadowVert {
    let v = index_buf[index];
    var out: ShadowVert;
    out.lP = vec3<f32>(pos_buf[v * 3u], pos_buf[v * 3u + 1u], pos_buf[v * 3u + 2u]);
    let view = view_buf[0];
    let L = pass_data.light_direction_ws;
    let ws_P = model_point_object_to_world(obj, out.lP);
    var extrude_distance = 1e5;
    let L_FP = dot(L, pass_data.far_plane.xyz);
    if (L_FP > 0.0) {
        let signed_distance = dot(pass_data.far_plane.xyz, ws_P) - pass_data.far_plane.w;
        extrude_distance = -signed_distance / L_FP;
        // Not past the far plane.
        extrude_distance -= 1e-3;
    }
    out.back = view_point_world_to_homogenous(view, ws_P + L * extrude_distance);
    out.front = view_point_world_to_homogenous(view, ws_P);
    return out;
}

fn length_squared(v: vec3<f32>) -> f32 {
    return dot(v, v);
}

@vertex
fn shadow_vert(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> @invariant @builtin(position) vec4<f32> {
    // Two triangles per quad, one quad per line, or two where every edge counts twice.
    let invocations = select(1u, 2u, double_manifold);
    let in_primitive = vert_id / (6u * invocations);
    let first = in_primitive * 4u;
    let out_vertex_id = vert_id % 3u;
    let out_primitive_id = (vert_id / 3u) % 2u;
    let out_invocation_id = (vert_id / 6u) % invocations;

    let obj = matrix_buf[resource_id_buf[inst_id]];
    let v0 = shadow_vertex(first, obj);
    let v1 = shadow_vertex(first + 1u, obj);
    let v2 = shadow_vertex(first + 2u, obj);
    let v3 = shadow_vertex(first + 3u, obj);

    let v10 = v0.lP - v1.lP;
    let v12 = v2.lP - v1.lP;
    let v13 = v3.lP - v1.lP;
    let n1 = cross(v12, v10);
    let n2 = cross(v13, v12);

    // Whether an area is null, relative to the lengths of the edges so that it does not depend on
    // the object's scale. Less or equal includes overlapping vertices, where both are zero.
    let faces_area = vec2<f32>(length_squared(n1), length_squared(n2));
    let edges_area = vec2<f32>(
        length_squared(v12) * length_squared(v10), length_squared(v13) * length_squared(v12));
    let degen_faces = faces_area <= 1e-10 * edges_area;
    if (all(degen_faces)) {
        return CLIP_DISCARD;
    }

    let ls_light_direction = model_normal_world_to_object(obj, pass_data.light_direction_ws);
    let facing = vec2<f32>(dot(n1, ls_light_direction), dot(n2, ls_light_direction));
    var backface = facing > vec2<f32>(0.0);
    var is_manifold = any(v0.lP != v3.lP);
    if (!double_manifold) {
        // A mesh known to be manifold only makes a quad when it meets a facing triangle.
        if ((degen_faces.x && backface.y) || (degen_faces.y && backface.x)) {
            return CLIP_DISCARD;
        }
    }
    // An edge with one degenerate triangle counts as open.
    backface.x = select(backface.x, !backface.y, degen_faces.x);
    backface.y = select(backface.y, !backface.x, degen_faces.y);
    is_manifold = select(is_manifold, false, any(degen_faces));

    // Both triangles face the same way: no silhouette.
    if (backface.x == backface.y) {
        return CLIP_DISCARD;
    }
    if (double_manifold && out_invocation_id != 0u && !is_manifold) {
        // Only edges with two triangles count twice.
        return CLIP_DISCARD;
    }

    // `extrude_edge`: a strip of four vertices, reversed when the first triangle faces away.
    var a = v1;
    var b = v2;
    if (backface.x) {
        a = v2;
        b = v1;
    }
    let is_odd = (out_primitive_id & 1u) != 0u;
    let strip_index = select(out_vertex_id, 2u - out_vertex_id, is_odd) + out_primitive_id;
    var position: vec4<f32>;
    switch (strip_index) {
        case 0u: { position = b.front; }
        case 1u: { position = a.front; }
        case 2u: { position = b.back; }
        default: { position = a.back; }
    }
    return clip_position(position);
}

@vertex
fn shadow_vert_caps(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> @invariant @builtin(position) vec4<f32> {
    // One triangle for the front cap, one for the back.
    let in_primitive = vert_id / 6u;
    let first = in_primitive * 3u;
    let out_vertex_id = vert_id % 3u;
    let out_invocation_id = (vert_id / 3u) % 2u;

    let obj = matrix_buf[resource_id_buf[inst_id]];
    let v0 = shadow_vertex(first, obj);
    let v1 = shadow_vertex(first + 1u, obj);
    let v2 = shadow_vertex(first + 2u, obj);
    let Ng = cross(v2.lP - v1.lP, v0.lP - v1.lP);
    let ls_light_direction = model_normal_world_to_object(obj, pass_data.light_direction_ws);
    let backface = dot(Ng, ls_light_direction) > 0.0;
    var invert = false;
    var is_manifold = true;
    if (double_manifold) {
        // Open meshes count every triangle once, as if it faced the light.
        invert = backface;
        is_manifold = false;
    }
    if (is_manifold && backface) {
        return CLIP_DISCARD;
    }
    // `emit_cap`.
    let front = out_invocation_id == 0u;
    var corner = v0;
    if (out_vertex_id == 1u) {
        corner = v1;
        if (invert == front) { corner = v2; }
    } else if (out_vertex_id == 2u) {
        corner = v2;
        if (invert == front) { corner = v1; }
    }
    if (front) {
        // It lies in the surface and must not be in front of it, which rounding makes it on OpenGL.
        corner.front.z += 1e-6 * corner.front.w;
        return clip_position(corner.front);
    }
    return clip_position(corner.back);
}

// Only depth and stencil are drawn.
@fragment
fn shadow_frag() {
}
