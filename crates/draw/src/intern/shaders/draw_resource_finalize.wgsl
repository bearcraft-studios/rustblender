// SPDX-FileCopyrightText: 2022-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/shaders/draw_resource_finalize.bsl.hh (v5.3.1): the world
// space bounds of every resource from its object space ones. `draw_resource.rs` has the same on
// the CPU, for devices whose draws are made there.
#include "draw_shader_shared.wgsl"

fn reduce_add(v: vec3<f32>) -> f32 {
    return v.x + v.y + v.z;
}

@compute @workgroup_size(64)
fn resource_finalize(@builtin(global_invocation_id) global_id: vec3<u32>) {
    // Only the resources that were sent again.
    let resource_id = global_id.x + u32(push.resource_first);
    if (resource_id >= u32(push.resource_len)) {
        return;
    }
    let model = matrix_buf[resource_id].model;
    // Box centre and half extent to what generated coordinates are scaled and moved by.
    let loc = infos_buf[resource_id].orco_add;
    let size = infos_buf[resource_id].orco_mul;
    let orco_mul = select(1.0 / (size * 2.0), vec3<f32>(0.0), size == vec3<f32>(0.0));
    infos_buf[resource_id].orco_add = (loc - size) * -orco_mul;
    infos_buf[resource_id].orco_mul = orco_mul;

    var bounds = bounds_buf[resource_id];
    if (!drw_bounds_corners_are_valid(bounds)) {
        return;
    }
    let model3 = to_mat3x3(model);
    // Corners to origin and sides.
    let p0 = bounds.bounding_corners[0].xyz;
    var p01 = bounds.bounding_corners[1].xyz - p0;
    var p02 = bounds.bounding_corners[2].xyz - p0;
    var p03 = bounds.bounding_corners[3].xyz - p0;
    // Avoid a flat box.
    p01.x = max(p01.x, 1e-4);
    p02.y = max(p02.y, 1e-4);
    p03.z = max(p03.z, 1e-4);
    let diagonal = p01 + p02 + p03;
    let center = p0 + diagonal * 0.5;
    let a = abs(diagonal);
    let min_axis = min(a.x, min(a.y, a.z));
    var sphere = vec4<f32>((model * vec4<f32>(center, 1.0)).xyz, length(model3 * diagonal) * 0.5);
    var corner0 = (model * vec4<f32>(p0, 1.0)).xyz;
    var side_x = model3 * p01;
    // Always have the right handedness in the corner vectors.
    if ((infos_buf[resource_id].flag & OBJECT_NEGATIVE_SCALE) != 0u) {
        corner0 += side_x;
        side_x = -side_x;
    }
    // Bypass the test for very large objects.
    if (sphere.w > 1e12) {
        sphere.w = -2.0;
    }
    // Bypass culling for objects flattened on an axis.
    let object_scale = vec3<f32>(
        reduce_add(abs(model[0].xyz)), reduce_add(abs(model[1].xyz)), reduce_add(abs(model[2].xyz)));
    if (any(object_scale < vec3<f32>(1e-10))) {
        sphere.w = -2.0;
    }
    bounds.bounding_corners[0] = vec4<f32>(corner0, bounds.bounding_corners[0].w);
    bounds.bounding_corners[1] = vec4<f32>(side_x, bounds.bounding_corners[1].w);
    bounds.bounding_corners[2] = vec4<f32>(model3 * p02, bounds.bounding_corners[2].w);
    bounds.bounding_corners[3] = vec4<f32>(model3 * p03, min_axis);
    bounds.bounding_sphere = sphere;
    bounds_buf[resource_id] = bounds;
}
