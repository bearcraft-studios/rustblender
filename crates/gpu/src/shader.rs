// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/intern/gpu_shader.cc, gpu_shader_interface.cc and the pipeline
// pool of gpu/vulkan (v5.3.1): a shader made from its create-info, the names of its resources, and
// one pipeline for each combination of state, targets and vertex formats it is drawn with.

use crate::batch::BatchBuffers;
use crate::create_info::{Frequency, PUSH_GROUP, ResourceKind, ShaderCreateInfo, TextureType};
use crate::preprocessor;
use crate::state::State;
use rayon::prelude::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// Looks up a shader source file by name.
pub type SourceLookup = dyn Fn(&str) -> Option<&'static str> + Send + Sync;

/// Everything a render pipeline is specific to.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PipelineKey {
    pub state: State,
    pub topology: wgpu::PrimitiveTopology,
    /// Format of each vertex input in the batch, `None` where the batch lacks it.
    pub vertex: Vec<Option<wgpu::VertexFormat>>,
    pub colors: Vec<Option<wgpu::TextureFormat>>,
    pub depth: Option<wgpu::TextureFormat>,
}

/// The vertex format an input is fed zeros in when a batch lacks it.
fn fallback_format(ty: &str) -> wgpu::VertexFormat {
    match ty {
        "u32" => wgpu::VertexFormat::Uint32,
        "i32" => wgpu::VertexFormat::Sint32,
        "f32" => wgpu::VertexFormat::Float32,
        "vec2<f32>" => wgpu::VertexFormat::Float32x2,
        "vec3<f32>" => wgpu::VertexFormat::Float32x3,
        _ => wgpu::VertexFormat::Float32x4,
    }
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Debug)]
pub struct Shader {
    pub(crate) id: u64,
    pub info: ShaderCreateInfo,
    module: wgpu::ShaderModule,
    layout: wgpu::PipelineLayout,
    /// Layouts of the pass and batch groups and of the push constants.
    pub(crate) groups: [wgpu::BindGroupLayout; 3],
    pipelines: Mutex<HashMap<PipelineKey, wgpu::RenderPipeline>>,
    compute: OnceLock<wgpu::ComputePipeline>,
    cache: Option<wgpu::PipelineCache>,
}

/// The complete WGSL of an info: its declarations, then its stages' files.
pub fn wgsl(info: &ShaderCreateInfo, sources: &SourceLookup) -> Result<String, String> {
    let mut src = info.declarations();
    let mut files: Vec<&str> = Vec::new();
    for stage in [&info.vertex, &info.fragment, &info.compute].into_iter().flatten() {
        if !files.contains(&stage.file) {
            files.push(stage.file);
        }
    }
    // The stages share one namespace, so each file comes in once whichever stage includes it.
    let all: String = files.iter().map(|f| format!("#include \"{f}\"\n")).collect();
    let lookup = |f: &str| if f == "<stages>" { Some(all.as_str()) } else { sources(f) };
    src.push_str(&preprocessor::resolve("<stages>", &info.defines, &lookup)?);
    Ok(src)
}

