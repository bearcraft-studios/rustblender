// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the original's `source/blender/gpu` does for the draw code, on wgpu: the device, vertex
//! formats and batches, shader create-infos with their shaders, uniform and storage buffers,
//! textures and samplers, frame buffers, fixed-function state, and a context that records it all.
//!
//! **Orientation.** Every picture is drawn the way the original's OpenGL-style code expects it:
//! row 0 of a texture is the *bottom* row, clip space has Y up and depth -1..1. wgpu puts row 0 at
//! the top and wants depth 0..1, so each vertex shader ends with `clip_position()` (in
//! `gpu_shader_compat.wgsl`), which flips Y and remaps depth, and triangles wind the other way
//! round (see [`state`]). Only the last copy to a window or a file turns the picture over.

pub mod batch;
pub mod context;
pub mod create_info;
pub mod device;
pub mod framebuffer;
pub mod material;
pub mod mesh_pool;
pub mod pipeline_cache;
pub mod preprocessor;
pub mod shader;
pub mod state;
pub mod storage_buffer;
pub mod texture;
pub mod uniform_buffer;
pub mod uploads;
pub mod vertex_format;

pub use batch::{Batch, BatchBuffers, PrimType};
pub use context::{Context, PassEncoder};
pub use create_info::{Frequency, PushType, ShaderCreateInfo, TextureType};
pub use device::{Capabilities, Gpu, GpuStartTimings, Offscreen, wait_idle};
pub use framebuffer::FrameBuffer;
pub use shader::{Shader, ShaderLibrary};
pub use storage_buffer::{StorageArrayBuffer, StorageVectorBuffer};
pub use texture::{ExtendMode, SamplerState, Texture, TexturePool};
pub use uniform_buffer::UniformBuffer;

/// The shader sources of this crate, for [`preprocessor::resolve`].
pub const SOURCES: &[(&str, &str)] = &[
    ("gpu_shader_compat.wgsl", include_str!("shaders/gpu_shader_compat.wgsl")),
    ("gpu_shader_fullscreen.wgsl", include_str!("shaders/gpu_shader_fullscreen.wgsl")),
    ("gpu_shader_smaa_lib.wgsl", include_str!("shaders/gpu_shader_smaa_lib.wgsl")),
];
