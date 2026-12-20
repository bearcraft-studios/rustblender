// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_engine.cc (v5.3.1): goes through the
// objects, gives each to the passes that draw it, and runs the passes.
//
// Where this differs: the original records all passes again for every redraw. Here they are kept
// and drawn again until the scene or the shading changes (`SyncKey`), so moving the view costs the
// CPU next to nothing per object.

use super::workbench_effect_antialiasing::{AntiAliasingPass, draw_outline};
use super::workbench_effect_dof::DofPass;
use super::workbench_materials::{MaterialTexture, get_material};
use super::workbench_mesh_passes::{MeshPass, OpaquePass, Targets, TransparentDepthPass, TransparentPass};
use super::workbench_resources::SceneResources;
use super::workbench_shader_cache as shaders;
use super::workbench_shadow::ShadowPass;
use super::workbench_state::{ColorType, DrawInput, ObjectState, SceneState, ViewShading};
use crate::intern::draw_cache_extract::MeshBatchCache;
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_curves::{CurveShape, CurvesEvalCache};
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_manager::Manager;
use crate::intern::draw_pointcloud::PointCloudBatchCache;
use crate::intern::draw_view::View;
use gpu::texture::{USAGE_ATTACHMENT, USAGE_GENERAL, USAGE_SHADER_READ};
use gpu::{Batch, Context, FrameBuffer, Texture};
use std::collections::HashMap;

/// What there is to draw.
#[derive(Debug, Clone, Copy)]
pub struct WorkbenchScene<'a> {
    pub objects: &'a [ObjectRef],
    /// By mesh block.
    pub meshes: &'a HashMap<u32, MeshBatchCache>,
    /// By point cloud block.
    pub pointclouds: &'a HashMap<u32, PointCloudBatchCache>,
    /// By curves block, and what the scene draws them as.
    pub curves: &'a HashMap<u32, CurvesEvalCache>,
    pub curve_shape: CurveShape,
    /// Lines of wires up to which they are drawn as quads (see `draw_lines`).
    pub quad_lines_max: u32,
    /// Meshes in edit mode have no surface: the "retopology" overlay shows their faces instead.
    pub hide_edited_meshes: bool,
    /// Images by material block.
    pub textures: &'a HashMap<u32, MaterialTexture>,
}

/// The textures of a view that all engines draw into (`DefaultTextureList`).
#[derive(Debug, Clone)]
pub struct ViewportTextures {
    pub size: (u32, u32),
    /// Scene linear, premultiplied.
    pub color: Texture,
    pub depth: Texture,
    /// Depth of "in front" objects only.
    pub depth_in_front: Texture,
}

impl ViewportTextures {
    #[must_use]
    pub fn new(ctx: &Context, size: (u32, u32)) -> Self {
        let make = |label, format| Texture::new_2d(&ctx.device, label, format, size, USAGE_GENERAL, 1);
        let color = make("txl.color", wgpu::TextureFormat::Rgba16Float);
        let depth = make("txl.depth", ctx.caps.depth_stencil);
        let depth_in_front = make("txl.depth_in_front", ctx.caps.depth_stencil);
        Self { size: color.size, color, depth, depth_in_front }
    }
}

/// Everything the recorded passes depend on besides the view's matrices.
#[derive(Debug, Clone, PartialEq)]
struct SyncKey {
    scene_update: u64,
    shading: ViewShading,
    clip: bool,
    is_scene_render: bool,
    curve_shape: CurveShape,
    hide_edited_meshes: bool,
}

/// `workbench::Instance`.
#[derive(Debug)]
pub struct Instance {
    view: View,
    /// The view without the jitter of anti-aliasing (`View::default_get`).
    default_view: View,
    pub manager: Manager,
    pub state: SceneState,
    resources: SceneResources,
    opaque_ps: OpaquePass,
    transparent_ps: TransparentPass,
    transparent_depth_ps: TransparentDepthPass,
    shadow_ps: ShadowPass,
    dof_ps: DofPass,
    anti_aliasing_ps: AntiAliasingPass,
    synced: Option<SyncKey>,
    /// Keep the object ids of the first sample, for overlays that read them.
    pub keep_object_id: bool,
    kept_object_id: Option<Texture>,
    /// How often the objects were gone through, for tests.
    pub sync_count: u64,
}

