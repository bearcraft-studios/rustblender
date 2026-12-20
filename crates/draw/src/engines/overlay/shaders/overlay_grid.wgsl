// SPDX-FileCopyrightText: 2017-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_grid_vert.glsl,
// overlay_grid_frag.glsl and overlay_grid_common_lib.glsl (v5.3.1): the floor and the axes as
// lines, three levels of spacing at a time. The UV editor's grid comes with that editor.
#include "overlay_common.wgsl"

const OVERLAY_GRID_STEPS_LEN = 8;
const OVERLAY_GRID_STEPS_DRAW = 3u;
const OVERLAY_GRID_ITER_LEN = 4;

const SHOW_GRID = 1 << 0u;
const SHOW_AXES = 1 << 1u;
const AXIS_X = 1 << 2u;
const AXIS_Y = 1 << 3u;
const AXIS_Z = 1 << 4u;
const PLANE_XY = 1 << 5u;
const PLANE_XZ = 1 << 6u;
const PLANE_YZ = 1 << 7u;
const GRID_ALIGNED = 1 << 8u;
const GRID_BEHIND_GEOMETRY = 1 << 12u;

struct OVERLAY_GridData {
    steps: array<vec4<f32>, 8>,
    offset: vec2<f32>,
    clip_rect: vec2<f32>,
    level: f32,
    num_lines: u32,
    _pad0: u32,
    _pad1: u32,
}

fn has(bits: i32) -> bool {
    return (push.grid_flag & bits) != 0;
}

struct GridVert {
    // False for lines that are not drawn.
    valid: bool,
    position: vec4<f32>,
    pos: vec3<f32>,
    coord: vec2<f32>,
    alpha: f32,
    emphasis: f32,
}

struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) coord: vec2<f32>,
    @location(2) @interpolate(flat, either) alpha_emphasis: vec2<f32>,
    @location(3) @interpolate(flat, either) edge_start: vec2<f32>,
    @location(4) @interpolate(linear) edge_pos: vec2<f32>,
}

fn pow3(x: f32) -> f32 {
    return x * x * x;
}

fn smooth_step(a: f32, b: f32, x: f32) -> f32 {
    // Defined for a > b too, which `smoothstep` is not.
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}

// One end of a line of the grid or of an axis.
fn grid_vertex(vertex_id: u32) -> GridVert {
    var v: GridVert;
    v.valid = false;
    let view = view_buf[0];
    let is_persp = view_is_perspective(view);
    let side = vertex_id & 1u;

    // `decode_grid_data` and `decode_axis_data`: which line this is.
    var P: vec2<f32>;
    var axis: u32;
    var line_level: u32;
    let lines_half = max(f32(grid_buf.num_lines >> 1u), 1.0);
    if (has(SHOW_GRID)) {
        var id = vertex_id >> 1u;
        axis = id & 1u;
        id = id >> 1u;
        line_level = OVERLAY_GRID_STEPS_DRAW - 1u - id / grid_buf.num_lines;
        id = id % grid_buf.num_lines;
        P = vec2<f32>((f32(id) - lines_half) / lines_half, select(-1.0, 1.0, side != 0u));
        P = select(P.yx, P, axis == 0u);
    } else {
        axis = vertex_id >> 1u;
        line_level = OVERLAY_GRID_STEPS_DRAW - 1u;
        P = vec2<f32>(select(-1.0, 1.0, side != 0u), 0.0);
    }

    let offset = select(1, 0, has(GRID_ALIGNED));
    let level = clamp(i32(grid_buf.level) + i32(line_level) - offset, 0, OVERLAY_GRID_STEPS_LEN - 1);
    let step_size = grid_buf.steps[level][axis];
    if (step_size == 0.0) {
        return v;
    }
    var step_offs = grid_buf.offset;
    if (has(SHOW_GRID)) {
        // Keep the lines where they are while the view moves.
        if (axis != 0u) {
            step_offs.y = round(step_offs.y / step_size) * step_size;
        } else {
            step_offs.x = round(step_offs.x / step_size) * step_size;
        }
    } else if (has(SHOW_AXES)) {
        step_offs = vec2<f32>(view_position(view)[axis], 0.0);
    }

    v.coord = P;
    v.emphasis = saturate(f32(line_level) - fract(grid_buf.level));
    v.alpha = saturate(f32(line_level) + 1.0 - fract(grid_buf.level));
    if (!is_persp) {
        v.alpha *= smooth_step(step_size * 0.25, step_size * pow3(0.25), uniform_buf.pixel_fac);
    }

    P *= lines_half;
    P = step_offs + step_size * P;

    var clip_min = vec2<f32>(-FLT_MAX);
    var clip_max = vec2<f32>(FLT_MAX);
    if (has(SHOW_GRID)) {
        clip_min = step_offs - grid_buf.clip_rect;
        clip_max = step_offs + grid_buf.clip_rect;
    } else {
        // `unpack_xy_to_axis`
        var rect = vec3<f32>(grid_buf.clip_rect, 0.0);
        if (has(PLANE_XZ)) {
            rect = vec3<f32>(grid_buf.clip_rect.x, 0.0, grid_buf.clip_rect.y);
        } else if (has(PLANE_YZ)) {
            rect = vec3<f32>(0.0, grid_buf.clip_rect);
        }
        let clip_rect = select(rect[axis], grid_buf.clip_rect.x, axis == 2u);
        clip_min = vec2<f32>(step_offs.x - clip_rect, 0.0);
        clip_max = vec2<f32>(step_offs.x + clip_rect, 0.0);
    }
    if (all(P < clip_min) || all(P > clip_max)) {
        return v;
    }
    P = clamp(P, clip_min, clip_max);

    if (has(SHOW_GRID)) {
        if (has(PLANE_XY)) {
            v.pos = vec3<f32>(P, 0.0);
        } else if (has(PLANE_XZ)) {
            v.pos = vec3<f32>(P.x, 0.0, P.y);
        } else {
            v.pos = vec3<f32>(0.0, P);
        }
        // `is_occluded_by_higher_level`: lines that are on a coarser level too are left to it.
        if (line_level < OVERLAY_GRID_STEPS_DRAW - 1u && level < OVERLAY_GRID_STEPS_LEN - 1) {
            let j = abs(P[axis]) / grid_buf.steps[level + 1][axis];
            if (abs(floor(j) - j) <= 1e-4) {
                return v;
            }
        }
    } else {
        if (!has(AXIS_X << axis)) {
            return v;
        }
        v.pos = vec3<f32>(0.0);
        v.pos[axis] = P.x;
    }

    v.position = view.winmat * (view.viewmat * vec4<f32>(v.pos, 1.0));
    if (is_persp) {
        // Each level a little nearer than the one below it, and all around the surfaces that lie
        // in the floor.
        let z_factor = f32(push.grid_iter * i32(OVERLAY_GRID_STEPS_DRAW) + i32(line_level)) /
            f32(OVERLAY_GRID_ITER_LEN * i32(OVERLAY_GRID_STEPS_DRAW));
        v.position.z += mix(0.00025, -0.00020, z_factor);
    } else if (has(GRID_BEHIND_GEOMETRY)) {
        v.position.z = 1.0;
    }
    v.valid = true;
    return v;
}

