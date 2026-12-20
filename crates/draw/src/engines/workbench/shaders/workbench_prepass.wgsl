// SPDX-FileCopyrightText: 2018-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/shaders/workbench_prepass.bsl.hh,
// workbench_material.bsl.hh and workbench_image.bsl.hh (v5.3.1): colours and normals into the
// G-buffer for opaque surfaces, weighted colours for see-through ones. Meshes, point clouds and
// curves have a vertex stage each; the one of Gaussian splats comes with them.
#include "workbench_world_light.wgsl"

struct VertOut {
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) alpha: f32,
    @location(4) @interpolate(flat, either) object_id: u32,
    // Roughness and metallic.
    @location(5) @interpolate(flat, either) material: vec2<f32>,
#ifdef USE_CLIP_DISCARD
    @location(6) world_pos: vec3<f32>,
#endif
};

#ifdef USE_CLIP_DISTANCES
// The same with the clip distances, which only the vertex stage has.
struct VertStageOut {
    @builtin(clip_distances) clip_distances: array<f32, 6>,
    @builtin(position) position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) alpha: f32,
    @location(4) @interpolate(flat, either) object_id: u32,
    @location(5) @interpolate(flat, either) material: vec2<f32>,
};
#else
alias VertStageOut = VertOut;
#endif

// The material of a draw, for every kind of geometry.
fn material_data_get(custom_id: u32, vertex_color: vec3<f32>, v_out: ptr<function, VertStageOut>) {
    let data = materials_data[custom_id];
    (*v_out).color = select(data.rgb, vertex_color, data.r == -1.0);
    let encoded = bitcast<u32>(data.w);
    (*v_out).alpha = f32((encoded >> 16u) & 0xFFu) * (1.0 / 255.0);
    (*v_out).material = vec2<f32>(
        f32((encoded >> 8u) & 0xFFu) * (1.0 / 255.0),
        f32(encoded & 0xFFu) * (1.0 / 255.0));
}

// Where the view's clip planes cut a point off.
fn clip_set(world_pos: vec3<f32>, v_out: ptr<function, VertStageOut>) {
#ifdef USE_CLIP_DISTANCES
    for (var i = 0; i < 6; i++) {
        (*v_out).clip_distances[i] = dot(drw_clipping[i], vec4<f32>(world_pos, 1.0));
    }
#endif
#ifdef USE_CLIP_DISCARD
    (*v_out).world_pos = world_pos;
#endif
}

#ifdef GEOMETRY_POINTCLOUD
// Ported from draw_pointcloud.bsl.hh: seven corners of a dome that faces the view, as a strip.
// `i` is the triangle of the strip, `corner` one of its three.
fn pointcloud_shape_pos(i: u32, corner: u32) -> vec3<f32> {
    // Every other triangle of a strip is turned round.
    let c = select(corner, select(corner, 1u - corner, corner < 2u), (i & 1u) != 0u);
    switch (i + c) {
        case 0u: { return vec3<f32>(-1.0, 0.0, 0.0); }
        case 1u: { return vec3<f32>(0.0, -1.0, 0.0); }
        case 2u: { return vec3<f32>(0.0, 0.0, 1.0); }
        case 3u: { return vec3<f32>(1.0, 0.0, 0.0); }
        case 4u: { return vec3<f32>(0.0, 0.0, 1.0); }
        case 5u: { return vec3<f32>(0.0, 1.0, 0.0); }
        default: { return vec3<f32>(-1.0, 0.0, 0.0); }
    }
}