fn layout_entries(info: &ShaderCreateInfo, frequency: Frequency) -> Vec<wgpu::BindGroupLayoutEntry> {
    let visibility =
        if info.compute.is_some() { wgpu::ShaderStages::COMPUTE } else { wgpu::ShaderStages::VERTEX_FRAGMENT };
    let mut entries = Vec::new();
    for (binding, r) in info.group(frequency) {
        let mut push = |binding: u32, ty: wgpu::BindingType| {
            entries.push(wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None });
        };
        let buffer = |ty: wgpu::BufferBindingType| wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        match &r.kind {
            ResourceKind::Uniform(_) => push(binding, buffer(wgpu::BufferBindingType::Uniform)),
            ResourceKind::Storage { write, .. } => {
                push(binding, buffer(wgpu::BufferBindingType::Storage { read_only: !write }));
            }
            ResourceKind::Texture { ty, sampler } => {
                let float = |filterable: bool| wgpu::TextureSampleType::Float { filterable };
                let (sample_type, view_dimension) = match ty {
                    TextureType::Float2D => (float(true), wgpu::TextureViewDimension::D2),
                    TextureType::Float2DUnfiltered => (float(false), wgpu::TextureViewDimension::D2),
                    TextureType::Uint2D => (wgpu::TextureSampleType::Uint, wgpu::TextureViewDimension::D2),
                    TextureType::Depth2D => (wgpu::TextureSampleType::Depth, wgpu::TextureViewDimension::D2),
                    TextureType::Float2DArray => (float(true), wgpu::TextureViewDimension::D2Array),
                };
                push(binding, wgpu::BindingType::Texture { sample_type, view_dimension, multisampled: false });
                if *sampler {
                    let filtering = matches!(ty, TextureType::Float2D | TextureType::Float2DArray);
                    push(
                        binding + 1,
                        wgpu::BindingType::Sampler(if filtering {
                            wgpu::SamplerBindingType::Filtering
                        } else {
                            wgpu::SamplerBindingType::NonFiltering
                        }),
                    );
                }
            }
        }
    }
    entries
}

impl Shader {
    pub fn new(
        device: &wgpu::Device,
        info: ShaderCreateInfo,
        sources: &SourceLookup,
        cache: Option<wgpu::PipelineCache>,
    ) -> Result<Self, String> {
        let source = wgsl(&info, sources).map_err(|e| format!("{}: {e}", info.name))?;
        let label = Some(&*info.name);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label,
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let bgl = |entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label, entries })
        };
        let push_entry = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: if info.compute.is_some() {
                wgpu::ShaderStages::COMPUTE
            } else {
                wgpu::ShaderStages::VERTEX_FRAGMENT
            },
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: true,
                min_binding_size: wgpu::BufferSize::new(u64::from(info.push_size())),
            },
            count: None,
        };
        let groups = [
            bgl(&layout_entries(&info, Frequency::Pass)),
            bgl(&layout_entries(&info, Frequency::Batch)),
            bgl(if info.push_size() > 0 { std::slice::from_ref(&push_entry) } else { &[] }),
        ];
        // Only as many groups as the shader uses: unused ones at the end are left out.
        let used = if info.push_size() > 0 {
            PUSH_GROUP as usize + 1
        } else if info.group(Frequency::Batch).next().is_some() {
            2
        } else {
            1
        };
        let list: Vec<Option<&wgpu::BindGroupLayout>> = groups.iter().take(used).map(Some).collect();
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label,
            bind_group_layouts: &list,
            immediate_size: 0,
        });
        Ok(Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            module,
            layout,
            groups,
            pipelines: Mutex::default(),
            compute: OnceLock::new(),
            cache,
            info,
        })
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.info.name
    }

    /// The formats a batch gives this shader's inputs, in input order.
    #[must_use]
    pub fn vertex_formats(&self, buffers: &BatchBuffers) -> Vec<Option<wgpu::VertexFormat>> {
        self.info.vertex_in.iter().map(|v| buffers.attribute(v.name).map(|b| b.attribute.format)).collect()
    }

    /// The pipeline for `key`, compiled the first time it is asked for.
    pub fn pipeline(&self, device: &wgpu::Device, key: &PipelineKey) -> Option<wgpu::RenderPipeline> {
        if let Some(p) = self.pipelines.lock().unwrap_or_else(PoisonError::into_inner).get(key) {
            return Some(p.clone());
        }
        // Compiled outside the lock, so threads can compile different pipelines at once.
        let p = self.create_pipeline(device, key)?;
        let mut map = self.pipelines.lock().unwrap_or_else(PoisonError::into_inner);
        Some(map.entry(key.clone()).or_insert(p).clone())
    }

    fn create_pipeline(&self, device: &wgpu::Device, key: &PipelineKey) -> Option<wgpu::RenderPipeline> {
        let info = &self.info;
        let vertex = info.vertex.as_ref()?;
        let attributes: Vec<[wgpu::VertexAttribute; 1]> = info
            .vertex_in
            .iter()
            .zip(&key.vertex)
            .map(|(v, format)| {
                [wgpu::VertexAttribute {
                    format: format.unwrap_or_else(|| fallback_format(v.ty)),
                    offset: 0,
                    shader_location: v.location,
                }]
            })
            .collect();
        let buffers: Vec<Option<wgpu::VertexBufferLayout<'_>>> = attributes
            .iter()
            .zip(&key.vertex)
            .map(|(a, format)| {
                Some(wgpu::VertexBufferLayout {
                    // A missing input reads the same zeros for every vertex.
                    array_stride: format.map_or(0, |f| f.size()),
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: a,
                })
            })
            .collect();
        let state = &key.state;
        let targets: Vec<Option<wgpu::ColorTargetState>> = key
            .colors
            .iter()
            .enumerate()
            .map(|(i, format)| {
                format.map(|format| {
                    let written = state.write_color && (i as u32) < info.fragment_outputs;
                    let float = matches!(format.sample_type(None, None), Some(wgpu::TextureSampleType::Float { .. }));
                    wgpu::ColorTargetState {
                        format,
                        blend: if written && float { state.blend.to_wgpu() } else { None },
                        write_mask: if written { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() },
                    }
                })
            })
            .collect();
        Some(device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(&info.name),
            layout: Some(&self.layout),
            vertex: wgpu::VertexState {
                module: &self.module,
                entry_point: Some(vertex.entry),
                compilation_options: Default::default(),
                buffers: &buffers,
            },
            primitive: wgpu::PrimitiveState {
                topology: key.topology,
                front_face: state.front_face(),
                cull_mode: state.cull_mode(),
                ..Default::default()
            },
            depth_stencil: key.depth.map(|f| state.depth_stencil(f)),
            multisample: wgpu::MultisampleState::default(),
            fragment: info.fragment.as_ref().map(|f| wgpu::FragmentState {
                module: &self.module,
                entry_point: Some(f.entry),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            multiview_mask: None,
            cache: self.cache.as_ref(),
        }))
    }

    pub(crate) fn compute_pipeline(&self, device: &wgpu::Device) -> Option<&wgpu::ComputePipeline> {
        let stage = self.info.compute.as_ref()?;
        Some(self.compute.get_or_init(|| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(&self.info.name),
                layout: Some(&self.layout),
                module: &self.module,
                entry_point: Some(stage.entry),
                compilation_options: Default::default(),
                cache: self.cache.as_ref(),
            })
        }))
    }
}

