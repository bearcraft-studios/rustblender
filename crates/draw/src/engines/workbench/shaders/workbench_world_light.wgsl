// SPDX-FileCopyrightText: 2018-2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/shaders/workbench_world_light.bsl.hh and
// workbench_matcap.bsl.hh (v5.3.1). The includer declares `world_data`, and `matcap_tx` for matcaps.
#include "workbench_common.wgsl"

// [Drobot2014a] Low Level Optimizations for GCN.
fn fast_rcp(v: vec4<f32>) -> vec4<f32> {
    return bitcast<vec4<f32>>(vec4<i32>(0x7eef370b) - bitcast<vec4<i32>>(v));
}

// A rough Fresnel effect with roughness attenuation.
fn brdf_approx(spec_color: vec3<f32>, roughness: f32, NV: f32) -> vec3<f32> {
    let fresnel = exp2(-8.35 * NV) * (1.0 - roughness);
    return mix(spec_color, vec3<f32>(1.0), fresnel);
}

// Normalized Blinn shading; pi is already divided into the light power.
fn blinn_specular(shininess: vec4<f32>, spec_angle: vec4<f32>, NL: vec4<f32>) -> vec4<f32> {
    let normalization_factor = shininess * 0.125 + 1.0;
    return pow(spec_angle, shininess) * NL * normalization_factor;
}

// NL has to be unclamped, w in 0..1.
fn wrapped_lighting(NL: vec4<f32>, w: vec4<f32>) -> vec4<f32> {
    let w_1 = w + 1.0;
    let denom = fast_rcp(w_1 * w_1);
    return clamp((NL + w) * denom, vec4<f32>(0.0), vec4<f32>(1.0));
}

fn get_world_lighting(base_color: vec3<f32>, roughness: f32, metallic: f32, N: vec3<f32>, I: vec3<f32>) -> vec3<f32> {
    var specular_color = vec3<f32>(0.0);
    var diffuse_color = base_color;
    let use_specular = world_data.use_specular != 0;
    if (use_specular) {
        diffuse_color = mix(base_color, vec3<f32>(0.0), metallic);
        specular_color = mix(vec3<f32>(0.05), base_color, metallic);
    }
    var specular_light = world_data.ambient_color.rgb;
    var diffuse_light = world_data.ambient_color.rgb;
    let wrap = vec4<f32>(
        world_data.lights[0].diffuse_color_wrap.a,
        world_data.lights[1].diffuse_color_wrap.a,
        world_data.lights[2].diffuse_color_wrap.a,
        world_data.lights[3].diffuse_color_wrap.a);
    if (use_specular) {
        // All four lights at once.
        let R = -reflect(I, N);
        var spec_angle: vec4<f32>;
        var spec_NL: vec4<f32>;
        var wrapped_NL: vec4<f32>;
        for (var i = 0; i < 4; i++) {
            let L = world_data.lights[i].direction.xyz;
            let half_dir = normalize(L + I);
            wrapped_NL[i] = dot(L, R);
            spec_angle[i] = saturate(dot(half_dir, N));
            spec_NL[i] = saturate(dot(L, N));
        }
        var gloss = vec4<f32>(1.0 - roughness);
        // Less gloss for smooth light, as for a bigger light.
        gloss *= 1.0 - wrap;
        let shininess = exp2(10.0 * gloss + 1.0);
        var spec_light = blinn_specular(shininess, spec_angle, spec_NL);
        // Simulates light from the surroundings.
        let w = mix(wrap, vec4<f32>(1.0), roughness);
        let spec_env = wrapped_lighting(wrapped_NL, w);
        spec_light = mix(spec_light, spec_env, wrap * wrap);
        for (var i = 0; i < 4; i++) {
            specular_light += spec_light[i] * world_data.lights[i].specular_color.rgb;
        }
        let NV = saturate(dot(N, I));
        specular_color = brdf_approx(specular_color, roughness, NV);
    }
    specular_light *= specular_color;
    var diff_NL: vec4<f32>;
    for (var i = 0; i < 4; i++) {
        diff_NL[i] = dot(world_data.lights[i].direction.xyz, N);
    }
    let diff_light = wrapped_lighting(diff_NL, wrap);
    for (var i = 0; i < 4; i++) {
        diffuse_light += diff_light[i] * world_data.lights[i].diffuse_color_wrap.rgb;
    }
    // Energy conservation with coloured specular looks strange: a monochromatic intensity
    // limits that.
    let spec_energy = dot(specular_color, vec3<f32>(0.33333));
    diffuse_light *= diffuse_color * (1.0 - spec_energy);
    return diffuse_light + specular_light;
}

fn get_shadow(N: vec3<f32>, force_shadow: bool) -> f32 {
    let light_factor = -dot(N, world_data.shadow_direction_vs.xyz);
    var shadow_mix = smoothstep(world_data.shadow_shift, world_data.shadow_focus, light_factor);
    shadow_mix *= select(world_data.shadow_mul, 0.0, force_shadow);
    return shadow_mix + world_data.shadow_add;
}

#ifdef USE_MATCAP
fn matcap_uv_compute(I: vec3<f32>, N: vec3<f32>, flipped: bool) -> vec2<f32> {
    // Quick creation of an orthonormal basis.
    let a = 1.0 / (1.0 + I.z);
    let b = -I.x * I.y * a;
    let b1 = vec3<f32>(1.0 - I.x * I.x * a, b, -I.x);
    let b2 = vec3<f32>(b, 1.0 - I.y * I.y * a, -I.y);
    var matcap_uv = vec2<f32>(dot(b1, N), dot(b2, N));
    if (flipped) {
        matcap_uv.x = -matcap_uv.x;
    }
    return matcap_uv * 0.496 + 0.5;
}

fn get_matcap_lighting(base_color: vec3<f32>, N: vec3<f32>, I: vec3<f32>) -> vec3<f32> {
    let flipped = world_data.matcap_orientation != 0;
    let uv = matcap_uv_compute(I, N, flipped);
    // Layer 1 holds the highlights, if the matcap has them; else this reads layer 0 again.
    let diffuse = textureSampleLevel(matcap_tx, matcap_tx_samp, uv, 0, 0.0).rgb;
    let specular = textureSampleLevel(matcap_tx, matcap_tx_samp, uv, 1, 0.0).rgb;
    return diffuse * base_color + specular * f32(world_data.use_specular);
}
#endif
