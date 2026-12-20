// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_fade.hh (v5.3.1).

//! Fades objects that are not being edited. What an armature in pose mode fades comes with the
//! modifiers that tell which meshes it moves.

use super::overlay_private::{Resources, State, background, overlay_flag};
use super::overlay_shader as shaders;
use super::overlay_shader_shared::linear;
use crate::intern::draw_context::{ObjectRef, draw_type, object_mode};
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::{Batch, Context};

#[derive(Debug)]
pub struct Fade {
    pub ps: Pass,
    enabled: bool,
}

impl Default for Fade {
    fn default() -> Self {
        Self { ps: Pass::main("FadeGeometry"), enabled: false }
    }
}

impl Fade {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        self.enabled = !state.xray_enabled && state.has(overlay_flag::FADE_INACTIVE);
        self.ps.init();
        if !self.enabled {
            return;
        }
        let Some(shader) = ctx.shaders.get("overlay_uniform_color", shaders::uniform_color) else { return };
        let pass_state = DrawState::WRITE_COLOR | DrawState::DEPTH_LESS_EQUAL | DrawState::BLEND_ALPHA;
        self.ps.state_set(Pass::ROOT, pass_state | state.clip_state());
        self.ps.shader_set(Pass::ROOT, &shader);
        res.bind(&mut self.ps, Pass::ROOT);
        let mut color = res.background_color(state);
        color[3] = state.settings.fade_alpha;
        if state.settings.background_type == background::THEME {
            color = linear(color);
        }
        self.ps.push_constant(Pass::ROOT, "ucolor", color);
    }

    /// `overlay_should_fade_object`
    #[must_use]
    pub fn wants(&self, ob: &ObjectRef, state: &State) -> bool {
        let Some((active, mode)) = state.active_object else { return false };
        if !self.enabled || ob.dt < draw_type::WIRE || matches!(mode, object_mode::OBJECT | object_mode::POSE) {
            return false;
        }
        // `effective_mode`: several objects can be edited at once, but only one painted.
        let effective = if mode == object_mode::EDIT {
            mode & ob.mode
        } else if active == ob.object {
            ob.mode
        } else {
            object_mode::OBJECT
        };
        effective != mode
    }

    pub fn object_sync(&mut self, surface: &Batch, handle: ResourceHandle) {
        self.ps.draw(Pass::ROOT, surface, handle, 0);
    }
}
