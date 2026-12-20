// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_background.hh (v5.3.1).

//! What is behind everything: a colour, a gradient or a checkerboard.

use super::overlay_private::{FrameTextures, Resources, State, background};
use super::overlay_shader as shaders;
use super::overlay_shader_shared::background_type;
use crate::intern::draw_context::draw_type;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::{Context, PrimType, SamplerState};

#[derive(Debug)]
pub struct Background {
    pub ps: Pass,
}

impl Default for Background {
    fn default() -> Self {
        Self { ps: Pass::simple("Background") }
    }
}

impl Background {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, tx: &FrameTextures, state: &State) {
        // The theme's kinds of background.
        const GRADIENT_LINEAR: i8 = 1;
        const GRADIENT_RADIAL: i8 = 2;
        let s = &state.settings;
        let is_solid = s.shading_type <= draw_type::SOLID;
        let opaque = |[r, g, b]: [f32; 3]| [r, g, b, 1.0];
        let (kind, color) = match (s.background_type, state.world_color) {
            _ if !state.draw_background && state.is_viewport_image_render => {
                (background_type::SOLID, [0.0, 0.0, 0.0, 1.0])
            }
            _ if !state.draw_background => (background_type::CHECKER, [0.0; 4]),
            (background::WORLD, Some(world)) if is_solid => (background_type::SOLID, opaque(world)),
            (background::VIEWPORT, _) if is_solid => (background_type::SOLID, opaque(s.background_color)),
            _ => match res.theme_background_type() {
                GRADIENT_LINEAR => (background_type::GRADIENT, [0.0; 4]),
                GRADIENT_RADIAL => (background_type::RADIAL, [0.0; 4]),
                _ => (background_type::SOLID, [0.0; 4]),
            },
        };
        let ps = &mut self.ps;
        ps.init();
        let Some(shader) = ctx.shaders.get("overlay_background", shaders::background_fill) else { return };
        ps.state_set(Pass::ROOT, DrawState::WRITE_COLOR | DrawState::BLEND_BACKGROUND);
        ps.shader_set(Pass::ROOT, &shader);
        res.bind(ps, Pass::ROOT);
        ps.bind_texture(Pass::ROOT, 0, &tx.color_render.sampled, SamplerState::DEFAULT);
        ps.bind_texture(Pass::ROOT, 1, &tx.depth.sampled, SamplerState::DEFAULT);
        ps.push_constant(Pass::ROOT, "color_override", color);
        ps.push_constant(Pass::ROOT, "bg_type", kind);
        ps.draw_procedural(Pass::ROOT, PrimType::Tris, 1, 3);
    }
}
