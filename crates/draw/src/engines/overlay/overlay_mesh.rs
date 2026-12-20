// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_mesh.hh (v5.3.1).

//! Meshes in edit mode: their faces, edges, vertices and normals, with what is selected.
//!
//! Waiting: colours by mesh analysis and measurements as text. The UV editor's meshes (`MeshUVs`) come with that editor.

use super::overlay_private::{FrameTextures, Resources, State, overlay_edit};
use super::overlay_shader as shaders;
use crate::intern::draw_cache_extract::EditMeshBatches;
use crate::intern::draw_context::draw_type;
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use crate::intern::mesh_extractors::extract_mesh_vbo_edit_data::select_mode;
use gpu::{Context, PrimType, SamplerState, Shader};
use std::sync::Arc;

// How far each part is moved towards the viewer, so that none hides in another.
const CAGE_NDC_OFFSET: f32 = 0.5;
const EDGE_NDC_OFFSET: f32 = 1.0;
const VERT_NDC_OFFSET: f32 = 1.5;

#[derive(Debug)]
pub struct Meshes {
    /// Depth of what faces are compared with, for the "retopology" overlay.
    prepass_ps: Pass,
    weight_ps: Pass,
    faces_ps: Pass,
    /// Faces of meshes that modifiers change, moved off the surface.
    cages_ps: Pass,
    skin_roots_ps: Pass,
    normals_ps: Pass,
    edges_ps: Pass,
    verts_ps: Pass,
    facedots_ps: Pass,
    xray_enabled: bool,
    xray_flag_enabled: bool,
    show_retopology: bool,
    show_weight: bool,
    /// Faces, corners and vertices.
    show_normals: [bool; 3],
    select_vert: bool,
    select_face_dots: bool,
    normal_values: NormalValues,
}

/// How normals are drawn.
#[derive(Debug, Clone, Copy, Default)]
struct NormalValues {
    alpha: f32,
    is_constant_screen_size: bool,
    retopology_offset: f32,
    size: f32,
    screen_size: f32,
}

impl Default for Meshes {
    fn default() -> Self {
        Self {
            prepass_ps: Pass::main("Prepass"),
            weight_ps: Pass::simple("Edit Weight"),
            faces_ps: Pass::main("Faces"),
            cages_ps: Pass::main("Cages"),
            skin_roots_ps: Pass::main("SkinRoots"),
            normals_ps: Pass::main("Normals"),
            edges_ps: Pass::main("Edges"),
            verts_ps: Pass::main("Verts"),
            facedots_ps: Pass::main("FaceDots"),
            xray_enabled: false,
            xray_flag_enabled: false,
            show_retopology: false,
            show_weight: false,
            show_normals: [false; 3],
            select_vert: false,
            select_face_dots: false,
            normal_values: NormalValues::default(),
        }
    }
}

/// `data_mask_get`: which marks are shown, a byte for each of `EditLoopData`.
fn data_mask(flag: i64) -> u32 {
    let keep = |shown: i64, bit: u8| if flag & shown == 0 { !bit } else { 0xff };
    let face = keep(overlay_edit::FACES, 1 << 1) & keep(overlay_edit::FREESTYLE_FACE, 1 << 2);
    let edge = keep(overlay_edit::FREESTYLE_EDGE, 1 << 7)
        & keep(overlay_edit::SEAMS, 1 << 5)
        & keep(overlay_edit::SHARP, 1 << 6);
    u32::from_le_bytes([face, edge, keep(overlay_edit::CREASES, 0xff), keep(overlay_edit::BWEIGHTS, 0xff)])
}

impl Meshes {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, tx: &FrameTextures, state: &State) {
        let s = &state.settings;
        let has = |flag: i64| s.edit_flag & flag != 0;
        (self.xray_enabled, self.xray_flag_enabled) = (state.xray_enabled, state.xray_flag_enabled);
        self.select_vert = s.select_mode & select_mode::VERTEX != 0;
        let select_edge = s.select_mode & select_mode::EDGE != 0;
        let select_face = s.select_mode & select_mode::FACE != 0;
        self.select_face_dots = (has(overlay_edit::FACE_DOT) || state.xray_flag_enabled) && select_face;
        self.show_retopology = has(overlay_edit::RETOPOLOGY) && !state.xray_enabled;
        self.show_weight = has(overlay_edit::WEIGHT);
        self.show_normals =
            [overlay_edit::FACE_NORMALS, overlay_edit::LOOP_NORMALS, overlay_edit::VERT_NORMALS].map(has);
        let retopology_offset = if self.show_retopology { s.retopology_offset.max(f32::EPSILON) } else { 0.0 };
        let backwire_opacity = if state.xray_flag_enabled { 0.5 } else { 1.0 };
        let face_alpha = if has(overlay_edit::FACES) { 1.0 } else { 0.0 };
        let face_culling = if self.show_retopology { DrawState::CULL_BACK } else { DrawState::NO_DRAW };
        let depth_tx = if state.xray_flag_enabled { &tx.depth.sampled } else { &res.dummy_depth_tx.sampled };
        let clip = state.clip_state();

