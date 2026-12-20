// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/shaders/draw_intersect.bsl.hh (v5.3.1): the shapes that
// objects' bounds are tested with against the view's frustum. `view_culling_buf` is bound by the
// includer.

struct IsectBox {
    corners: array<vec3<f32>, 8>,
    planes: array<vec4<f32>, 6>,
};

fn isect_plane_setup(p: vec3<f32>, v1: vec3<f32>, v2: vec3<f32>) -> vec4<f32> {
    let normal_to_plane = normalize(cross(v1, v2));
    return vec4<f32>(normal_to_plane, -dot(normal_to_plane, p));
}

// A box from its origin and three sides, right-handed.
fn isect_box_setup(origin: vec3<f32>, side_x: vec3<f32>, side_y: vec3<f32>, side_z: vec3<f32>) -> IsectBox {
    var data: IsectBox;
    data.corners[0] = origin;
    data.corners[1] = origin + side_x;
    data.corners[2] = origin + side_y + side_x;
    data.corners[3] = origin + side_y;
    data.corners[4] = data.corners[0] + side_z;
    data.corners[5] = data.corners[1] + side_z;
    data.corners[6] = data.corners[2] + side_z;
    data.corners[7] = data.corners[3] + side_z;
    data.planes[0] = isect_plane_setup(data.corners[0], side_y, side_z);
    data.planes[1] = isect_plane_setup(data.corners[0], side_x, side_y);
    data.planes[2] = isect_plane_setup(data.corners[0], side_z, side_x);
    // Assumes that the opposite sides are parallel.
    data.planes[3] = vec4<f32>(-data.planes[0].xyz, -dot(-data.planes[0].xyz, data.corners[6]));
    data.planes[4] = vec4<f32>(-data.planes[1].xyz, -dot(-data.planes[1].xyz, data.corners[6]));
    data.planes[5] = vec4<f32>(-data.planes[2].xyz, -dot(-data.planes[2].xyz, data.corners[6]));
    return data;
}

fn intersect_view_box(box_in: IsectBox, view_id: u32) -> bool {
    var i_box = box_in;
    // All corners outside one plane of the frustum: not in view.
    for (var p = 0; p < 6; p++) {
        let plane = view_culling_buf[view_id].frustum_planes[p];
        var any_positive = false;
        for (var v = 0; v < 8; v++) {
            if (dot(plane, vec4<f32>(i_box.corners[v], 1.0)) > 0.0) {
                any_positive = true;
                break;
            }
        }
        if (!any_positive) {
            return false;
        }
    }
    // The whole frustum outside one side of the box.
    for (var p = 0; p < 6; p++) {
        var any_positive = false;
        for (var v = 0; v < 8; v++) {
            if (dot(i_box.planes[p], vec4<f32>(view_culling_buf[view_id].frustum_corners[v].xyz, 1.0)) > 0.0) {
                any_positive = true;
                break;
            }
        }
        if (!any_positive) {
            return false;
        }
    }
    return true;
}

fn intersect_view_sphere(center: vec3<f32>, radius: f32, view_id: u32) -> bool {
    for (var p = 0; p < 6; p++) {
        if (dot(view_culling_buf[view_id].frustum_planes[p], vec4<f32>(center, 1.0)) < -radius) {
            return false;
        }
    }
    return true;
}
