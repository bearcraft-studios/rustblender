// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_shader_cache.cc, the `PipelineGraphic`
// lists of its shaders and shaders/infos/workbench_effect_antialiasing_infos.hh (v5.3.1): every
// variant of every workbench shader as a create-info.

use super::workbench_shader_shared::{
    GeometryType, LightingType, PipelineType, ShaderType, WB_MATCAP_SLOT, WB_MATERIAL_SLOT, WB_TEXTURE_SLOT,
    WB_TILE_ARRAY_SLOT, WB_TILE_DATA_SLOT, WB_WORLD_SLOT,
};
use crate::intern::draw_command::{EXPAND_INDEX_SLOT, EXPAND_POS_SLOT};
use crate::intern::draw_curves::CurveShape;
use crate::intern::draw_shader_shared::{
    DRW_CLIPPING_UBO_SLOT, DRW_OBJ_INFOS_SLOT, DRW_OBJ_MAT_SLOT, DRW_RESOURCE_ID_SLOT, DRW_VIEW_CULLING_UBO_SLOT,
    DRW_VIEW_UBO_SLOT,
};
use gpu::TextureType::{Depth2D, Float2D, Float2DArray, Uint2D};
use gpu::{Capabilities, Frequency, PushType, ShaderCreateInfo};

const PASS: Frequency = Frequency::Pass;
const BATCH: Frequency = Frequency::Batch;

/// The view, for any shader that reads it.
fn view(info: ShaderCreateInfo) -> ShaderCreateInfo {
    info.uniform(DRW_VIEW_UBO_SLOT, "view_buf", "array<ViewMatrices, 64>")
}

fn world(info: ShaderCreateInfo) -> ShaderCreateInfo {
    info.uniform(WB_WORLD_SLOT, "world_data", "WorldData")
}

