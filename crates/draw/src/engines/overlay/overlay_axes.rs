// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_axes.hh (v5.3.1).

//! Axes of objects that show them.

use super::overlay_base::shapes_end_sync;
use super::overlay_private::{ExtraInstanceBuf, Resources, ShapeInstanceBuf, State};
use super::overlay_shader_shared::ExtraInstanceData;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use gpu::Context;

/// `Object.dtx`.
const OB_AXIS: i64 = 1 << 1;

#[derive(Debug)]
pub struct Axes {
    pub ps: Pass,
    axes: ExtraInstanceBuf,
}

impl Default for Axes {
    fn default() -> Self {
        Self { ps: Pass::simple("Axes"), axes: ShapeInstanceBuf::new("object_axes") }
    }
}

impl Axes {
    pub fn begin_sync(&mut self) {
        self.ps.init();
        self.axes.clear();
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources) {
        if ob.dtx & OB_AXIS != 0 {
            self.axes.append(ExtraInstanceData::new(&ob.object_to_world, res.object_wire_color(ob), 1.0));
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        shapes_end_sync(ctx, &mut self.ps, res, state, &mut [(&mut self.axes, &res.shapes.arrows)]);
    }
}
