// SPDX-FileCopyrightText: 2016-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/shaders/overlay_extra_vert.glsl,
// overlay_extra_frag.glsl, overlay_extra_wire_vert.glsl, overlay_extra_wire_frag.glsl,
// overlay_extra_groundline_vert.glsl, overlay_extra_point_vert.glsl,
// overlay_point_varying_color_varying_outline_aa_frag.glsl, overlay_extra_loose_point_vert.glsl,
// overlay_extra_loose_point_frag.glsl and overlay_extra_lightprobe_grid_vert.glsl (v5.3.1): what
// helps to see objects that have no surface.
#include "overlay_common.wgsl"

struct LineOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
    @location(1) @interpolate(flat, either) edge_start: vec2<f32>,
    @location(2) @interpolate(linear) edge_pos: vec2<f32>,
}

struct FragOut {
    @location(0) color: vec4<f32>,
    @location(1) line_output: vec4<f32>,
}

fn line_out(a: vec4<f32>, b: vec4<f32>, color: vec4<f32>, corner: u32) -> LineOut {
    var v_out: LineOut;
    let c = line_corner_get(a, b, corner);
    v_out.position = clip_position(c.position);
    v_out.final_color = color;
    v_out.edge_start = screen_position(b);
    v_out.edge_pos = mix(screen_position(a), v_out.edge_start, c.t);
    return v_out;
}

#ifdef EXTRA_SHAPE
struct ExtraVert {
    position: vec4<f32>,
    color: vec4<f32>,
}

fn flag_test(flag: u32, bits: u32) -> bool {
    return (flag & bits) != 0u;
}

