// SPDX-FileCopyrightText: 2020-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/shaders/draw_pointcloud.bsl.hh (v5.3.1): each point as a
// dome that faces the view, five triangles of a strip. The shader binds `ptcloud_pos_rad`.

struct PointcloudShapePoint {
    P: vec3<f32>,
    N: vec3<f32>,
}

// `i` is the triangle of the strip, `corner` one of its three.
fn pointcloud_shape_pos(i: u32, corner: u32) -> vec3<f32> {
    // Every other triangle of a strip is turned round.
    let c = select(corner, select(corner, 1u - corner, corner < 2u), (i & 1u) != 0u);
    switch (i + c) {
        case 0u: { return vec3<f32>(-1.0, 0.0, 0.0); }
        case 1u: { return vec3<f32>(0.0, -1.0, 0.0); }
        case 2u: { return vec3<f32>(0.0, 0.0, 1.0); }
        case 3u: { return vec3<f32>(1.0, 0.0, 0.0); }
        case 4u: { return vec3<f32>(0.0, 0.0, 1.0); }
        case 5u: { return vec3<f32>(0.0, 1.0, 0.0); }
        default: { return vec3<f32>(-1.0, 0.0, 0.0); }
    }
}

// Vertex `vert_id` of all points' triangles, in world space.
fn pointcloud_shape_point_get(
    view: ViewMatrices, obj: ObjectMatrices, is_mirrored: bool, vert_id: u32
) -> PointcloudShapePoint {
    let pos_rad = ptcloud_pos_rad[vert_id / 15u];
    let P = model_point_object_to_world(obj, pos_rad.xyz);
    let scale = vec3<f32>(length(obj.model[0].xyz), length(obj.model[1].xyz), length(obj.model[2].xyz));
    let radius = pos_rad.w * length(scale) * 0.57735026918962576451;
    // A basis that faces the view.
    let V = view_world_incident_vector(view, P);
    let facing_y = normalize(cross(view.viewinv[1].xyz, V));
    let facing = mat3x3<f32>(cross(facing_y, V), facing_y, V);
    var N = facing * pointcloud_shape_pos((vert_id % 15u) / 3u, vert_id % 3u);
    if (is_mirrored) {
        N = -N;
    }
    return PointcloudShapePoint(P + N * radius, N);
}
