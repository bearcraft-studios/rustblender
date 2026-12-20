// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_instance.cc and overlay_instance.hh (v5.3.1).

//! The overlay engine: goes through the objects once for all overlays, and draws them in the
//! original's order into pictures of its own, which are merged with the view's in the end.
//!
//! Not here yet: what is shown in sculpt and paint modes, metaballs,
//! curves, Grease Pencil, particles, fluids, motion paths, attribute values and picking.

use super::overlay_antialiasing::AntiAliasing;
use super::overlay_armature::Armatures;
use super::overlay_axes::Axes;
use super::overlay_background::Background;
use super::overlay_bounds::Bounds;
use super::overlay_camera::{CameraScene, Cameras};
use super::overlay_cursor::Cursor;
use super::overlay_empty::{Empties, polygon_offset};
use super::overlay_facing::Facing;
use super::overlay_fade::Fade;
use super::overlay_force_field::ForceFields;
use super::overlay_grid::Grid;
use super::overlay_lattice::Lattices;
use super::overlay_light::Lights;
use super::overlay_lightprobe::LightProbes;
use super::overlay_mesh::Meshes;
use super::overlay_mode_transfer::{ModeTransfer, factor};
use super::overlay_name::{bone_names, object_name};
use super::overlay_object::OverlayData;
use super::overlay_origin::Origins;
use super::overlay_outline::Outline;
use super::overlay_pointcloud::PointClouds;
use super::overlay_private::{FrameTextures, OverlaySettings, Resources, State, ob_kind, overlay_flag};
use super::overlay_relation::Relations;
use super::overlay_shader_shared::OverlayPreferences;
use super::overlay_speaker::Speakers;
use super::overlay_wireframe::Wireframe;
use super::overlay_xray_fade::XrayFade;
use crate::engines::workbench::{ViewportTextures, WorkbenchScene};
use crate::intern::draw_context::{ObjectRef, draw_type, object_mode};
use crate::intern::draw_curves::CurveShape;
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_manager::Manager;
use crate::intern::draw_manager_text::{PlacedText, TextStore};
use crate::intern::draw_pass::Pass;
use crate::intern::draw_view::View;
use blenlib::Float4x4;
use dna::bTheme;
use gpu::{Batch, Context, Texture};

/// `OverlayLayer`: what is drawn once for ordinary objects and once for those in front.
#[derive(Debug, Default)]
struct OverlayLayer {
    armatures: Armatures,
    axes: Axes,
    bounds: Bounds,
    cameras: Cameras,
    empties: Empties,
    facing: Facing,
    fade: Fade,
    force_fields: ForceFields,
    lattices: Lattices,
    mode_transfer: ModeTransfer,
    pointclouds: PointClouds,
    lights: Lights,
    meshes: Meshes,
    light_probes: LightProbes,
    relations: Relations,
    speakers: Speakers,
    wireframe: Wireframe,
}

/// What a view's overlays are drawn from, besides the objects.
#[derive(Debug, Clone)]
pub struct OverlayInput {
    pub settings: OverlaySettings,
    pub prefs: OverlayPreferences,
    pub viewmat: Float4x4,
    pub winmat: Float4x4,
    pub size: (u32, u32),
    /// The world's colour, for views that show it behind everything.
    pub world_color: Option<[f32; 3]>,
    pub camera_scene: CameraScene,
    /// Set for a picture made from a view (`GPUOffScreen.draw_view3d`), which leaves out the
    /// cursor and the camera's border.
    pub is_viewport_image_render: bool,
    /// Off to leave what nothing covers transparent.
    pub draw_background: bool,
    /// The objects a mode was just handed over to, by name with the "OB", and how strong their flash
    /// is: from 1 down to 0 (`mode_transfer_overlay_current_state`).
    pub mode_transfer: Vec<(String, f32)>,
    /// Changes whenever the scene does.
    pub scene_update: u64,
}

/// What the recorded objects depend on.
#[derive(Debug, Clone, PartialEq)]
struct SyncKey {
    scene_update: u64,
    /// The settings without what only moves the view.
    settings: OverlaySettings,
    prefs: OverlayPreferences,
    is_persp: bool,
    is_viewport_image_render: bool,
    camera_scene: CameraScene,
    curve_shape: CurveShape,
    mode_transfer: Vec<(String, f32)>,
    /// The view, where something in the scene is sorted by it.
    viewmat: Option<Float4x4>,
}

