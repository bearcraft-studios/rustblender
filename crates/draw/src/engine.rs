// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the program draws a 3D view with: a file's scene on the GPU ([`GpuScene`]) and a
//! [`Renderer`] that runs the engines over it (the job of the original's `draw_context.cc`).

use crate::engines::overlay::{self, Overlays};
use crate::engines::workbench::workbench_materials::{MaterialImage, MaterialTexture};
use crate::engines::workbench::workbench_state::shading_flag;
use crate::engines::workbench::{
    self, CameraDof, ColorType, DrawInput, Instance, SceneDisplay, ViewShading, ViewportTextures, WorkbenchScene,
};
use crate::intern::draw_cache_extract::{self, MeshBatchCache, MeshBatchRequest, add_edges, mesh_caches};
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_curves::{CurveShape, CurvesData, CurvesEvalCache, OB_CURVES};
use crate::intern::draw_pointcloud::{OB_POINTCLOUD, PointCloudBatchCache, PointCloudData};
use crate::theme;
use blenkernel::DisplayScene;
use blenkernel::view3d::{Shading, find_view3d};
use blenlib::Float4x4;
use blenloader::BlendFile;
use gpu::Context;
use rayon::prelude::*;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

pub use gpu::{Gpu, GpuStartTimings, Offscreen, wait_idle};

/// A headless GPU device and renderer brought up on another thread, so the driver's start-up and
/// the pipelines' compiling overlap with opening the file (the original starts its GPU context
/// first, then reads the file).
pub struct GpuStart(std::thread::JoinHandle<Result<(Gpu, Renderer), String>>);

impl GpuStart {
    /// Starts bringing up a device and a renderer writing `format`, caching pipelines in
    /// `cache_dir` when given.
    #[must_use]
    pub fn headless(format: wgpu::TextureFormat, cache_dir: Option<PathBuf>) -> GpuStart {
        GpuStart(std::thread::spawn(move || {
            let gpu = Gpu::headless_cached(cache_dir.as_deref())?;
            let renderer = Renderer::new(&gpu, format);
            gpu.save_pipeline_cache();
            Ok((gpu, renderer))
        }))
    }

    /// Waits for the device and the renderer.
    pub fn wait(self) -> Result<(Gpu, Renderer), String> {
        self.0.join().map_err(|_| "the GPU start-up thread stopped".to_owned())?
    }
}

/// Timings and sizes of putting a scene on the GPU.
#[derive(Debug, Clone, Copy, Default)]
pub struct SceneStats {
    pub meshes: usize,
    pub objects: usize,
    pub vertices: usize,
    pub triangles: usize,
    /// Reading meshes out of the file (parallel over meshes).
    pub read: Duration,
    /// Normals, triangles and vertex arrays (parallel over meshes and inside each).
    pub extract: Duration,
    pub upload: Duration,
}

/// The scene's objects, with their meshes and images on the GPU.
#[derive(Debug)]
pub struct GpuScene {
    pub objects: Vec<ObjectRef>,
    meshes: HashMap<u32, MeshBatchCache>,
    pointclouds: HashMap<u32, PointCloudBatchCache>,
    curves: HashMap<u32, CurvesEvalCache>,
    /// What curves are drawn as (the render settings' "curves shape type").
    pub curve_shape: CurveShape,
    textures: HashMap<u32, MaterialTexture>,
    /// The solid mode settings of the scene and of the file's 3D view.
    pub display: SceneDisplay,
    pub view_shading: ViewShading,
    /// Depth of field of the scene's camera.
    pub camera_dof: Option<CameraDof>,
    pub film_transparent: bool,
    /// Different for every state of every scene.
    update: u64,
    pub stats: SceneStats,
}

static NEXT_UPDATE: AtomicU64 = AtomicU64::new(1);

fn next_update() -> u64 {
    NEXT_UPDATE.fetch_add(1, Ordering::Relaxed)
}