/// The shaders made so far, by name.
pub struct ShaderLibrary {
    device: wgpu::Device,
    sources: Box<SourceLookup>,
    cache: Option<wgpu::PipelineCache>,
    shaders: Mutex<HashMap<String, Option<Arc<Shader>>>>,
}

impl ShaderLibrary {
    #[must_use]
    pub fn new(device: &wgpu::Device, sources: Box<SourceLookup>, cache: Option<wgpu::PipelineCache>) -> Self {
        Self { device: device.clone(), sources, cache, shaders: Mutex::default() }
    }

    /// The shader called `name`, made from `info` the first time. `None` when it does not compile
    /// (said once in the log).
    pub fn get(&self, name: &str, info: impl FnOnce() -> ShaderCreateInfo) -> Option<Arc<Shader>> {
        if let Some(s) = self.shaders.lock().unwrap_or_else(PoisonError::into_inner).get(name) {
            return s.clone();
        }
        let made = match Shader::new(&self.device, info(), &*self.sources, self.cache.clone()) {
            Ok(s) => Some(Arc::new(s)),
            Err(e) => {
                log::error!("shader {e}");
                None
            }
        };
        let mut map = self.shaders.lock().unwrap_or_else(PoisonError::into_inner);
        map.entry(name.to_owned()).or_insert(made).clone()
    }

    /// Makes several shaders at once, on all threads.
    pub fn warm(&self, infos: Vec<ShaderCreateInfo>) {
        infos.into_par_iter().for_each(|info| {
            let name = info.name.to_string();
            self.get(&name, || info);
        });
    }
}

impl std::fmt::Debug for ShaderLibrary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ShaderLibrary").finish_non_exhaustive()
    }
}
