// SPDX-FileCopyrightText: 2017-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/shaders/workbench_composite.bsl.hh,
// workbench_cavity.bsl.hh and workbench_curvature.bsl.hh (v5.3.1): lights the G-buffer.
#include "gpu_shader_fullscreen.wgsl"
#include "workbench_world_light.wgsl"

#ifdef USE_CAVITY
// From The Alchemy screen-space ambient obscurance algorithm
// http://graphics.cs.williams.edu/papers/AlchemyHPG11/VV11AlchemyAO.pdf
// x: darkening of valleys, y: lightening of ridges.
fn cavity_compute(view: ViewMatrices, screenco: vec2<f32>) -> vec2<f32> {
    let depth = textureSampleLevel(depth_tx, depth_tx_samp, screenco, 0.0).r;
    // Background, and in front.
    if (depth == 1.0 || depth == 0.0) {
        return vec2<f32>(0.0);
    }
    let position = view_point_screen_to_view(view, vec3<f32>(screenco, depth));
    let normal = normal_decode(textureSampleLevel(normal_tx, normal_tx_samp, screenco, 0.0));
    let jitter_co = (screenco * world_data.viewport_size) * world_data.cavity_jitter_scale;
    let noise = textureSampleLevel(jitter_tx, jitter_tx_samp, jitter_co, 0.0).rgb;

    // The offset in screen space: a point in camera space at the depth of the pixel, times the
    // projection matrix.
    let homcoord = view.winmat[2][3] * position.z + view.winmat[3][3];
    var offset = vec2<f32>(
        view.winmat[0][0] * world_data.cavity_distance / homcoord,
        view.winmat[1][1] * world_data.cavity_distance / homcoord);
    // From -1..1 to 0..1 for texture coordinates.
    offset *= 0.5;

    let rotX = noise.rg;
    let rotY = vec2<f32>(-rotX.y, rotX.x);
    var cavities = 0.0;
    var edges = 0.0;
    for (var i = world_data.cavity_sample_start; i < world_data.cavity_sample_end && i < 512; i++) {
        // xy: direction of the sample, z: its distance from the centre of the disk.
        let sample_coord = cavity_samples[i].xyz;
        // Turned by a random angle.
        var dir_jittered = vec2<f32>(dot(sample_coord.xy, rotX), dot(sample_coord.xy, rotY));
        dir_jittered *= sample_coord.z + noise.b;
        let uvcoords = screenco + dir_jittered * offset;
        if (any(abs(uvcoords - 0.5) > vec2<f32>(0.5))) {
            continue;
        }
        var s_depth = textureSampleLevel(depth_tx, depth_tx_samp, uvcoords, 0.0).r;
        // Gives good edges even where no neighbour is found.
        let is_background = s_depth == 1.0;
        s_depth = select(s_depth, depth, is_background);
        var s_pos = view_point_screen_to_view(view, vec3<f32>(uvcoords, s_depth));
        if (is_background) {
            s_pos.z -= world_data.cavity_distance;
        }
        let dir = s_pos - position;
        let len = length(dir);
        let f_cavities = dot(dir, normal);
        let f_edge = -f_cavities;
        let f_bias = 0.05 * len + 0.0001;
        let attenuation = 1.0 / (len * (1.0 + len * len * world_data.cavity_attenuation));
        // The bias avoids self shadowing.
        if (f_cavities > -f_bias) {
            cavities += f_cavities * attenuation;
        }
        if (f_edge > f_bias) {
            edges += f_edge * attenuation;
        }
    }
    cavities *= world_data.cavity_sample_count_inv;
    edges *= world_data.cavity_sample_count_inv;
    // Cavities must not wash out the look of the surface.
    cavities = clamp(cavities * world_data.cavity_valley_factor, 0.0, 1.0);
    return vec2<f32>(cavities, edges * world_data.cavity_ridge_factor);
}
#endif

#ifdef USE_CURVATURE
fn curvature_soft_clamp(curvature: f32, control: f32) -> f32 {
    if (curvature < 0.5 / control) {
        return curvature * (1.0 - curvature * control);
    }
    return 0.25 / control;
}

fn object_id_at(uv: vec2<f32>) -> u32 {
    return textureLoad(object_id_tx, texel_of(uv, textureDimensions(object_id_tx)), 0).r;
}

fn normal_at(uv: vec2<f32>) -> vec3<f32> {
    return normal_decode(textureSampleLevel(normal_tx, normal_tx_samp, uv, 0.0));
}

fn curvature_compute(uv: vec2<f32>) -> f32 {
    let offset = vec3<f32>(world_data.viewport_size_inv, 0.0) * world_data.ui_scale;
    let object_up = object_id_at(uv + offset.zy);
    let object_down = object_id_at(uv - offset.zy);
    let object_right = object_id_at(uv + offset.xz);
    let object_left = object_id_at(uv - offset.xz);
    // No outlines of objects.
    if (object_up != object_down || object_right != object_left) {
        return 0.0;
    }
    // Nor the background.
    if (object_up == object_right && object_right == 0u) {
        return 0.0;
    }
    let normal_up = normal_at(uv + offset.zy).g;
    let normal_down = normal_at(uv - offset.zy).g;
    let normal_right = normal_at(uv + offset.xz).r;
    let normal_left = normal_at(uv - offset.xz).r;
    let normal_diff = (normal_up - normal_down) + (normal_right - normal_left);
    if (normal_diff < 0.0) {
        return -2.0 * curvature_soft_clamp(-normal_diff, world_data.curvature_valley);
    }
    return 2.0 * curvature_soft_clamp(normal_diff, world_data.curvature_ridge);
}
#endif

@fragment
fn resolve_frag(@builtin(position) frag_coord: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = frag_coord.xy / vec2<f32>(textureDimensions(depth_tx));
    let depth = textureSampleLevel(depth_tx, depth_tx_samp, uv, 0.0).r;
    if (depth == 1.0) {
        // The background.
        discard;
    }
    let view = view_buf[0];
    // Lighting is worked out in view space.
    let P = view_point_screen_to_view(view, vec3<f32>(uv, 0.5));
    let V = view_incident_vector(view, P);
    var N = normal_decode(textureSampleLevel(normal_tx, normal_tx_samp, uv, 0.0));
    let mat_data = textureSampleLevel(material_tx, material_tx_samp, uv, 0.0);
    let base_color = mat_data.rgb;
    var color = base_color;
#ifdef USE_MATCAP
    // With matcaps alpha says which side faces the view.
    N = select(-N, N, mat_data.a > 0.0);
    color = get_matcap_lighting(base_color, N, V);
#endif
    if (lighting_mode == WORKBENCH_LIGHTING_STUDIO) {
        let m = float_pair_decode(mat_data.a);
        color = get_world_lighting(base_color, m.x, m.y, N, V);
    }
    var cavity = vec2<f32>(0.0);
    var curvature = 0.0;
#ifdef USE_CAVITY
    cavity = cavity_compute(view, uv);
#endif
#ifdef USE_CURVATURE
    curvature = curvature_compute(uv);
#endif
    color *= clamp((1.0 - cavity.x) * (1.0 + cavity.y) * (1.0 + curvature), 0.0, 4.0);
#ifdef USE_SHADOW
    let shadow = textureLoad(stencil_tx, texel_of(uv, textureDimensions(stencil_tx)), 0).r != 0u;
    color *= get_shadow(N, shadow);
#endif
    return vec4<f32>(color, 1.0);
}
