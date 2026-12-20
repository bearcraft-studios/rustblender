// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_light.hh (v5.3.1).

//! Lights: an icon of constant size, their reach and shape, and a line down to the floor.

use super::overlay_object::{LightData, OverlayData};
use super::overlay_private::{ExtraInstanceBuf, Resources, ShapeInstanceBuf, State, overlay_flag};
use super::overlay_shader as shaders;
use super::overlay_shader_shared::ExtraInstanceData;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::Context;

const LA_LOCAL: i64 = 0;
const LA_SUN: i64 = 1;
const LA_SPOT: i64 = 2;
const LA_AREA: i64 = 4;
const LA_AREA_SQUARE: i64 = 0;
const LA_AREA_RECT: i64 = 1;
const LA_AREA_ELLIPSE: i64 = 5;

#[derive(Debug)]
pub struct Lights {
    pub ps: Pass,
    enabled: bool,
    ground_line: ShapeInstanceBuf<[f32; 4]>,
    icon_inner: ExtraInstanceBuf,
    icon_outer: ExtraInstanceBuf,
    icon_sun_rays: ExtraInstanceBuf,
    point: ExtraInstanceBuf,
    sun: ExtraInstanceBuf,
    spot: ExtraInstanceBuf,
    spot_cone_back: ExtraInstanceBuf,
    spot_cone_front: ExtraInstanceBuf,
    area_disk: ExtraInstanceBuf,
    area_square: ExtraInstanceBuf,
}

impl Default for Lights {
    fn default() -> Self {
        Self {
            ps: Pass::simple("Lights"),
            enabled: false,
            ground_line: ShapeInstanceBuf::new("ground_line_buf"),
            icon_inner: ShapeInstanceBuf::new("icon_inner_buf"),
            icon_outer: ShapeInstanceBuf::new("icon_outer_buf"),
            icon_sun_rays: ShapeInstanceBuf::new("icon_sun_rays_buf"),
            point: ShapeInstanceBuf::new("point_buf"),
            sun: ShapeInstanceBuf::new("sun_buf"),
            spot: ShapeInstanceBuf::new("spot_buf"),
            spot_cone_back: ShapeInstanceBuf::new("spot_cone_back_buf"),
            spot_cone_front: ShapeInstanceBuf::new("spot_cone_front_buf"),
            area_disk: ShapeInstanceBuf::new("area_disk_buf"),
            area_square: ShapeInstanceBuf::new("area_square_buf"),
        }
    }
}

/// `rescale_m4`: the axes at lengths of their own, whatever they were.
fn rescale(m: &mut [[f32; 4]; 4], length: f32) {
    for axis in m.iter_mut().take(3) {
        let [x, y, z, _] = *axis;
        let (n, _) = blenlib::normalize_v3([x, y, z]);
        for (c, v) in axis.iter_mut().zip(n) {
            *c = v * length;
        }
    }
}

impl Lights {
    pub fn begin_sync(&mut self, state: &State) {
        self.enabled = state.show_extras();
        self.ps.init();
        self.ground_line.clear();
        for buf in [
            &mut self.icon_inner,
            &mut self.icon_outer,
            &mut self.icon_sun_rays,
            &mut self.point,
            &mut self.sun,
            &mut self.spot,
            &mut self.spot_cone_back,
            &mut self.spot_cone_front,
            &mut self.area_disk,
            &mut self.area_square,
        ] {
            buf.clear();
        }
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources, state: &State) {
        let OverlayData::Light(la) = &ob.overlay.data else { return };
        if !self.enabled {
            return;
        }
        let [r, g, b, _] = res.object_wire_color(ob);
        let mut data = ExtraInstanceData::new(&ob.object_to_world, [r, g, b, 1.0], 1.0);
        // The shader finds the light's reach in the matrix's last row.
        data.object_to_world[2][3] = la.clipsta;
        data.object_to_world[3][3] = la.att_dist;
        let [x, y, z, _] = data.object_to_world[3];
        self.ground_line.append([x, y, z, 0.0]);

        let [lr, lg, lb] = la.color;
        let coloured = |d: ExtraInstanceData| {
            if state.has(overlay_flag::SHOW_LIGHT_COLORS) { d.with_color([lr, lg, lb, 1.0]) } else { d }
        };
        self.icon_outer.append(data);
        self.icon_inner.append(coloured(data));
        match la.kind {
            LA_LOCAL => {
                data.object_to_world[0][3] = la.radius;
                data.object_to_world[1][3] = la.radius;
                self.point.append(data);
            }
            LA_SUN => {
                self.sun.append(data);
                self.icon_sun_rays.append(coloured(data));
            }
            LA_SPOT => self.spot_sync(data, la),
            LA_AREA => {
                let [size_x, size_y] = la.area_size;
                let uniform = !matches!(la.area_shape, LA_AREA_RECT | LA_AREA_ELLIPSE);
                data.object_to_world[0][3] = size_x;
                data.object_to_world[1][3] = if uniform { size_x } else { size_y };
                let is_square = matches!(la.area_shape, LA_AREA_SQUARE | LA_AREA_RECT);
                if is_square { self.area_square.append(data) } else { self.area_disk.append(data) }
            }
            _ => {}
        }
    }

