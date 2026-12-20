// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_materials.cc and the materials of
// workbench_private.hh (v5.3.1): the colour of a surface in 16 bytes, and the image of a material.
//
// Seam, until images and node trees are in the kernel: `MaterialImage::read` finds a material's
// active Image Texture node in the file and decodes the image if it is a packed PNG. Other files,
// generated images, movies and UDIM tiles show the material's plain colour.

use super::workbench_state::ColorType;
use crate::intern::draw_context::ObjectRef;
use crate::until_imbuf::png_image;
use blenkernel::material::MaterialDisplay;
use blenlib::hash::{hash_int_01, hash_mm2};
use blenlib::math_color::hsv_to_rgb;
use blenloader::{BlendFile, StructRef};
use bytemuck::{Pod, Zeroable};
use gpu::{ExtendMode, SamplerState, Texture};

/// `workbench::Material`.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct Material {
    /// Red -1 takes the vertex colour instead.
    pub base_color: [f32; 3],
    /// Alpha, roughness and metallic, 8 bits each from bit 16 down.
    pub packed_data: u32,
}

impl Default for Material {
    fn default() -> Self {
        Self::from_color([1.0; 3])
    }
}

/// `unit_float_to_uchar_clamp`.
fn unit_float_to_uchar_clamp(v: f32) -> u32 {
    if v <= 0.0 {
        0
    } else if v > 1.0 - 0.5 / 255.0 {
        255
    } else {
        (255.0 * v + 0.5) as u32
    }
}

impl Material {
    #[must_use]
    pub fn from_color(color: [f32; 3]) -> Self {
        Self { base_color: color, packed_data: Self::pack_data(0.0, 0.4, 1.0) }
    }

    #[must_use]
    pub fn from_material(m: &MaterialDisplay) -> Self {
        Self { base_color: m.color, packed_data: Self::pack_data(m.metallic, m.roughness, m.alpha) }
    }

    /// An object's colour, its own or one made up from its name.
    #[must_use]
    pub fn from_object(ob: &ObjectRef, random: bool) -> Self {
        let base_color = if random {
            let mut hash = name_hash(&ob.id_name);
            if let Some(lib) = &ob.library {
                hash = hash.wrapping_mul(13) ^ name_hash(lib);
            }
            // Made as Rec.709, which is what the scene is in too.
            hsv_to_rgb([hash_int_01(hash), 0.5, 0.8])
        } else {
            [ob.color[0], ob.color[1], ob.color[2]]
        };
        Self { base_color, packed_data: Self::pack_data(0.0, 0.4, ob.color[3]) }
    }

    /// `Material::pack_data`.
    #[must_use]
    pub fn pack_data(metallic: f32, roughness: f32, alpha: f32) -> u32 {
        // Remapped to "Disney" roughness.
        let roughness = unit_float_to_uchar_clamp(roughness.sqrt());
        (unit_float_to_uchar_clamp(alpha) << 16) | (roughness << 8) | unit_float_to_uchar_clamp(metallic)
    }

    #[must_use]
    pub fn is_transparent(&self) -> bool {
        self.packed_data & 0x00ff_0000 != 0x00ff_0000
    }
}

/// `Instance::get_material`.
#[must_use]
pub fn get_material(
    ob: &ObjectRef,
    color_type: ColorType,
    slot: usize,
    single: Material,
    attribute: Material,
) -> Material {
    match color_type {
        ColorType::Object => Material::from_object(ob, false),
        ColorType::Random => Material::from_object(ob, true),
        ColorType::Single => single,
        ColorType::Vertex => attribute,
        ColorType::Texture | ColorType::Material => {
            Material::from_material(ob.materials.get(slot).unwrap_or(&MaterialDisplay::DEFAULT))
        }
    }
}

/// `MaterialTexture`: an image ready to draw with.
#[derive(Debug, Clone)]
pub struct MaterialTexture {
    pub texture: Texture,
    pub sampler: SamplerState,
    /// Colours are stored times alpha.
    pub premultiplied: bool,
    /// Texels with little alpha are holes.
    pub alpha_cutoff: bool,
}

/// A material's image, decoded.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialImage {
    pub width: u32,
    pub height: u32,
    /// sRGB, bottom row first.
    pub rgba: Vec<u8>,
    pub sampler: SamplerState,
    pub premultiplied: bool,
    pub alpha_cutoff: bool,
}

