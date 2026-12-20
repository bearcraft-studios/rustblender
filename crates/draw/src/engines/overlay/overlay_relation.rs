// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_relation.hh (v5.3.1).

//! Lines to parents and to constraints' targets.

use super::overlay_private::{PrimitiveBuf, Resources, State, view_flag};
use super::overlay_shader as shaders;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::Context;

/// Dashed lines to parents and to what constraints follow. Hooks and rigid body constraints wait
/// for modifiers and physics.
#[derive(Debug)]
pub struct Relations {
    pub ps: Pass,
    enabled: bool,
    lines: PrimitiveBuf,
}

impl Default for Relations {
    fn default() -> Self {
        Self { ps: Pass::simple("Relations"), enabled: false, lines: PrimitiveBuf::lines("relations_buf_") }
    }
}

impl Relations {
    pub fn begin_sync(&mut self, state: &State) {
        self.enabled = state.settings.v3d_flag & view_flag::HIDE_HELPLINES == 0 && !state.hide_overlays;
        self.ps.init();
        self.lines.clear();
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources) {
        if !self.enabled {
            return;
        }
        let colors = &res.theme().colors;
        let [.., [x, y, z, _]] = ob.object_to_world.0;
        if let Some(parent) = ob.overlay.parent_origin {
            self.lines.line([x, y, z], parent, colors.wire);
        }
        for target in &ob.overlay.constraint_targets {
            self.lines.line(*target, [x, y, z], colors.grid_axis_z);
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        if !self.enabled {
            return;
        }
        let Some(shader) = ctx.shaders.get("overlay_extra_wire", shaders::extra_wire) else { return };
        let pass_state = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL;
        self.ps.state_set(Pass::ROOT, pass_state | state.clip_state());
        self.ps.shader_set(Pass::ROOT, &shader);
        res.bind(&mut self.ps, Pass::ROOT);
        self.lines.end_sync(ctx, &mut self.ps, Pass::ROOT);
    }
}
