// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/intern/gpu_shader_create_info.hh (v5.3.1): a shader described by
// its resources (slot, name, type, how often they change), push constants, vertex inputs and
// sources. The WGSL declarations are generated from it, so a source file only holds code.

use std::borrow::Cow;
use std::fmt::Write;

/// How often a resource changes; each has a bind group of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Frequency {
    /// Once per pass (and what the original binds per pass and per draw manager).
    Pass,
    /// Per batch: its vertex and index buffers read as storage, its textures.
    Batch,
}

impl Frequency {
    pub(crate) fn group(self) -> u32 {
        match self {
            Frequency::Pass => 0,
            Frequency::Batch => 1,
        }
    }
}

/// The bind group of the push constants.
pub(crate) const PUSH_GROUP: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureType {
    Float2D,
    /// Read without filtering (32-bit floats on devices that cannot filter them).
    Float2DUnfiltered,
    Uint2D,
    /// Depth, in the first component. Declared as a texture of floats that are not filtered, because
    /// OpenGL has no way to read single texels of what it calls a depth texture.
    Depth2D,
    Float2DArray,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    /// A uniform buffer of this WGSL type.
    Uniform(Cow<'static, str>),
    /// A storage buffer of this WGSL type.
    Storage { ty: Cow<'static, str>, write: bool },
    /// A texture, with a sampler named `<name>_samp` unless it only needs loads.
    Texture { ty: TextureType, sampler: bool },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Resource {
    pub slot: u32,
    pub name: &'static str,
    pub kind: ResourceKind,
    pub frequency: Frequency,
}

/// The types push constants may have (`Type` in the original).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PushType {
    I32,
    U32,
    F32,
    Vec2,
    IVec2,
    Vec3,
    Vec4,
    Mat4,
}

impl PushType {
    fn wgsl(self) -> &'static str {
        match self {
            PushType::I32 => "i32",
            PushType::U32 => "u32",
            PushType::F32 => "f32",
            PushType::Vec2 => "vec2<f32>",
            PushType::IVec2 => "vec2<i32>",
            PushType::Vec3 => "vec3<f32>",
            PushType::Vec4 => "vec4<f32>",
            PushType::Mat4 => "mat4x4<f32>",
        }
    }

    /// Alignment and size in a uniform buffer.
    fn layout(self) -> (u32, u32) {
        match self {
            PushType::I32 | PushType::U32 | PushType::F32 => (4, 4),
            PushType::Vec2 | PushType::IVec2 => (8, 8),
            PushType::Vec3 => (16, 12),
            PushType::Vec4 => (16, 16),
            PushType::Mat4 => (16, 64),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PushConstant {
    pub name: &'static str,
    pub ty: PushType,
    /// 0 for a single value. Only [`PushType::Vec4`] and [`PushType::Mat4`] may be arrays (a
    /// uniform buffer pads the elements of the others).
    pub array: u32,
    pub offset: u32,
    pub size: u32,
}

/// A shader attribute and the WGSL type it is read as.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VertexInput {
    pub location: u32,
    pub name: &'static str,
    pub ty: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Stage {
    pub file: &'static str,
    pub entry: &'static str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ShaderCreateInfo {
    pub name: Cow<'static, str>,
    pub vertex: Option<Stage>,
    pub fragment: Option<Stage>,
    pub compute: Option<Stage>,
    pub vertex_in: Vec<VertexInput>,
    pub resources: Vec<Resource>,
    pub push_constants: Vec<PushConstant>,
    /// Names for `#ifdef`.
    pub defines: Vec<&'static str>,
    /// `const` declarations: name, type and value (the original's compilation constants).
    pub constants: Vec<(&'static str, &'static str, Cow<'static, str>)>,
    /// WGSL extensions to enable.
    pub enables: Vec<&'static str>,
    /// Number of colour outputs of the fragment stage.
    pub fragment_outputs: u32,
}

impl ShaderCreateInfo {
    #[must_use]
    pub fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self { name: name.into(), ..Default::default() }
    }

    #[must_use]
    pub fn vertex(mut self, file: &'static str, entry: &'static str) -> Self {
        self.vertex = Some(Stage { file, entry });
        self
    }

    /// `outputs` counts the colour targets the stage writes.
    #[must_use]
    pub fn fragment(mut self, file: &'static str, entry: &'static str, outputs: u32) -> Self {
        self.fragment = Some(Stage { file, entry });
        self.fragment_outputs = outputs;
        self
    }

    #[must_use]
    pub fn compute(mut self, file: &'static str, entry: &'static str) -> Self {
        self.compute = Some(Stage { file, entry });
        self
    }

    #[must_use]
    pub fn vertex_in(mut self, location: u32, name: &'static str, ty: &'static str) -> Self {
        self.vertex_in.push(VertexInput { location, name, ty });
        self
    }

    #[must_use]
    pub fn uniform(mut self, slot: u32, name: &'static str, ty: impl Into<Cow<'static, str>>) -> Self {
        self.resources.push(Resource {
            slot,
            name,
            kind: ResourceKind::Uniform(ty.into()),
            frequency: Frequency::Pass,
        });
        self
    }

    /// A read-only storage buffer.
    #[must_use]
    pub fn storage(
        mut self,
        slot: u32,
        name: &'static str,
        ty: impl Into<Cow<'static, str>>,
        frequency: Frequency,
    ) -> Self {
        self.resources.push(Resource {
            slot,
            name,
            kind: ResourceKind::Storage { ty: ty.into(), write: false },
            frequency,
        });
        self
    }

    /// A storage buffer that is written to (compute only).
    #[must_use]
    pub fn storage_write(mut self, slot: u32, name: &'static str, ty: impl Into<Cow<'static, str>>) -> Self {
        self.resources.push(Resource {
            slot,
            name,
            kind: ResourceKind::Storage { ty: ty.into(), write: true },
            frequency: Frequency::Pass,
        });
        self
    }

    /// A sampled texture.
    #[must_use]
    pub fn sampler(mut self, slot: u32, name: &'static str, ty: TextureType, frequency: Frequency) -> Self {
        self.resources.push(Resource { slot, name, kind: ResourceKind::Texture { ty, sampler: true }, frequency });
        self
    }

    /// A texture that is only read with `textureLoad`.
    #[must_use]
    pub fn texture(mut self, slot: u32, name: &'static str, ty: TextureType, frequency: Frequency) -> Self {
        self.resources.push(Resource { slot, name, kind: ResourceKind::Texture { ty, sampler: false }, frequency });
        self
    }

    /// A push constant; `array` is 0 for a single value.
    #[must_use]
    pub fn push_constant(mut self, name: &'static str, ty: PushType, array: u32) -> Self {
        let (align, size) = ty.layout();
        let end = self.push_constants.last().map_or(0, |p| p.offset + p.size);
        let offset = end.next_multiple_of(align);
        self.push_constants.push(PushConstant { name, ty, array, offset, size: size * array.max(1) });
        self
    }

    #[must_use]
    pub fn define(mut self, name: &'static str) -> Self {
        self.defines.push(name);
        self
    }

    #[must_use]
    pub fn define_if(self, on: bool, name: &'static str) -> Self {
        if on { self.define(name) } else { self }
    }

    #[must_use]
    pub fn constant(mut self, name: &'static str, ty: &'static str, value: impl Into<Cow<'static, str>>) -> Self {
        self.constants.push((name, ty, value.into()));
        self
    }

    #[must_use]
    pub fn enable(mut self, extension: &'static str) -> Self {
        self.enables.push(extension);
        self
    }

    /// Adds another info's resources, constants and defines (`additional_info`).
    #[must_use]
    pub fn additional(mut self, other: &ShaderCreateInfo) -> Self {
        self.resources.extend(other.resources.iter().cloned());
        self.defines.extend(other.defines.iter().copied());
        self.constants.extend(other.constants.iter().cloned());
        for p in &other.push_constants {
            self = self.push_constant(p.name, p.ty, p.array);
        }
        self
    }

    /// Size of the push constant block, 0 without one.
    #[must_use]
    pub fn push_size(&self) -> u32 {
        self.push_constants.last().map_or(0, |p| (p.offset + p.size).next_multiple_of(16))
    }

    /// The resources of a bind group with their first binding numbers (a texture's sampler has the
    /// next one).
    pub(crate) fn group(&self, frequency: Frequency) -> impl Iterator<Item = (u32, &Resource)> {
        let mut next = 0;
        self.resources.iter().filter(move |r| r.frequency == frequency).map(move |r| {
            let binding = next;
            next += if matches!(r.kind, ResourceKind::Texture { sampler: true, .. }) { 2 } else { 1 };
            (binding, r)
        })
    }

    /// The WGSL declarations of everything above.
    #[must_use]
    pub fn declarations(&self) -> String {
        let mut s = String::new();
        for e in &self.enables {
            let _ = writeln!(s, "enable {e};");
        }
        for (name, ty, value) in &self.constants {
            let _ = writeln!(s, "const {name}: {ty} = {value};");
        }
        for frequency in [Frequency::Pass, Frequency::Batch] {
            let group = frequency.group();
            for (binding, r) in self.group(frequency) {
                let name = r.name;
                let at = format!("@group({group}) @binding({binding})");
                let _ = match &r.kind {
                    ResourceKind::Uniform(ty) => writeln!(s, "{at} var<uniform> {name}: {ty};"),
                    ResourceKind::Storage { ty, write } => {
                        writeln!(s, "{at} var<storage, {}> {name}: {ty};", if *write { "read_write" } else { "read" })
                    }
                    ResourceKind::Texture { ty, .. } => {
                        let ty = match ty {
                            TextureType::Float2D | TextureType::Float2DUnfiltered | TextureType::Depth2D => {
                                "texture_2d<f32>"
                            }
                            TextureType::Uint2D => "texture_2d<u32>",
                            TextureType::Float2DArray => "texture_2d_array<f32>",
                        };
                        writeln!(s, "{at} var {name}: {ty};")
                    }
                };
                if matches!(r.kind, ResourceKind::Texture { sampler: true, .. }) {
                    let _ = writeln!(s, "@group({group}) @binding({}) var {name}_samp: sampler;", binding + 1);
                }
            }
        }
        if !self.push_constants.is_empty() {
            s.push_str("struct PushConstants {\n");
            for p in &self.push_constants {
                let ty = p.ty.wgsl();
                let _ = if p.array == 0 {
                    writeln!(s, "    {}: {ty},", p.name)
                } else {
                    writeln!(s, "    {}: array<{ty}, {}>,", p.name, p.array)
                };
            }
            let _ = writeln!(s, "}}\n@group({PUSH_GROUP}) @binding(0) var<uniform> push: PushConstants;");
        }
        if !self.vertex_in.is_empty() {
            s.push_str("struct VertexIn {\n");
            for v in &self.vertex_in {
                let _ = writeln!(s, "    @location({}) {}: {},", v.location, v.name, v.ty);
            }
            s.push_str("}\n");
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_constants_follow_uniform_layout() {
        let info = ShaderCreateInfo::new("t")
            .push_constant("a", PushType::F32, 0)
            .push_constant("b", PushType::Vec3, 0)
            .push_constant("c", PushType::F32, 0)
            .push_constant("d", PushType::Vec2, 0)
            .push_constant("e", PushType::Vec4, 3);
        let at: Vec<(u32, u32)> = info.push_constants.iter().map(|p| (p.offset, p.size)).collect();
        assert_eq!(at, vec![(0, 4), (16, 12), (28, 4), (32, 8), (48, 48)]);
        assert_eq!(info.push_size(), 96);
    }

    #[test]
    fn bindings_are_numbered_per_group() {
        let info = ShaderCreateInfo::new("t")
            .sampler(3, "color_tx", TextureType::Float2D, Frequency::Pass)
            .uniform(1, "world", "World")
            .storage(0, "index", "array<u32>", Frequency::Batch);
        let d = info.declarations();
        assert!(d.contains("@group(0) @binding(0) var color_tx: texture_2d<f32>;"), "{d}");
        assert!(d.contains("@group(0) @binding(1) var color_tx_samp: sampler;"), "{d}");
        assert!(d.contains("@group(0) @binding(2) var<uniform> world: World;"), "{d}");
        assert!(d.contains("@group(1) @binding(0) var<storage, read> index: array<u32>;"), "{d}");
    }
}