        for ps in [
            &mut self.prepass_ps,
            &mut self.weight_ps,
            &mut self.faces_ps,
            &mut self.cages_ps,
            &mut self.skin_roots_ps,
            &mut self.normals_ps,
            &mut self.edges_ps,
            &mut self.verts_ps,
            &mut self.facedots_ps,
        ] {
            ps.init();
        }
        let start = |ps: &mut Pass, pass_state: DrawState, shader: Option<Arc<Shader>>| {
            let Some(shader) = shader else { return };
            ps.state_set(Pass::ROOT, pass_state | clip);
            ps.shader_set(Pass::ROOT, &shader);
            res.bind(ps, Pass::ROOT);
            ps.push_constant(Pass::ROOT, "retopology_offset", retopology_offset);
        };
        let common = |ps: &mut Pass, alpha: f32, ndc_offset: f32| {
            let root = Pass::ROOT;
            ps.bind_texture(root, shaders::WIRE_DEPTH_SLOT, depth_tx, SamplerState::DEFAULT);
            ps.push_constant(root, "wire_shading", s.shading_type == draw_type::WIRE);
            ps.push_constant(root, "select_face", select_face);
            ps.push_constant(root, "select_edge", select_edge);
            ps.push_constant(root, "alpha", alpha);
            ps.push_constant(root, "ndc_offset_factor", 0.0f32);
            ps.push_constant(root, "ndc_offset", ndc_offset);
            ps.push_constant(root, "data_mask", data_mask(s.edit_flag));
        };
        let depth = DrawState::DEPTH_LESS_EQUAL;
        let blended = DrawState::WRITE_COLOR | depth | DrawState::BLEND_ALPHA;
        start(
            &mut self.prepass_ps,
            DrawState::WRITE_DEPTH | depth | face_culling,
            ctx.shaders.get("overlay_edit_mesh_depth", shaders::mesh_edit_depth),
        );
        start(
            &mut self.faces_ps,
            blended | face_culling,
            ctx.shaders.get("overlay_edit_mesh_face", shaders::mesh_edit_face),
        );
        common(&mut self.faces_ps, face_alpha, 0.0);
        start(&mut self.cages_ps, blended, ctx.shaders.get("overlay_edit_mesh_face", shaders::mesh_edit_face));
        common(&mut self.cages_ps, face_alpha, CAGE_NDC_OFFSET);
        if self.show_weight
            && let Some(shader) = ctx.shaders.get("overlay_paint_weight", shaders::paint_weight)
        {
            let (ps, root) = (&mut self.weight_ps, Pass::ROOT);
            ps.state_set(root, DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | depth | clip);
            ps.shader_set(root, &shader);
            res.bind(ps, root);
            let sampler = SamplerState { linear: true, ..SamplerState::DEFAULT };
            ps.bind_texture(root, 0, &res.weight_ramp_tx.sampled, sampler);
            // An arbitrary light, to hint at the shape behind the weights.
            let ([x, y, z], _) = blenlib::normalize_v3([0.0, 0.5, 0.86602]);
            ps.push_constant(root, "light_dir", [x, y, z, 0.0]);
            ps.push_constant(root, "opacity", s.weight_opacity);
            ps.push_constant(root, "fake_shading", s.shading_type != draw_type::WIRE);
            ps.push_constant(root, "draw_contours", false);
        }
        let root_name = "overlay_edit_mesh_skin_root";
        if let Some(shader) = ctx.shaders.get(root_name, || shaders::edit_object(root_name)) {
            let (ps, root) = (&mut self.skin_roots_ps, Pass::ROOT);
            ps.state_set(root, blended | DrawState::WRITE_DEPTH | clip);
            ps.shader_set(root, &shader);
            res.bind(ps, root);
        }
        start(&mut self.edges_ps, blended, ctx.shaders.get("overlay_edit_mesh_edge", shaders::mesh_edit_edge));
        common(&mut self.edges_ps, backwire_opacity, EDGE_NDC_OFFSET);
        self.edges_ps.push_constant(Pass::ROOT, "do_smooth_wire", state.prefs.smooth_edit_wire);
        self.edges_ps.push_constant(Pass::ROOT, "use_vertex_selection", self.select_vert);
        let points = blended | DrawState::WRITE_DEPTH;
        start(&mut self.verts_ps, points, ctx.shaders.get("overlay_edit_mesh_vert", shaders::mesh_edit_vert));
        common(&mut self.verts_ps, backwire_opacity, VERT_NDC_OFFSET);
        let facedot = ctx.shaders.get("overlay_edit_mesh_facedot", shaders::mesh_edit_facedot);
        start(&mut self.facedots_ps, points, facedot);
        common(&mut self.facedots_ps, backwire_opacity, VERT_NDC_OFFSET);

