// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_wireframe.hh (v5.3.1).

//! Edges of objects shown as wires, loose edges, and the points of what has no edges.
//!
//! Waiting for their data: legacy curves, text, surfaces, Grease Pencil, volumes, Gaussian splats
//! and what is sculpted.

use super::overlay_private::{FrameTextures, Resources, State, overlay_flag};
use super::overlay_shader as shaders;
use crate::intern::draw_cache_extract::MeshBatchCache;
use crate::intern::draw_context::{ObjectRef, draw_extra, draw_type};
use crate::intern::draw_depth_copy::depth_copy;
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_pass::{Pass, SubPassId};
use crate::intern::draw_pointcloud::PointCloudBatchCache;
use crate::intern::draw_state::DrawState;
use gpu::{Batch, Context, PrimType, SamplerState, Shader, Texture};
use std::sync::Arc;

/// `ColoringPass`
#[derive(Debug, Clone, Copy)]
struct ColoringPass {
    mesh: SubPassId,
    mesh_all_edges: SubPassId,
    points: SubPassId,
    pointcloud: SubPassId,
}

#[derive(Debug)]
pub struct Wireframe {
    pub ps: Pass,
    enabled: bool,
    show_wire: bool,
    native_lines: bool,
    colored: Option<ColoringPass>,
    non_colored: Option<ColoringPass>,
    /// Where lines compare themselves with the surface they are on, when they write that depth too.
    pub tmp_depth: Option<Texture>,
}

impl Default for Wireframe {
    fn default() -> Self {
        Self {
            ps: Pass::main("Wireframe"),
            enabled: false,
            show_wire: false,
            native_lines: false,
            colored: None,
            non_colored: None,
            tmp_depth: None,
        }
    }
}

/// `wire_discard_threshold_get`
fn wire_discard_threshold(threshold: f32) -> f32 {
    // Closer to what the slider feels like.
    threshold.abs().sqrt() * (1.0 - 1.0 / 255.0)
}

