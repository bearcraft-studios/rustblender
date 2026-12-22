// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the program draws a 3D view with: a file's scene on the GPU ([`GpuScene`]) and a
//! [`Renderer`] that runs the engines over it (the job of the original's `draw_context.cc`).

use crate::engines::overlay::{self, CameraScene, OverlayInput, OverlayPreferences, OverlaySettings};
use crate::engines::overlay::{
    overlay_outline::flat_axis_index, overlay_private, overlay_shader_shared::Theme, overlay_wireframe::Wireframe,
};
use crate::engines::workbench::workbench_materials::{MaterialImage, MaterialTexture, active_image};
use crate::engines::workbench::workbench_state::shading_flag;
use crate::engines::workbench::{
    self, CameraDof, ColorType, DrawInput, Instance, SceneDisplay, ViewShading, ViewportTextures, WorkbenchScene,
};
use crate::intern::draw_cache_extract::{self, MeshBatchCache, MeshBatchRequest, add_lines, mesh_caches};
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_curves::{CurveShape, CurvesData, CurvesEvalCache, OB_CURVES};
use crate::intern::draw_lines::QUAD_LINES_MAX;
use crate::intern::draw_manager_text::PlacedText;
use crate::intern::draw_pointcloud::{OB_POINTCLOUD, PointCloudBatchCache, PointCloudData};
use blenkernel::scene::EvaluatedId;
use blenkernel::view3d::{Shading, find_view3d};
use blenkernel::{DisplayObject, DisplayScene};
use blenlib::Float4x4;
use blenloader::BlendFile;
use dna::bTheme;
use gpu::Context;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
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
    /// What `objects` were read of, one each.
    shown: Arc<Vec<DisplayObject>>,
    meshes: HashMap<u32, MeshBatchCache>,
    pointclouds: HashMap<u32, PointCloudBatchCache>,
    curves: HashMap<u32, CurvesEvalCache>,
    /// What `pointclouds` and `curves` were read of.
    points: HashMap<u32, EvaluatedId>,
    /// What curves are drawn as (the render settings' "curves shape type").
    pub curve_shape: CurveShape,
    /// Lines of one kind a view may have for them to be drawn as quads (see `draw_lines`).
    pub quad_lines_max: u32,
    textures: HashMap<u32, MaterialTexture>,
    /// The images of `textures`, each on the GPU once.
    images: HashMap<dna::Ptr, (EvaluatedId, MaterialTexture)>,
    /// What the views that were drawn need, besides the file's.
    views: Vec<ViewNeeds>,
    /// The solid mode settings of the scene and of the file's 3D view.
    pub display: SceneDisplay,
    pub view_shading: ViewShading,
    /// Depth of field of the scene's camera.
    pub camera_dof: Option<CameraDof>,
    pub film_transparent: bool,
    /// The overlays of the file's 3D view, and what cameras show of the scene.
    pub overlay: OverlaySettings,
    pub camera_scene: CameraScene,
    /// The scene's camera: its object and where it is.
    camera: Option<Float4x4>,
    world_color: Option<[f32; 3]>,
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
        ..MeshBatchRequest::default()
    };
    let mut slots: HashMap<u32, usize> = HashMap::new();
    for o in scene.mesh_objects() {
        if let Some(m) = o.mesh_key() {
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

/// What of the objects' meshes is extracted for a view.
#[derive(Debug, Clone)]
struct ViewNeeds {
    shading: ViewShading,
    lines: LineNeeds,
    /// Drawn since the objects were last changed.
    used: bool,
}

/// Which lines of the objects' meshes the overlays of a view draw.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LineNeeds {
    is_wire_mode: bool,
    hidden: bool,
    outlines: bool,
    xray_and_not_wire: bool,
    show_wire: bool,
    bones: bool,
    select_mode: i64,
    weights: Option<i64>,
}

impl LineNeeds {
    fn of(overlay: &OverlaySettings) -> Self {
        let is_wire_mode = overlay.shading_type == draw_type::WIRE;
        let hidden = overlay.v3d_flag2 & overlay_private::view_flag::HIDE_OVERLAYS != 0;
        Self {
            is_wire_mode,
            hidden,
            outlines: !hidden && overlay.v3d_flag & overlay_private::view_flag::SELECT_OUTLINE != 0,
            xray_and_not_wire: overlay.xray().0 && !is_wire_mode,
            show_wire: is_wire_mode || (!hidden && overlay.flag & overlay_private::overlay_flag::WIREFRAMES != 0),
            bones: !hidden && overlay.flag & overlay_private::overlay_flag::HIDE_BONES == 0,
            select_mode: overlay.select_mode,
            weights: (overlay.edit_flag & overlay_private::overlay_edit::WEIGHT != 0).then_some(overlay.weight_user),
        }
    }
}

/// Adds the lines that the overlays draw of the objects' meshes.
fn add_overlay_requests(requests: &mut [(u32, MeshBatchRequest)], objects: &[ObjectRef], needs: LineNeeds) {
    let LineNeeds { is_wire_mode, hidden, outlines, xray_and_not_wire, show_wire, .. } = needs;
    let mut wanted: HashMap<u32, MeshBatchRequest> = HashMap::new();
    for ob in objects.iter().filter(|o| o.is_mesh()) {
        let Some(data) = ob.data else { continue };
        let shown = (is_wire_mode || !hidden) && ob.dt >= draw_type::WIRE;
        let lines = MeshBatchRequest {
            edge_detection: outlines && ob.is_selected && (xray_and_not_wire || flat_axis_index(ob).is_some()),
            wires: shown && Wireframe::show_surface_wire(show_wire, ob),
            loose: shown,
            edit_mode: if ob.is_in_edit_mode() && !hidden { needs.select_mode } else { 0 },
            weights: needs.weights,
            ..MeshBatchRequest::default()
        };
        let w = wanted.entry(data).or_default();
        *w = w.union(lines);
    }
    if needs.bones {
        for mesh in objects.iter().filter_map(|o| o.overlay.armature.as_deref()).flat_map(|a| a.custom_meshes()) {
            let shape = MeshBatchRequest { edge_detection: true, wires: true, loose: true, ..Default::default() };
            let w = wanted.entry(mesh).or_default();
            *w = w.union(shape);
        }
    }
    for (mesh, request) in requests {
        if let Some(lines) = wanted.get(&*mesh) {
            *request = request.union(*lines);
        }
    }
}

/// What of a scene shows on its cameras.
fn read_camera_scene(display: &DisplayScene) -> Option<CameraScene> {
    let scene = display.scene_eval()?;
    let r = &scene.r;
    let aspect = [r.xsch as f32 * r.xasp, r.ysch as f32 * r.yasp];
    let world = display.evaluated_id(scene.world).and_then(|w| w.data.own::<dna::World>());
    Some(CameraScene { aspect, mist: world.map(|w| [w.miststa, w.mistdist]) })
}

impl GpuScene {
    /// Reads, extracts (in parallel) and uploads what the scene shows, for the shading of the
    /// file's 3D view and of its renders.
    pub fn build(gpu: &Gpu, file: &BlendFile, scene: &DisplayScene) -> Result<GpuScene, String> {
        let scene_struct = scene.scene.and_then(|s| file.block(s)).and_then(|b| b.first());
        let view_shading = find_view3d(file)
            .and_then(|(v3d, ..)| v3d.sub("shading"))
            .map(|s| ViewShading::read(&s))
            .unwrap_or_default();
        let overlay = find_view3d(file)
            .map(|(v3d, rv3d, ..)| OverlaySettings::read(&v3d, &rv3d, scene_struct.as_ref()))
            .unwrap_or_default();
        let mut s = GpuScene {
            objects: scene.objects.par_iter().map(|o| ObjectRef::read(file, scene, o)).collect(),
            shown: Arc::clone(&scene.objects),
            meshes: HashMap::new(),
            pointclouds: HashMap::new(),
            curves: HashMap::new(),
            points: HashMap::new(),
            curve_shape: CurveShape::from_dna(0),
            quad_lines_max: QUAD_LINES_MAX,
            textures: HashMap::new(),
            images: HashMap::new(),
            display: SceneDisplay::default(),
            view_shading,
            views: Vec::new(),
            camera_dof: None,
            film_transparent: false,
            overlay,
            camera_scene: CameraScene::default(),
            camera: None,
            world_color: None,
            update: next_update(),
            stats: SceneStats::default(),
        };
        s.set_cameras(scene);
        s.set_settings(scene);
        s.load_points(gpu, scene);
        s.ensure_shadings(gpu, file, scene)?;
        Ok(s)
    }

    /// What the scene's settings say about drawing it.
    fn set_settings(&mut self, scene: &DisplayScene) {
        /// The render settings' "transparent film".
        const R_ALPHAPREMUL: u8 = 1;
        let Some(sc) = scene.scene_eval() else { return };
        self.display = SceneDisplay::of(&sc.display);
        self.curve_shape = CurveShape::from_dna(i64::from(sc.r.hair_type));
        self.film_transparent = sc.r.alphamode == R_ALPHAPREMUL;
    }

    /// Point clouds and curves on the GPU, those evaluated since anew.
    fn load_points(&mut self, gpu: &Gpu, scene: &DisplayScene) {
        let shown: HashMap<u32, &EvaluatedId> = scene
            .objects
            .iter()
            .filter(|o| matches!(o.kind, OB_POINTCLOUD | OB_CURVES))
            .filter_map(|o| Some((o.data?, o.ob_data.as_ref()?)))
            .collect();
        self.points.retain(|d, of| shown.get(d) == Some(&&*of));
        self.pointclouds.retain(|d, _| self.points.contains_key(d));
        self.curves.retain(|d, _| self.points.contains_key(d));
        for (data, id) in shown {
            if self.points.contains_key(&data) {
                continue;
            }
            self.pointclouds.extend(PointCloudData::read(&id.data).map(|p| (data, p.upload(&gpu.device))));
            self.curves.extend(CurvesData::read(&id.data).map(|c| (data, c.upload(&gpu.device))));
            self.points.insert(data, id.clone());
        }
    }

    /// Extracts what a view with this shading and these overlays needs, once.
    pub fn ensure_view(
        &mut self,
        gpu: &Gpu,
        file: &BlendFile,
        scene: &DisplayScene,
        shading: &ViewShading,
        overlay: &OverlaySettings,
    ) -> Result<(), String> {
        let needs = |s: &ViewShading| (s.color_type, s.flag & shading_flag::SHADOW);
        let lines = LineNeeds::of(overlay);
        if let Some(v) = self.views.iter_mut().find(|v| needs(&v.shading) == needs(shading) && v.lines == lines) {
            v.used = true;
            return Ok(());
        }
        self.views.push(ViewNeeds { shading: shading.clone(), lines, used: true });
        if LineNeeds::of(&self.overlay) == lines
            && [&self.view_shading, &self.display.shading].into_iter().any(|s| needs(s) == needs(shading))
        {
            return Ok(());
        }
        self.ensure_shadings(gpu, file, scene)
    }

    /// Extracts what the views' shadings and the scene's need.
    fn ensure_shadings(&mut self, gpu: &Gpu, file: &BlendFile, scene: &DisplayScene) -> Result<(), String> {
        let mut shadings: Vec<_> = self.views.iter().map(|v| v.shading.clone()).collect();
        shadings.extend([self.display.shading.clone(), self.view_shading.clone()]);
        self.ensure(gpu, file, scene, &shadings.iter().collect::<Vec<_>>())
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
        let mut wanted = mesh_requests(scene, shadings);
        // Shapes of bones need not be in the view themselves.
        for mesh in self.objects.iter().filter_map(|o| o.overlay.armature.as_deref()).flat_map(|a| a.custom_meshes()) {
            if !wanted.iter().any(|(m, _)| *m == mesh) {
                wanted.push((mesh, MeshBatchRequest { materials: 1, ..MeshBatchRequest::default() }));
            }
        }
        let edited: HashSet<u32> = self.objects.iter().filter(|o| o.is_in_edit_mode()).filter_map(|o| o.data).collect();
        for (mesh, request) in &mut wanted {
            request.visible_only = edited.contains(mesh);
        }
        // Lines are added to meshes that are there already, so a mesh without some keeps its buffers.
        let missing: Vec<(u32, MeshBatchRequest)> = wanted
            .iter()
            .filter_map(|(m, r)| {
                let surface = |r: MeshBatchRequest| MeshBatchRequest { edge_detection: false, ..r };
                match self.meshes.get(m) {
                    Some(c) if c.request.covers(surface(*r)) => None,
                    Some(c) => Some((*m, c.request.union(*r))),
                    None => Some((*m, *r)),
                }
            })
            .collect();
        if !missing.is_empty() {
            let (caches, stats) =
                mesh_caches(&gpu.device, file, &scene.evaluated_meshes, &scene.evaluated_attributes, &missing)?;
            self.meshes.extend(caches);
            self.stats.read += stats.read;
            self.stats.extract += stats.extract;
            self.stats.upload += stats.upload;
            self.update = next_update();
        }
        self.read_bounds();
        let mut lines = vec![LineNeeds::of(&self.overlay)];
        lines.extend(self.views.iter().map(|v| v.lines));
        for (i, needs) in lines.iter().enumerate() {
            if !lines.iter().take(i).any(|before| before == needs) {
                add_overlay_requests(&mut wanted, &self.objects, *needs);
            }
        }
        wanted.retain(|(m, r)| self.meshes.get(m).is_some_and(|c| !c.request.covers(*r)));
        if !wanted.is_empty() {
            let (mut caches, requests): (Vec<_>, Vec<_>) =
                wanted.iter().filter_map(|(m, r)| Some((self.meshes.remove_entry(m)?, *r))).unzip();
            let stats = add_lines(&gpu.device, file, &scene.evaluated_meshes, &mut caches, &requests)?;
            self.meshes.extend(caches);
            self.stats.extract += stats.extract;
            self.stats.upload += stats.upload;
            self.update = next_update();
        }
        if shadings.iter().any(|s| s.color_type == ColorType::Texture) {
            self.load_textures(gpu, scene);
        }
        self.stats.meshes = self.meshes.len();
        self.stats.objects =
            self.objects.iter().filter(|o| o.data.is_some_and(|d| self.meshes.contains_key(&d))).count();
        self.stats.vertices = self.meshes.values().map(|m| m.vertices).sum();
        self.stats.triangles = self.meshes.values().map(|m| m.triangles).sum();
        Ok(())
    }

    /// Takes the objects of `scene` in place of those there, as the depsgraph evaluated them since. Only
    /// what it evaluated again is read, extracted and uploaded: an evaluated mesh that is still the same
    /// has the same key.
    pub fn set_objects(&mut self, gpu: &Gpu, file: &BlendFile, scene: &DisplayScene) -> Result<(), String> {
        let mut before: Vec<Option<ObjectRef>> = std::mem::take(&mut self.objects).into_iter().map(Some).collect();
        before.resize_with(scene.objects.len(), || None);
        let shown = &self.shown;
        self.objects = scene
            .objects
            .par_iter()
            .zip(before)
            .enumerate()
            .map(|(i, (o, before))| {
                let is_same = |(at, image): &(dna::Ptr, _)| scene.evaluated_id(*at) == Some(image);
                let same = |b: &ObjectRef| {
                    !b.overlay.shows_others && b.overlay.images.iter().all(is_same) && shown.get(i) == Some(o)
                };
                before.filter(same).unwrap_or_else(|| ObjectRef::read(file, scene, o))
            })
            .collect();
        self.shown = Arc::clone(&scene.objects);
        let is_evaluated = |key: u32| key & blenkernel::scene::EVALUATED_MESH_KEYS != 0;
        self.meshes.retain(|key, _| !is_evaluated(*key) || scene.evaluated_meshes.contains_key(key));
        self.set_cameras(scene);
        self.set_settings(scene);
        self.load_points(gpu, scene);
        self.update = next_update();
        // What no view was drawn with any more is not kept up.
        self.views.retain_mut(|v| std::mem::take(&mut v.used));
        self.ensure_shadings(gpu, file, scene)
    }

    /// What cameras show, and the world's colour, as the depsgraph evaluated them.
    fn set_cameras(&mut self, scene: &DisplayScene) {
        self.world_color = scene.world_color;
        self.camera_scene = read_camera_scene(scene).unwrap_or_default();
        self.camera = scene.camera.map(|(world, _)| world);
        let world_of = |ob| Some(scene.object_world(scene.evaluated_id(ob)?.block)?.0);
        let cam = scene.camera_eval();
        self.camera_dof = self.camera.zip(cam).map(|(world, cam)| CameraDof::read(cam, &world, &world_of));
        // The camera of the view may be another one than the scene's.
        let of_view = scene.objects.iter().find(|o| Some(o.object) == self.overlay.camera);
        let of_view = of_view.and_then(|o| o.ob_data.as_ref()?.data.own::<dna::Camera>());
        if let Some(cam) = of_view.or(cam.filter(|_| self.overlay.camera.is_some())) {
            self.overlay.camera_clip_end = Some(cam.clip_end);
        }
    }

    /// The size of each object's data.
    fn read_bounds(&mut self) {
        for ob in &mut self.objects {
            ob.bounds = ob.data.and_then(|d| match self.meshes.get(&d) {
                Some(m) => m.bounds,
                None => match self.pointclouds.get(&d) {
                    Some(p) => p.bounds,
                    None => self.curves.get(&d).and_then(|c| c.bounds),
                },
            });
        }
    }

    /// The images of all materials the objects use.
    fn load_textures(&mut self, gpu: &Gpu, scene: &DisplayScene) {
        let materials: HashSet<u32> =
            self.objects.iter().flat_map(|o| o.material_blocks.iter().flatten().copied()).collect();
        let wanted: Vec<_> = materials
            .into_iter()
            .filter_map(|m| {
                let (image, sampler) = active_image(scene, &scene.evaluated_ids.of_block(m)?.data)?;
                Some((m, image, sampler, scene.evaluated_id(image)?))
            })
            .collect();
        self.images.retain(|at, (image, _)| wanted.iter().any(|(_, i, _, now)| i == at && *now == image));
        let missing: HashMap<_, _> =
            wanted.iter().filter(|(_, i, ..)| !self.images.contains_key(i)).map(|(_, i, _, now)| (*i, *now)).collect();
        let read: Vec<_> =
            missing.into_par_iter().filter_map(|(i, id)| Some((i, id, MaterialImage::read(&id.data)?))).collect();
        self.images.extend(read.into_iter().map(|(i, id, m)| (i, (id.clone(), m.upload(&gpu.device, &gpu.queue)))));
        self.textures = wanted
            .iter()
            .filter_map(|(m, i, sampler, _)| {
                Some((*m, MaterialTexture { sampler: *sampler, ..self.images.get(i)?.1.clone() }))
            })
            .collect();
        self.update = next_update();
    }

    /// What the engines go through for a view with these overlays, or for a render.
    #[must_use]
    pub fn workbench(&self, overlay: Option<&OverlaySettings>) -> WorkbenchScene<'_> {
        let segments = if self.curves.is_empty() {
            0
        } else {
            let data = self.objects.iter().filter_map(|o| self.curves.get(&o.data?));
            data.fold(0, |n: u32, c| n.saturating_add(c.segments()))
        };
        WorkbenchScene {
            objects: &self.objects,
            meshes: &self.meshes,
            pointclouds: &self.pointclouds,
            curves: &self.curves,
            curve_shape: self.curve_shape.with_quads(segments, self.quad_lines_max),
            quad_lines_max: self.quad_lines_max,
            hide_edited_meshes: overlay.is_some_and(|o| {
                o.edit_flag & overlay_private::overlay_edit::RETOPOLOGY != 0
                    && o.v3d_flag2 & overlay_private::view_flag::HIDE_OVERLAYS == 0
            }),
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
    let read = draw_cache_extract::read_meshes_with(file, &scene.evaluated_meshes, &mesh_requests(scene, &[]));
    let t1 = std::time::Instant::now();
    let batches = draw_cache_extract::extract_meshes_with(file, &scene.evaluated_attributes, &read);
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
    /// All of a running view's shading; `None` takes what `shading` leaves out from the file's view.
    pub view_shading: Option<ViewShading>,
    /// A running view's overlays; `None` takes the file's view's, and finds out from the matrices where
    /// it was moved to.
    pub view_overlays: Option<OverlaySettings>,
    /// Grid and selection outline (the viewport); off for a render through the camera, which is
    /// drawn with the scene's display settings and all its samples.
    pub overlays: bool,
    /// Background, linear RGB.
    pub background: Option<[f32; 3]>,
}

impl FrameSettings {
    /// The theme's viewport background as linear RGB.
    #[must_use]
    pub fn theme_background() -> [f32; 3] {
        let back = editors::interface::theme_default::theme_default().space_view3d.back;
        let [r, g, b, _] = overlay::overlay_shader_shared::linear(back.map(|v| f32::from(v) / 255.0));
        [r, g, b]
    }
}

/// The view's shading as the frame has it; what `Shading` does not carry comes from the file's
/// view. Until there is EEVEE, its modes are drawn solid.
#[must_use]
pub fn merged_shading(base: &ViewShading, s: &Shading) -> ViewShading {
    ViewShading {
        shading_type: base.shading_type.min(draw_type::SOLID),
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
    overlays: Option<overlay::Instance>,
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
    theme: Theme,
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
            theme: Theme(editors::interface::theme_default::theme_default()),
            needs_redraw: false,
        }
    }

    /// Draws with another theme from now on.
    pub fn set_theme(&mut self, theme: Box<bTheme>) {
        self.theme = Theme(theme);
        self.views.clear();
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
            view_shading: (!is_render).then(|| match &frame.view_shading {
                Some(s) => ViewShading { shading_type: s.shading_type.min(draw_type::SOLID), ..s.clone() },
                None => merged_shading(&scene.view_shading, &frame.shading),
            }),
            display: scene.display.clone(),
            world_color: if is_render { frame.background } else { scene.world_color },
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
        let prefs = OverlayPreferences::of_pixelsize(self.pixelsize);
        let v = self.views.entry(key).or_insert_with(|| Viewport {
            workbench: Instance::new(ctx),
            textures: ViewportTextures::new(ctx, input.size),
            overlays: overlay::Instance::new(ctx, &self.theme, &prefs),
            age: 0,
        });
        v.age = 0;
        if v.textures.size != input.size {
            v.textures = ViewportTextures::new(ctx, input.size);
        }
        let color_overlay = if is_render {
            v.workbench.render_image(ctx, &input, &scene.workbench(None), &v.textures);
            self.needs_redraw = false;
            None
        } else {
            let settings = frame.view_overlays.clone().unwrap_or_else(|| OverlaySettings {
                background_type: frame.shading.background_type,
                background_color: frame.shading.background_color,
                clip_end: frame.clip_end,
                ..scene.overlay.for_view(&frame.viewmat, &frame.winmat, input.size, scene.camera.as_ref())
            });
            let shown = scene.workbench(Some(&settings));
            self.needs_redraw = v.workbench.draw_viewport(ctx, &input, &shown, &v.textures);
            v.overlays.as_mut().and_then(|o| {
                let overlays = OverlayInput {
                    settings,
                    prefs,
                    viewmat: frame.viewmat,
                    winmat: frame.winmat,
                    size: input.size,
                    world_color: scene.world_color,
                    camera_scene: scene.camera_scene,
                    is_viewport_image_render: false,
                    draw_background: true,
                    mode_transfer: Vec::new(),
                    scene_update: scene.update,
                };
                o.draw(ctx, &overlays, &shown, &v.textures);
                o.color_overlay().cloned()
            })
        };
        overlay::draw_output(ctx, &v.textures, color_overlay.as_ref(), output, self.output_format);
        ctx.textures.reset();
        let index = ctx.flush();
        self.views.retain(|_, v| {
            v.age += 1;
            v.age <= VIEWPORT_KEEP
        });
        index
    }

    /// The words over a view's last frame (names of objects and bones), in pixels from its lower left
    /// corner: the interface draws them, as it has the fonts.
    #[must_use]
    pub fn view_text(&self, key: u64) -> Vec<PlacedText> {
        self.views.get(&key).and_then(|v| v.overlays.as_ref()).map(overlay::Instance::text).unwrap_or_default()
    }

    /// Draws a render of the scene and reads its scene linear colours back, bottom row first. For
    /// tests and tools that compare pictures without a display transform.
    pub fn render_linear(&mut self, scene: &GpuScene, input: &DrawInput) -> Result<Vec<[f32; 4]>, String> {
        let ctx = &mut self.ctx;
        let textures = ViewportTextures::new(ctx, input.size);
        Instance::new(ctx).render_image(ctx, input, &scene.workbench(None), &textures);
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
        while engine.draw_viewport(ctx, input, &scene.workbench(Some(&scene.overlay)), &textures) {
            ctx.flush();
        }
        read_rgba16f(ctx, &textures.color)
    }

    /// As [`Renderer::viewport_linear`], with the overlays over it: display values, the top row
    /// first.
    pub fn viewport_display(
        &mut self,
        scene: &GpuScene,
        input: &DrawInput,
        overlays: &OverlayInput,
    ) -> Result<Vec<[f32; 4]>, String> {
        let mut overlay_engine =
            overlay::Instance::new(&self.ctx, &self.theme, &overlays.prefs).ok_or("no shapes for the overlays")?;
        let ctx = &mut self.ctx;
        let textures = ViewportTextures::new(ctx, input.size);
        let mut engine = Instance::new(ctx);
        let shown = scene.workbench(Some(&overlays.settings));
        while engine.draw_viewport(ctx, input, &shown, &textures) {
            ctx.flush();
        }
        overlay_engine.draw(ctx, overlays, &shown, &textures);
        let usage = gpu::texture::USAGE_GENERAL;
        let format = wgpu::TextureFormat::Rgba16Float;
        let output = gpu::Texture::new_2d(&ctx.device, "display", format, input.size, usage, 1);
        overlay::draw_output(ctx, &textures, overlay_engine.color_overlay(), &output.view, format);
        read_rgba16f(ctx, &output)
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
