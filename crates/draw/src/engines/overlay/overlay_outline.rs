// SPDX-FileCopyrightText: 2019-2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_outline.hh and `FlatObjectRef` from overlay_private.hh (v5.3.1).

//! Outlines of selected objects. Volumes, Grease Pencil and Gaussian splats wait for their data.

use super::overlay_private::{FrameTextures, Resources, State, view_flag};
use super::overlay_shader as shaders;
use crate::intern::draw_cache_extract::MeshBatchCache;
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_curves::{CurveShape, CurvesEvalCache};
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_manager::Manager;
use crate::intern::draw_pass::{Pass, SubPassId};
use crate::intern::draw_pointcloud::{PointCloudBatchCache, TRIS_PER_POINT};
use crate::intern::draw_state::DrawState;
use crate::intern::draw_view::View;
use blenlib::Float4x4;
use gpu::texture::{USAGE_ATTACHMENT, USAGE_SHADER_READ};
use gpu::{Batch, Context, FrameBuffer, PrimType, SamplerState};

/// `FlatObjectRef`: an object without any thickness along an axis, whose faces are not seen at all
/// in a view along it.
#[derive(Debug, Clone)]
struct FlatObjectRef {
    batch: Batch,
    handle: ResourceHandle,
    axis: usize,
    object_to_world: Float4x4,
}

/// `flat_axis_index_get`: the axis an object has no size along.
#[must_use]
pub fn flat_axis_index(ob: &ObjectRef) -> Option<usize> {
    let (lo, hi) = ob.bounds?;
    let [x, y, z, _] = ob.object_to_world.0;
    let mut dim = [0.0f32; 3];
    for (((d, axis), lo), hi) in dim.iter_mut().zip([x, y, z]).zip(lo).zip(hi) {
        // `BKE_object_dimensions_get`
        *d = blenlib::len_v3([axis[0], axis[1], axis[2]]) * (hi - lo);
    }
    let epsilon = dim.iter().copied().fold(0.0, f32::max) * 1e-6;
    dim.iter().position(|d| *d <= epsilon)
}

impl FlatObjectRef {
    fn is_orthogonal_to_view(&self, view_forward: [f32; 3]) -> bool {
        let xyz = |v: [f32; 4]| [v[0], v[1], v[2]];
        let [x, y, z, _] = self.object_to_world.0;
        let not_flat_a = if self.axis == 0 { y } else { x };
        let not_flat_b = if self.axis == 1 { z } else { y };
        let axis_flat = blenlib::cross_v3(xyz(not_flat_a), xyz(not_flat_b));
        blenlib::dot_v3(view_forward, axis_flat).abs() < 1e-3
    }
}

#[derive(Debug)]
pub struct Outline {
    /// Writes which object is where.
    prepass_ps: Pass,
    prepass_flat_ps: Pass,
    resolve_ps: Pass,
    enabled: bool,
    mesh: Option<SubPassId>,
    wire: Option<SubPassId>,
    pointcloud: Option<SubPassId>,
    curves: Option<(CurveShape, SubPassId)>,
    flat_objects: Vec<FlatObjectRef>,
}

impl Default for Outline {
    fn default() -> Self {
        Self {
            prepass_ps: Pass::main("Prepass"),
            prepass_flat_ps: Pass::main("PrepassFlat"),
            resolve_ps: Pass::simple("Resolve"),
            enabled: false,
            mesh: None,
            wire: None,
            pointcloud: None,
            curves: None,
            flat_objects: Vec::new(),
        }
    }
}