/// What of their meshes the objects need, drawn with any of `shadings`.
fn mesh_requests(scene: &DisplayScene, shadings: &[&ViewShading]) -> Vec<(u32, MeshBatchRequest)> {
    let any = |f: &dyn Fn(&ViewShading) -> bool| shadings.iter().any(|s| f(s));
    let request = MeshBatchRequest {
        materials: 1,
        color: any(&|s| s.color_type == ColorType::Vertex),
        uv: any(&|s| s.color_type == ColorType::Texture),
        edge_detection: any(&|s| s.flag & shading_flag::SHADOW != 0),
    };
    let mut slots: HashMap<u32, usize> = HashMap::new();
    for o in scene.mesh_objects() {
        if let Some(m) = o.data {
            let s = slots.entry(m).or_insert(1);
            *s = (*s).max(o.materials.len());
        }
    }
    scene
        .meshes()
        .into_iter()
        .map(|m| (m, MeshBatchRequest { materials: slots.get(&m).copied().unwrap_or(1), ..request }))
        .collect()
}

impl GpuScene {
    /// Reads, extracts (in parallel) and uploads what the scene shows, for the shading of the
    /// file's 3D view and of its renders.
    pub fn build(gpu: &Gpu, file: &BlendFile, scene: &DisplayScene) -> Result<GpuScene, String> {
        let scene_struct = scene.scene.and_then(|s| file.block(s)).and_then(|b| b.first());
        let display =
            scene_struct.as_ref().and_then(|s| s.sub("display")).map(|d| SceneDisplay::read(&d)).unwrap_or_default();
        let view_shading = find_view3d(file)
            .and_then(|(v3d, ..)| v3d.sub("shading"))
            .map(|s| ViewShading::read(&s))
            .unwrap_or_default();
        // The render settings' "transparent film" (`R_ALPHAPREMUL`).
        const ALPHA_PREMUL: i64 = 1;
        let render = scene_struct.as_ref().and_then(|s| s.sub("r"));
        let alphamode = render.as_ref().and_then(|r| r.int("alphamode"));
        let hair_type = render.as_ref().and_then(|r| r.int("hair_type"));
        let camera_dof = scene.camera.and_then(|(world, data)| {
            CameraDof::read(file, data?, &world, &|ob| scene.object_world(Some(ob)).map(|(w, _)| w))
        });
        let mut s = GpuScene {
            objects: scene.objects.par_iter().map(|o| ObjectRef::read(file, o)).collect(),
            meshes: HashMap::new(),
            pointclouds: HashMap::new(),
            curves: HashMap::new(),
            curve_shape: CurveShape::from_dna(hair_type.unwrap_or(0)),
            textures: HashMap::new(),
            display,
            view_shading,
            camera_dof,
            film_transparent: alphamode == Some(ALPHA_PREMUL),
            update: next_update(),
            stats: SceneStats::default(),
        };
        for ob in &s.objects {
            if let Some(data) = ob.data.filter(|d| ob.ob_type == OB_POINTCLOUD && !s.pointclouds.contains_key(d))
                && let Some(points) = PointCloudData::read(file, data)
            {
                s.pointclouds.insert(data, points.upload(&gpu.device));
            }
            if let Some(data) = ob.data.filter(|d| ob.ob_type == OB_CURVES && !s.curves.contains_key(d))
                && let Some(curves) = CurvesData::read(file, data)
            {
                s.curves.insert(data, curves.upload(&gpu.device));
            }
        }
        let shadings = [s.display.shading.clone(), s.view_shading.clone()];
        s.ensure(gpu, file, scene, &shadings.each_ref())?;
        Ok(s)
    }

