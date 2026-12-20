// SPDX-FileCopyrightText: 2022-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/shaders/draw_visibility.bsl.hh (v5.3.1): clears the
// visibility bit of every resource outside the view. With one view there is a bit per resource,
// with more there are whole words per resource with a bit per view.
#include "draw_shader_shared.wgsl"
#include "draw_intersect.wgsl"

fn mask_visibility_bit(resource_id: u32, view_id: u32) {
    if (push.view_len > 1) {
        let index = resource_id * u32(push.visibility_word_per_draw) + (view_id / 32u);
        atomicAnd(&visibility_buf[index], ~(1u << (view_id & 31u)));
    } else {
        atomicAnd(&visibility_buf[resource_id / 32u], ~(1u << (resource_id & 31u)));
    }
}

@compute @workgroup_size(32)
fn visibility(@builtin(global_invocation_id) global_id: vec3<u32>) {
    let id = global_id.x;
    if (i32(id) >= push.resource_len) {
        return;
    }
    let bounds = bounds_buf[id];
    let valid = drw_bounds_are_valid(bounds);
    let box = isect_box_setup(
        bounds.bounding_corners[0].xyz,
        bounds.bounding_corners[1].xyz,
        bounds.bounding_corners[2].xyz,
        bounds.bounding_corners[3].xyz);
    let sphere = bounds.bounding_sphere;
    let inner = bounds.bounding_corners[3].w;
    for (var view_id = 0u; view_id < u32(push.view_len); view_id++) {
        if (view_culling_buf[view_id].bound_sphere.w == -1.0) {
            // This view is switched off.
            mask_visibility_bit(id, view_id);
        } else if (!valid) {
            // No culling.
            continue;
        } else if (intersect_view_sphere(sphere.xyz, inner, view_id)) {
            // Visible.
            continue;
        } else if (!intersect_view_sphere(sphere.xyz, sphere.w, view_id)) {
            mask_visibility_bit(id, view_id);
        } else if (!intersect_view_box(box, view_id)) {
            mask_visibility_bit(id, view_id);
        }
    }
}
