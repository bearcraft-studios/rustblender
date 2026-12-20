// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/workbench/workbench_shadow.cc (v5.3.1).
//
// Sharp shadows over opaque surfaces from shadow volumes. After the G-buffer, volumes extruded
// from the objects' silhouettes count up and down in the stencil buffer; the lighting pass darkens
// what is not at 0. Objects that reach over the near plane need closed volumes counted behind the
// surface (the "fail" method), the others are counted in front of it ("pass"), which is faster; a
// compute shader picks the method for each. Ray traced shadows, an option of the preferences that
// is off by default, are not ported.

use super::workbench_shader_cache::{self as shaders, SHADOW_FRUSTUM_SLOT, SHADOW_PASS_DATA_SLOT};
use super::workbench_shader_shared::{ExtrudedFrustum, ShadowPassData, WorldData};
use super::workbench_state::{DrawInput, SceneState};
use crate::intern::draw_cache_extract::MeshBatchCache;
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_manager::Manager;
use crate::intern::draw_pass::{Pass, SubPassId};
use crate::intern::draw_shader_shared::{DRW_VIEW_CULLING_UBO_SLOT, DRW_VISIBILITY_GROUP_SIZE, ViewCullingData};
use crate::intern::draw_state::DrawState;
use crate::intern::draw_view::View;
use blenlib::{Float4x4, add_v3, cross_v3, dot_v3, mul_v3_fl, normalize_v3, sub_v3};
use gpu::{Context, FrameBuffer, PrimType, StorageArrayBuffer, Texture, UniformBuffer};

/// `ShadowPass::PassType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PassType {
    Pass,
    Fail,
    /// Objects known beforehand to need the "fail" method.
    ForcedFail,
}

/// A pass and its sub-passes: open and manifold meshes, sides and caps.
#[derive(Debug)]
struct MethodPass {
    pass: Pass,
    /// By `[is manifold][is cap]`.
    subs: [[Option<SubPassId>; 2]; 2],
}

impl MethodPass {
    fn new(name: &'static str) -> Self {
        Self { pass: Pass::main(name), subs: [[None; 2]; 2] }
    }

    fn sub(&self, manifold: bool, cap: bool) -> Option<SubPassId> {
        self.subs.get(usize::from(manifold)).and_then(|s| s.get(usize::from(cap))).copied().flatten()
    }
}

/// `ShadowPass`.
#[derive(Debug)]
pub struct ShadowPass {
    enabled: bool,
    pass_data: UniformBuffer<ShadowPassData>,
    pass_ps: MethodPass,
    fail_ps: MethodPass,
    forced_fail_ps: MethodPass,
    extruded_frustum: UniformBuffer<ExtrudedFrustum>,
    pass_visibility_buf: StorageArrayBuffer<u32>,
    fail_visibility_buf: StorageArrayBuffer<u32>,
    visibility_buf: StorageArrayBuffer<u32>,
}

fn xyz(v: [f32; 4]) -> [f32; 3] {
    [v[0], v[1], v[2]]
}

