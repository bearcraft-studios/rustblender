// SPDX-FileCopyrightText: 2018-2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// The area borders are ported from source/blender/gpu/shaders/gpu_shader_area_borders.bsl.hh
// (v5.3.1), with the ring the original builds from vertices worked out per pixel.

// A window's frame: regions' pictures, the borders between areas and their outlines. Colours are
// display values and are blended as such, as the original's interface is.

struct Window {
    // Width and height in pixels.
    size: vec2<f32>,
    pad: vec2<f32>,
}

@group(0) @binding(0) var<uniform> window: Window;
@group(1) @binding(0) var picture: texture_2d<f32>;

struct Shape {
    // xmin, xmax, ymin, ymax in window pixels, y up.
    @location(0) rect: vec4<f32>,
    @location(1) color: vec4<f32>,
    // Borders: how far they reach in, the part of it that is border. Outlines: line width, radius.
    @location(2) params: vec4<f32>,
}

struct Varying {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) rect: vec4<f32>,
    @location(1) @interpolate(flat) color: vec4<f32>,
    @location(2) @interpolate(flat) params: vec4<f32>,
}

// A quad over the rectangle, `grow` pixels bigger all around.
fn quad(vertex: u32, shape: Shape, grow: f32) -> Varying {
    let right = (vertex & 1u) != 0u;
    let top = (vertex & 2u) != 0u;
    let x = select(shape.rect.x - grow, shape.rect.y + grow, right);
    let y = select(shape.rect.z - grow, shape.rect.w + grow, top);
    var out: Varying;
    out.position = vec4(x / window.size.x * 2.0 - 1.0, y / window.size.y * 2.0 - 1.0, 0.0, 1.0);
    out.rect = shape.rect;
    out.color = shape.color;
    out.params = shape.params;
    return out;
}

// The pixel in window coordinates, y up. The original draws the frame shifted by 0.375 pixels
// (GLA_PIXEL_OFS).
fn pixel(position: vec4<f32>) -> vec2<f32> {
    return vec2(position.x, window.size.y - position.y) - vec2(0.375);
}

@vertex
fn vs_picture(@builtin(vertex_index) vertex: u32, shape: Shape) -> Varying {
    return quad(vertex, shape, 0.0);
}

// Pixel for pixel: region pictures have their first row at the top.
@fragment
fn fs_picture(in: Varying) -> @location(0) vec4<f32> {
    let top = window.size.y - in.rect.w;
    let at = vec2<i32>(floor(in.position.xy - vec2(in.rect.x, top)));
    return textureLoad(picture, at, 0);
}

@vertex
fn vs_border(@builtin(vertex_index) vertex: u32, shape: Shape) -> Varying {
    return quad(vertex, shape, 0.05 * shape.params.x + 1.0);
}

@fragment
fn fs_border(in: Varying) -> @location(0) vec4<f32> {
    let scale = in.params.x;
    let width = in.params.y;
    let p = pixel(in.position);
    let center = vec2(in.rect.x + in.rect.y, in.rect.z + in.rect.w) * 0.5;
    let half_size = vec2(in.rect.y - in.rect.x, in.rect.w - in.rect.z) * 0.5;
    // 0 at the start of the border's reach, 1 at the rectangle's edge.
    let uv = max(abs(p - center) - (half_size - vec2(scale)), vec2(0.0)) / scale;
    if max(uv.x, uv.y) > 1.05 {
        discard;
    }
    // The inner side of the ring: two straight pieces per corner.
    let inner = (1.0 - width) * 0.9238795;
    if dot(uv, vec2(0.9238795, 0.3826834)) < inner && dot(uv, vec2(0.3826834, 0.9238795)) < inner {
        discard;
    }
    let dist = (length(uv) - (0.98 - width)) * scale;
    let alpha = in.color.a * smoothstep(-0.09, 1.09, dist);
    return vec4(in.color.rgb * alpha, alpha);
}

@vertex
fn vs_outline(@builtin(vertex_index) vertex: u32, shape: Shape) -> Varying {
    return quad(vertex, shape, 1.0);
}

@fragment
fn fs_outline(in: Varying) -> @location(0) vec4<f32> {
    let line = in.params.x;
    let radius = in.params.y;
    let p = pixel(in.position);
    let center = vec2(in.rect.x + in.rect.y, in.rect.z + in.rect.w) * 0.5;
    let half_size = vec2(in.rect.y - in.rect.x, in.rect.w - in.rect.z) * 0.5;
    let q = abs(p - center) - half_size + vec2(radius);
    let d = length(max(q, vec2(0.0))) + min(max(q.x, q.y), 0.0) - radius;
    // The line lies inside the rectangle.
    let cover = clamp(0.5 - d, 0.0, 1.0) * clamp(0.5 + d + line, 0.0, 1.0);
    let alpha = in.color.a * cover;
    return vec4(in.color.rgb * alpha, alpha);
}