impl Instance {
    #[must_use]
    pub fn new(ctx: &Context) -> Self {
        Self {
            view: View::new(&ctx.device, "DefaultView", 1),
            default_view: View::new(&ctx.device, "DefaultView unjittered", 1),
            manager: Manager::new(),
            state: SceneState::default(),
            resources: SceneResources::new(ctx),
            opaque_ps: OpaquePass::default(),
            transparent_ps: TransparentPass::default(),
            transparent_depth_ps: TransparentDepthPass::default(),
            shadow_ps: ShadowPass::new(&ctx.device),
            dof_ps: DofPass::new(&ctx.device),
            anti_aliasing_ps: AntiAliasingPass::new(ctx),
            synced: None,
            keep_object_id: false,
            kept_object_id: None,
            sync_count: 0,
        }
    }

    /// Compiles what an ordinary first frame needs, on all threads.
    pub fn warm(ctx: &Context) {
        use super::workbench_shader_shared::{GeometryType, LightingType, PipelineType, ShaderType};
        let studio = LightingType::Studio;
        ctx.shaders.warm(vec![
            crate::intern::draw_command::command_generate_info(),
            crate::intern::draw_manager::visibility_info(),
            crate::intern::draw_manager::resource_finalize_info(),
            shaders::prepass(&ctx.caps, GeometryType::Mesh, PipelineType::Opaque, studio, ShaderType::Material, false),
            shaders::resolve(studio, false, false, false),
            shaders::resolve(studio, false, true, false),
            shaders::outline(),
            shaders::taa_accumulation(),
            shaders::smaa_edge_detect(),
            shaders::smaa_aa_weight(),
            shaders::smaa_resolve(),
        ]);
    }

    /// `Instance::init`, and the settings of the current sample.
    fn init(&mut self, ctx: &Context, input: &DrawInput) {
        self.default_view.sync(&input.viewmat, &input.winmat, 0);
        self.state.init(input);
        self.init_sample(ctx, input);
    }

    fn init_sample(&mut self, ctx: &Context, input: &DrawInput) {
        let planes = self.default_view.frustum().planes;
        self.shadow_ps.init(ctx, &self.state, input, &planes, &mut self.resources.world_buf);
        self.resources.init(ctx, &self.state, input);
        self.dof_ps.init(ctx, &self.state, input.camera.as_ref());
    }

    /// Records all passes anew, unless they still are what they have to be.
    fn sync(&mut self, ctx: &mut Context, input: &DrawInput, scene: &WorkbenchScene<'_>) {
        let key = SyncKey {
            scene_update: input.scene_update,
            shading: self.state.shading.clone(),
            clip: !self.state.clip_planes.is_empty(),
            is_scene_render: input.is_scene_render,
            curve_shape: scene.curve_shape,
            hide_edited_meshes: scene.hide_edited_meshes,
        };
        if self.synced.as_ref() == Some(&key) {
            return;
        }
        let started = std::time::Instant::now();
        self.sync_count += 1;
        self.manager.begin_sync();
        self.resources.material_buf.clear();
        self.opaque_ps.sync(&self.state);
        self.transparent_ps.sync(&self.state);
        self.transparent_depth_ps.sync(&self.state);
        self.shadow_ps.sync(ctx);
        for ob in scene.objects {
            self.object_sync(ctx, ob, scene, input.is_scene_render);
        }
        self.resources.material_buf.push_update(&ctx.device, &ctx.queue);
        self.manager.end_sync(ctx);
        self.synced = Some(key);
        log::debug!("workbench: {} objects recorded in {:?}", scene.objects.len(), started.elapsed());
    }

    /// `object_sync`: meshes, point clouds and curves. Volumes, hair and sculpt meshes follow with
    /// their data.
    fn object_sync(&mut self, ctx: &mut Context, ob: &ObjectRef, scene: &WorkbenchScene<'_>, is_scene_render: bool) {
        if !(ob.dt >= draw_type::SOLID || is_scene_render) {
            return;
        }
        // `DRW_object_is_renderable`
        if scene.hide_edited_meshes && !is_scene_render && ob.is_mesh() && ob.is_in_edit_mode() {
            return;
        }
        let Some(data) = ob.data else { return };
        if let Some(mesh) = scene.meshes.get(&data) {
            self.mesh_sync(ctx, ob, mesh, scene);
        } else if let Some(points) = scene.pointclouds.get(&data) {
            self.pointcloud_sync(ctx, ob, points);
        } else if let Some(curves) = scene.curves.get(&data) {
            curves.ensure_evaluated(ctx);
            self.curves_sync(ctx, ob, curves, scene.curve_shape);
        }
    }

