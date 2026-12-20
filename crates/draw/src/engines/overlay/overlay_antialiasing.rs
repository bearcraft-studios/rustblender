// SPDX-FileCopyrightText: 2019 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_antialiasing.hh (v5.3.1).

//! Smooths the overlays' lines and puts them into the picture of what is drawn over the view.

use super::overlay_private::{FrameTextures, Resources, State, view_axis};
use super::overlay_shader as shaders;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::{Context, PrimType, SamplerState};

#[derive(Debug)]
pub struct AntiAliasing {
    pub ps: Pass,
}

impl Default for AntiAliasing {
    fn default() -> Self {
        Self { ps: Pass::simple("AntiAliasing") }
    }
}

impl AntiAliasing {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, tx: &FrameTextures, state: &State) {
        let ps = &mut self.ps;
        ps.init();
        let Some(shader) = ctx.shaders.get("overlay_antialiasing_pipeline", shaders::anti_aliasing) else { return };
        // Not in views along an axis, whose grid would be taken for the background.
        let do_background_fetch =
            state.xray_enabled_and_not_wire && (state.is_persp || state.settings.view == view_axis::USER);
        ps.state_set(Pass::ROOT, DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA_PREMUL);
        ps.shader_set(Pass::ROOT, &shader);
        res.bind(ps, Pass::ROOT);
        ps.bind_texture(Pass::ROOT, 0, &tx.depth_target.sampled, SamplerState::DEFAULT);
        ps.bind_texture(Pass::ROOT, 1, &tx.overlay.sampled, SamplerState::DEFAULT);
        ps.bind_texture(Pass::ROOT, 2, &tx.line.sampled, SamplerState::DEFAULT);
        ps.push_constant(Pass::ROOT, "do_smooth_lines", state.prefs.smooth_wire);
        ps.push_constant(Pass::ROOT, "do_background_fetch", do_background_fetch);
        ps.draw_procedural(Pass::ROOT, PrimType::Tris, 1, 3);
    }
}
