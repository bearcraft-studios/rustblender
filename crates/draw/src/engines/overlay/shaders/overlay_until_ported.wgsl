// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later
//
// What a view needs around the solid mode until the overlay engine is ported: the background, the
// outlines of selected objects (after the original's colours and one pixel width, but not its
// separate pass, so hidden objects have none), and the copy to the window.
#include "gpu_shader_fullscreen.wgsl"
#include "draw_shader_shared.wgsl"

#ifdef BACKGROUND
@fragment
fn background_frag() -> @location(0) vec4<f32> {
    return push.color;
}
#endif

#ifdef OUTLINE_SELECT
fn id_at(p: vec2<i32>) -> u32 {
    let size = vec2<i32>(textureDimensions(object_id_tx));
    return textureLoad(object_id_tx, clamp(p, vec2<i32>(0), size - 1), 0).r;
}

// 2 for the active object, 1 for another selected one.
fn rank(id: u32) -> u32 {
    if (id == 0u || id > arrayLength(&infos_buf)) {
        return 0u;
    }
    let flag = infos_buf[id - 1u].flag;
    if ((flag & OBJECT_SELECTED) == 0u) {
        return 0u;
    }
    return select(1u, 2u, (flag & OBJECT_ACTIVE) != 0u);
}

@fragment
fn outline_select_frag(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(frag_co.xy);
    let center = id_at(p);
    let ids = vec4<u32>(
        id_at(p + vec2<i32>(-1, 0)), id_at(p + vec2<i32>(1, 0)),
        id_at(p + vec2<i32>(0, -1)), id_at(p + vec2<i32>(0, 1)));
    var best = 0u;
    for (var i = 0; i < 4; i++) {
        if (ids[i] != center) {
            best = max(best, max(rank(center), rank(ids[i])));
        }
    }
    if (best == 0u) {
        discard;
    }
    return select(push.selected, push.active_color, best == 2u);
}
#endif

#ifdef OUTPUT
// Row 0 of the picture is its bottom row; a window's is its top one.
@fragment
fn output_frag(@builtin(position) frag_co: vec4<f32>) -> @location(0) vec4<f32> {
    let size = vec2<i32>(textureDimensions(color_tx));
    // The triangle is drawn upside down too, so the pixel is found from the window's end.
    let p = vec2<i32>(i32(frag_co.x), size.y - 1 - i32(frag_co.y));
    return vec4<f32>(textureLoad(color_tx, clamp(p, vec2<i32>(0), size - 1), 0).rgb, 1.0);
}
#endif