        // Normals: a sub-pass for each kind, when one is drawn.
        let mut pass_state = DrawState::WRITE_DEPTH | DrawState::WRITE_COLOR | depth | clip;
        if state.xray_flag_enabled {
            pass_state |= DrawState::BLEND_ALPHA;
        }
        let ps = &mut self.normals_ps;
        ps.state_set(Pass::ROOT, pass_state);
        res.bind(ps, Pass::ROOT);
        ps.bind_texture(Pass::ROOT, shaders::WIRE_DEPTH_SLOT, depth_tx, SamplerState::DEFAULT);
        self.normal_values = NormalValues {
            alpha: backwire_opacity,
            is_constant_screen_size: has(overlay_edit::CONSTANT_SCREEN_SIZE_NORMALS),
            retopology_offset,
            size: s.normals_length,
            screen_size: s.normals_constant_screen_size,
        };
    }

    /// `edit_object_sync`
    pub fn edit_object_sync(&mut self, ctx: &Context, mesh: &EditMeshBatches, has_cage: bool, handle: ResourceHandle) {
        let root = Pass::ROOT;
        if self.show_retopology
            && let Some(tris) = &mesh.tris
        {
            self.prepass_ps.draw(root, tris, handle, 0);
        }
        if let Some(weights) = mesh.weights.as_ref().filter(|_| self.show_weight) {
            self.weight_ps.draw(root, weights, handle, 0);
        }
        let kinds = [
            ("overlay_mesh_face_normal", &mesh.fdots),
            ("overlay_mesh_loop_normal", &mesh.corners),
            ("overlay_mesh_vert_normal", &mesh.vert_normals),
        ];
        for ((name, batch), show) in kinds.into_iter().zip(self.show_normals) {
            let Some(batch) = batch.as_ref().filter(|_| show) else { continue };
            let Some(shader) = ctx.shaders.get(name, || shaders::mesh_normal(name)) else { continue };
            let ps = &mut self.normals_ps;
            let sub = ps.sub(root, "Normals");
            ps.shader_set(sub, &shader);
            let v = self.normal_values;
            ps.push_constant(sub, "alpha", v.alpha);
            ps.push_constant(sub, "is_constant_screen_size_normals", v.is_constant_screen_size);
            ps.push_constant(sub, "normal_size", v.size);
            ps.push_constant(sub, "normal_screen_size", v.screen_size);
            ps.push_constant(sub, "retopology_offset", v.retopology_offset);
            ps.draw_expand(sub, batch, PrimType::Tris, 2, handle);
        }
        if let Some(lines) = &mesh.lines {
            self.edges_ps.draw_expand(root, lines, PrimType::Tris, 2, handle);
        }
        if let Some(tris) = &mesh.tris {
            let ps = if has_cage { &mut self.cages_ps } else { &mut self.faces_ps };
            ps.draw(root, tris, handle, 0);
        }
        if let Some(points) = mesh.points.as_ref().filter(|_| self.select_vert) {
            self.verts_ps.draw_expand(root, points, PrimType::Tris, 2, handle);
        }
        if let Some(dots) = mesh.fdots.as_ref().filter(|_| self.select_face_dots) {
            self.facedots_ps.draw_expand(root, dots, PrimType::Tris, 2, handle);
        }
        if let Some(roots) = &mesh.skin_roots {
            // Fifteen lines, each of two triangles.
            self.skin_roots_ps.draw_expand(root, roots, PrimType::Tris, 30, handle);
        }
    }

    /// What depends on the view.
    pub fn pre_draw(&mut self, ndc_offset_factor: f32) {
        for ps in
            [&mut self.faces_ps, &mut self.cages_ps, &mut self.edges_ps, &mut self.verts_ps, &mut self.facedots_ps]
        {
            ps.push_constant_update(Pass::ROOT, "ndc_offset_factor", ndc_offset_factor);
        }
    }

    /// `draw_line`: what is tested against depth.
    pub fn line_passes(&mut self) -> Vec<&mut Pass> {
        let mut passes = vec![&mut self.prepass_ps, &mut self.weight_ps];
        if !self.xray_enabled {
            passes.extend([&mut self.faces_ps, &mut self.cages_ps]);
        }
        if !self.xray_flag_enabled {
            passes.extend([&mut self.normals_ps, &mut self.edges_ps, &mut self.verts_ps]);
            passes.extend([&mut self.skin_roots_ps, &mut self.facedots_ps]);
        }
        passes
    }

    /// `draw_line_only`: with X-ray everything is seen, only fainter when it is behind something.
    pub fn line_only_passes(&mut self) -> Vec<&mut Pass> {
        let mut passes = Vec::new();
        if self.xray_enabled {
            passes.extend([&mut self.faces_ps, &mut self.cages_ps]);
        }
        if self.xray_flag_enabled {
            passes.extend([&mut self.normals_ps, &mut self.edges_ps, &mut self.verts_ps]);
            passes.extend([&mut self.skin_roots_ps, &mut self.facedots_ps]);
        }
        passes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_that_are_not_shown_are_masked() {
        assert_eq!(data_mask(0).to_le_bytes(), [0b1111_1001, 0b0001_1111, 0, 0]);
        let all = overlay_edit::FACES
            | overlay_edit::FREESTYLE_FACE
            | overlay_edit::FREESTYLE_EDGE
            | overlay_edit::SEAMS
            | overlay_edit::SHARP
            | overlay_edit::CREASES
            | overlay_edit::BWEIGHTS;
        assert_eq!(data_mask(all), u32::MAX);
    }
}