    fn mesh_sync(&mut self, ctx: &Context, ob: &ObjectRef, mesh: &MeshBatchCache, scene: &WorkbenchScene<'_>) {
        let object_state = ObjectState::new(&self.state, ob, mesh.has_color, mesh.has_uv);
        let handle = self.manager.unique_handle(ob);
        let mut has_transparent_material = false;
        if object_state.use_per_material_batches {
            for (slot, batch) in mesh.surface_per_mat.iter().enumerate() {
                let Some(batch) = batch else { continue };
                let texture = (object_state.color_type == ColorType::Texture)
                    .then(|| ob.material_blocks.get(slot).copied().flatten().and_then(|m| scene.textures.get(&m)))
                    .flatten();
                has_transparent_material |= self.draw_mesh(ctx, ob, object_state, slot, batch, texture, handle);
            }
        } else if let Some(batch) = &mesh.surface {
            has_transparent_material |= self.draw_mesh(ctx, ob, object_state, 0, batch, None, handle);
        }
        if object_state.draw_shadow {
            self.shadow_ps.object_sync(&self.state, mesh, handle, has_transparent_material);
        }
    }

    fn pointcloud_sync(&mut self, ctx: &Context, ob: &ObjectRef, points: &PointCloudBatchCache) {
        let Some(batch) = &points.surface else { return };
        let handle = self.manager.unique_handle(ob);
        let object_state = ObjectState::new(&self.state, ob, false, false);
        let (index, transparent) = self.add_material(ob, object_state, 0);
        for pass in self.passes_of(ob, transparent).into_iter().flatten() {
            pass.draw_points(ctx, batch, handle, index);
        }
    }

    fn curves_sync(&mut self, ctx: &Context, ob: &ObjectRef, curves: &CurvesEvalCache, shape: CurveShape) {
        let Some(batch) = curves.batch(shape) else { return };
        let handle = self.manager.unique_handle(ob);
        let object_state = ObjectState::new(&self.state, ob, false, false);
        let (index, transparent) = self.add_material(ob, object_state, 0);
        for pass in self.passes_of(ob, transparent).into_iter().flatten() {
            pass.draw_curves(ctx, shape, batch, handle, index);
        }
    }

    /// Adds the material of a slot: its number, and whether it is see-through.
    fn add_material(&mut self, ob: &ObjectRef, object_state: ObjectState, slot: usize) -> (u32, bool) {
        let (single, attribute) = (self.state.material_override, self.state.material_attribute_color);
        let material = get_material(ob, object_state.color_type, slot, single, attribute);
        (self.resources.material_buf.append(material), material.is_transparent())
    }

    /// `draw_to_mesh_pass`: the passes a surface goes to.
    fn passes_of(&mut self, ob: &ObjectRef, is_transparent: bool) -> [Option<&mut MeshPass>; 2] {
        let (transparent, depth) = (&mut self.transparent_ps, &mut self.transparent_depth_ps);
        match (self.state.xray_mode || is_transparent, ob.is_in_front()) {
            (true, true) => [Some(&mut transparent.accumulation_in_front_ps), Some(&mut depth.in_front_ps)],
            (true, false) => [Some(&mut transparent.accumulation_ps), Some(&mut depth.main_ps)],
            (false, true) => [Some(&mut self.opaque_ps.gbuffer_in_front_ps), None],
            (false, false) => [Some(&mut self.opaque_ps.gbuffer_ps), None],
        }
    }

    /// `draw_mesh`. Whether the material is see-through.
    fn draw_mesh(
        &mut self,
        ctx: &Context,
        ob: &ObjectRef,
        object_state: ObjectState,
        slot: usize,
        batch: &Batch,
        texture: Option<&MaterialTexture>,
        handle: ResourceHandle,
    ) -> bool {
        let (index, transparent) = self.add_material(ob, object_state, slot);
        for pass in self.passes_of(ob, transparent).into_iter().flatten() {
            pass.draw(ctx, batch, texture, handle, index);
        }
        transparent
    }