/// `ShadowView::setup`: the frustum stretched towards the light, whose planes everything that can
/// cast a shadow into the view is inside of.
#[must_use]
pub fn extruded_frustum(f: &ViewCullingData, light_direction: [f32; 3]) -> ExtrudedFrustum {
    // Planes: left, bottom, far, top, near, right. Each corner's three, and each edge's two
    // planes and two corners.
    const X_NEG: usize = 0;
    const Y_NEG: usize = 1;
    const Z_NEG: usize = 2;
    const Y_POS: usize = 3;
    const Z_POS: usize = 4;
    const X_POS: usize = 5;
    const CORNER_FACES: [[usize; 3]; 8] = [
        [X_NEG, Y_NEG, Z_POS],
        [X_NEG, Y_NEG, Z_NEG],
        [X_NEG, Y_POS, Z_NEG],
        [X_NEG, Y_POS, Z_POS],
        [X_POS, Y_NEG, Z_POS],
        [X_POS, Y_NEG, Z_NEG],
        [X_POS, Y_POS, Z_NEG],
        [X_POS, Y_POS, Z_POS],
    ];
    const EDGES: [([usize; 2], [usize; 2]); 12] = [
        ([X_NEG, Y_NEG], [0, 1]),
        ([X_NEG, Z_NEG], [1, 2]),
        ([X_NEG, Y_POS], [2, 3]),
        ([X_NEG, Z_POS], [3, 0]),
        ([Y_NEG, X_POS], [4, 5]),
        ([Z_NEG, X_POS], [5, 6]),
        ([Y_POS, X_POS], [6, 7]),
        ([Z_POS, X_POS], [7, 4]),
        ([Y_NEG, Z_POS], [0, 4]),
        ([Z_NEG, Y_NEG], [1, 5]),
        ([Y_POS, Z_NEG], [2, 6]),
        ([Z_POS, Y_POS], [3, 7]),
    ];
    let corners = f.corners.map(xyz);
    let center = corners.iter().fold([0.0; 3], |a, c| add_v3(a, mul_v3_fl(*c, 1.0 / 8.0)));
    // Normals outwards.
    let planes = f.planes.map(|p| [-p[0], -p[1], -p[2], p[3]]);
    let lit = planes.map(|p| dot_v3(xyz(p), light_direction) < 0.0);
    let is_lit = |i: usize| lit.get(i).copied().unwrap_or(false);
    let corner = |i: usize| corners.get(i).copied().unwrap_or([0.0; 3]);

    // Sides that face away from the light stay as they are.
    let mut faces: Vec<[f32; 4]> = planes.iter().zip(&lit).filter(|(_, l)| !**l).map(|(p, _)| *p).collect();
    // Edges between lit and unlit sides are extruded towards the light.
    for ([a, b], [from, to]) in EDGES {
        if is_lit(a) == is_lit(b) {
            continue;
        }
        let (corner_a, corner_b) = (corner(from), corner(to));
        let edge_direction = normalize_v3(sub_v3(corner_b, corner_a)).0;
        let mut normal = normalize_v3(cross_v3(light_direction, edge_direction)).0;
        if dot_v3(sub_v3(corner_a, center), normal) < 0.0 {
            normal = normal.map(|v| -v);
        }
        faces.push([normal[0], normal[1], normal[2], dot_v3(normal, corner_a)]);
    }
    let mut corners_result: Vec<[f32; 3]> = Vec::new();
    for (i, faces) in CORNER_FACES.iter().enumerate() {
        let lit_faces = faces.iter().filter(|f| is_lit(**f)).count();
        if lit_faces < 3 {
            corners_result.push(corner(i));
            if lit_faces > 0 {
                corners_result.push(sub_v3(corner(i), mul_v3_fl(light_direction, 1e4)));
            }
        }
    }
    let mut out: ExtrudedFrustum = bytemuck::Zeroable::zeroed();
    for (dst, c) in out.corners.iter_mut().zip(&corners_result) {
        *dst = [c[0], c[1], c[2], 1.0];
    }
    for (dst, p) in out.planes.iter_mut().zip(&faces) {
        *dst = *p;
    }
    out.corners_count = corners_result.len().min(16) as i32;
    out.planes_count = faces.len().min(12) as i32;
    out
}

