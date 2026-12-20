// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_lightprobe.hh (v5.3.1).

//! Light probes: an icon, what they influence, and the sample points of volumes.

use super::overlay_object::{LightProbeData, OverlayData};
use super::overlay_private::{ExtraInstanceBuf, FrameTextures, Resources, ShapeInstanceBuf, State, WireTheme};
use super::overlay_shader as shaders;
use super::overlay_shader_shared::ExtraInstanceData;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use blenlib::Float4x4;
use gpu::{Context, PrimType, SamplerState};

mod probe {
    pub const TYPE_SPHERE: i64 = 0;
    pub const TYPE_PLANE: i64 = 1;
    pub const TYPE_VOLUME: i64 = 2;
    pub const FLAG_CUSTOM_PARALLAX: i64 = 1 << 0;
    pub const FLAG_SHOW_INFLUENCE: i64 = 1 << 1;
    pub const FLAG_SHOW_PARALLAX: i64 = 1 << 2;
    pub const FLAG_SHOW_CLIP_DIST: i64 = 1 << 3;
    pub const SHAPE_BOX: i64 = 1;
}

#[derive(Debug)]
pub struct LightProbes {
    pub ps: Pass,
    pub ps_dots: Pass,
    enabled: bool,
    ground_line: ShapeInstanceBuf<[f32; 4]>,
    probe_cube: ExtraInstanceBuf,
    probe_planar: ExtraInstanceBuf,
    probe_grid: ExtraInstanceBuf,
    cube: ExtraInstanceBuf,
    sphere: ExtraInstanceBuf,
    single_arrow: ExtraInstanceBuf,
}

impl Default for LightProbes {
    fn default() -> Self {
        Self {
            ps: Pass::simple("LightProbe"),
            ps_dots: Pass::simple("LightProbe.Dots"),
            enabled: false,
            ground_line: ShapeInstanceBuf::new("ground_line_buf"),
            probe_cube: ShapeInstanceBuf::new("probe_cube_buf"),
            probe_planar: ShapeInstanceBuf::new("probe_planar_buf"),
            probe_grid: ShapeInstanceBuf::new("probe_grid_buf"),
            cube: ShapeInstanceBuf::new("cube_buf"),
            sphere: ShapeInstanceBuf::new("sphere_buf"),
            single_arrow: ShapeInstanceBuf::new("single_arrow_buf"),
        }
    }
}

