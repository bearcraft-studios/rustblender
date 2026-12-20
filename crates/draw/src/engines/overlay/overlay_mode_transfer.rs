// SPDX-FileCopyrightText: 2023-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_mode_transfer.hh and .cc (v5.3.1).

//! Makes the object flash that a mode was just handed over to.

use super::overlay_private::{Resources, State};
use super::overlay_shader as shaders;
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::{Batch, Context};

/// How opaque the flash is at its brightest.
const FLASH_ALPHA: f32 = 0.25;

#[derive(Debug)]
pub struct ModeTransfer {
    pub ps: Pass,
    color: [f32; 4],
}

impl Default for ModeTransfer {
    fn default() -> Self {
        Self { ps: Pass::simple("ModeTransfer"), color: [0.0; 4] }
    }
}

/// How strong an object's flash is now, if it has one; `factors` has the names and 1 down to 0.
#[must_use]
pub fn factor(factors: &[(String, f32)], ob: &ObjectRef) -> Option<f32> {
    factors.iter().find(|(name, _)| *name == ob.id_name).map(|(_, f)| *f)
}

impl ModeTransfer {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, state: &State, is_flashing: bool) {
        self.ps.init();
        if !is_flashing {
            return;
        }
        let Some(shader) = ctx.shaders.get("overlay_uniform_color", shaders::uniform_color) else { return };
        // The colour is multiplied with its alpha, and blended by what merges the overlays.
        let pass_state = DrawState::WRITE_COLOR | DrawState::DEPTH_LESS_EQUAL | DrawState::WRITE_DEPTH;
        self.ps.state_set(Pass::ROOT, pass_state | state.clip_state());
        self.ps.shader_set(Pass::ROOT, &shader);
        res.bind(&mut self.ps, Pass::ROOT);
        self.color = res.theme().colors.vert_select;
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, surface: &Batch, factor: f32, handle: ResourceHandle) {
        if ob.dt < draw_type::WIRE {
            return;
        }
        let alpha = factor * FLASH_ALPHA;
        let [r, g, b, _] = self.color;
        let sub = self.ps.sub(Pass::ROOT, "flash");
        self.ps.push_constant(sub, "ucolor", [r * alpha, g * alpha, b * alpha, alpha]);
        self.ps.draw(sub, surface, handle, 0);
    }
}
