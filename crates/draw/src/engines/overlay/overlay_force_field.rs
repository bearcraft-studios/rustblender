// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_force_field.hh (v5.3.1).

//! Force fields and how far they reach.

use super::overlay_base::shapes_end_sync;
use super::overlay_object::ForceFieldData;
use super::overlay_private::{ExtraInstanceBuf, Resources, ShapeInstanceBuf, State};
use super::overlay_shader_shared::ExtraInstanceData;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use gpu::Context;

mod field {
    pub const FORCE: i64 = 1;
    pub const VORTEX: i64 = 2;
    pub const WIND: i64 = 4;
    pub const USEMAX: i64 = 1 << 0;
    pub const USEMIN: i64 = 1 << 8;
    pub const USEMAXR: i64 = 1 << 9;
    pub const USEMINR: i64 = 1 << 10;
    pub const FALL_SPHERE: i64 = 0;
    pub const FALL_TUBE: i64 = 1;
    pub const FALL_CONE: i64 = 2;
}

/// Force fields and how far they reach. Guides along curves wait for curves' paths.
#[derive(Debug)]
pub struct ForceFields {
    pub ps: Pass,
    force: ExtraInstanceBuf,
    wind: ExtraInstanceBuf,
    vortex: ExtraInstanceBuf,
    sphere_limit: ExtraInstanceBuf,
    tube_limit: ExtraInstanceBuf,
    cone_limit: ExtraInstanceBuf,
}

impl Default for ForceFields {
    fn default() -> Self {
        Self {
            ps: Pass::simple("ForceFields"),
            force: ShapeInstanceBuf::new("field_force_buf"),
            wind: ShapeInstanceBuf::new("field_wind_buf"),
            vortex: ShapeInstanceBuf::new("field_vortex_buf"),
            sphere_limit: ShapeInstanceBuf::new("field_sphere_limit_buf"),
            tube_limit: ShapeInstanceBuf::new("field_tube_limit_buf"),
            cone_limit: ShapeInstanceBuf::new("field_cone_limit_buf"),
        }
    }
}

impl ForceFields {
    pub fn begin_sync(&mut self) {
        self.ps.init();
        self.force.clear();
        self.wind.clear();
        self.vortex.clear();
        self.sphere_limit.clear();
        self.tube_limit.clear();
        self.cone_limit.clear();
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources) {
        let Some(pd) = &ob.overlay.field else { return };
        let base = ExtraInstanceData::new(&ob.object_to_world, res.object_background_blend_color(ob), 1.0);
        let sized = |size: [f32; 3]| {
            let mut data = base;
            for (column, s) in data.object_to_world.iter_mut().zip(size) {
                column[3] = s;
            }
            data
        };
        let d = ob.overlay.empty_drawsize;
        match pd.forcefield {
            field::FORCE => self.force.append(sized([d; 3])),
            field::WIND => self.wind.append(sized([d, d, pd.strength])),
            field::VORTEX => self.vortex.append(sized([d, if pd.strength < 0.0 { -d } else { d }, d])),
            _ => {}
        }
        for (dist_flag, rad_flag, dist, rad) in [
            (field::USEMAX, field::USEMAXR, pd.maxdist, pd.maxrad),
            (field::USEMIN, field::USEMINR, pd.mindist, pd.minrad),
        ] {
            self.limit(pd, pd.flag & dist_flag != 0, pd.flag & rad_flag != 0, dist, rad, &sized);
        }
    }

    fn limit(
        &mut self,
        pd: &ForceFieldData,
        use_dist: bool,
        use_rad: bool,
        dist: f32,
        rad: f32,
        sized: &dyn Fn([f32; 3]) -> ExtraInstanceData,
    ) {
        let distance = if use_dist { dist } else { 0.0 };
        let radius = if use_rad { rad } else { 1.0 };
        match pd.falloff {
            field::FALL_TUBE if use_dist || use_rad => self.tube_limit.append(sized([radius, radius, distance])),
            field::FALL_CONE if use_dist || use_rad => {
                let angle = radius.to_radians();
                let wide = distance * angle.sin();
                self.cone_limit.append(sized([wide, wide, distance * angle.cos()]));
            }
            field::FALL_SPHERE if use_dist => self.sphere_limit.append(sized([dist; 3])),
            _ => {}
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        let s = &res.shapes;
        let mut shapes = [
            (&mut self.force, &s.field_force),
            (&mut self.wind, &s.field_wind),
            (&mut self.vortex, &s.field_vortex),
            (&mut self.sphere_limit, &s.field_sphere_limit),
            (&mut self.tube_limit, &s.field_tube_limit),
            (&mut self.cone_limit, &s.field_cone_limit),
        ];
        shapes_end_sync(ctx, &mut self.ps, res, state, &mut shapes);
    }
}