    fn spot_sync(&mut self, mut data: ExtraInstanceData, la: &LightData) {
        // Cones are ten units long, at any scale.
        rescale(&mut data.object_to_world, 10.0);
        let a = (la.spotsize * 0.5).cos();
        let b = la.spotblend;
        let c = a * b - a - b;
        let (a2, c2) = (a * a, c * c);
        // Where the light starts to fade.
        data.object_to_world[0][3] = a;
        data.object_to_world[1][3] = ((a2 - a2 * c2) / (c2 - a2 * c2)).sqrt();
        // The opacity carries the size, and its sign says so.
        data.color[3] = -la.radius.max(f32::MIN_POSITIVE);
        self.spot.append(data);
        if la.show_cone {
            self.spot_cone_front.append(data.with_color([0.0, 0.0, 0.0, 0.5]));
            self.spot_cone_back.append(data.with_color([1.0, 1.0, 1.0, 0.3]));
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        if !self.enabled {
            return;
        }
        let shapes = &res.shapes;
        res.bind(&mut self.ps, Pass::ROOT);
        let depth = DrawState::WRITE_COLOR | DrawState::DEPTH_LESS_EQUAL;
        let clip = state.clip_state();
        if let Some(shader) = ctx.shaders.get("overlay_extra_spot_cone", shaders::light_spot_cone) {
            for (buf, cull) in
                [(&mut self.spot_cone_front, DrawState::CULL_FRONT), (&mut self.spot_cone_back, DrawState::CULL_BACK)]
            {
                let sub = self.ps.sub(Pass::ROOT, "spot_cone");
                self.ps.state_set(sub, depth | DrawState::BLEND_ALPHA | cull | clip);
                self.ps.shader_set(sub, &shader);
                buf.end_sync(ctx, &mut self.ps, sub, &shapes.light_spot_volume);
            }
        }
        if let Some(shader) = ctx.shaders.get("overlay_extra", shaders::extra_shape) {
            let sub = self.ps.sub(Pass::ROOT, "light_shapes");
            self.ps.state_set(sub, depth | DrawState::WRITE_DEPTH | clip);
            self.ps.shader_set(sub, &shader);
            // The names are the wrong way round in the original too.
            self.icon_inner.end_sync(ctx, &mut self.ps, sub, &shapes.light_icon_outer_lines);
            self.icon_outer.end_sync(ctx, &mut self.ps, sub, &shapes.light_icon_inner_lines);
            self.icon_sun_rays.end_sync(ctx, &mut self.ps, sub, &shapes.light_icon_sun_rays);
            self.point.end_sync(ctx, &mut self.ps, sub, &shapes.light_point_lines);
            self.sun.end_sync(ctx, &mut self.ps, sub, &shapes.light_sun_lines);
            self.spot.end_sync(ctx, &mut self.ps, sub, &shapes.light_spot_lines);
            self.area_disk.end_sync(ctx, &mut self.ps, sub, &shapes.light_area_disk_lines);
            self.area_square.end_sync(ctx, &mut self.ps, sub, &shapes.light_area_square_lines);
        }
        if let Some(shader) = ctx.shaders.get("overlay_extra_groundline", shaders::extra_ground_line) {
            let sub = self.ps.sub(Pass::ROOT, "ground_line");
            self.ps.state_set(sub, depth | DrawState::WRITE_DEPTH | DrawState::BLEND_ALPHA | clip);
            self.ps.shader_set(sub, &shader);
            self.ground_line.end_sync(ctx, &mut self.ps, sub, &shapes.ground_line);
        }
    }
}
