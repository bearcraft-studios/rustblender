// SPDX-FileCopyrightText: 2006 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/intern/gpu_material.cc (v5.3.1).

//! A material as the GPU has it: its graph, the pixels of its colour bands and skies, and what its
//! nodes said about it.
//!
//! `GPU_material_from_nodetree` is in the `nodes` crate, which knows the trees. The passes (compiled
//! shaders, the optimized one, their status and time) wait for the shader library in WGSL; until
//! then the ramps and skies are kept as the pixels their textures are made from.

use super::gpu_material_library::GPUType;
use super::gpu_node_graph::{GPUAttributeDomain, GPUNodeGraph, GPUNodeLink};

/// `CM_TABLE`: a colour band has one pixel more.
pub const CM_TABLE: usize = 256;
pub const MAX_COLOR_BAND: usize = 128;
pub const MAX_GPU_SKIES: usize = 8;

// `eGPUMaterialFlag`.
pub const GPU_MATFLAG_DIFFUSE: u32 = 1 << 0;
pub const GPU_MATFLAG_SUBSURFACE: u32 = 1 << 1;
pub const GPU_MATFLAG_GLOSSY: u32 = 1 << 2;
pub const GPU_MATFLAG_REFRACT: u32 = 1 << 3;
pub const GPU_MATFLAG_EMISSION: u32 = 1 << 4;
pub const GPU_MATFLAG_TRANSPARENT: u32 = 1 << 5;
pub const GPU_MATFLAG_HOLDOUT: u32 = 1 << 6;
pub const GPU_MATFLAG_SHADER_TO_RGBA: u32 = 1 << 7;
pub const GPU_MATFLAG_AO: u32 = 1 << 8;
pub const GPU_MATFLAG_COAT: u32 = 1 << 9;
pub const GPU_MATFLAG_TRANSLUCENT: u32 = 1 << 10;
pub const GPU_MATFLAG_RAYCAST: u32 = 1 << 11;
pub const GPU_MATFLAG_LIGHTING: u32 = 1 << 12;
pub const GPU_MATFLAG_LIGHT_ATTRIBUTE: u32 = 1 << 13;
pub const GPU_MATFLAG_SHADOW_OFFSET: u32 = 1 << 14;
pub const GPU_MATFLAG_VOLUME_SCATTER: u32 = 1 << 16;
pub const GPU_MATFLAG_VOLUME_ABSORPTION: u32 = 1 << 17;
pub const GPU_MATFLAG_OBJECT_INFO: u32 = 1 << 18;
pub const GPU_MATFLAG_AOV: u32 = 1 << 19;
pub const GPU_MATFLAG_BARYCENTRIC: u32 = 1 << 20;
pub const GPU_MATFLAG_REFLECTION_MAYBE_COLORED: u32 = 1 << 21;
pub const GPU_MATFLAG_REFRACTION_MAYBE_COLORED: u32 = 1 << 22;
pub const GPU_MATFLAG_TRANSPARENT_MAYBE_COLORED: u32 = 1 << 23;
pub const GPU_MATFLAG_IS_DIFFUSE_OR_GLOSSY_RAY_FLAG: u32 = 1 << 24;
pub const GPU_MATFLAG_SCENE_TIME: u32 = 1 << 25;
pub const GPU_MATFLAG_UPDATED: u32 = 1 << 29;

/// `GPUSamplerState::internal_sampler` as a number.
const INTERNAL_SAMPLER: u32 = 2;

/// `GPUMaterial`.
#[derive(Clone, Debug, Default)]
pub struct GPUMaterial {
    pub graph: GPUNodeGraph,
    pub flag: u32,
    /// Tells shader variations apart (shadow, probe, world background).
    pub uuid: u64,
    pub name: String,
    /// The rows of the 1D array texture with the material's colour bands (`coba_tex`), each of
    /// `CM_TABLE + 1` pixels.
    pub color_bands: Vec<Vec<[f32; 4]>>,
    /// The layers of `sky_tex`.
    pub skies: Vec<Vec<[f32; 4]>>,
    generated_function_len: u32,
    /// What a node would need that is not ported: the material is then not as the original's.
    pub not_ported: Vec<String>,
    pub has_surface_output: bool,
    pub has_volume_output: bool,
    pub has_displacement_output: bool,
}

impl GPUMaterial {
    /// `GPUMaterial(engine)`.
    #[must_use]
    pub fn new(name: String) -> Self {
        Self { name, flag: GPU_MATFLAG_UPDATED, ..Default::default() }
    }