// A vertex of a shape: what its class does with it, and with the numbers the instance brings in
// the last row of its matrix.
fn extra_vertex(vert_id: u32, inst_id: u32) -> ExtraVert {
    let view = view_buf[0];
    let vert = shape_verts[vert_id];
    let pos = vert.xyz;
    let vclass = bitcast<u32>(vert.w);
    var obmat = data_buf[inst_id].object_to_world;
    let inst_data = vec4<f32>(obmat[0][3], obmat[1][3], obmat[2][3], obmat[3][3]);
    obmat[0][3] = 0.0;
    obmat[1][3] = 0.0;
    obmat[2][3] = 0.0;
    obmat[3][3] = 1.0;
    let color = data_buf[inst_id].color_;
    let inst_color_data = color.a;
    var final_color = color;
    if (color.a < 0.0) {
        final_color.a = 1.0;
    }

    var vpos = pos;
    var vofs = vec3<f32>(0.0);
    let spot_cosine = inst_data.x;
    let spot_blend = inst_data.y;
    var spot_sine = 0.0;
    if (flag_test(vclass, VCLASS_LIGHT_AREA_SHAPE)) {
        // Spots and points give their size in the colour's opacity.
        let area_size = select(inst_data.xy, vec2<f32>(-inst_color_data), inst_color_data < 0.0);
        vpos = vec3<f32>(vpos.xy * area_size, vpos.z);
    } else if (flag_test(vclass, VCLASS_LIGHT_SPOT_SHAPE)) {
        spot_sine = sqrt(1.0 - spot_cosine * spot_cosine);
        spot_sine *= select(1.0, spot_blend, flag_test(vclass, VCLASS_LIGHT_SPOT_BLEND));
        vpos = vec3<f32>(pos.xy * spot_sine, -spot_cosine);
    } else if (flag_test(vclass, VCLASS_LIGHT_DIST)) {
        // One of the six directions (see `light_distance_z` in overlay_shape.rs).
        let dist_axis = i32(pos.z);
        var dist = pos.z - floor(pos.z) - 0.5;
        let inv = sign(dist);
        dist = select(inst_data.z, inst_data.w, abs(dist) > 0.15);
        vofs[dist_axis] = inv * dist / length(obmat[dist_axis].xyz);
        vpos.z = 0.0;
        if (inst_data.w < 0.0) {
            vpos = vec3<f32>(0.0);
            vofs = vec3<f32>(0.0);
        }
    } else if (flag_test(vclass, VCLASS_CAMERA_FRAME)) {
        let camera_dist = color.a;
        if (flag_test(vclass, VCLASS_CAMERA_VOLUME)) {
            vpos.z = mix(color.b, color.a, pos.z);
        } else if (camera_dist > 0.0) {
            vpos.z = -abs(camera_dist);
        } else {
            vpos.z *= -abs(camera_dist);
        }
        vpos = vec3<f32>((inst_data.zw + inst_data.xy * vpos.xy) * abs(vpos.z), vpos.z);
    } else if (flag_test(vclass, VCLASS_CAMERA_DIST)) {
        vofs = vec3<f32>(0.0, 0.0, -mix(inst_data.z, inst_data.w, pos.z));
        vpos.z = 0.0;
        // The ends of the line.
        if (any(pos.xy != vec2<f32>(0.0))) {
            switch (i32(inst_data.x)) {
                case 0: { final_color = vec4<f32>(0.5, 0.5, 0.5, 1.0); }
                case 1: { final_color = vec4<f32>(1.0, 1.0, 1.0, 1.0); }
                case 2: { final_color = vec4<f32>(0.5, 0.5, 0.25, 1.0); }
                case 3: { final_color = vec4<f32>(1.0, 1.0, 0.5, 1.0); }
                default: {}
            }
        }
        // The cross where the camera is in focus.
        if (pos.z == 2.0) {
            vofs.z = 0.0;
            if (color.a < 0.0) {
                vpos.z = -abs(color.a);
            } else {
                vpos = vec3<f32>(0.0);
            }
        }
    } else if (flag_test(vclass, VCLASS_EMPTY_SCALED)) {
        vpos *= inst_data.w;
    } else if (flag_test(vclass, VCLASS_EMPTY_SIZE)) {
        vpos *= inst_data.xyz;
    } else if (flag_test(vclass, VCLASS_EMPTY_AXES)) {
        let axis = vpos.z;
        let i = i32(axis);
        vofs[i] = (1.0 + fract(axis)) * inst_data.w;
        // As long as the axis on both of its sides.
        vpos *= length(obmat[i].xyz) * inst_data.w;
        var axis_color = vec3<f32>(0.0);
        axis_color[i] = 1.0;
        final_color = vec4<f32>(mix(axis_color + fract(axis), color.rgb, color.a), 1.0);
    }
    // Besides the above.
    if (flag_test(vclass, VCLASS_CAMERA_VOLUME)) {
        let intensity = fract(color.r);
        switch (i32(floor(color.r))) {
            case 0: { final_color = vec4<f32>(1.0, 1.0, 1.0, 1.0); }
            case 1: { final_color = vec4<f32>(0.0, 1.0, 1.0, 1.0); }
            case 2: { final_color = vec4<f32>(1.0, 0.0, 0.0, 1.0); }
            default: {}
        }
        final_color *= vec4<f32>(vec3<f32>(intensity), color.g);
    }

    let right = view.viewinv[0].xyz;
    let up = view.viewinv[1].xyz;
    let screen_pos = right * vpos.x + up * vpos.y;
    var world_pos = (obmat * vec4<f32>(vofs + vpos, 1.0)).xyz;
    if (flag_test(vclass, VCLASS_SCREENSPACE)) {
        // The same size on the screen wherever it is.
        let p = (obmat * vec4<f32>(vofs, 1.0)).xyz;
        let size = mul_project_m4_v3_zfac(view, uniform_buf.pixel_fac, p) * uniform_buf.sizes.pixel;
        world_pos = p + screen_pos * size;
    } else if (flag_test(vclass, VCLASS_SCREENALIGNED)) {
        // Facing the view.
        world_pos = (obmat * vec4<f32>(vofs, 1.0)).xyz + screen_pos;
    }

    if (flag_test(vclass, VCLASS_LIGHT_SPOT_CONE)) {
        // Only the lines at the cone's outline: those between a side facing here and one facing away.
        let perp = vec2<f32>(pos.y, -pos.x);
        let angle = 2.0 * 3.1415 / 32.0;
        let slope = vec2<f32>(cos(angle), sin(angle));
        let l0 = vec3<f32>((pos.xy * slope.x + perp * slope.y) * spot_sine, -spot_cosine);
        let l1 = vec3<f32>((pos.xy * slope.x - perp * slope.y) * spot_sine, -spot_cosine);
        let p0 = (obmat * vec4<f32>(l0, 1.0)).xyz;
        let p1 = (obmat * vec4<f32>(l1, 1.0)).xyz;
        let edge = obmat[3].xyz - world_pos;
        let n0 = normalize(cross(edge, p0 - world_pos));
        let n1 = normalize(cross(edge, world_pos - p1));
        let V = select(view.viewinv[2].xyz, normalize(view.viewinv[3].xyz - world_pos), view.winmat[3][3] == 0.0);
        if ((dot(n0, V) > 0.0) == (dot(n1, V) > 0.0)) {
            // No length, so no pixels.
            world_pos = obmat[3].xyz;
        }
    }
    var v: ExtraVert;
    v.position = view_point_world_to_homogenous(view, world_pos);
    v.color = final_color;
    return v;
}