/// `workbench_prepass_*`.
#[must_use]
pub fn prepass(
    caps: &Capabilities,
    geometry: GeometryType,
    pipeline: PipelineType,
    lighting: LightingType,
    shader: ShaderType,
    clip: bool,
) -> ShaderCreateInfo {
    let transparent = pipeline == PipelineType::Transparent;
    let textured = shader == ShaderType::Texture;
    let name = format!(
        "workbench_prepass_{}_{}_{}_{}_{}",
        geometry.name(),
        if transparent { "transparent" } else { "opaque" },
        lighting.name(),
        if textured { "texture" } else { "material" },
        if clip { "clip" } else { "no_clip" }
    );
    let file = "workbench_prepass.wgsl";
    let mut info = ShaderCreateInfo::new(name)
        .fragment(file, if transparent { "frag_transparent" } else { "frag_opaque" }, 3)
        .storage(DRW_OBJ_MAT_SLOT, "matrix_buf", "array<ObjectMatrices>", PASS)
        .storage(DRW_RESOURCE_ID_SLOT, "resource_id_buf", "array<u32>", PASS)
        .storage(WB_MATERIAL_SLOT, "materials_data", "array<vec4<f32>>", PASS)
        .constant("lighting_mode", "i32", lighting.constant())
        .push_constant("force_shadowing", PushType::I32, 0);
    info = match geometry {
        GeometryType::Mesh => info
            .vertex(file, "vert_mesh")
            .vertex_in(0, "pos", "vec3<f32>")
            .vertex_in(1, "nor", "u32")
            .vertex_in(2, "ac", "vec4<f32>")
            .vertex_in(3, "au", "vec2<f32>")
            .define("GEOMETRY_MESH"),
        GeometryType::PointCloud => info
            .vertex(file, "vert_pointcloud")
            .storage(DRW_OBJ_INFOS_SLOT, "infos_buf", "array<ObjectInfos>", PASS)
            .storage(EXPAND_POS_SLOT, "ptcloud_pos_rad", "array<vec4<f32>>", BATCH)
            .define("GEOMETRY_POINTCLOUD"),
        GeometryType::Curves(shape) => {
            let faces = shape.faces();
            // Vertices of the strip for each step along the curve.
            let per_segment = if faces < 2 { faces + 1 } else { (faces + 1) * 2 + 1 };
            let (corners, define) = match shape {
                CurveShape::Strand => (2, "CURVES_STRAND"),
                CurveShape::Strip => (3, "CURVES_STRIP"),
                CurveShape::Cylinder => (3, "CURVES_CYLINDER"),
            };
            info.vertex(file, "vert_curves")
                .storage(EXPAND_POS_SLOT, "curves_pos_rad", "array<vec4<f32>>", BATCH)
                .storage(EXPAND_INDEX_SLOT, "curves_indirection", "array<i32>", BATCH)
                .constant("CURVES_FACES", "u32", faces.to_string())
                .constant("CURVES_VERTEX_PER_SEGMENT", "u32", per_segment.to_string())
                .constant("CURVES_CORNERS", "u32", corners.to_string())
                .define("CURVES_VERTEX")
                .define(define)
        }
    };
    info = world(view(info));
    if clip {
        info = info.uniform(DRW_CLIPPING_UBO_SLOT, "drw_clipping", "array<vec4<f32>, 6>");
        info = if caps.clip_distances {
            info.enable("clip_distances").define("USE_CLIP_DISTANCES")
        } else {
            info.define("USE_CLIP_DISCARD")
        };
    }
    if lighting == LightingType::Matcap && transparent {
        info = info.sampler(WB_MATCAP_SLOT, "matcap_tx", Float2DArray, PASS).define("USE_MATCAP");
    }
    if textured {
        info = info
            .sampler(WB_TEXTURE_SLOT, "image_texture", Float2D, BATCH)
            .sampler(WB_TILE_ARRAY_SLOT, "image_tile_array", Float2DArray, BATCH)
            .texture(WB_TILE_DATA_SLOT, "image_tile_data", Float2D, BATCH)
            .push_constant("is_image_tile", PushType::I32, 0)
            .push_constant("image_premult", PushType::I32, 0)
            .push_constant("image_transparency_cutoff", PushType::F32, 0)
            .define("USE_TEXTURE");
    }
    info
}

/// Texture slots of the resolve pass.
pub mod resolve_slot {
    pub const DEPTH: u32 = 3;
    pub const NORMAL: u32 = 4;
    pub const MATERIAL: u32 = 5;
    pub const OBJECT_ID: u32 = 6;
    pub const JITTER: u32 = 7;
    pub const STENCIL: u32 = 8;
    /// Uniform slot of the cavity samples.
    pub const CAVITY_SAMPLES: u32 = 5;
}

/// `workbench_resolve_opaque_*`.
#[must_use]
pub fn resolve(lighting: LightingType, cavity: bool, curvature: bool, shadow: bool) -> ShaderCreateInfo {
    use resolve_slot as slot;
    let part = |on: bool, name: &str| if on { name.to_owned() } else { format!("no_{name}") };
    let name = format!(
        "workbench_resolve_opaque_{}_{}_{}_{}",
        lighting.name(),
        part(cavity, "cavity"),
        part(curvature, "curvature"),
        part(shadow, "shadow")
    );
    let file = "workbench_composite.wgsl";
    let mut info = ShaderCreateInfo::new(name)
        .vertex(file, "fullscreen_vertex")
        .fragment(file, "resolve_frag", 1)
        .sampler(slot::DEPTH, "depth_tx", Depth2D, PASS)
        .sampler(slot::NORMAL, "normal_tx", Float2D, PASS)
        .sampler(slot::MATERIAL, "material_tx", Float2D, PASS)
        .constant("lighting_mode", "i32", lighting.constant());
    info = world(view(info));
    if lighting == LightingType::Matcap {
        info = info.sampler(WB_MATCAP_SLOT, "matcap_tx", Float2DArray, PASS).define("USE_MATCAP");
    }
    if cavity {
        info = info
            .sampler(slot::JITTER, "jitter_tx", Float2D, PASS)
            .uniform(slot::CAVITY_SAMPLES, "cavity_samples", "array<vec4<f32>, 512>")
            .define("USE_CAVITY");
    }
    if curvature {
        info = info.texture(slot::OBJECT_ID, "object_id_tx", Uint2D, PASS).define("USE_CURVATURE");
    }
    if shadow {
        info = info.texture(slot::STENCIL, "stencil_tx", Uint2D, PASS).define("USE_SHADOW");
    }
    info
}

