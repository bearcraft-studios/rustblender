// SPDX-FileCopyrightText: 2016 by Mike Erwin. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/GPU_vertex_format.hh and intern/gpu_vertex_format.cc (v5.3.1):
// named attributes with aliases, and the packed 10-bit normal. One attribute per buffer, as the
// mesh extractors make them (the original's "deinterleaved" formats).

/// One vertex buffer's attribute: the names a shader may ask for it by, and its format.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VertexAttribute {
    /// The first is its own name, the rest aliases (`GPU_vertformat_alias_add`).
    pub names: Vec<String>,
    pub format: wgpu::VertexFormat,
}

impl VertexAttribute {
    #[must_use]
    pub fn new(name: &str, format: wgpu::VertexFormat) -> Self {
        Self { names: vec![name.to_owned()], format }
    }

    #[must_use]
    pub fn alias(mut self, name: &str) -> Self {
        self.names.push(name.to_owned());
        self
    }

    #[must_use]
    pub fn has_name(&self, name: &str) -> bool {
        self.names.iter().any(|n| n == name)
    }

    #[must_use]
    pub fn stride(&self) -> u64 {
        self.format.size()
    }
}

/// `convert_i10_fl`: -1..1 to a 10-bit signed integer, truncated, clamped to -512..511.
#[inline]
fn i10(x: f32) -> u32 {
    let v = (x * 511.0).trunc().clamp(-512.0, 511.0) as i32;
    (v as u32) & 0x3ff
}

/// `GPU_normal_convert_i10_v3`: the `SNORM_10_10_10_2` normal, w left at 0. WebGPU has no such
/// vertex format, so it goes to the shader as one `u32` that `normal_unpack_i10` decodes the way
/// the hardware would.
#[inline]
#[must_use]
pub fn normal_convert_i10(n: [f32; 3]) -> u32 {
    i10(n[0]) | (i10(n[1]) << 10) | (i10(n[2]) << 20)
}

/// What a shader reads back from [`normal_convert_i10`].
#[must_use]
pub fn normal_unpack_i10(p: u32) -> [f32; 3] {
    let c = |shift: u32| {
        let v = ((p >> shift) & 0x3ff) as i32;
        let v = if v >= 512 { v - 1024 } else { v };
        (v as f32 / 511.0).max(-1.0)
    };
    [c(0), c(10), c(20)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normals_pack_at_ten_bits() {
        assert_eq!(normal_convert_i10([0.0, 0.0, 1.0]), 511 << 20);
        assert_eq!(normal_unpack_i10(normal_convert_i10([0.0, 0.0, 1.0])), [0.0, 0.0, 1.0]);
        // 0.5 * 511 = 255.5, truncated towards zero on both sides.
        let p = normal_unpack_i10(normal_convert_i10([0.5, -0.5, 0.0]));
        assert_eq!(p, [255.0 / 511.0, -255.0 / 511.0, 0.0]);
        assert_eq!(normal_unpack_i10(normal_convert_i10([-1.0, 1.0, -1.0])), [-1.0, 1.0, -1.0]);
    }
}