// Lines, as quads.
@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> LineOut {
    let line = vert_id / 6u;
    let a = extra_vertex(line * 2u, inst_id);
    let b = extra_vertex(line * 2u + 1u, inst_id);
    return line_out(a.position, b.position, b.color, vert_id % 6u);
}

@vertex
fn vert_tris(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> LineOut {
    let v = extra_vertex(vert_id, inst_id);
    var v_out: LineOut;
    v_out.position = clip_position(v.position);
    v_out.final_color = v.color;
    v_out.edge_start = screen_position(v.position);
    v_out.edge_pos = v_out.edge_start;
    return v_out;
}

@fragment
fn frag_main(v_in: LineOut) -> FragOut {
    var out: FragOut;
    out.color = v_in.final_color;
#ifdef IS_SPOT_CONE
    out.line_output = vec4<f32>(0.0);
#else
    out.line_output = pack_line_data(v_in.position.xy, v_in.edge_start, v_in.edge_pos);
#endif
    return out;
}
#endif

#ifdef EXTRA_GROUND_LINE
// From a light down to the floor, with a diamond there.
fn ground_vertex(vert_id: u32, inst_id: u32) -> vec4<f32> {
    let view = view_buf[0];
    let pos = shape_verts[vert_id].xyz;
    let screen_pos = view.viewinv[0].xyz * pos.x + view.viewinv[1].xyz * pos.y;
    var p = data_buf[inst_id].xyz;
    if (pos.z == 0.0) {
        p.z = 0.0;
    }
    let size = mul_project_m4_v3_zfac(view, uniform_buf.pixel_fac, p) * uniform_buf.sizes.pixel;
    return view_point_world_to_homogenous(view, p + screen_pos * size);
}

@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> LineOut {
    let line = vert_id / 6u;
    let a = ground_vertex(line * 2u, inst_id);
    let b = ground_vertex(line * 2u + 1u, inst_id);
    return line_out(a, b, uniform_buf.colors.light, vert_id % 6u);
}

@fragment
fn frag_main(v_in: LineOut) -> FragOut {
    var out: FragOut;
    out.color = v_in.final_color;
    out.line_output = pack_line_data(v_in.position.xy, v_in.edge_start, v_in.edge_pos);
    return out;
}
#endif

#ifdef EXTRA_WIRE
// Lines between two places, dashed unless they are of a colour the theme names.
@vertex
fn vert_lines(@builtin(vertex_index) vert_id: u32) -> LineOut {
    let view = view_buf[0];
    let line = vert_id / 6u;
    let start = data_buf[line * 2u];
    let end = data_buf[line * 2u + 1u];
    var color = vec4<f32>(end.color_.rgb, 1.0);
    if (push.colorid != 0) {
        color = vec4<f32>(uniform_buf.colors.camera_path.rgb, 0.0);
    }
    return line_out(
        view_point_world_to_homogenous(view, start.pos_.xyz), view_point_world_to_homogenous(view, end.pos_.xyz),
        color, vert_id % 6u);
}

@fragment
fn frag_main(v_in: LineOut) -> FragOut {
    var out: FragOut;
    let dist = select(distance(v_in.edge_start, v_in.edge_pos), 0.0, v_in.final_color.a == 0.0);
    if (fract(dist / 6.0) > 0.5) {
        discard;
    }
    out.color = vec4<f32>(v_in.final_color.rgb, 1.0);
    out.line_output = pack_line_data(v_in.position.xy, v_in.edge_start, v_in.edge_pos);
    return out;
}
#endif

#ifdef EXTRA_POINT
struct PointOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) fill_color: vec4<f32>,
    @location(1) coord: vec2<f32>,
}

// A round dot with an outline.
@vertex
fn vert_points(@builtin(vertex_index) vert_id: u32) -> PointOut {
    var v_out: PointOut;
    let data = data_buf[vert_id / 6u];
    let center = view_point_world_to_homogenous(view_buf[0], data.pos_.xyz);
    var coord: vec2<f32>;
    v_out.position = clip_position(point_corner(center, uniform_buf.sizes.object_center, vert_id % 6u, &coord));
    v_out.coord = coord;
    v_out.fill_color = data.color_;
    return v_out;
}

