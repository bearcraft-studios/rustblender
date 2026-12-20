// SPDX-FileCopyrightText: 2019-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_background_frag.glsl,
// overlay_antialiasing.bsl.hh and overlay_xray_fade.bsl.hh (v5.3.1): the overlays' passes over the
// whole view.
#include "gpu_shader_fullscreen.wgsl"
#include "overlay_common.wgsl"

#ifdef BACKGROUND
const BG_SOLID = 0;
const BG_GRADIENT = 1;
const BG_CHECKER = 2;
const BG_RADIAL = 3;

// 4x4 pattern of less than one step of 8 bits, against bands in gradients.
fn dither(frag_co: vec2<f32>) -> f32 {
    let pattern = array<vec4<f32>, 4>(
        vec4<f32>(0.0, 8.0, 2.0, 10.0),
        vec4<f32>(12.0, 4.0, 14.0, 6.0),
        vec4<f32>(3.0, 11.0, 1.0, 9.0),
        vec4<f32>(15.0, 7.0, 13.0, 5.0));
    let co = vec2<i32>(frag_co) % 4;
    return ((pattern[co.x][co.y] + 0.5) * (1.0 / 16.0) - 0.5) * (1.0 / 255.0);
}

@fragment
fn background_frag(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = vec2<i32>(frag_co.xy);
    let screen_uv = frag_co.xy * uniform_buf.size_viewport_inv;
    let alpha = textureLoad(color_buffer, texel, 0).a;
    let depth = textureLoad(depth_buffer, texel, 0).r;
    let colors = uniform_buf.colors;
    let col_high = pow(colors.background.rgb, vec3<f32>(1.0 / 2.2));
    let col_low = pow(colors.background_gradient.rgb, vec3<f32>(1.0 / 2.2));
    var bg_col = colors.background.rgb;
    switch (push.bg_type) {
        case BG_GRADIENT: {
            bg_col = pow(mix(col_low, col_high, screen_uv.y), vec3<f32>(2.2)) + dither(frag_co.xy);
        }
        case BG_RADIAL: {
            let dist = length(screen_uv - 0.5) * 1.41421356237;
            bg_col = pow(mix(col_high, col_low, dist), vec3<f32>(2.2)) + dither(frag_co.xy);
        }
        case BG_CHECKER: {
            let p = vec2<i32>(floor(frag_co.xy / (uniform_buf.sizes.checker * uniform_buf.sizes.pixel)));
            bg_col = select(colors.checker_secondary.rgb, colors.checker_primary.rgb, p.x % 2 == p.y % 2);
        }
        default: {}
    }
    bg_col = mix(bg_col, push.color_override.rgb, push.color_override.a);
    // Multiplied already, as the picture under it is.
    var color = vec4<f32>(bg_col, 1.0) * (1.0 - alpha);
    // Overlays are added to what has nothing behind it.
    if (depth == 1.0 && alpha == 1.0) {
        color.a = 1.0;
    }
    return color;
}
#endif

#ifdef XRAY_FADE
// Dims overlays that surfaces cover, by how much the surfaces let through.
@fragment
fn xray_fade_frag(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = vec2<i32>(frag_co.xy);
    let front_depth = textureLoad(depth_in_front_tx, texel, 0).r;
    let front_xray_depth = textureLoad(xray_depth_in_front_tx, texel, 0).r;
    if (front_xray_depth != 1.0) {
        if (front_depth < front_xray_depth) {
            return vec4<f32>(push.opacity);
        }
        discard;
    }
    // Merge the two.
    let depth = select(textureLoad(depth_tx, texel, 0).r, 0.0, front_depth != 1.0);
    if (depth < textureLoad(xray_depth_tx, texel, 0).r) {
        return vec4<f32>(push.opacity);
    }
    discard;
}
#endif

#ifdef ANTIALIASING
// Each line covers a pixel's width but is drawn on whole pixels only; every pixel keeps how far
// from its centre the line is, so here its neighbours can take their share of it.

const M_1_SQRTPI = 0.5641895835477563;
const DISC_RADIUS = M_1_SQRTPI * 1.05;
const LINE_SMOOTH_START = 0.5 - DISC_RADIUS;
const LINE_SMOOTH_END = 0.5 + DISC_RADIUS;

struct TexelData {
    color: vec4<f32>,
    depth: f32,
    dir: vec2<f32>,
    dist: f32,
    dist_raw: f32,
}

fn line_is_valid(t: TexelData) -> bool {
    return t.dist_raw != 0.0 && t.dist_raw != 1.0;
}

fn smooth_falloff(x: f32) -> f32 {
    let t = saturate((x - LINE_SMOOTH_END) / (LINE_SMOOTH_START - LINE_SMOOTH_END));
    return t * t * (3.0 - 2.0 * t);
}