    /// Draws one sample into the view's textures.
    fn draw(&mut self, ctx: &mut Context, input: &DrawInput, vt: &ViewportTextures) {
        let state = &self.state;
        let in_front_opaque = !self.opaque_ps.gbuffer_in_front_ps.is_empty();
        let needs_depth_in_front =
            !self.transparent_ps.accumulation_in_front_ps.is_empty() || (in_front_opaque && state.sample == 0);
        if !needs_depth_in_front || !in_front_opaque {
            let fb = FrameBuffer::new("Clear In Front", vt.size).depth(&vt.depth_in_front);
            ctx.render_pass(&fb.clear_depth_stencil(Some(1.0), Some(0)), |_| {});
        }
        let mut targets = Targets {
            size: vt.size,
            color: &vt.color,
            depth: &vt.depth,
            depth_in_front: &vt.depth_in_front,
            object_id: None,
        };
        if state.render_finished {
            // Only the finished picture again.
            self.anti_aliasing_ps.draw(ctx, state, &targets, needs_depth_in_front, input.is_scene_render);
            return;
        }
        self.anti_aliasing_ps.setup_view(&mut self.view, state, &input.viewmat, &input.winmat);

        // All draw commands first, so the drawing is not interrupted by them.
        let (manager, view, res) = (&self.manager, &mut self.view, &self.resources);
        for pass in [
            &mut self.opaque_ps.gbuffer_in_front_ps,
            &mut self.opaque_ps.gbuffer_ps,
            &mut self.transparent_ps.accumulation_ps,
            &mut self.transparent_ps.accumulation_in_front_ps,
            &mut self.transparent_depth_ps.main_ps,
            &mut self.transparent_depth_ps.in_front_ps,
        ] {
            pass.prepare(ctx, manager, view);
        }

        let device = ctx.device.clone();
        // The first sample is the one without jitter.
        let keep = self.keep_object_id && state.sample == 0;
        if keep && let Some(old) = self.kept_object_id.take() {
            ctx.textures.release(old);
        }
        let object_id = (state.draw_object_id || keep).then(|| {
            let usage = USAGE_SHADER_READ | USAGE_ATTACHMENT;
            ctx.textures.acquire_2d(&device, "wb_object_id_tx", vt.size, wgpu::TextureFormat::R16Uint, usage)
        });
        targets.object_id = object_id.as_ref();
        let clear = FrameBuffer::new("Clear Main", vt.size)
            .depth(&vt.depth)
            .color(&vt.color)
            .color_opt(object_id.as_ref())
            .clear_color(0, state.background_color.map(f64::from))
            .clear_color(1, [0.0; 4])
            .clear_depth_stencil(Some(1.0), Some(0));
        ctx.render_pass(&clear, |_| {});

        let shadow = state.draw_shadows.then_some(&mut self.shadow_ps);
        self.opaque_ps.draw(ctx, manager, view, res, state, &targets, shadow);
        self.transparent_ps.draw(ctx, manager, view, res, &targets);
        self.transparent_depth_ps.draw(ctx, manager, view, res, &targets);
        if state.draw_outline {
            draw_outline(ctx, res, &targets);
        }
        if state.draw_dof {
            self.dof_ps.draw(ctx, view, res, &targets);
        }
        self.anti_aliasing_ps.draw(ctx, state, &targets, needs_depth_in_front, input.is_scene_render);
        if keep {
            self.kept_object_id = object_id;
        } else if let Some(id) = object_id {
            ctx.textures.release(id);
        }
        ctx.unbind_all();
    }

    /// Draws a view: one sample more than last time while nothing changes. Whether more samples
    /// would make it better (the view wants another redraw). Nothing is submitted yet.
    pub fn draw_viewport(
        &mut self,
        ctx: &mut Context,
        input: &DrawInput,
        scene: &WorkbenchScene<'_>,
        vt: &ViewportTextures,
    ) -> bool {
        self.init(ctx, input);
        if !self.state.render_finished {
            self.sync(ctx, input, scene);
        }
        self.draw(ctx, input, vt);
        self.state.sample + 1 < self.state.samples_len
    }

    /// Draws all samples of a render (`draw_image_render`), submitting each.
    pub fn render_image(
        &mut self,
        ctx: &mut Context,
        input: &DrawInput,
        scene: &WorkbenchScene<'_>,
        vt: &ViewportTextures,
    ) {
        self.init(ctx, input);
        self.state.sample = 0;
        self.state.render_finished = false;
        self.init_sample(ctx, input);
        self.sync(ctx, input, scene);
        for i in 0..self.state.samples_len {
            if i != 0 {
                self.state.sample = i;
                self.init_sample(ctx, input);
            }
            self.draw(ctx, input, vt);
            ctx.flush();
        }
    }

    /// The object ids of the last frame's surfaces, when `keep_object_id` is set: a resource's
    /// index and 1.
    #[must_use]
    pub fn object_id(&self) -> Option<&Texture> {
        self.kept_object_id.as_ref()
    }

    /// The objects and the view of the last frame without jitter, for what is drawn on top.
    pub fn manager_and_view(&mut self) -> (&Manager, &mut View) {
        (&self.manager, &mut self.default_view)
    }

    /// The opaque surfaces' pass and the view they were drawn with, for tests.
    pub fn debug_gbuffer(&mut self) -> (&Manager, &mut MeshPass, &mut View) {
        (&self.manager, &mut self.opaque_ps.gbuffer_ps, &mut self.view)
    }
}