    /// Extracts what drawing with `shadings` needs and is not there yet: colours, UVs and images,
    /// the edges shadows are cast from. Call it when the shading of a view changes.
    pub fn ensure(
        &mut self,
        gpu: &Gpu,
        file: &BlendFile,
        scene: &DisplayScene,
        shadings: &[&ViewShading],
    ) -> Result<(), String> {
        let missing: Vec<(u32, MeshBatchRequest)> = mesh_requests(scene, shadings)
            .into_iter()
            .filter_map(|(m, r)| match self.meshes.get(&m) {
                Some(c) if c.request.covers(r) => None,
                Some(c) => Some((m, c.request.union(r))),
                None => Some((m, r)),
            })
            .collect();
        // Shadows turned on: meshes that only lack edges keep the buffers they have.
        let (edges, missing): (Vec<_>, Vec<_>) = missing.into_iter().partition(|(m, r)| {
            self.meshes.get(m).is_some_and(|c| MeshBatchRequest { edge_detection: true, ..c.request } == *r)
        });
        if !edges.is_empty() {
            let mut caches: Vec<_> = edges.iter().filter_map(|(m, _)| self.meshes.remove_entry(m)).collect();
            let stats = add_edges(&gpu.device, file, &mut caches)?;
            self.meshes.extend(caches);
            self.stats.extract += stats.extract;
            self.stats.upload += stats.upload;
            self.update = next_update();
        }
        if !missing.is_empty() {
            let (caches, stats) = mesh_caches(&gpu.device, file, &missing)?;
            self.meshes.extend(caches);
            self.stats.read += stats.read;
            self.stats.extract += stats.extract;
            self.stats.upload += stats.upload;
            self.update = next_update();
        }
        if shadings.iter().any(|s| s.color_type == ColorType::Texture) {
            self.load_textures(gpu, file);
        }
        for ob in &mut self.objects {
            ob.bounds = ob.data.and_then(|d| match self.meshes.get(&d) {
                Some(m) => m.bounds,
                None => match self.pointclouds.get(&d) {
                    Some(p) => p.bounds,
                    None => self.curves.get(&d).and_then(|c| c.bounds),
                },
            });
        }
        self.stats.meshes = self.meshes.len();
        self.stats.objects =
            self.objects.iter().filter(|o| o.data.is_some_and(|d| self.meshes.contains_key(&d))).count();
        self.stats.vertices = self.meshes.values().map(|m| m.vertices).sum();
        self.stats.triangles = self.meshes.values().map(|m| m.triangles).sum();
        Ok(())
    }

    /// The images of all materials the objects use.
    fn load_textures(&mut self, gpu: &Gpu, file: &BlendFile) {
        let mut wanted: Vec<u32> =
            self.objects.iter().flat_map(|o| o.material_blocks.iter().flatten().copied()).collect();
        wanted.sort_unstable();
        wanted.dedup();
        wanted.retain(|m| !self.textures.contains_key(m));
        let images: Vec<(u32, MaterialImage)> =
            wanted.par_iter().filter_map(|m| Some((*m, MaterialImage::read(file, *m)?))).collect();
        if images.is_empty() {
            return;
        }
        let mut uploaded: HashMap<u64, MaterialTexture> = HashMap::new();
        for (material, image) in images {
            let mut t = uploaded.entry(image.key()).or_insert_with(|| image.upload(&gpu.device, &gpu.queue)).clone();
            t.sampler = image.sampler;
            self.textures.insert(material, t);
        }
        self.update = next_update();
    }

    /// What the engines go through.
    #[must_use]
    pub fn workbench(&self) -> WorkbenchScene<'_> {
        WorkbenchScene {
            objects: &self.objects,
            meshes: &self.meshes,
            pointclouds: &self.pointclouds,
            curves: &self.curves,
            curve_shape: self.curve_shape,
            textures: &self.textures,
        }
    }

    /// Changes whenever the scene does.
    #[must_use]
    pub fn update(&self) -> u64 {
        self.update
    }
}

/// Reads and extracts every distinct mesh of the scene, in parallel, on the CPU only (for
/// timings): each mesh's block and number of triangles.
#[must_use]
pub fn extract_scene(file: &BlendFile, scene: &DisplayScene) -> (Vec<(u32, usize)>, SceneStats) {
    let t0 = std::time::Instant::now();
    let read = draw_cache_extract::read_meshes(file, &mesh_requests(scene, &[]));
    let t1 = std::time::Instant::now();
    let batches = draw_cache_extract::extract_meshes(file, &read);
    let stats = SceneStats {
        meshes: batches.len(),
        objects: 0,
        vertices: batches.iter().map(|(.., b)| b.pos.len()).sum(),
        triangles: batches.iter().map(|(.., b)| b.tris.indices.len() / 3).sum(),
        read: t1 - t0,
        extract: t1.elapsed(),
        upload: Duration::ZERO,
    };
    (batches.iter().map(|(b, _, d)| (*b, d.tris.indices.len() / 3)).collect(), stats)
}

/// What to draw a frame with.
#[derive(Debug, Clone)]
pub struct FrameSettings {
    /// World to view.
    pub viewmat: Float4x4,
    /// OpenGL-style projection (depth -1..1).
    pub winmat: Float4x4,
    pub is_persp: bool,
    pub clip_end: f32,
    pub shading: Shading,
    /// Grid and selection outline (the viewport); off for a render through the camera, which is
    /// drawn with the scene's display settings and all its samples.
    pub overlays: bool,
    /// Background, linear RGB.
    pub background: [f32; 3],
}