@vertex
fn vert_pointcloud(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertStageOut {
    var v_out: VertStageOut;
    let resource_id = resource_id_buf[inst_id * 2u];
    let custom_id = resource_id_buf[inst_id * 2u + 1u];
    let view = view_buf[0];
    let obj = matrix_buf[resource_id];

    let pos_rad = ptcloud_pos_rad[vert_id / 15u];
    let P = model_point_object_to_world(obj, pos_rad.xyz);
    let scale = vec3<f32>(length(obj.model[0].xyz), length(obj.model[1].xyz), length(obj.model[2].xyz));
    let radius = pos_rad.w * length(scale) * 0.57735026918962576451;
    // A basis that faces the view.
    let V = view_world_incident_vector(view, P);
    let facing_y = normalize(cross(view.viewinv[1].xyz, V));
    let facing = mat3x3<f32>(cross(facing_y, V), facing_y, V);
    var N = facing * pointcloud_shape_pos((vert_id % 15u) / 3u, vert_id % 3u);
    if ((infos_buf[resource_id].flag & OBJECT_NEGATIVE_SCALE) != 0u) {
        N = -N;
    }
    let world_pos = P + N * radius;
    v_out.position = clip_position(view_point_world_to_homogenous(view, world_pos));
    v_out.normal = normalize(view_normal_world_to_view(view, N));
    v_out.object_id = (resource_id & 0xFFFFu) + 1u;
    clip_set(world_pos, &v_out);
    material_data_get(custom_id, vec3<f32>(1.0), &v_out);
    return v_out;
}
#endif

#ifdef CURVES_VERTEX
#include "draw_curves_lib.wgsl"

fn integer_noise(n: i32) -> f32 {
    var nn = (u32(n) >> 13u) ^ u32(n);
    nn = (nn * (nn * nn * 60493u + 19990303u) + 1376312589u) & 0x7fffffffu;
    return f32(nn) / 1073741824.0;
}

fn sin_from_cos(c: f32) -> f32 {
    return sqrt(max(0.0, 1.0 - c * c));
}

// To look like strands that shine along their length, each has its normal turned a little.
fn hair_random_normal(tangent: vec3<f32>, binor: vec3<f32>, nor: vec3<f32>, rand: f32) -> vec3<f32> {
    let n = normalize(mix(nor, -tangent, rand * 0.1));
    let cos_theta = (rand * 2.0 - 1.0) * 0.2;
    return n * sin_from_cos(cos_theta) + binor * cos_theta;
}

@vertex
fn vert_curves(@builtin(vertex_index) vert_id: u32, @builtin(instance_index) inst_id: u32) -> VertStageOut {
    var v_out: VertStageOut;
    let resource_id = resource_id_buf[inst_id * 2u];
    let custom_id = resource_id_buf[inst_id * 2u + 1u];
    let view = view_buf[0];
    let obj = matrix_buf[resource_id];

    let prim = vert_id / CURVES_CORNERS;
    var pt: CurvesPoint;
    var is_cut = false;
    for (var corner = 0u; corner < CURVES_CORNERS; corner++) {
        let p = curves_point_get(curves_strip_vertex(prim, corner));
        is_cut = is_cut || p.is_restart;
        if (corner == vert_id % CURVES_CORNERS) {
            pt = p;
        }
    }

    // `object_to_world`
    let P = model_point_object_to_world(obj, pt.P);
    let T = normalize((obj.model * vec4<f32>(pt.T, 0.0)).xyz);
    let scale = vec3<f32>(length(obj.model[0].xyz), length(obj.model[1].xyz), length(obj.model[2].xyz));
    let radius = pt.radius * length(scale) * 0.57735026918962576451;

    // `shape_point_get`
    let curve_B = normalize(cross(T, view_world_incident_vector(view, P)));
    let curve_N = cross(curve_B, T);
    let N = curve_B * pt.azimuthal_offset + curve_N * sin_from_cos(abs(pt.azimuthal_offset));
#ifdef CURVES_STRAND
    let world_pos = P;
#else
    let world_pos = P + N * radius;
#endif
    v_out.position = clip_position(view_point_world_to_homogenous(view, world_pos));

    let hair_rand = integer_noise(pt.curve_id);
#ifdef CURVES_STRAND
    let nor = hair_random_normal(-T, curve_B, curve_N, hair_rand);
#endif
#ifdef CURVES_STRIP
    // A cheap smooth normal: the true ones at the edges would not mix like those of a cylinder, so
    // they are kept within a narrower range.
    let nor = N + curve_N;
#endif
#ifdef CURVES_CYLINDER
    let nor = N;
#endif
    v_out.normal = normalize(view_normal_world_to_view(view, nor));
    v_out.object_id = (resource_id & 0xFFFFu) + 1u;
    clip_set(world_pos, &v_out);
    material_data_get(custom_id, vec3<f32>(0.0), &v_out);
    // Hair has many layers and soon covers everything else, so it is made more see-through.
    v_out.alpha *= 0.3;
    // `hair_random_material`: some variation, less of it where the colour is dark.
    let rand = (hair_rand - 0.5) * 0.1;
    v_out.material.x = saturate(v_out.material.x + rand);
    v_out.color = saturate(v_out.color + rand * (v_out.color + 0.05));
    if (is_cut) {
        v_out.position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
    }
    return v_out;
}
#endif

#ifdef GEOMETRY_MESH
@vertex
fn vert_mesh(v_in: VertexIn, @builtin(instance_index) inst_id: u32) -> VertStageOut {
    var v_out: VertStageOut;
    let resource_id = resource_id_buf[inst_id * 2u];
    let custom_id = resource_id_buf[inst_id * 2u + 1u];
    let view = view_buf[0];
    let obj = matrix_buf[resource_id];

    let world_pos = model_point_object_to_world(obj, v_in.pos);
    v_out.position = clip_position(view_point_world_to_homogenous(view, world_pos));
    clip_set(world_pos, &v_out);
    v_out.uv = v_in.au;
    v_out.normal = normalize(model_normal_object_to_view(obj, view, normal_unpack_i10(v_in.nor)));
    v_out.object_id = (resource_id & 0xFFFFu) + 1u;
    material_data_get(custom_id, v_in.ac.rgb, &v_out);
    return v_out;
}
#endif

#ifdef USE_TEXTURE
// Where a UDIM tile is in the tile array; a negative layer when there is none.
fn tile_lookup(co: vec2<f32>) -> vec3<f32> {
    let tile_pos = floor(co);
    let none = vec3<f32>(0.0, 0.0, -1.0);
    if (tile_pos.x < 0.0 || tile_pos.y < 0.0 || tile_pos.x >= 10.0) {
        return none;
    }
    let tile = 10.0 * tile_pos.y + tile_pos.x;
    if (tile >= f32(textureDimensions(image_tile_data).x)) {
        return none;
    }
    let tile_layer = textureLoad(image_tile_data, vec2<i32>(i32(tile), 0), 0).x;
    if (tile_layer < 0.0) {
        return none;
    }
    let tile_info = textureLoad(image_tile_data, vec2<i32>(i32(tile), 1), 0);
    return vec3<f32>((co - tile_pos) * tile_info.zw + tile_info.xy, tile_layer);
}

fn image_color(uvs: vec2<f32>) -> vec3<f32> {
    // Sampled before anything depends on them: both need the derivatives of `uvs`.
    let dx = dpdx(uvs);
    let dy = dpdy(uvs);
    var color: vec4<f32>;
    if (push.is_image_tile != 0) {
        let co = tile_lookup(uvs);
        if (co.z >= 0.0) {
            color = textureSampleGrad(image_tile_array, image_tile_array_samp, co.xy, i32(co.z), dx, dy);
        } else {
            color = vec4<f32>(1.0, 0.0, 1.0, 1.0);
        }
    } else {
        color = textureSampleGrad(image_texture, image_texture_samp, uvs, dx, dy);
    }
    // Straight alpha is expected by the shading.
    if (push.image_premult != 0 && !(color.a == 0.0 || color.a == 1.0)) {
        color = vec4<f32>(color.rgb / color.a, color.a);
    }
    if (color.a < push.image_transparency_cutoff) {
        discard;
    }
    return color.rgb;
}
#endif

#ifdef USE_CLIP_DISCARD
fn clip_fragment(world_pos: vec3<f32>) {
    for (var i = 0; i < 6; i++) {
        if (dot(drw_clipping[i], vec4<f32>(world_pos, 1.0)) < 0.0) {
            discard;
        }
    }
}
#endif

struct OpaqueOut {
    @location(0) material: vec4<f32>,
    @location(1) normal: vec2<f32>,
    @location(2) object_id: u32,
};

@fragment
fn frag_opaque(v_out: VertOut, @builtin(front_facing) facing: bool) -> OpaqueOut {
    var frag_out: OpaqueOut;
    var color = v_out.color;
#ifdef USE_TEXTURE
    color = image_color(v_out.uv);
#endif
#ifdef USE_CLIP_DISCARD
    clip_fragment(v_out.world_pos);
#endif
    frag_out.object_id = v_out.object_id;
    frag_out.normal = normal_encode(facing, v_out.normal);
    frag_out.material = vec4<f32>(color, float_pair_encode(v_out.material.x, v_out.material.y));
    if (lighting_mode == WORKBENCH_LIGHTING_MATCAP) {
        // For matcaps, the alpha channel says which side faces the view.
        frag_out.material.a = select(0.0, 1.0, facing);
    }
    return frag_out;
}

// The distance `calculate_transparent_weight` works with.
fn linear_zdepth(depth: f32, proj_mat: mat4x4<f32>) -> f32 {
    if (proj_mat[3][3] == 0.0) {
        let d = 2.0 * depth - 1.0;
        return -proj_mat[3][2] / (d + proj_mat[2][2]);
    }
    // Depth from the near plane.
    let z_delta = -2.0 / proj_mat[2][2];
    return depth * z_delta;
}

// Based on McGuire and Bavoil, Weighted Blended Order-Independent Transparency, Journal of
// Computer Graphics Techniques (JCGT), vol. 2, no. 2, 122-141, 2013. Equation 7.
fn calculate_transparent_weight(frag_z: f32, proj_mat: mat4x4<f32>) -> f32 {
    let z = linear_zdepth(frag_z, proj_mat);
    let a = abs(z) / 5.0;
    var b = abs(z) / 200.0;
    b *= b;
    let w = 10.0 / ((1e-5 + a * a) + b * (b * b));
    return clamp(w, 1e-2, 3e2);
}

struct TransparentOut {
    @location(0) transparent_accum: vec4<f32>,
    @location(1) revealage_accum: vec4<f32>,
    @location(2) object_id: u32,
};

@fragment
fn frag_transparent(v_out: VertOut) -> TransparentOut {
    var frag_out: TransparentOut;
    var color = v_out.color;
#ifdef USE_TEXTURE
    color = image_color(v_out.uv);
#endif
#ifdef USE_CLIP_DISCARD
    clip_fragment(v_out.world_pos);
#endif
    let view = view_buf[0];
    // Lighting is worked out in view space.
    let uv_viewport = v_out.position.xy * world_data.viewport_size_inv;
    let vP = view_point_screen_to_view(view, vec3<f32>(uv_viewport, 0.5));
    let I = view_incident_vector(view, vP);
    let N = normalize(v_out.normal);
    var shaded_color = color;
#ifdef USE_MATCAP
    shaded_color = get_matcap_lighting(color, N, I);
#endif
    if (lighting_mode == WORKBENCH_LIGHTING_STUDIO) {
        shaded_color = get_world_lighting(color, v_out.material.x, v_out.material.y, N, I);
    }
    shaded_color *= get_shadow(N, push.force_shadowing != 0);

    // Listing 4.
    let alpha = v_out.alpha * world_data.xray_alpha;
    let weight = calculate_transparent_weight(v_out.position.z, view.winmat) * alpha;
    frag_out.transparent_accum = vec4<f32>(shaded_color * weight, alpha);
    frag_out.revealage_accum = vec4<f32>(weight);
    frag_out.object_id = v_out.object_id;
    return frag_out;
}
