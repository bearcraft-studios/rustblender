// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_facing.hh (v5.3.1).

//! Face orientation: the front of faces in one colour, their back in another.

use super::overlay_private::{Resources, State, overlay_flag};
use super::overlay_shader as shaders;
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::{Batch, Context};

#[derive(Debug)]
pub struct Facing {
    pub ps: Pass,
    pub enabled: bool,
}

impl Default for Facing {
    fn default() -> Self {
        Self { ps: Pass::main("Facing"), enabled: false }
    }
}

impl Facing {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        self.enabled = state.has(overlay_flag::FACE_ORIENTATION) && !state.xray_enabled;
        self.ps.init();
        if !self.enabled {
            return;
        }
        let Some(shader) = ctx.shaders.get("overlay_facing", shaders::facing) else { return };
        let is_solid = state.settings.shading_type == draw_type::SOLID;
        let cull = if is_solid && state.settings.backface_culling { DrawState::CULL_BACK } else { DrawState::NO_DRAW };
        let compare = if is_solid { DrawState::DEPTH_EQUAL } else { DrawState::DEPTH_LESS_EQUAL };
        let pass_state = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | compare | cull | state.clip_state();
        self.ps.state_set(Pass::ROOT, pass_state);
        self.ps.shader_set(Pass::ROOT, &shader);
        res.bind(&mut self.ps, Pass::ROOT);
    }

    /// Whether an object's faces are shown; `surface` is then drawn with [`Facing::draw`].
    #[must_use]
    pub fn wants(&self, ob: &ObjectRef) -> bool {
        self.enabled && ob.dt >= draw_type::SOLID
    }

    pub fn object_sync(&mut self, surface: &Batch, handle: ResourceHandle) {
        self.ps.draw(Pass::ROOT, surface, handle, 0);
    }
}
