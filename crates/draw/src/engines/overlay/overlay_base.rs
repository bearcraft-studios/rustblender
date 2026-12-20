// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_base.hh (v5.3.1).

//! What the overlays have in common.

use super::overlay_private::{ExtraInstanceBuf, Resources, State};
use super::overlay_shader as shaders;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use gpu::{Batch, Context};

/// Draws buffers of shapes made of lines, tested against depth.
pub fn shapes_end_sync(
    ctx: &Context,
    ps: &mut Pass,
    res: &Resources,
    state: &State,
    shapes: &mut [(&mut ExtraInstanceBuf, &Batch)],
) {
    let Some(shader) = ctx.shaders.get("overlay_extra", shaders::extra_shape) else { return };
    let pass_state = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL;
    let sub = ps.sub(Pass::ROOT, "shapes");
    ps.state_set(sub, pass_state | state.clip_state());
    ps.shader_set(sub, &shader);
    res.bind(ps, sub);
    for (buf, shape) in shapes {
        buf.end_sync(ctx, ps, sub, shape);
    }
}