    /// `GPU_material_flag_set`.
    pub fn flag_set(&mut self, flag: u32) {
        if flag & self.flag & GPU_MATFLAG_GLOSSY != 0 {
            // More than one glossy BSDF counts as a clear coat.
            self.flag |= GPU_MATFLAG_COAT;
        }
        self.flag |= flag;
    }

    /// `GPU_link`.
    pub fn link(&mut self, name: &str, inputs: Vec<GPUNodeLink>) -> Vec<GPUNodeLink> {
        self.graph.link(name, inputs).unwrap_or_default()
    }

    /// `GPU_link` of a function with one output.
    pub fn link1(&mut self, name: &str, inputs: Vec<GPUNodeLink>) -> Option<GPUNodeLink> {
        self.link(name, inputs).into_iter().next()
    }

    /// `GPU_attribute`.
    pub fn attribute(&mut self, ty: GPUAttributeDomain, name: &str) -> GPUNodeLink {
        if ty == GPUAttributeDomain::Orco {
            // They might be worked out from local positions, which needs the object's data.
            self.flag_set(GPU_MATFLAG_OBJECT_INFO);
        }
        self.graph.attribute(ty, name, [false; 3])
    }

    /// `GPU_color_band`: the band's link and its row (`gpu_material_ramp_texture_row_set`). All
    /// bands of a material are in one texture.
    pub fn color_band(&mut self, pixels: &[[f32; 4]]) -> (GPUNodeLink, f32) {
        let row = self.color_bands.len();
        if row == MAX_COLOR_BAND {
            log::warn!("Too many color band in shader! Remove some Curve, Black Body or Color Ramp Node.");
        } else {
            self.color_bands.push(pixels.to_vec());
        }
        (self.graph.color_band(0, INTERNAL_SAMPLER), row as f32)
    }

    /// `GPU_image_sky`: the sky's link and its layer (`gpu_material_sky_texture_layer_set`).
    pub fn image_sky(&mut self, pixels: &[[f32; 4]], sampler_state: u32) -> (GPUNodeLink, f32) {
        let layer = self.skies.len();
        if layer == MAX_GPU_SKIES {
            log::warn!("Too many sky textures in shader!");
        } else {
            self.skies.push(pixels.to_vec());
        }
        (self.graph.image_sky(0, sampler_state), layer as f32)
    }

    /// `GPU_material_output_surface`.
    pub fn output_surface(&mut self, link: Option<GPUNodeLink>) {
        if self.graph.outlink_surface.is_none() {
            self.graph.outlink_surface = link;
            self.has_surface_output = true;
        }
    }

    /// `GPU_material_output_volume`.
    pub fn output_volume(&mut self, link: Option<GPUNodeLink>) {
        if self.graph.outlink_volume.is_none() {
            self.graph.outlink_volume = link;
            self.has_volume_output = true;
        }
    }

    /// `GPU_material_output_displacement`.
    pub fn output_displacement(&mut self, link: Option<GPUNodeLink>) {
        if self.graph.outlink_displacement.is_none() {
            self.graph.outlink_displacement = link;
            self.has_displacement_output = true;
        }
    }

    /// `GPU_material_output_thickness`.
    pub fn output_thickness(&mut self, link: Option<GPUNodeLink>) {
        if self.graph.outlink_thickness.is_none() {
            self.graph.outlink_thickness = link;
        }
    }

    /// `GPU_material_add_output_link_aov`.
    pub fn add_output_link_aov(&mut self, link: Option<GPUNodeLink>, hash: i32) {
        self.graph.outlink_aovs.extend(link.map(|link| (hash, link)));
    }

    /// `GPU_material_add_output_link_composite`.
    pub fn add_output_link_composite(&mut self, link: Option<GPUNodeLink>) {
        self.graph.outlink_compositor.extend(link.map(|link| (0, link)));
    }

    /// `GPU_material_split_sub_function`: makes what leads to a link a function of its own, and
    /// names it.
    pub fn split_sub_function(&mut self, return_type: GPUType, link: &mut Option<GPUNodeLink>) -> Option<String> {
        let cast = match return_type {
            GPUType::Vec3 => "set_rgb",
            GPUType::Vec4 => "set_rgba",
            _ => "set_value",
        };
        *link = self.link1(cast, vec![link.take()?]);
        let name = format!("ntree_fn{}", self.generated_function_len);
        self.generated_function_len += 1;
        self.graph.material_functions.push((name.clone(), link.clone()?));
        Some(name)
    }
}