/// A full-screen pass of `workbench_effects.wgsl`.
fn effect(name: &'static str, entry: &'static str, define: &'static str, outputs: u32) -> ShaderCreateInfo {
    let file = "workbench_effects.wgsl";
    ShaderCreateInfo::new(name).vertex(file, "fullscreen_vertex").fragment(file, entry, outputs).define(define)
}

#[must_use]
pub fn transparent_resolve() -> ShaderCreateInfo {
    effect("workbench_transparent_resolve", "transparent_resolve", "TRANSPARENT_RESOLVE", 1)
        .sampler(0, "transparent_accum", Float2D, PASS)
        .sampler(1, "transparent_revealage", Float2D, PASS)
}

#[must_use]
pub fn merge_depth() -> ShaderCreateInfo {
    effect("workbench_merge_depth", "merge_depth", "MERGE_DEPTH", 0).sampler(0, "depth_tx", Depth2D, PASS)
}

#[must_use]
pub fn overlay_depth() -> ShaderCreateInfo {
    effect("workbench_overlay_depth", "overlay_depth", "OVERLAY_DEPTH", 0)
}

#[must_use]
pub fn outline() -> ShaderCreateInfo {
    world(effect("workbench_effect_outline", "outline", "OUTLINE", 1)).texture(0, "object_id_buffer", Uint2D, PASS)
}

#[must_use]
pub fn taa_accumulation() -> ShaderCreateInfo {
    effect("workbench_taa", "taa", "TAA", 1).sampler(0, "color_buffer", Float2D, PASS).push_constant(
        "samples_weights",
        PushType::Vec4,
        3,
    )
}

fn smaa(name: &'static str, stage: &'static str) -> ShaderCreateInfo {
    let file = "workbench_effect_smaa.wgsl";
    ShaderCreateInfo::new(name).vertex(file, "smaa_vert").fragment(file, "smaa_frag", 1).define(stage).push_constant(
        "viewport_metrics",
        PushType::Vec4,
        0,
    )
}

#[must_use]
pub fn smaa_edge_detect() -> ShaderCreateInfo {
    smaa("workbench_smaa_stage_0", "SMAA_STAGE_0").sampler(0, "color_tx", Float2D, PASS)
}

#[must_use]
pub fn smaa_aa_weight() -> ShaderCreateInfo {
    smaa("workbench_smaa_stage_1", "SMAA_STAGE_1")
        .sampler(0, "edges_tx", Float2D, PASS)
        .sampler(1, "area_tx", Float2D, PASS)
        .sampler(2, "search_tx", Float2D, PASS)
}

#[must_use]
pub fn smaa_resolve() -> ShaderCreateInfo {
    smaa("workbench_smaa_stage_2", "SMAA_STAGE_2")
        .sampler(0, "color_tx", Float2D, PASS)
        .sampler(1, "blend_tx", Float2D, PASS)
        .push_constant("mix_factor", PushType::F32, 0)
        .push_constant("taa_accumulated_weight", PushType::F32, 0)
}

/// Uniform slots of the shadow shaders.
pub const SHADOW_PASS_DATA_SLOT: u32 = 2;
pub const SHADOW_FRUSTUM_SLOT: u32 = 2;

