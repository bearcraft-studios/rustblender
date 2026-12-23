// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/GPU_material.hh (GPUType and its helpers),
// source/blender/gpu/intern/gpu_material_library.hh and the function dictionary of
// source/blender/gpu/intern/gpu_shader_dependency.cc (v5.3.1).

//! The node functions a graph may call: `gpu_material_library_get_function`. The original fills its
//! dictionary as the shader sources are loaded; ours is a table written from the same sources by
//! `tools/material_functions.py`.

use super::gpu_material_library_generated::FUNCTIONS;

/// `GPUType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GPUType {
    None,
    Float,
    Vec2,
    Vec3,
    Vec4,
    Mat3,
    Mat4,
    Int,
    Int2,
    Int3,
    Int4,
    Bool,
    Tex1DArray,
    Tex2D,
    Tex2DArray,
    Tex3D,
    Closure,
    KernelGlobals,
    ShadingData,
    Attr,
}

impl GPUType {
    /// `gpu_type_element_count`.
    pub fn element_count(self) -> usize {
        match self {
            Self::Float | Self::Int | Self::Bool => 1,
            Self::Vec2 | Self::Int2 => 2,
            Self::Vec3 | Self::Int3 => 3,
            Self::Vec4 | Self::Int4 => 4,
            Self::Mat3 => 9,
            Self::Mat4 => 16,
            _ => 0,
        }
    }

    /// `gpu_type_is_ubo_scalar`.
    pub fn is_ubo_scalar(self) -> bool {
        matches!(self, Self::Float | Self::Int | Self::Bool)
    }

    /// The name the original's `operator<<` writes: the type as its shader sources spell it.
    pub fn name(self) -> &'static str {
        match self {
            Self::None => "void",
            Self::Float => "float",
            Self::Vec2 => "float2",
            Self::Vec3 => "float3",
            Self::Vec4 => "float4",
            Self::Mat3 => "float3x3",
            Self::Mat4 => "float4x4",
            Self::Int => "int",
            Self::Int2 => "int2",
            Self::Int3 => "int3",
            Self::Int4 => "int4",
            Self::Bool => "bool",
            Self::Tex1DArray => "sampler1DArray",
            Self::Tex2D => "sampler2D",
            Self::Tex2DArray => "sampler2DArray",
            Self::Tex3D => "sampler3D",
            Self::Closure => "Closure",
            Self::KernelGlobals => "KernelGlobals",
            Self::ShadingData => "ShadingData",
            Self::Attr => "attr",
        }
    }

    /// The same type in WGSL. Closures and the two context structs keep their names.
    pub fn wgsl_name(self) -> &'static str {
        match self {
            Self::Float => "f32",
            Self::Vec2 => "vec2f",
            Self::Vec3 => "vec3f",
            Self::Vec4 => "vec4f",
            Self::Mat3 => "mat3x3f",
            Self::Mat4 => "mat4x4f",
            Self::Int => "i32",
            Self::Int2 => "vec2i",
            Self::Int3 => "vec3i",
            Self::Int4 => "vec4i",
            Self::Bool => "bool",
            other => other.name(),
        }
    }
}

/// `GPUFunctionQual`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GPUFunctionQual {
    In,
    Out,
}

/// `GPUFunction`: a node function's name, the file it is in and its parameters in order.
#[derive(Clone, Copy, Debug)]
pub struct GPUFunction {
    pub name: &'static str,
    pub source: &'static str,
    pub params: &'static [(GPUType, GPUFunctionQual)],
}

/// `gpu_material_library_get_function`.
pub fn gpu_material_library_get_function(name: &str) -> Option<GPUFunction> {
    let index = FUNCTIONS.binary_search_by(|(n, _, _)| (*n).cmp(name)).ok()?;
    let (name, source, params) = *FUNCTIONS.get(index)?;
    Some(GPUFunction { name, source, params })
}

/// How many node functions the table has.
pub fn gpu_material_library_function_count() -> usize {
    FUNCTIONS.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_and_reads_the_principled_node() {
        assert!(FUNCTIONS.windows(2).all(|w| w[0].0 < w[1].0));
        let function = gpu_material_library_get_function("node_bsdf_principled").unwrap();
        assert_eq!(function.params.len(), 39);
        assert_eq!(function.params[36], (GPUType::KernelGlobals, GPUFunctionQual::In));
        assert_eq!(function.params[38], (GPUType::Closure, GPUFunctionQual::Out));
        assert!(gpu_material_library_get_function("no_such_node").is_none());
    }
}