@fragment
fn frag_main(v_in: PointOut) -> @location(0) vec4<f32> {
    let size = uniform_buf.sizes.object_center;
    let radius = 0.5 * size;
    let width = uniform_buf.sizes.pixel;
    let radii = vec4<f32>(radius, radius - 1.0, radius - width, radius - width - 1.0) / size;
    let outline = uniform_buf.colors.outline;
    let dist = length(v_in.coord - 0.5);
    if (dist > 0.5 * (radii[1] + radii[2])) {
        return vec4<f32>(outline.rgb, mix(outline.a, 0.0, smoothstep(radii[1], radii[0], dist)));
    }
    return mix(v_in.fill_color, outline, smoothstep(radii[3], radii[2], dist));
}
#endif

#ifdef EXTRA_LOOSE_POINT
struct PointOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
    @location(1) coord: vec2<f32>,
}

@vertex
fn vert_points(@builtin(vertex_index) vert_id: u32) -> PointOut {
    var v_out: PointOut;
    let data = data_buf[vert_id / 6u];
    let center = view_point_world_to_homogenous(view_buf[0], data.pos_.xyz);
    var coord: vec2<f32>;
    v_out.position = clip_position(point_corner(center, uniform_buf.sizes.vert * 2.0, vert_id % 6u, &coord));
    v_out.coord = coord;
    v_out.final_color = data.color_;
    return v_out;
}

@fragment
fn frag_main(v_in: PointOut) -> FragOut {
    var out: FragOut;
    let centered = abs(v_in.coord - 0.5);
    let dist = max(centered.x, centered.y);
    let fac = dist * dist * 4.0;
    // Mixed in a way that is not linear.
    let c = mix(sqrt(uniform_buf.colors.edit_mesh_middle), sqrt(v_in.final_color), 0.45 + fac * 0.65);
    out.color = c * c;
    out.line_output = vec4<f32>(0.0);
    return out;
}
#endif

#ifdef EXTRA_GRID
struct PointOut {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat, either) final_color: vec4<f32>,
    @location(1) coord: vec2<f32>,
}

// The sample points of a light probe volume.
@vertex
fn vert_points(@builtin(vertex_index) vert_id: u32) -> PointOut {
    var v_out: PointOut;
    let packed = push.grid_model_matrix;
    var model = packed;
    model[0][3] = 0.0;
    model[1][3] = 0.0;
    model[2][3] = 0.0;
    model[3][3] = 1.0;
    let resolution = vec3<i32>(vec3<f32>(packed[0][3], packed[1][3], packed[2][3]));
    let i = i32(vert_id / 6u);
    var cell = vec3<f32>(
        f32(i / (resolution.z * resolution.y)), f32((i / resolution.z) % resolution.y), f32(i % resolution.z));
    cell = (cell + 1.0) / vec3<f32>(resolution + 1) * 2.0 - 1.0;
    let center = view_point_world_to_homogenous(view_buf[0], (model * vec4<f32>(cell, 1.0)).xyz);
    var coord: vec2<f32>;
    v_out.position = clip_position(point_corner(center, uniform_buf.sizes.vert * 2.0, vert_id % 6u, &coord));
    v_out.coord = coord;
    let colors = uniform_buf.colors;
    v_out.final_color = select(colors.object_select, colors.active_object, packed[3][3] == 1.0);
    // Dimmed behind surfaces.
    let p = center / center.w;
    let size = vec2<f32>(textureDimensions(depth_buffer));
    let texel = clamp(vec2<i32>((p.xy * 0.5 + 0.5) * size), vec2<i32>(0), vec2<i32>(size) - 1);
    let z_delta = p.z - (textureLoad(depth_buffer, texel, 0).r * 2.0 - 1.0);
    if (z_delta > 0.0) {
        let fac = clamp(1.0 - z_delta * 10000.0, 0.2, 1.0);
        v_out.final_color = mix(colors.background, v_out.final_color, fac);
    }
    return v_out;
}

// overlay_point_varying_color_frag.glsl
@fragment
fn frag_main(v_in: PointOut) -> FragOut {
    var out: FragOut;
    let centered = v_in.coord - 0.5;
    if (dot(centered, centered) > 0.25) {
        discard;
    }
    out.color = v_in.final_color;
    out.line_output = vec4<f32>(0.0);
    return out;
}
#endif