#[derive(Debug)]
pub struct Instance {
    resources: Resources,
    manager: Manager,
    view: View,
    regular: OverlayLayer,
    infront: OverlayLayer,
    outline: Outline,
    origins: Origins,
    grid: Grid,
    xray_fade: XrayFade,
    background: Background,
    anti_aliasing: AntiAliasing,
    cursor: Cursor,
    /// Names, for the interface to draw.
    text: TextStore,
    /// The last frame's view: its matrices and size.
    last_view: (Float4x4, Float4x4, (u32, u32)),
    synced: Option<SyncKey>,
    /// How often the objects were gone through, for tests.
    pub sync_count: u64,
}

/// The triangles of an object's surface.
fn surface<'s>(ob: &ObjectRef, scene: &WorkbenchScene<'s>) -> Option<&'s Batch> {
    scene.meshes.get(&ob.data?)?.surface.as_ref()
}

/// How many lines the wires of a view have.
fn wire_lines(scene: &WorkbenchScene<'_>, show_wire: bool) -> u32 {
    let lines = |ob: &ObjectRef| {
        let mesh = scene.meshes.get(&ob.data?)?;
        let wires = mesh.wires.as_ref().filter(|_| Wireframe::show_surface_wire(show_wire, ob));
        Some([wires, mesh.loose_edges.as_ref()].into_iter().flatten().map(|b| b.len / 2).sum::<u32>())
    };
    scene.objects.iter().filter_map(lines).fold(0, u32::saturating_add)
}

impl Instance {
    /// `None` when the shapes cannot be made, which no device refuses.
    #[must_use]
    pub fn new(ctx: &Context, theme: &bTheme, prefs: &OverlayPreferences) -> Option<Self> {
        Some(Self {
            resources: Resources::new(&ctx.device, &ctx.queue, theme, prefs)?,
            manager: Manager::new(),
            view: View::new(&ctx.device, "Overlay view", 1),
            regular: OverlayLayer::default(),
            infront: OverlayLayer::default(),
            outline: Outline::default(),
            origins: Origins::default(),
            grid: Grid::default(),
            xray_fade: XrayFade::default(),
            background: Background::default(),
            anti_aliasing: AntiAliasing::default(),
            cursor: Cursor::default(),
            text: TextStore::default(),
            last_view: (Float4x4::IDENTITY, Float4x4::IDENTITY, (1, 1)),
            synced: None,
            sync_count: 0,
        })
    }

    /// `Instance::init`
    fn state(input: &OverlayInput, scene: &WorkbenchScene<'_>) -> State {
        let mut state =
            State::new(&input.settings, &input.prefs, &input.viewmat, &input.winmat, input.size, input.world_color);
        state.is_viewport_image_render = input.is_viewport_image_render;
        state.draw_background = input.draw_background;
        state.active_object = scene.objects.iter().find(|o| o.is_active).map(|o| (o.object, o.mode));
        state.is_paint_mode = state.active_object.is_some_and(|(_, mode)| mode & object_mode::ALL_PAINT != 0);
        state
    }

