// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_shader_shared.hh, workbench_defines.hh
// and workbench_enums.hh (v5.3.1). The shaders' side of the structs is in shaders/workbench_common.wgsl
// and the shadow shaders.

use crate::intern::draw_curves::CurveShape;
use bytemuck::{Pod, Zeroable};

pub const WB_MATCAP_SLOT: u32 = 2;
pub const WB_TEXTURE_SLOT: u32 = 3;
pub const WB_TILE_ARRAY_SLOT: u32 = 4;
pub const WB_TILE_DATA_SLOT: u32 = 5;
pub const WB_MATERIAL_SLOT: u32 = 0;
pub const WB_WORLD_SLOT: u32 = 1;

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct SolidLightData {
    pub direction: [f32; 4],
    pub specular_color: [f32; 4],
    /// rgb: diffuse colour, a: wrapped lighting factor.
    pub diffuse_color_wrap: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct WorldData {
    pub viewport_size: [f32; 2],
    pub viewport_size_inv: [f32; 2],
    pub object_outline_color: [f32; 4],
    pub shadow_direction_vs: [f32; 4],
    pub shadow_focus: f32,
    pub shadow_shift: f32,
    pub shadow_mul: f32,
    pub shadow_add: f32,
    pub lights: [SolidLightData; 4],
    pub ambient_color: [f32; 4],
    pub cavity_sample_start: i32,
    pub cavity_sample_end: i32,
    pub cavity_sample_count_inv: f32,
    pub cavity_jitter_scale: f32,
    pub cavity_valley_factor: f32,
    pub cavity_ridge_factor: f32,
    pub cavity_attenuation: f32,
    pub cavity_distance: f32,
    pub curvature_ridge: f32,
    pub curvature_valley: f32,
    pub ui_scale: f32,
    pub _pad0: f32,
    pub matcap_orientation: i32,
    pub use_specular: i32,
    pub xray_mode: i32,
    pub xray_alpha: f32,
    pub background_color: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct ExtrudedFrustum {
    pub corners: [[f32; 4]; 16],
    /// Normals point outwards; the fourth value is the distance along them.
    pub planes: [[f32; 4]; 12],
    pub corners_count: i32,
    pub planes_count: i32,
    pub _pad: [i32; 2],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct ShadowPassData {
    pub far_plane: [f32; 4],
    pub light_direction_ws: [f32; 3],
    pub pixel_size: f32,
}

/// `eGeometryType`. Gaussian splats follow with their data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GeometryType {
    Mesh,
    PointCloud,
    Curves(CurveShape),
}

impl GeometryType {
    /// Its part of a shader's name.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Mesh => "mesh",
            Self::PointCloud => "ptcloud",
            Self::Curves(CurveShape::Strand) => "strands",
            Self::Curves(CurveShape::StrandQuads) => "strand_quads",
            Self::Curves(CurveShape::Strip) => "strips",
            Self::Curves(CurveShape::Cylinder) => "cylinders",
        }
    }
}

/// `ePipelineType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PipelineType {
    #[default]
    Opaque,
    Transparent,
}

/// `eLightingType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LightingType {
    Flat,
    #[default]
    Studio,
    Matcap,
}

impl LightingType {
    /// `lighting_type_from_v3d_lighting`.
    #[must_use]
    pub fn from_v3d(light: i64) -> Self {
        match light {
            0 => Self::Flat,
            2 => Self::Matcap,
            _ => Self::Studio,
        }
    }

    /// The shaders' `WORKBENCH_LIGHTING_*`.
    #[must_use]
    pub fn constant(self) -> &'static str {
        match self {
            Self::Studio => "0",
            Self::Matcap => "1",
            Self::Flat => "2",
        }
    }

    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Studio => "studio",
            Self::Matcap => "matcap",
            Self::Flat => "flat",
        }
    }
}

/// `eShaderType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderType {
    Material,
    Texture,
}