impl Wireframe {
    /// `native_lines` for views with too many lines to draw them as quads.
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, state: &State, native_lines: bool) {
        self.enabled = state.is_wireframe_mode || !state.hide_overlays;
        self.ps.init();
        (self.colored, self.non_colored) = (None, None);
        if !self.enabled {
            return;
        }
        self.show_wire = state.is_wireframe_mode || state.has(overlay_flag::WIREFRAMES);
        self.native_lines = native_lines;
        let pass_state = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL;
        self.ps.state_set(Pass::ROOT, pass_state | state.clip_state());
        res.bind(&mut self.ps, Pass::ROOT);
        self.non_colored = self.coloring_pass(ctx, state, false);
        self.colored = self.coloring_pass(ctx, state, true);
    }

    fn coloring_pass(&mut self, ctx: &Context, state: &State, use_coloring: bool) -> Option<ColoringPass> {
        let (native, bias) = (self.native_lines, state.prefs.smooth_wire);
        let mesh =
            ctx.shaders.get(shaders::wireframe_mesh_name(native, bias), || shaders::wireframe_mesh(native, bias))?;
        let points = ctx.shaders.get("overlay_wireframe_points", || shaders::wireframe_points(false))?;
        let with_radius =
            ctx.shaders.get("overlay_wireframe_points_with_radius", || shaders::wireframe_points(true))?;
        let mut sub = |name: &'static str, shader: &Arc<Shader>, threshold: f32| {
            let sub = self.ps.sub(Pass::ROOT, name);
            self.ps.shader_set(sub, shader);
            self.ps.push_constant(sub, "wire_opacity", state.settings.wireframe_opacity);
            self.ps.push_constant(sub, "is_transform", false);
            self.ps.push_constant(sub, "color_type", state.settings.wire_color_type as i32);
            self.ps.push_constant(sub, "use_coloring", use_coloring);
            self.ps.push_constant(sub, "wire_step_param", threshold);
            self.ps.push_constant(sub, "ndc_offset_factor", 0.0f32);
            sub
        };
        Some(ColoringPass {
            mesh: sub("Mesh", &mesh, wire_discard_threshold(state.settings.wireframe_threshold)),
            mesh_all_edges: sub("Wire", &mesh, 1.0),
            points: sub("Points", &points, 1.0),
            pointcloud: sub("PtCloud", &with_radius, 1.0),
        })
    }

    /// Whether an object's edges are shown, and not only those without faces.
    #[must_use]
    pub fn show_surface_wire(show_wire: bool, ob: &ObjectRef) -> bool {
        show_wire || ob.dtx & draw_extra::DRAWWIRE != 0 || ob.dt == draw_type::WIRE
    }

    fn draw_lines(&mut self, sub: SubPassId, batch: &Batch, handle: ResourceHandle) {
        let (prim, count) = if self.native_lines { (PrimType::Lines, 1) } else { (PrimType::Tris, 2) };
        self.ps.draw_expand(sub, batch, prim, count, handle);
    }

    pub fn mesh_sync(
        &mut self,
        ob: &ObjectRef,
        mesh: &MeshBatchCache,
        handle: &mut dyn FnMut() -> ResourceHandle,
        in_edit_paint_mode: bool,
        state: &State,
    ) {
        let coloring = if in_edit_paint_mode { self.non_colored } else { self.colored };
        let Some(coloring) = coloring.filter(|_| self.enabled && ob.dt >= draw_type::WIRE) else { return };
        // In edit mode the mesh's own edges are drawn there, until a modifier makes others.
        let bypass_mode_check = (state.hide_overlays && state.is_wireframe_mode) || !ob.is_in_edit_mode();
        if Self::show_surface_wire(self.show_wire, ob)
            && bypass_mode_check
            && let Some(wires) = &mesh.wires
        {
            let all_edges = ob.dtx & draw_extra::DRAW_ALL_EDGES != 0;
            self.draw_lines(if all_edges { coloring.mesh_all_edges } else { coloring.mesh }, wires, handle());
        }
        if !in_edit_paint_mode || bypass_mode_check {
            if let Some(points) = &mesh.loose_points {
                self.ps.draw_expand(coloring.points, points, PrimType::Tris, 2, handle());
            }
            if let Some(loose) = &mesh.loose_edges {
                self.draw_lines(coloring.mesh_all_edges, loose, handle());
            }
        }
    }

    pub fn pointcloud_sync(
        &mut self,
        ob: &ObjectRef,
        points: &PointCloudBatchCache,
        handle: &mut dyn FnMut() -> ResourceHandle,
    ) {
        let shown = self.enabled && ob.dt >= draw_type::WIRE && Self::show_surface_wire(self.show_wire, ob);
        if let Some((coloring, batch)) = self.colored.zip(points.surface.as_ref()).filter(|_| shown) {
            self.ps.draw_expand(coloring.pointcloud, batch, PrimType::Tris, 2, handle());
        }
    }

    /// What depends on the view and the frame's textures: `copy_depth`, and how much nearer lines
    /// are drawn. Copies `depth`, unless it is not the one drawn to.
    pub fn pre_draw(&mut self, ctx: &mut Context, depth: &Texture, tx: &FrameTextures, state: &State, offset: f32) {
        if self.ps.is_empty() {
            return;
        }
        for c in [self.colored, self.non_colored].into_iter().flatten() {
            for sub in [c.mesh, c.mesh_all_edges, c.points, c.pointcloud] {
                self.ps.push_constant_update(sub, "ndc_offset_factor", offset);
            }
        }
        let depth_tx = if state.xray_enabled {
            tx.depth.clone()
        } else {
            let usage = gpu::texture::USAGE_GENERAL;
            let device = ctx.device.clone();
            let t = ctx.textures.acquire_2d(&device, "tmp_depth_tx", depth.size, depth.format, usage);
            depth_copy(ctx, &t, depth);
            self.tmp_depth = Some(t.clone());
            t
        };
        self.ps.bind_texture_update(Pass::ROOT, shaders::WIRE_DEPTH_SLOT, &depth_tx.sampled, SamplerState::DEFAULT);
    }

    /// Gives the copied depth back.
    pub fn post_draw(&mut self, ctx: &mut Context) {
        if let Some(t) = self.tmp_depth.take() {
            ctx.textures.release(t);
        }
    }
}