    /// Records the overlays of all objects anew, unless they still are what they have to be.
    fn sync(
        &mut self,
        ctx: &mut Context,
        input: &OverlayInput,
        scene: &WorkbenchScene<'_>,
        tx: &FrameTextures,
        state: &State,
    ) {
        let sorted_by_view = scene.objects.iter().any(|o| matches!(o.overlay.data, OverlayData::EmptyImage(_)));
        let key = SyncKey {
            scene_update: input.scene_update,
            settings: OverlaySettings {
                dist: 0.0,
                view: 0,
                cursor_location: [0.0; 3],
                cursor_rotation: [0.0; 4],
                ..state.settings.clone()
            },
            prefs: state.prefs,
            is_persp: state.is_persp,
            is_viewport_image_render: state.is_viewport_image_render,
            camera_scene: input.camera_scene,
            curve_shape: scene.curve_shape,
            mode_transfer: input.mode_transfer.clone(),
            viewmat: sorted_by_view.then_some(input.viewmat),
        };
        if self.synced.as_ref() == Some(&key) {
            return;
        }
        let started = std::time::Instant::now();
        self.sync_count += 1;
        if self.synced.as_ref().is_none_or(|k| k.scene_update != key.scene_update) {
            self.regular.empties.forget_images();
            self.infront.empties.forget_images();
            self.regular.cameras.forget_images();
            self.infront.cameras.forget_images();
        }
        let res = &self.resources;
        self.manager.begin_sync();
        self.origins.begin_sync(state);
        self.text.clear();
        self.outline.begin_sync(ctx, res, state, scene.curve_shape);
        let lines = wire_lines(scene, state.is_wireframe_mode || state.has(overlay_flag::WIREFRAMES));
        let native_lines = lines > scene.quad_lines_max;
        for layer in [&mut self.regular, &mut self.infront] {
            layer.begin_sync(ctx, res, tx, state, native_lines);
            layer.mode_transfer.begin_sync(ctx, res, state, !input.mode_transfer.is_empty());
        }
        for ob in scene.objects {
            self.object_sync(ctx, ob, scene, state, input);
        }
        let res = &self.resources;
        for layer in [&mut self.regular, &mut self.infront] {
            layer.end_sync(ctx, res, state);
        }
        self.origins.end_sync(ctx, res, state);
        self.manager.end_sync(ctx);
        self.synced = Some(key);
        log::debug!("overlays: {} objects recorded in {:?}", scene.objects.len(), started.elapsed());
    }

    /// `object_sync`, for objects that are not being edited.
    fn object_sync(
        &mut self,
        ctx: &mut Context,
        ob: &ObjectRef,
        scene: &WorkbenchScene<'_>,
        state: &State,
        input: &OverlayInput,
    ) {
        let res = &self.resources;
        let in_front = ob.is_in_front();
        let layer = if in_front { &mut self.infront } else { &mut self.regular };
        // An object has one resource, made when the first overlay asks for it.
        let mut resource: Option<ResourceHandle> = None;
        let manager = &mut self.manager;
        let mut handle = || *resource.get_or_insert_with(|| manager.unique_handle(ob));

        let in_paint_mode = ob.is_active && ob.mode & object_mode::ALL_PAINT != 0;
        let in_edit_paint_mode = ob.is_in_edit_mode() || in_paint_mode;
        let mesh = ob.data.and_then(|d| scene.meshes.get(&d));
        let points = ob.data.and_then(|d| scene.pointclouds.get(&d));
        let curves = ob.data.and_then(|d| scene.curves.get(&d));
        if state.is_wireframe_mode || !state.hide_overlays {
            if let Some(mesh) = mesh {
                layer.wireframe.mesh_sync(ob, mesh, &mut handle, in_edit_paint_mode, state);
            } else if let Some(points) = points {
                layer.wireframe.pointcloud_sync(ob, points, &mut handle);
            }
        }
        if state.hide_overlays {
            return;
        }
        if ob.is_in_edit_mode()
            && let Some(edit) = mesh.and_then(|m| m.edit.as_ref())
        {
            layer.meshes.edit_object_sync(ctx, edit, ob.overlay.has_edit_cage, handle());
        }
        if let Some(points) = points.filter(|_| ob.is_in_edit_mode()) {
            layer.pointclouds.edit_object_sync(points, handle());
        }
        match ob.ob_type {
            ob_kind::EMPTY => layer.empties.object_sync(ctx, ob, res, state),
            ob_kind::CAMERA => layer.cameras.object_sync(ctx, ob, res, state, &input.camera_scene),
            ob_kind::LAMP => layer.lights.object_sync(ob, res, state),
            ob_kind::LIGHTPROBE => layer.light_probes.object_sync(ob, res),
            ob_kind::LATTICE => layer.lattices.object_sync(ob, res),
            ob_kind::SPEAKER => layer.speakers.object_sync(ob, res),
            ob_kind::ARMATURE => layer.armatures.object_sync(ob, res, state, scene),
            _ => {}
        }
        object_name(&mut self.text, ob, res, state);
        if let Some(armature) = &ob.overlay.armature {
            let is_object_mode = ob.mode & (object_mode::POSE | object_mode::EDIT) == 0;
            bone_names(&mut self.text, ob, armature, is_object_mode, res, state);
        }
        layer.bounds.object_sync(ob, res, state);
        let is_hidden = scene.hide_edited_meshes && ob.is_in_edit_mode();
        if let Some(surface) = surface(ob, scene).filter(|_| !is_hidden) {
            if layer.facing.wants(ob) {
                layer.facing.object_sync(surface, handle());
            }
            if let Some(factor) = factor(&input.mode_transfer, ob) {
                layer.mode_transfer.object_sync(ob, surface, factor, handle());
            }
            if layer.fade.wants(ob, state) {
                layer.fade.object_sync(surface, handle());
            }
        }
        layer.force_fields.object_sync(ob, res);
        layer.relations.object_sync(ob, res);
        layer.axes.object_sync(ob, res);
        self.origins.object_sync(ob, res, state);
        if self.outline.wants(ob) && !in_edit_paint_mode {
            if let Some(mesh) = mesh {
                self.outline.mesh_sync(ob, mesh, handle(), state);
            } else if let Some(points) = points {
                self.outline.pointcloud_sync(points, handle(), state);
            } else if let Some(curves) = curves {
                curves.ensure_evaluated(ctx);
                self.outline.curves_sync(curves, handle());
            }
        }
    }