impl FrameSettings {
    /// The theme's viewport background as linear RGB.
    #[must_use]
    pub fn theme_background() -> [f32; 3] {
        let b = theme::linear_rgb(theme::shade(theme::BACK, 0));
        [b[0], b[1], b[2]]
    }
}

/// The view's shading as the frame has it; what `Shading` does not carry comes from the file's
/// view. Until there is EEVEE and the wireframe overlay, those modes are drawn solid.
#[must_use]
pub fn merged_shading(base: &ViewShading, s: &Shading) -> ViewShading {
    ViewShading {
        shading_type: draw_type::SOLID,
        light: s.light,
        color_type: ColorType::from_dna(s.color_type),
        flag: s.flag,
        single_color: s.single_color,
        background_type: s.background_type,
        background_color: s.background_color,
        object_outline_color: s.object_outline_color,
        studio_light: s.studio_light.clone(),
        studiolight_rot_z: s.studiolight_rot_z,
        ..base.clone()
    }
}

/// The state of one view: each keeps its engine, its textures and the samples it has gathered.
#[derive(Debug)]
struct Viewport {
    workbench: Instance,
    textures: ViewportTextures,
    overlays: Overlays,
    /// Frames since it was last drawn.
    age: u32,
}

/// Frames a view that is not drawn any more keeps its textures for.
const VIEWPORT_KEEP: u32 = 240;

/// Draws scenes into views.
#[derive(Debug)]
pub struct Renderer {
    ctx: Context,
    views: HashMap<u64, Viewport>,
    pub output_format: wgpu::TextureFormat,
    /// The preferences' "viewport anti-aliasing" samples; 0 for none.
    pub viewport_aa: i64,
    /// Set while the view is being moved: one sample a frame.
    pub is_navigating: bool,
    /// Pixels per interface pixel.
    pub pixelsize: f32,
    needs_redraw: bool,
}

/// The shader sources of all engines.
#[must_use]
pub fn shader_source(name: &str) -> Option<&'static str> {
    workbench::SOURCES.iter().chain(overlay::SOURCES).find(|(n, _)| *n == name).map(|(_, s)| *s)
}

impl Renderer {
    /// A renderer whose final pass writes `output_format` (an sRGB format applies the view
    /// transform's display encoding).
    #[must_use]
    pub fn new(gpu: &Gpu, output_format: wgpu::TextureFormat) -> Renderer {
        let ctx = Context::new(gpu, Box::new(shader_source));
        Instance::warm(&ctx);
        Renderer {
            ctx,
            views: HashMap::new(),
            output_format,
            viewport_aa: 8,
            is_navigating: false,
            pixelsize: 1.0,
            needs_redraw: false,
        }
    }

    /// Whether the view drawn last gets better when drawn again: it still gathers samples.
    #[must_use]
    pub fn needs_redraw(&self) -> bool {
        self.needs_redraw
    }

    #[must_use]
    pub fn context(&mut self) -> &mut Context {
        &mut self.ctx
    }

    /// Draws a frame of `scene` into `output` (`w` x `h`, `self.output_format`).
    pub fn render(
        &mut self,
        gpu: &Gpu,
        scene: &GpuScene,
        frame: &FrameSettings,
        output: &wgpu::TextureView,
        w: u32,
        h: u32,
    ) -> wgpu::SubmissionIndex {
        self.render_view(0, gpu, scene, frame, output, w, h)
    }

