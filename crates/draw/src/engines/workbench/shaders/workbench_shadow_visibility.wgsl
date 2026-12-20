// SPDX-FileCopyrightText: 2022-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/shaders/workbench_shadow_visibility.bsl.hh
// (v5.3.1): which objects cast a shadow into the view, and by which method it has to be counted.
#include "draw_shader_shared.wgsl"
#include "draw_intersect.wgsl"

struct ExtrudedFrustum {
    corners: array<vec4<f32>, 16>,
    planes: array<vec4<f32>, 12>,
    corners_count: i32,
    planes_count: i32,
    _pad0: i32,
    _pad1: i32,
};

fn is_visible(box_in: IsectBox) -> bool {
    var box = box_in;
    for (var i_plane = 0; i_plane < extruded_frustum.planes_count; i_plane++) {
        let plane = extruded_frustum.planes[i_plane];
        var separating_axis = true;
        for (var i_corner = 0; i_corner < 8; i_corner++) {
            let signed_distance = dot(box.corners[i_corner], plane.xyz) - plane.w;
            if (signed_distance <= 0.0) {
                separating_axis = false;
                break;
            }
        }
        if (separating_axis) {
            return false;
        }
    }
    return true;
}

fn intersects_near_plane(box_in: IsectBox) -> bool {
    var box = box_in;
    let near_plane = view_culling_buf[0].frustum_planes[4];
    var on_positive_side = false;
    var on_negative_side = false;
    for (var i_corner = 0; i_corner < 8; i_corner++) {
        for (var i_displace = 0; i_displace < 2; i_displace++) {
            let corner = box.corners[i_corner] + push.shadow_direction * 1e5 * f32(i_displace);
            let signed_distance = dot(corner, -near_plane.xyz) - near_plane.w;
            if (signed_distance <= 0.0) {
                on_negative_side = true;
            } else {
                on_positive_side = true;
            }
            if (on_negative_side && on_positive_side) {
                return true;
            }
        }
    }
    return false;
}

@compute @workgroup_size(32)
fn culling_main(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let id = global_id.x;
    if (i32(id) >= push.resource_len) {
        return;
    }
    let bounds = bounds_buf[id];
    if (!drw_bounds_are_valid(bounds)) {
        return;
    }
    let box = isect_box_setup(
        bounds.bounding_corners[0].xyz,
        bounds.bounding_corners[1].xyz,
        bounds.bounding_corners[2].xyz,
        bounds.bounding_corners[3].xyz);
    let hide = ~(1u << (id & 31u));
    let visible = is_visible(box);
#ifdef DYNAMIC_PASS_SELECTION
    let use_fail_pass = push.force_fail_method != 0 || intersects_near_plane(box);
    if (!(visible && !use_fail_pass)) {
        atomicAnd(&pass_visibility_buf[id / 32u], hide);
    }
    if (!(visible && use_fail_pass)) {
        atomicAnd(&fail_visibility_buf[id / 32u], hide);
    }
#else
    if (!visible) {
        atomicAnd(&visibility_buf[id / 32u], hide);
    }
#endif
}
