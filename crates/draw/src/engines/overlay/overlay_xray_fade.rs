// SPDX-FileCopyrightText: 2019 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_xray_fade.hh (v5.3.1).

//! With X-ray, overlays are drawn through surfaces; this dims those that are behind one.

use super::overlay_private::{FrameTextures, Resources, State};
use super::overlay_shader as shaders;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::{Context, PrimType, SamplerState};

#[derive(Debug)]
pub struct XrayFade {
    pub ps: Pass,
}

impl Default for XrayFade {
    fn default() -> Self {
        Self { ps: Pass::simple("XrayFade") }
    }
}

impl XrayFade {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, tx: &FrameTextures, state: &State) {
        let ps = &mut self.ps;
        ps.init();
        if !state.xray_enabled || state.xray_opacity <= 0.0 {
            return;
        }
        let Some(shader) = ctx.shaders.get("overlay_xray_fade_pipeline", shaders::xray_fade) else { return };
        ps.state_set(Pass::ROOT, DrawState::WRITE_COLOR | DrawState::BLEND_MUL);
        ps.shader_set(Pass::ROOT, &shader);
        res.bind(ps, Pass::ROOT);
        for (slot, t) in [&tx.depth, &tx.depth_in_front, &tx.depth_target, &tx.depth_target_in_front].iter().enumerate()
        {
            ps.bind_texture(Pass::ROOT, slot as u32, &t.sampled, SamplerState::DEFAULT);
        }
        ps.push_constant(Pass::ROOT, "opacity", 1.0 - state.xray_opacity);
        ps.draw_procedural(Pass::ROOT, PrimType::Tris, 1, 3);
    }
}
