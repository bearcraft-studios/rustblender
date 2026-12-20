// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_origin.hh (v5.3.1).

//! Dots at the origins of objects: of selected ones, or of all.

use super::overlay_private::{PrimitiveBuf, Resources, State, overlay_flag, view_flag};
use super::overlay_shader as shaders;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::Context;

#[derive(Debug)]
pub struct Origins {
    pub ps: Pass,
    enabled: bool,
    points: PrimitiveBuf,
}

impl Default for Origins {
    fn default() -> Self {
        Self { ps: Pass::simple("Origins"), enabled: false, points: PrimitiveBuf::points("point_buf_") }
    }
}

impl Origins {
    pub fn begin_sync(&mut self, state: &State) {
        self.enabled = !state.is_paint_mode && !state.has(overlay_flag::HIDE_OBJECT_ORIGINS);
        self.points.clear();
        self.ps.init();
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources, state: &State) {
        if !self.enabled {
            return;
        }
        let c = &res.theme().colors;
        let is_library = ob.library.is_some();
        let color = if ob.is_active {
            c.active_object
        } else if ob.is_selected {
            if is_library { c.library_select } else { c.object_select }
        } else if state.settings.v3d_flag & view_flag::DRAW_CENTERS != 0 {
            if is_library { c.library } else { c.deselect }
        } else {
            return;
        };
        let [.., [x, y, z, _]] = ob.object_to_world.0;
        self.points.point([x, y, z], color);
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        if !self.enabled {
            return;
        }
        let Some(shader) = ctx.shaders.get("overlay_extra_point", shaders::extra_point) else { return };
        self.ps.state_set(Pass::ROOT, DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA | state.clip_state());
        self.ps.shader_set(Pass::ROOT, &shader);
        res.bind(&mut self.ps, Pass::ROOT);
        self.points.end_sync(ctx, &mut self.ps, Pass::ROOT);
    }
}