fn line_coverage(t: TexelData, kernel_size: f32) -> f32 {
    if (push.do_smooth_lines != 0) {
        return smooth_falloff(abs(t.dist) - kernel_size);
    }
    return step(-0.5, kernel_size - abs(t.dist));
}

fn fetch_texel(texel: vec2<i32>, offset: vec2<i32>) -> TexelData {
    var t: TexelData;
    // Outside of the view there is nothing.
    let at = texel + offset;
    let size = vec2<i32>(textureDimensions(color_tx));
    let inside = all(at >= vec2<i32>(0)) && all(at < size);
    var data = vec2<f32>(0.0);
    if (inside) {
        t.color = textureLoad(color_tx, at, 0);
        t.depth = textureLoad(depth_tx, at, 0).r;
        data = textureLoad(line_tx, at, 0).rg;
    }
    // Data for a pixel that is drawn but not to be smoothed counts as none.
    t.dist_raw = select(data.y, 0.0, data.y == 1.0);
    t.dist = (data.y - 0.5) * 2.5;
    let sin_theta = (data.x - 0.5) * 2.0;
    t.dir = normalize(vec2<f32>(sin_theta, sqrt(max(0.0, 1.0 - sin_theta * sin_theta))));
    if (any(offset != vec2<i32>(0))) {
        // `offset_to_neighbor`: only across the line's main direction.
        let is_dir_horizontal = abs(t.dir.x) > abs(t.dir.y);
        if (!line_is_valid(t) || (offset.x != 0) != is_dir_horizontal) {
            t.dist = 1e10;
        } else {
            t.dist += dot(vec2<f32>(offset), -t.dir);
        }
    }
    return t;
}

fn neighbor_kernel(
    target_in: TexelData, neighbor_in: TexelData, background: vec4<f32>, kernel_size: f32
) -> TexelData {
    var center = target_in;
    if (!line_is_valid(neighbor_in)) {
        return center;
    }
    let coverage = line_coverage(neighbor_in, kernel_size);
    if (coverage == 0.0) {
        return center;
    }
    let neighbor = mix(background, neighbor_in.color, coverage);
    let target_over = center.depth < neighbor_in.depth;
    let over = select(neighbor, center.color, target_over);
    var under = select(center.color, neighbor, target_over);
    if (background.a == 0.0) {
        center.color = over + under * (1.0 - over.a);
    } else {
        under.a *= 1.0 - over.a;
        center.color = (over * over.a + under * under.a) / (over.a + under.a);
    }
    if (!target_over) {
        center.depth = neighbor_in.depth;
    }
    return center;
}

@fragment
fn antialiasing_frag(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = vec2<i32>(frag_co.xy);
    var center = fetch_texel(texel, vec2<i32>(0));
    if (push.do_smooth_lines == 0 && center.dist <= 1.0) {
        // Neither wide nor smooth lines.
        return center.color;
    }
    let neighbors = array<TexelData, 4>(
        fetch_texel(texel, vec2<i32>(1, 0)), fetch_texel(texel, vec2<i32>(-1, 0)),
        fetch_texel(texel, vec2<i32>(0, 1)), fetch_texel(texel, vec2<i32>(0, -1)));

    // `furthest_texel`: the colour behind the lines, guessed from the pixel farthest away.
    var background = vec4<f32>(0.0);
    if (push.do_background_fetch != 0) {
        background = center.color;
        var depth = center.depth;
        for (var i = 0; i < 4; i++) {
            if (neighbors[i].depth > depth) {
                depth = neighbors[i].depth;
                background = neighbors[i].color;
            }
        }
    }

    let original_center_has_alpha = center.color.a < 1.0;
    let kernel_size = uniform_buf.sizes.pixel * 0.5 - 0.5;
    if (line_is_valid(center)) {
        center.color = mix(background, center.color, line_coverage(center, kernel_size));
    }
    for (var i = 0; i < 4; i++) {
        center = neighbor_kernel(center, neighbors[i], background, kernel_size);
    }

    // Thin lines in a dense wireframe would be too dark, so they are filled in.
    if (!original_center_has_alpha && line_is_valid(center) && kernel_size < 0.45) {
        let lines_raw =
            vec4<f32>(neighbors[0].dist_raw, neighbors[1].dist_raw, neighbors[2].dist_raw, neighbors[3].dist_raw);
        let blend = saturate(dot(vec4<f32>(0.25), step(vec4<f32>(1e-2), lines_raw)) * 2.0 - 1.0);
        center.color = mix(center.color, center.color / center.color.a, blend);
    }
    return center.color;
}
#endif