impl ShadowPass {
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        Self {
            enabled: false,
            pass_data: UniformBuffer::new(device, "shadow pass_data"),
            pass_ps: MethodPass::new("Shadow.Pass"),
            fail_ps: MethodPass::new("Shadow.Fail"),
            forced_fail_ps: MethodPass::new("Shadow.ForcedFail"),
            extruded_frustum: UniformBuffer::new(device, "extruded_frustum"),
            pass_visibility_buf: StorageArrayBuffer::new("pass_visibility_buf"),
            fail_visibility_buf: StorageArrayBuffer::new("fail_visibility_buf"),
            visibility_buf: StorageArrayBuffer::new("shadow_visibility_buf"),
        }
    }

    /// `ShadowPass::init`. `planes` are the frustum planes of the view before jitter.
    pub fn init(
        &mut self,
        ctx: &Context,
        state: &SceneState,
        input: &DrawInput,
        planes: &[[f32; 4]; 6],
        world: &mut WorldData,
    ) {
        self.enabled = state.draw_shadows;
        if !self.enabled {
            world.shadow_mul = 0.0;
            world.shadow_add = 1.0;
            return;
        }
        // Turned so that it is easier to control.
        let [x, y, z] = input.display.light_direction;
        let direction_ws = [-x, z, -y];
        let [_, _, far, ..] = planes;
        self.pass_data.light_direction_ws = direction_ws;
        self.pass_data.far_plane = [-far[0], -far[1], -far[2], far[3]];
        self.pass_data.push_update(&ctx.queue);

        let d = Float4x4::transform_direction(&input.viewmat, direction_ws);
        world.shadow_direction_vs = [d[0], d[1], d[2], 0.0];
        // Clamped to avoid too much shadow and shading errors.
        let focus = input.display.shadow_focus.clamp(0.0001, 0.99999);
        world.shadow_shift = input.display.shadow_shift;
        world.shadow_focus = 1.0 - focus * (1.0 - world.shadow_shift);
        world.shadow_mul = state.shading.shadow_intensity;
        world.shadow_add = 1.0 - world.shadow_mul;
    }

    pub fn sync(&mut self, ctx: &Context) {
        if !self.enabled {
            return;
        }
        let state = DrawState::DEPTH_LESS | DrawState::STENCIL_ALWAYS;
        let depth_pass_state = state | DrawState::WRITE_STENCIL_SHADOW_PASS;
        let depth_fail_state = state | DrawState::WRITE_STENCIL_SHADOW_FAIL;
        for (kind, ps) in [
            (PassType::Pass, &mut self.pass_ps),
            (PassType::Fail, &mut self.fail_ps),
            (PassType::ForcedFail, &mut self.forced_fail_ps),
        ] {
            ps.pass.init();
            let method = if kind == PassType::Pass { depth_pass_state } else { depth_fail_state };
            ps.pass.state_set(Pass::ROOT, method);
            ps.pass.state_stencil(Pass::ROOT, 0xFF, 0xFF, 0xFF);
            ps.subs = [[None; 2]; 2];
            for (manifold, subs) in [false, true].into_iter().zip(&mut ps.subs) {
                for (cap, slot) in [false, true].into_iter().zip(subs) {
                    // Counting in front of the surface needs no caps.
                    if cap && kind == PassType::Pass {
                        continue;
                    }
                    let info = shaders::shadow(manifold, cap);
                    let name = info.name.to_string();
                    let Some(shader) = ctx.shaders.get(&name, || info) else { continue };
                    let sub = ps.pass.sub(Pass::ROOT, "Volume");
                    ps.pass.shader_set(sub, &shader);
                    ps.pass.bind_uniform(sub, SHADOW_PASS_DATA_SLOT, self.pass_data.buffer());
                    *slot = Some(sub);
                }
            }
        }
    }

    /// `ShadowPass::object_sync`: adds an object's volumes.
    pub fn object_sync(
        &mut self,
        state: &SceneState,
        mesh: &MeshBatchCache,
        handle: ResourceHandle,
        has_transparent_material: bool,
    ) {
        if !self.enabled {
            return;
        }
        let Some(geom_shadow) = &mesh.edge_detection else { return };
        let is_manifold = mesh.is_manifold;
        // The "pass" method needs all of the object's surface to be opaque, and does not work for
        // open meshes whose back faces are not drawn.
        let force_fail = has_transparent_material || (!is_manifold && state.cull_state != DrawState::NO_DRAW);
        let tri_len = if is_manifold { 2 } else { 4 };
        let prim = PrimType::Tris;
        // Draws go to both methods; the visibility shader then picks one.
        if !force_fail && let Some(sub) = self.pass_ps.sub(is_manifold, false) {
            self.pass_ps.pass.draw_expand(sub, geom_shadow, prim, tri_len, handle);
        }
        let fail = if force_fail { &mut self.forced_fail_ps } else { &mut self.fail_ps };
        if let (Some(sub), Some(faces)) = (fail.sub(is_manifold, true), &mesh.surface) {
            fail.pass.draw_expand(sub, faces, prim, 2, handle);
        }
        if let Some(sub) = fail.sub(is_manifold, false) {
            fail.pass.draw_expand(sub, geom_shadow, prim, tri_len, handle);
        }
    }

    /// `ShadowView::compute_visibility`: which objects cast a shadow into the view, by method.
    fn compute_visibility(
        &mut self,
        ctx: &mut Context,
        manager: &Manager,
        view: &View,
        dynamic: bool,
        force_fail: bool,
    ) {
        let len = manager.resource_len();
        let words = view.visibility_words(len) as usize;
        let ones = vec![u32::MAX; words];
        let outputs = if dynamic {
            vec![(1, &mut self.pass_visibility_buf), (2, &mut self.fail_visibility_buf)]
        } else {
            vec![(1, &mut self.visibility_buf)]
        };
        for (slot, b) in outputs {
            b.ensure_size(&ctx.device, words);
            b.write(&ctx.queue, &ones);
            if let Some(b) = b.buffer() {
                ctx.bind_storage(slot, b);
            }
        }
        let info = shaders::shadow_visibility(dynamic);
        let name = info.name.to_string();
        let Some(shader) = ctx.shaders.get(&name, || info) else { return };
        ctx.bind_uniform(DRW_VIEW_CULLING_UBO_SLOT, view.culling_buffer());
        ctx.bind_uniform(SHADOW_FRUSTUM_SLOT, self.extruded_frustum.buffer());
        if let Some(b) = manager.bounds_buffer() {
            ctx.bind_storage(0, b);
        }
        ctx.push_constant(&shader, "resource_len", &(len as i32).to_ne_bytes());
        ctx.push_constant(&shader, "force_fail_method", &i32::from(force_fail).to_ne_bytes());
        ctx.push_constant(&shader, "shadow_direction", bytemuck::bytes_of(&self.pass_data.light_direction_ws));
        ctx.compute_dispatch(&shader, len.div_ceil(DRW_VISIBILITY_GROUP_SIZE), 1, 1);
    }

    /// Counts the volumes into the stencil of `depth_stencil_tx`, which holds the scene's depth.
    pub fn draw(
        &mut self,
        ctx: &mut Context,
        manager: &Manager,
        view: &mut View,
        depth_stencil_tx: &Texture,
        force_fail_method: bool,
    ) {
        if !self.enabled {
            return;
        }
        let fb = FrameBuffer::new("Shadow", depth_stencil_tx.size).depth(depth_stencil_tx);
        let clear = fb.clone().clear_depth_stencil(None, Some(0));
        ctx.render_pass(&clear, |_| {});

        if manager.on_cpu(ctx) {
            // Without indirect draws: the "fail" method for everything, which is always right.
            for ps in [&mut self.fail_ps, &mut self.forced_fail_ps] {
                manager.submit_unculled(ctx, &mut ps.pass, view, &fb);
            }
            return;
        }
        view.upload(&ctx.queue);
        *self.extruded_frustum = extruded_frustum(view.frustum(), self.pass_data.light_direction_ws);
        self.extruded_frustum.push_update(&ctx.queue);
        if !self.pass_ps.pass.is_empty() || !self.fail_ps.pass.is_empty() {
            self.compute_visibility(ctx, manager, view, true, force_fail_method);
        }
        if !self.forced_fail_ps.pass.is_empty() {
            self.compute_visibility(ctx, manager, view, false, force_fail_method);
        }
        for (ps, visibility) in [
            (&mut self.pass_ps, &self.pass_visibility_buf),
            (&mut self.fail_ps, &self.fail_visibility_buf),
            (&mut self.forced_fail_ps, &self.visibility_buf),
        ] {
            if let Some(v) = visibility.buffer() {
                manager.submit_with_visibility(ctx, &mut ps.pass, view, v, &fb);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box from -1 to 1 as a "frustum", planes pointing inside.
    fn cube() -> ViewCullingData {
        let c = |x: f32, y: f32, z: f32| [x, y, z, 1.0];
        ViewCullingData {
            corners: [
                c(-1.0, -1.0, 1.0),
                c(-1.0, -1.0, -1.0),
                c(-1.0, 1.0, -1.0),
                c(-1.0, 1.0, 1.0),
                c(1.0, -1.0, 1.0),
                c(1.0, -1.0, -1.0),
                c(1.0, 1.0, -1.0),
                c(1.0, 1.0, 1.0),
            ],
            planes: [
                [1.0, 0.0, 0.0, 1.0],
                [0.0, 1.0, 0.0, 1.0],
                [0.0, 0.0, 1.0, 1.0],
                [0.0, -1.0, 0.0, 1.0],
                [0.0, 0.0, -1.0, 1.0],
                [-1.0, 0.0, 0.0, 1.0],
            ],
            bound_sphere: [0.0; 4],
        }
    }

    #[test]
    fn the_frustum_grows_towards_the_light() {
        // Light shining down: everything above can cast a shadow, nothing below or beside.
        let e = extruded_frustum(&cube(), [0.0, 0.0, -1.0]);
        let inside =
            |p: [f32; 3]| e.planes[..e.planes_count as usize].iter().all(|q| dot_v3(xyz(*q), p) - q[3] <= 1e-4);
        assert!(inside([0.0, 0.0, 0.0]) && inside([0.5, -0.5, 100.0]));
        assert!(!inside([0.0, 0.0, -1.5]) && !inside([1.5, 0.0, 5.0]) && !inside([0.0, -1.5, 5.0]));
        // Four sides stretched, the bottom and the four sides kept.
        assert_eq!(e.planes_count, 9);
        assert_eq!(e.corners_count, 12);
    }
}