    /// As [`Renderer::render`], for a program with several views: `key` tells them apart, and each
    /// gathers its own samples.
    pub fn render_view(
        &mut self,
        key: u64,
        _gpu: &Gpu,
        scene: &GpuScene,
        frame: &FrameSettings,
        output: &wgpu::TextureView,
        w: u32,
        h: u32,
    ) -> wgpu::SubmissionIndex {
        let is_render = !frame.overlays;
        let input = DrawInput {
            viewmat: frame.viewmat,
            winmat: frame.winmat,
            size: (w.max(1), h.max(1)),
            view_shading: (!is_render).then(|| merged_shading(&scene.view_shading, &frame.shading)),
            display: scene.display.clone(),
            world_color: Some(frame.background),
            film_transparent: false,
            is_scene_render: is_render,
            camera: scene.camera_dof.filter(|_| is_render),
            clip_planes: Vec::new(),
            viewport_aa: self.viewport_aa,
            is_navigating: self.is_navigating,
            pixelsize: self.pixelsize,
            scene_update: scene.update,
        };
        let ctx = &mut self.ctx;
        let v = self.views.entry(key).or_insert_with(|| Viewport {
            workbench: Instance::new(ctx),
            textures: ViewportTextures::new(ctx, input.size),
            overlays: Overlays::new(&ctx.device),
            age: 0,
        });
        v.age = 0;
        if v.textures.size != input.size {
            v.textures = ViewportTextures::new(ctx, input.size);
        }
        if is_render {
            v.workbench.render_image(ctx, &input, &scene.workbench(), &v.textures);
            self.needs_redraw = false;
        } else {
            v.workbench.keep_object_id = true;
            self.needs_redraw = v.workbench.draw_viewport(ctx, &input, &scene.workbench(), &v.textures);
            v.overlays.draw_background(ctx, &v.textures, frame.background);
            v.overlays.draw_grid(ctx, &v.textures, &frame.viewmat, &frame.winmat, frame.clip_end);
            if let Some(id) = v.workbench.object_id().cloned() {
                let (manager, view) = v.workbench.manager_and_view();
                v.overlays.draw_outlines(ctx, &v.textures, &id, manager, view);
            }
        }
        overlay::draw_output(ctx, &v.textures, output, self.output_format);
        ctx.textures.reset();
        let index = ctx.flush();
        self.views.retain(|_, v| {
            v.age += 1;
            v.age <= VIEWPORT_KEEP
        });
        index
    }

    /// Draws a render of the scene and reads its scene linear colours back, bottom row first. For
    /// tests and tools that compare pictures without a display transform.
    pub fn render_linear(&mut self, scene: &GpuScene, input: &DrawInput) -> Result<Vec<[f32; 4]>, String> {
        let ctx = &mut self.ctx;
        let textures = ViewportTextures::new(ctx, input.size);
        Instance::new(ctx).render_image(ctx, input, &scene.workbench(), &textures);
        read_rgba16f(ctx, &textures.color)
    }
}

impl Renderer {
    /// As [`Renderer::render_linear`], the way a viewport is drawn: one sample a redraw, until it
    /// has all of them.
    pub fn viewport_linear(&mut self, scene: &GpuScene, input: &DrawInput) -> Result<Vec<[f32; 4]>, String> {
        let ctx = &mut self.ctx;
        let textures = ViewportTextures::new(ctx, input.size);
        let mut engine = Instance::new(ctx);
        while engine.draw_viewport(ctx, input, &scene.workbench(), &textures) {
            ctx.flush();
        }
        read_rgba16f(ctx, &textures.color)
    }
}

/// Reads an RGBA half-float texture back, row 0 first.
pub fn read_rgba16f(ctx: &mut Context, t: &gpu::Texture) -> Result<Vec<[f32; 4]>, String> {
    let (w, h) = t.size;
    let row = w as usize * 8;
    let padded = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize);
    let buffer = ctx.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: (padded * h as usize) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    ctx.encoder().copy_texture_to_buffer(
        t.raw.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded as u32),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    ctx.flush();
    let bytes = read_buffer(&ctx.device, &buffer)?;
    let half = |b: &[u8; 2]| crate::until_imbuf::half::half_to_float(u16::from_le_bytes(*b));
    let mut out = Vec::with_capacity(w as usize * h as usize);
    for line in bytes.chunks(padded) {
        for px in line.get(..row).unwrap_or(&[]).as_chunks::<8>().0 {
            if let [r, g, b, a] = px.as_chunks::<2>().0 {
                out.push([half(r), half(g), half(b), half(a)]);
            }
        }
    }
    Ok(out)
}

/// Maps a `MAP_READ` buffer and copies it.
pub fn read_buffer(device: &wgpu::Device, buffer: &wgpu::Buffer) -> Result<Vec<u8>, String> {
    let (tx, rx) = std::sync::mpsc::channel();
    buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
    rx.recv().map_err(|e| e.to_string())?.map_err(|e| e.to_string())?;
    let data = buffer.slice(..).get_mapped_range().map_err(|e| e.to_string())?.to_vec();
    buffer.unmap();
    Ok(data)
}