@vertex
fn vert_main(@builtin(vertex_index) vert_id: u32) -> VertOut {
    var v_out: VertOut;
    v_out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    let line = vert_id / 6u;
    let a = grid_vertex(line * 2u);
    let b = grid_vertex(line * 2u + 1u);
    if (!a.valid || !b.valid) {
        return v_out;
    }
    let corner = line_corner_get(a.position, b.position, vert_id % 6u);
    v_out.position = clip_position(corner.position);
    v_out.pos = mix(a.pos, b.pos, corner.t_smooth);
    v_out.coord = mix(a.coord, b.coord, corner.t_smooth);
    // Flat values are those of the line's last end.
    v_out.alpha_emphasis = vec2<f32>(b.alpha, b.emphasis);
    v_out.edge_start = screen_position(b.position);
    v_out.edge_pos = mix(screen_position(a.position), v_out.edge_start, corner.t);
    return v_out;
}

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
}

@fragment
fn frag_main(v_in: VertOut) -> FragOut {
    var out: FragOut;
    let view = view_buf[0];
    let eps = vec2<f32>(2e-7);
    let mask = vec3<bool>(
        has(AXIS_X) && all(abs(v_in.pos.yz) <= eps),
        has(AXIS_Y) && all(abs(v_in.pos.xz) <= eps),
        has(AXIS_Z) && all(abs(v_in.pos.xy) <= eps));
    // Lines of the grid make room for the axes.
    if (any(mask) && has(SHOW_GRID)) {
        discard;
    }
    let colors = uniform_buf.colors;
    var color = mix(colors.grid, colors.grid_emphasis, v_in.alpha_emphasis.y);
    if (mask.x) {
        color = colors.grid_axis_x;
    } else if (mask.y) {
        color = colors.grid_axis_y;
    } else if (mask.z) {
        color = colors.grid_axis_z;
    }
    color.a *= v_in.alpha_emphasis.x;

    let is_persp = view_is_perspective(view);
    if (is_persp) {
        color.a *= 1.0 - min(1.0, length(v_in.coord));
        // Fade at low angles and towards the far plane.
        var V = view_position(view) - v_in.pos;
        let dist = length(V);
        V /= dist;
        if (v_in.pos.z == 0.0) {
            color.a *= 1.0 - pow3(1.0 - abs(V.z));
        }
        let far_clip = -view_far(view);
        color.a *= 1.0 - smoothstep(0.0, 0.5 * far_clip, dist - 0.5 * far_clip);
    } else {
        if (!has(GRID_ALIGNED)) {
            let fade = 1.0 - min(1.0, dot(v_in.coord, v_in.coord));
            color.a *= fade * fade;
        }
        if (has(PLANE_XY)) {
            color.a *= 1.0 - pow3(1.0 - abs(view_forward(view).z));
        }
    }

    out.line_output = vec4<f32>(0.0);
    if (color.a != 0.0 && !has(GRID_ALIGNED)) {
        out.line_output = pack_line_data(v_in.position.xy, v_in.edge_start, v_in.edge_pos);
    }

    // Faint lines are dashed, as 8 bits cannot hold their last steps.
    let dist = distance(v_in.edge_start, v_in.edge_pos);
    if (color.a < 0.1 && color.a * 10.0 < fract(dist / 4.0)) {
        discard;
    }
    if (is_persp) {
        // Drawn four times at slightly different depths, so that surfaces in the floor do not cut
        // the lines into pieces; each time adds less.
        color.a *= 1.0 / f32(1 << u32(push.grid_iter));
    }
    out.color = color;
    return out;
}