impl LightProbes {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, tx: &FrameTextures, state: &State) {
        self.enabled = state.show_extras();
        self.ps.init();
        self.ps_dots.init();
        self.ground_line.clear();
        for buf in [
            &mut self.probe_cube,
            &mut self.probe_planar,
            &mut self.probe_grid,
            &mut self.cube,
            &mut self.sphere,
            &mut self.single_arrow,
        ] {
            buf.clear();
        }
        if self.enabled
            && let Some(shader) = ctx.shaders.get("overlay_extra_grid", shaders::extra_grid)
        {
            self.ps_dots.state_set(Pass::ROOT, DrawState::WRITE_COLOR | state.clip_state());
            self.ps_dots.shader_set(Pass::ROOT, &shader);
            res.bind(&mut self.ps_dots, Pass::ROOT);
            self.ps_dots.bind_texture(Pass::ROOT, 0, &tx.depth.sampled, SamplerState::DEFAULT);
        }
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources) {
        let OverlayData::LightProbe(prb) = &ob.overlay.data else { return };
        if !self.enabled {
            return;
        }
        match prb.kind {
            probe::TYPE_SPHERE => self.sphere_sync(ob, prb, res),
            probe::TYPE_VOLUME => self.volume_sync(ob, prb, res),
            probe::TYPE_PLANE => self.plane_sync(ob, prb, res),
            _ => {}
        }
    }

    fn sphere_sync(&mut self, ob: &ObjectRef, prb: &LightProbeData, res: &Resources) {
        let color = res.object_wire_color(ob);
        let has = |flag: i64| prb.flag & flag != 0;
        let mut data = ExtraInstanceData::new(&ob.object_to_world, color, 1.0);
        let clipping = has(probe::FLAG_SHOW_CLIP_DIST);
        data.object_to_world[2][3] = if clipping { prb.clipsta } else { -1.0 };
        data.object_to_world[3][3] = if clipping { prb.clipend } else { -1.0 };
        self.probe_cube.append(data);
        let [x, y, z, _] = data.object_to_world[3];
        self.ground_line.append([x, y, z, 0.0]);
        let mut shape = |is_box: bool, size: f32| {
            let data = ExtraInstanceData::new(&ob.object_to_world, color, size);
            if is_box { self.cube.append(data) } else { self.sphere.append(data) }
        };
        if has(probe::FLAG_SHOW_INFLUENCE) {
            let is_box = prb.attenuation_type == probe::SHAPE_BOX;
            shape(is_box, prb.distinf);
            shape(is_box, prb.distinf * (1.0 - prb.falloff));
        }
        if has(probe::FLAG_SHOW_PARALLAX) {
            let dist = if has(probe::FLAG_CUSTOM_PARALLAX) { prb.distpar } else { prb.distinf };
            shape(prb.parallax_type == probe::SHAPE_BOX, dist);
        }
    }

    fn volume_sync(&mut self, ob: &ObjectRef, prb: &LightProbeData, res: &Resources) {
        let color = res.object_wire_color(ob);
        let mut data = ExtraInstanceData::new(&ob.object_to_world, color, 1.0);
        let clipping = prb.flag & probe::FLAG_SHOW_CLIP_DIST != 0;
        data.object_to_world[2][3] = if clipping { 0.0 } else { -1.0 };
        data.object_to_world[3][3] = if clipping { prb.clipend } else { -1.0 };
        self.probe_grid.append(data);

        // The size of a surfel, in the volume's corner.
        let [ax, ay, az, _] = ob.object_to_world.0;
        let axes_len = [ax, ay, az].map(|a| blenlib::len_v3([a[0], a[1], a[2]]));
        let max_len = axes_len.iter().copied().fold(0.0, f32::max);
        let density = 0.5 / prb.grid_surfel_density.max(1) as f32;
        let [sx, sy, sz] = axes_len.map(|l| density * (max_len / l));
        let surfel = Float4x4([
            [sx, 0.0, 0.0, 0.0],
            [0.0, sy, 0.0, 0.0],
            [0.0, 0.0, sz, 0.0],
            [-1.0 + sx, -1.0 + sy, -1.0 + sz, 1.0],
        ]);
        self.cube.append(ExtraInstanceData::new(&ob.object_to_world.mul(&surfel), color, 1.0));
        if prb.flag & probe::FLAG_SHOW_INFLUENCE != 0 {
            self.cube.append(ExtraInstanceData::new(&ob.object_to_world, color, 1.0));
        }
        if ob.is_selected {
            let [nx, ny, nz] = prb.grid_resolution;
            let mut m = ob.object_to_world.0;
            m[0][3] = nx as f32;
            m[1][3] = ny as f32;
            m[2][3] = nz as f32;
            m[3][3] = if res.object_wire_theme(ob) == WireTheme::Active { 1.0 } else { 2.0 };
            let cells = (nx * ny * nz).clamp(0, 1 << 24) as u32;
            self.ps_dots.push_constant(Pass::ROOT, "grid_model_matrix", m);
            self.ps_dots.draw_procedural(Pass::ROOT, PrimType::Tris, 1, cells * 6);
        }
    }

    fn plane_sync(&mut self, ob: &ObjectRef, prb: &LightProbeData, res: &Resources) {
        let mut data = ExtraInstanceData::new(&ob.object_to_world, res.object_wire_color(ob), 1.0);
        self.probe_planar.append(data);
        let mut z_axis = |z: [f32; 3], data: &mut ExtraInstanceData| {
            for (c, v) in data.object_to_world[2].iter_mut().zip(z) {
                *c = v;
            }
            self.cube.append(*data);
        };
        let [_, _, [x, y, z, _], _] = ob.object_to_world.0;
        let (normal, _) = blenlib::normalize_v3([x, y, z]);
        if prb.flag & probe::FLAG_SHOW_INFLUENCE != 0 {
            z_axis(normal.map(|c| c * prb.distinf), &mut data);
            z_axis(normal.map(|c| c * prb.distinf * (1.0 - prb.falloff)), &mut data);
        }
        z_axis([0.0; 3], &mut data);
        for (column, from) in data.object_to_world.iter_mut().zip(ob.object_to_world.0).take(3) {
            let (n, _) = blenlib::normalize_v3([from[0], from[1], from[2]]);
            for (c, v) in column.iter_mut().zip(n) {
                *c = v;
            }
        }
        data.object_to_world[3][3] = ob.overlay.empty_drawsize;
        self.single_arrow.append(data);
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        if !self.enabled {
            return;
        }
        let shapes = &res.shapes;
        res.bind(&mut self.ps, Pass::ROOT);
        let pass_state =
            DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL | state.clip_state();
        if let Some(shader) = ctx.shaders.get("overlay_extra", shaders::extra_shape) {
            let sub = self.ps.sub(Pass::ROOT, "empties");
            self.ps.state_set(sub, pass_state);
            self.ps.shader_set(sub, &shader);
            self.probe_cube.end_sync(ctx, &mut self.ps, sub, &shapes.lightprobe_cube);
            self.probe_planar.end_sync(ctx, &mut self.ps, sub, &shapes.lightprobe_planar);
            self.probe_grid.end_sync(ctx, &mut self.ps, sub, &shapes.lightprobe_grid);
            self.cube.end_sync(ctx, &mut self.ps, sub, &shapes.cube);
            self.sphere.end_sync(ctx, &mut self.ps, sub, &shapes.empty_sphere);
            self.single_arrow.end_sync(ctx, &mut self.ps, sub, &shapes.single_arrow);
        }
        if let Some(shader) = ctx.shaders.get("overlay_extra_groundline", shaders::extra_ground_line) {
            let sub = self.ps.sub(Pass::ROOT, "ground_line");
            self.ps.state_set(sub, pass_state | DrawState::BLEND_ALPHA);
            self.ps.shader_set(sub, &shader);
            self.ground_line.end_sync(ctx, &mut self.ps, sub, &shapes.ground_line);
        }
    }
}