    /// `Instance::draw_v3d`: draws the overlays over the engines' picture in `vt`. What they are is
    /// in [`Instance::color_overlay`] then.
    pub fn draw(&mut self, ctx: &mut Context, input: &OverlayInput, scene: &WorkbenchScene<'_>, vt: &ViewportTextures) {
        self.last_view = (input.viewmat, input.winmat, input.size);
        let state = Self::state(input, scene);
        self.resources.update(ctx, &state);
        let tx = self.resources.acquire(ctx, vt, &state);
        self.view.sync(&input.viewmat, &input.winmat, 0);
        self.sync(ctx, input, scene, &tx, &state);

        let res = &self.resources;
        self.grid.begin_sync(ctx, res, &state);
        self.xray_fade.begin_sync(ctx, res, &tx, &state);
        self.background.begin_sync(ctx, res, &tx, &state);
        self.anti_aliasing.begin_sync(ctx, res, &tx, &state);
        self.cursor.begin_sync(ctx, res, &state);

        let (manager, view) = (&self.manager, &mut self.view);
        let (regular, infront) = (&mut self.regular, &mut self.infront);
        let transparent = [0.0; 4];
        let clear = tx.overlay_line_fb().clear_color(0, transparent).clear_color(1, transparent);
        // With X-ray the overlays have a depth of their own, still empty.
        let clear = if state.xray_enabled { clear.clear_depth_stencil(Some(1.0), None) } else { clear };
        ctx.render_pass(&clear, |_| {});
        let mut below = [&mut regular.cameras.background_scene_ps, &mut infront.cameras.background_scene_ps];
        manager.submit_all(ctx, &mut below, view, &tx.render_fb());
        manager.submit(ctx, &mut regular.empties.images_ps, view, &tx.overlay_fb());
        if state.xray_enabled || state.settings.shading_type > draw_type::SOLID {
            let fb = gpu::FrameBuffer::new("overlay_in_front_clear", tx.size).depth(&tx.depth_target_in_front);
            ctx.render_pass(&fb.clear_depth_stencil(Some(1.0), None), |_| {});
        }

        let offset = polygon_offset(&state, 1.0);
        regular.wireframe.pre_draw(ctx, &tx.depth_target, &tx, &state, offset);
        regular.meshes.pre_draw(offset);
        infront.meshes.pre_draw(offset);
        infront.wireframe.pre_draw(ctx, &tx.depth_target_in_front, &tx, &state, offset);

        manager.submit(ctx, &mut regular.facing.ps, view, &tx.overlay_fb());
        self.outline.draw(ctx, manager, view, res, &tx, &state);

        manager.submit(ctx, &mut regular.fade.ps, view, &tx.overlay_fb());
        manager.submit(ctx, &mut regular.mode_transfer.ps, view, &tx.overlay_fb());
        let mut lines = regular.lines();
        lines.push(&mut self.grid.ps);
        manager.submit_all(ctx, &mut lines, view, &tx.overlay_line_fb());
        manager.submit(ctx, &mut infront.facing.ps, view, &tx.overlay_fb());
        manager.submit(ctx, &mut infront.fade.ps, view, &tx.overlay_in_front_fb());
        manager.submit(ctx, &mut infront.mode_transfer.ps, view, &tx.overlay_in_front_fb());
        manager.submit_all(ctx, &mut infront.lines(), view, &tx.overlay_line_in_front_fb());
        regular.wireframe.post_draw(ctx);
        infront.wireframe.post_draw(ctx);

        manager.submit(ctx, &mut self.xray_fade.ps, view, &tx.overlay_color_only_fb());
        manager.submit_all(ctx, &mut regular.meshes.line_passes(), view, &tx.overlay_line_fb());
        manager.submit_all(ctx, &mut infront.meshes.line_passes(), view, &tx.overlay_line_in_front_fb());
        let mut dots = [&mut regular.light_probes.ps_dots, &mut infront.light_probes.ps_dots];
        manager.submit_all(ctx, &mut dots, view, &tx.overlay_color_only_fb());
        let mut line_only = regular.meshes.line_only_passes();
        line_only.extend(infront.meshes.line_only_passes());
        manager.submit_all(ctx, &mut line_only, view, &tx.overlay_line_only_fb());
        let mut color_only = [
            &mut regular.empties.images_front_ps,
            &mut infront.empties.images_front_ps,
            &mut regular.cameras.foreground_ps,
            &mut infront.cameras.foreground_ps,
            &mut self.origins.ps,
        ];
        manager.submit_all(ctx, &mut color_only, view, &tx.overlay_color_only_fb());

        let mut output = [
            &mut regular.cameras.background_ps,
            &mut infront.cameras.background_ps,
            &mut regular.empties.images_back_ps,
            &mut self.background.ps,
            &mut self.anti_aliasing.ps,
            &mut self.cursor.ps,
        ];
        let fb = tx.overlay_output_color_only_fb().clear_color(0, transparent);
        manager.submit_all(ctx, &mut output, view, &fb);
        ctx.unbind_all();
    }