impl Outline {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, state: &State, curve_shape: CurveShape) {
        self.enabled = state.settings.v3d_flag & view_flag::SELECT_OUTLINE != 0;
        self.flat_objects.clear();
        self.prepass_ps.init();
        if !self.enabled {
            return;
        }
        let ps = &mut self.prepass_ps;
        let pass_state = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL;
        ps.state_set(Pass::ROOT, pass_state | state.clip_state());
        res.bind(ps, Pass::ROOT);
        let mut sub = |name: &'static str, shader: Option<std::sync::Arc<gpu::Shader>>| {
            let sub = ps.sub(Pass::ROOT, name);
            ps.shader_set(sub, &shader?);
            ps.push_constant(sub, "is_transform", false);
            Some(sub)
        };
        let curves = shaders::outline_prepass_curves(curve_shape);
        let curves_name = curves.name.to_string();
        self.curves = sub("Curves", ctx.shaders.get(&curves_name, || curves)).map(|s| (curve_shape, s));
        self.pointcloud = sub(
            "PointCloud",
            ctx.shaders.get("overlay_outline_prepass_pointcloud", shaders::outline_prepass_pointcloud),
        );
        self.mesh = sub("Mesh", ctx.shaders.get("overlay_outline_prepass_mesh", shaders::outline_prepass_mesh));
        self.wire = sub("Wire", ctx.shaders.get("overlay_outline_prepass_wire", shaders::outline_prepass_wire));
    }

    /// Whether `ob` gets an outline; what it is then depends on its data.
    #[must_use]
    pub fn wants(&self, ob: &ObjectRef) -> bool {
        self.enabled && ob.is_selected && ob.dt != draw_type::BOUNDBOX
    }

    pub fn mesh_sync(&mut self, ob: &ObjectRef, mesh: &MeshBatchCache, handle: ResourceHandle, state: &State) {
        if state.xray_enabled_and_not_wire {
            if let Some((sub, edges)) = self.wire.zip(mesh.edge_detection.as_ref()) {
                self.prepass_ps.draw_expand(sub, edges, PrimType::Tris, 2, handle);
            }
            return;
        }
        if let Some((sub, surface)) = self.mesh.zip(mesh.surface.as_ref()) {
            self.prepass_ps.draw(sub, surface, handle, 0);
        }
        if let Some(axis) = flat_axis_index(ob)
            && let Some(edges) = &mesh.edge_detection
        {
            let object_to_world = ob.object_to_world;
            self.flat_objects.push(FlatObjectRef { batch: edges.clone(), handle, axis, object_to_world });
        }
    }

    pub fn pointcloud_sync(&mut self, points: &PointCloudBatchCache, handle: ResourceHandle, state: &State) {
        if let Some((sub, batch)) = self.pointcloud.zip(points.surface.as_ref()).filter(|_| !state.is_wireframe_mode) {
            self.prepass_ps.draw_expand(sub, batch, PrimType::Tris, TRIS_PER_POINT, handle);
        }
    }

    pub fn curves_sync(&mut self, curves: &CurvesEvalCache, handle: ResourceHandle) {
        if let Some((shape, sub)) = self.curves
            && let Some(batch) = curves.batch(shape)
        {
            let (prim, count) = shape.expand();
            self.prepass_ps.draw_expand(sub, batch, prim, count, handle);
        }
    }

    /// `flat_objects_pass_sync`
    fn flat_objects_pass_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        self.prepass_flat_ps.init();
        if state.is_persp || self.flat_objects.is_empty() {
            return;
        }
        let Some(shader) = ctx.shaders.get("overlay_outline_prepass_wire", shaders::outline_prepass_wire) else {
            return;
        };
        let ps = &mut self.prepass_flat_ps;
        let pass_state = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL;
        ps.state_set(Pass::ROOT, pass_state | state.clip_state());
        ps.shader_set(Pass::ROOT, &shader);
        res.bind(ps, Pass::ROOT);
        ps.push_constant(Pass::ROOT, "is_transform", false);
        let (_, forward) = state.camera();
        for flat in self.flat_objects.iter().filter(|f| f.is_orthogonal_to_view(forward)) {
            ps.draw_expand(Pass::ROOT, &flat.batch, PrimType::Tris, 2, flat.handle);
        }
    }

    /// `draw_line_only_ex`
    pub fn draw(
        &mut self,
        ctx: &mut Context,
        manager: &Manager,
        view: &mut View,
        res: &Resources,
        tx: &FrameTextures,
        state: &State,
    ) {
        if !self.enabled {
            return;
        }
        self.flat_objects_pass_sync(ctx, res, state);
        if self.prepass_ps.is_empty() && self.prepass_flat_ps.is_empty() {
            // Nothing is selected.
            return;
        }
        let Some(shader) = ctx.shaders.get("overlay_outline_detect", shaders::outline_detect) else { return };
        let device = ctx.device.clone();
        let usage = USAGE_SHADER_READ | USAGE_ATTACHMENT;
        let depth = ctx.textures.acquire_2d(&device, "outline_depth_tx", tx.size, ctx.caps.depth_stencil, usage);
        let ids = ctx.textures.acquire_2d(&device, "outline_ob_id_tx", tx.size, wgpu::TextureFormat::R16Uint, usage);
        let fb = FrameBuffer::new("outline.prepass_fb", tx.size)
            .depth(&depth)
            .color(&ids)
            .clear_color(0, [0.0; 4])
            .clear_depth_stencil(Some(1.0), Some(0));
        manager.submit_all(ctx, &mut [&mut self.prepass_ps, &mut self.prepass_flat_ps], view, &fb);

        let outline_width = res.theme_outline_width();
        let ps = &mut self.resolve_ps;
        ps.init();
        ps.state_set(Pass::ROOT, DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA_PREMUL);
        ps.shader_set(Pass::ROOT, &shader);
        res.bind(ps, Pass::ROOT);
        ps.push_constant(Pass::ROOT, "alpha_occlu", if state.xray_enabled { 1.0f32 } else { 0.35 });
        ps.push_constant(Pass::ROOT, "do_thick_outlines", state.prefs.pixelsize > 1.0 || outline_width > 2.0);
        ps.push_constant(Pass::ROOT, "do_anti_aliasing", state.prefs.smooth_wire);
        ps.push_constant(Pass::ROOT, "is_xray_wires", state.xray_enabled_and_not_wire);
        for (slot, t) in [&ids, &depth, &tx.depth].into_iter().enumerate() {
            ps.bind_texture(Pass::ROOT, slot as u32, &t.sampled, SamplerState::DEFAULT);
        }
        ps.draw_procedural(Pass::ROOT, PrimType::Tris, 1, 3);
        manager.submit(ctx, ps, view, &tx.overlay_line_only_fb());
        ctx.textures.release(depth);
        ctx.textures.release(ids);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_along_a_plane_sees_it_edge_on() {
        let bounds = Some(([-1.0, -1.0, 0.0], [1.0, 1.0, 0.0]));
        let mut ob = ObjectRef { bounds, ..ObjectRef::default() };
        assert_eq!(flat_axis_index(&ob), Some(2));
        let batch = Batch::procedural(PrimType::LinesAdjacency, 4);
        let flat =
            FlatObjectRef { batch, handle: ResourceHandle::default(), axis: 2, object_to_world: ob.object_to_world };
        assert!(flat.is_orthogonal_to_view([0.0, -1.0, 0.0]));
        assert!(!flat.is_orthogonal_to_view([0.0, 0.0, 1.0]));
        ob.bounds = Some(([-1.0; 3], [1.0; 3]));
        assert_eq!(flat_axis_index(&ob), None);
    }
}