const SH_NODE_TEX_IMAGE: i64 = 143;
/// `NODE_ACTIVE_TEXTURE`, set on the node whose image the solid mode shows.
const NODE_ACTIVE_TEXTURE: i64 = 1 << 14;
const NODE_ACTIVE: i64 = 1 << 5;

impl MaterialImage {
    /// The image of the active texture node of material block `material`
    /// (`ED_object_get_active_image`).
    #[must_use]
    pub fn read(file: &BlendFile, material: u32) -> Option<Self> {
        let mat = file.block(material)?.first()?;
        let tree = mat.deref("nodetree")?.first()?;
        let nodes: Vec<StructRef<'_>> = tree.list("nodes").collect();
        let flagged = |flag: i64| {
            nodes.iter().find(|n| {
                n.int("flag").unwrap_or(0) & flag != 0
                    && n.int("type_legacy").or_else(|| n.int("type")) == Some(SH_NODE_TEX_IMAGE)
            })
        };
        let node = flagged(NODE_ACTIVE_TEXTURE).or_else(|| flagged(NODE_ACTIVE))?;
        let image = node.deref("id")?.first()?;
        let storage = node.deref("storage").and_then(|s| s.first());
        let int = |n: &str| storage.as_ref().and_then(|s| s.int(n)).unwrap_or(0);
        // SHD_INTERP_CLOSEST; then SHD_IMAGE_EXTENSION_REPEAT, _EXTEND, _CLIP and _MIRROR.
        let linear = int("interpolation") != 1;
        let extend = match int("extension") {
            0 => ExtendMode::Repeat,
            2 => ExtendMode::ClampToBorder,
            3 => ExtendMode::MirroredRepeat,
            _ => ExtendMode::Extend,
        };
        let image = Self::read_image(&image)?;
        Some(Self { sampler: SamplerState { linear, mipmap: false, extend_x: extend, extend_yz: extend }, ..image })
    }

    /// The pixels of an image block.
    #[must_use]
    pub fn read_image(image: &StructRef<'_>) -> Option<Self> {
        let packed = image
            .list("packedfiles")
            .next()
            .and_then(|p| p.deref("packedfile"))
            .or_else(|| image.deref("packedfile"))?
            .first()?;
        let bytes = packed.deref("data")?;
        let png = match png_image::read(bytes.data()) {
            Ok(p) => p,
            Err(e) => {
                log::warn!("packed image: {e}; only PNGs are read until images are ported");
                return None;
            }
        };
        // IMA_ALPHA_STRAIGHT, _PREMUL, _CHANNEL_PACKED, _IGNORE.
        let alpha_mode = image.int("alpha_mode").unwrap_or(0);
        Some(Self {
            width: png.width,
            height: png.height,
            rgba: png.rgba,
            sampler: SamplerState { linear: true, ..SamplerState::DEFAULT },
            premultiplied: alpha_mode == 1,
            alpha_cutoff: !matches!(alpha_mode, 2 | 3),
        })
    }

    #[must_use]
    pub fn upload(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> MaterialTexture {
        let usage = gpu::texture::USAGE_SHADER_READ | wgpu::TextureUsages::COPY_DST;
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let texture = Texture::new_2d(device, "material image", format, (self.width, self.height), usage, 1);
        texture.update(queue, 0, &self.rgba);
        MaterialTexture {
            texture,
            sampler: self.sampler,
            premultiplied: self.premultiplied,
            alpha_cutoff: self.alpha_cutoff,
        }
    }

    /// Tells images apart, to upload each once.
    #[must_use]
    pub fn key(&self) -> u64 {
        u64::from(hash_mm2(&self.rgba, self.width)) << 32 | u64::from(hash_mm2(&self.rgba, !self.height))
    }
}

/// `BLI_ghashutil_strhash_p_murmur`: of the string with its terminating zero.
fn name_hash(s: &str) -> u32 {
    let mut bytes = s.as_bytes().to_vec();
    bytes.push(0);
    hash_mm2(&bytes, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_packs_into_bytes() {
        // Roughness 0.4: sqrt 0.632 -> 161.
        assert_eq!(Material::pack_data(0.0, 0.4, 1.0), 0x00ff_a100);
        assert_eq!(Material::pack_data(1.0, 0.0, 0.5), 0x0080_00ff);
        assert!(!Material::from_color([0.5; 3]).is_transparent());
        assert!(Material { base_color: [0.0; 3], packed_data: Material::pack_data(0.0, 0.0, 0.99) }.is_transparent());
        assert_eq!(size_of::<Material>(), 16);
    }
}