    /// The words over the last frame, for the interface to draw with its fonts.
    #[must_use]
    pub fn text(&self) -> Vec<PlacedText> {
        let (viewmat, winmat, size) = &self.last_view;
        self.text.placed(viewmat, winmat, *size)
    }

    /// The overlays of the last frame, to be put over the view's picture.
    #[must_use]
    pub fn color_overlay(&self) -> Option<&Texture> {
        self.resources.textures.as_ref().map(|t| &t.color_overlay)
    }
}

impl OverlayLayer {
    fn begin_sync(&mut self, ctx: &Context, res: &Resources, tx: &FrameTextures, state: &State, native_lines: bool) {
        self.armatures.begin_sync(state);
        self.axes.begin_sync();
        self.bounds.begin_sync();
        self.cameras.begin_sync(state);
        self.empties.begin_sync(state);
        self.facing.begin_sync(ctx, res, state);
        self.fade.begin_sync(ctx, res, state);
        self.force_fields.begin_sync();
        self.lattices.begin_sync(state);
        self.pointclouds.begin_sync(ctx, res, state);
        self.lights.begin_sync(state);
        self.meshes.begin_sync(ctx, res, tx, state);
        self.light_probes.begin_sync(ctx, res, tx, state);
        self.relations.begin_sync(state);
        self.speakers.begin_sync(state);
        self.wireframe.begin_sync(ctx, res, state, native_lines);
    }

    fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        self.armatures.end_sync(ctx, res, state);
        self.axes.end_sync(ctx, res, state);
        self.bounds.end_sync(ctx, res, state);
        self.cameras.end_sync(ctx, res, state);
        self.empties.end_sync(ctx, res, state);
        self.force_fields.end_sync(ctx, res, state);
        self.lattices.end_sync(ctx, res, state);
        self.lights.end_sync(ctx, res, state);
        self.light_probes.end_sync(ctx, res, state);
        self.relations.end_sync(ctx, res, state);
        self.speakers.end_sync(ctx, res, state);
    }

    /// `draw_line`, in the original's order.
    fn lines(&mut self) -> Vec<&mut Pass> {
        vec![
            &mut self.bounds.ps,
            &mut self.wireframe.ps,
            &mut self.cameras.ps,
            &mut self.empties.ps,
            &mut self.axes.ps,
            &mut self.force_fields.ps,
            &mut self.lights.ps,
            &mut self.light_probes.ps,
            &mut self.speakers.ps,
            &mut self.lattices.ps,
            &mut self.pointclouds.ps,
            &mut self.relations.ps,
            &mut self.armatures.ps,
        ]
    }
}