/// `workbench_shadow_*`. The "pass" and "fail" methods only differ in their state.
#[must_use]
pub fn shadow(manifold: bool, caps: bool) -> ShaderCreateInfo {
    let file = "workbench_shadow.wgsl";
    let name = match (manifold, caps) {
        (true, true) => "workbench_shadow_manifold_caps",
        (true, false) => "workbench_shadow_manifold_no_caps",
        (false, true) => "workbench_shadow_no_manifold_caps",
        (false, false) => "workbench_shadow_no_manifold_no_caps",
    };
    view(ShaderCreateInfo::new(name))
        .vertex(file, if caps { "shadow_vert_caps" } else { "shadow_vert" })
        .fragment(file, "shadow_frag", 0)
        .constant("double_manifold", "bool", if manifold { "false" } else { "true" })
        .uniform(SHADOW_PASS_DATA_SLOT, "pass_data", "ShadowPassData")
        .storage(DRW_OBJ_MAT_SLOT, "matrix_buf", "array<ObjectMatrices>", PASS)
        .storage(DRW_RESOURCE_ID_SLOT, "resource_id_buf", "array<u32>", PASS)
        .storage(EXPAND_POS_SLOT, "pos_buf", "array<f32>", BATCH)
        .storage(EXPAND_INDEX_SLOT, "index_buf", "array<u32>", BATCH)
}

/// `workbench_shadow_visibility_compute_*`: with `dynamic`, also which method each object needs.
#[must_use]
pub fn shadow_visibility(dynamic: bool) -> ShaderCreateInfo {
    let name = if dynamic {
        "workbench_shadow_visibility_compute_dynamic_pass_type"
    } else {
        "workbench_shadow_visibility_compute_static_pass_type"
    };
    let info = ShaderCreateInfo::new(name)
        .compute("workbench_shadow_visibility.wgsl", "culling_main")
        .storage(0, "bounds_buf", "array<ObjectBounds>", PASS)
        .uniform(DRW_VIEW_CULLING_UBO_SLOT, "view_culling_buf", "array<ViewCullingData, 64>")
        .uniform(SHADOW_FRUSTUM_SLOT, "extruded_frustum", "ExtrudedFrustum")
        .push_constant("resource_len", PushType::I32, 0)
        .push_constant("force_fail_method", PushType::I32, 0)
        .push_constant("shadow_direction", PushType::Vec3, 0);
    if dynamic {
        info.storage_write(1, "pass_visibility_buf", "array<atomic<u32>>")
            .storage_write(2, "fail_visibility_buf", "array<atomic<u32>>")
            .define("DYNAMIC_PASS_SELECTION")
    } else {
        info.storage_write(1, "visibility_buf", "array<atomic<u32>>")
    }
}

/// Texture slots of the depth of field passes, the same in all of them.
pub mod dof_slot {
    pub const COC: u32 = 0;
    pub const SCENE_COLOR: u32 = 1;
    pub const SCENE_DEPTH: u32 = 2;
    pub const HALF_RES_COLOR: u32 = 3;
    pub const BLUR: u32 = 4;
    pub const NOISE: u32 = 5;
    /// Uniform slot of the sample positions.
    pub const SAMPLES: u32 = 1;
}

fn dof(name: &'static str, entry: &'static str, define: &'static str, outputs: u32) -> ShaderCreateInfo {
    let file = "workbench_fx_dof.wgsl";
    ShaderCreateInfo::new(name).vertex(file, "fullscreen_vertex").fragment(file, entry, outputs).define(define)
}

#[must_use]
pub fn dof_prepare() -> ShaderCreateInfo {
    view(dof("workbench_effect_dof_prepare", "dof_prepare", "DOF_PREPARE", 2))
        .texture(dof_slot::SCENE_COLOR, "scene_color_tx", Float2D, PASS)
        .texture(dof_slot::SCENE_DEPTH, "scene_depth_tx", Depth2D, PASS)
        .push_constant("dof_params", PushType::Vec3, 0)
        .define("DOF_PARAMS")
}

#[must_use]
pub fn dof_downsample() -> ShaderCreateInfo {
    dof("workbench_effect_dof_downsample", "dof_downsample", "DOF_DOWNSAMPLE", 2)
        .sampler(dof_slot::COC, "input_coc_tx", Float2D, PASS)
        .sampler(dof_slot::SCENE_COLOR, "scene_color_tx", Float2D, PASS)
}

#[must_use]
pub fn dof_blur1() -> ShaderCreateInfo {
    dof("workbench_effect_dof_blur1", "dof_blur1", "DOF_BLUR1", 1)
        .sampler(dof_slot::COC, "input_coc_tx", Float2D, PASS)
        .sampler(dof_slot::HALF_RES_COLOR, "half_res_color_tx", Float2D, PASS)
        .texture(dof_slot::NOISE, "noise_tx", Float2D, PASS)
        .uniform(dof_slot::SAMPLES, "dof_samples", "array<vec4<f32>, 49>")
        .push_constant("inverted_viewport_size", PushType::Vec2, 0)
        .push_constant("noise_offset", PushType::F32, 0)
}

#[must_use]
pub fn dof_blur2() -> ShaderCreateInfo {
    dof("workbench_effect_dof_blur2", "dof_blur2", "DOF_BLUR2", 1)
        .sampler(dof_slot::COC, "input_coc_tx", Float2D, PASS)
        .sampler(dof_slot::BLUR, "blur_tx", Float2D, PASS)
}

#[must_use]
pub fn dof_resolve(caps: &Capabilities) -> ShaderCreateInfo {
    let info = view(dof("workbench_effect_dof_resolve", "dof_resolve", "DOF_RESOLVE", 1))
        .texture(dof_slot::SCENE_DEPTH, "scene_depth_tx", Depth2D, PASS)
        .sampler(dof_slot::HALF_RES_COLOR, "half_res_color_tx", Float2D, PASS)
        .push_constant("dof_params", PushType::Vec3, 0)
        .define("DOF_PARAMS");
    if caps.dual_source_blending { info.enable("dual_source_blending").define("DUAL_SOURCE") } else { info }
}

/// Every workbench shader there is, to check them all.
#[must_use]
pub fn all(caps: &Capabilities) -> Vec<ShaderCreateInfo> {
    let mut v = vec![
        transparent_resolve(),
        merge_depth(),
        overlay_depth(),
        outline(),
        taa_accumulation(),
        smaa_edge_detect(),
        smaa_aa_weight(),
        smaa_resolve(),
        dof_prepare(),
        dof_downsample(),
        dof_blur1(),
        dof_blur2(),
        dof_resolve(caps),
        shadow_visibility(true),
        shadow_visibility(false),
    ];
    for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
        v.push(shadow(a, b));
    }
    for lighting in [LightingType::Flat, LightingType::Studio, LightingType::Matcap] {
        for bits in 0..8 {
            v.push(resolve(lighting, bits & 1 != 0, bits & 2 != 0, bits & 4 != 0));
            let pipeline = if bits & 1 != 0 { PipelineType::Transparent } else { PipelineType::Opaque };
            let shader = if bits & 2 != 0 { ShaderType::Texture } else { ShaderType::Material };
            let clip = bits & 4 != 0;
            v.push(prepass(caps, GeometryType::Mesh, pipeline, lighting, shader, clip));
            let points = [
                GeometryType::PointCloud,
                GeometryType::Curves(CurveShape::Strand),
                GeometryType::Curves(CurveShape::Strip),
                GeometryType::Curves(CurveShape::Cylinder),
            ];
            v.extend(points.map(|g| prepass(caps, g, pipeline, lighting, ShaderType::Material, clip)));
        }
    }
    v
}
