// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Copies of depth textures, also where the GPU's interface copies only colours.

use super::draw_state::DrawState;
use gpu::{Context, FrameBuffer, Frequency, PrimType, SamplerState, ShaderCreateInfo, Texture, TextureType};

#[must_use]
pub fn depth_copy_info() -> ShaderCreateInfo {
    let file = "draw_depth_copy.wgsl";
    ShaderCreateInfo::new("draw_depth_copy").vertex(file, "fullscreen_vertex").fragment(file, "depth_copy", 0).texture(
        0,
        "depth_tx",
        TextureType::Depth2D,
        Frequency::Pass,
    )
}

/// Copies `src` into `dst`, which has the same size and format. Where the depth has to be drawn
/// ([`gpu::Capabilities::depth_copies`]), the stencil values of `dst` stay as they are, and nothing
/// is bound afterwards.
pub fn depth_copy(ctx: &mut Context, dst: &Texture, src: &Texture) {
    if ctx.caps.depth_copies {
        ctx.texture_copy(&dst.raw, &src.raw);
        return;
    }
    let Some(shader) = ctx.shaders.get("draw_depth_copy", depth_copy_info) else { return };
    ctx.unbind_all();
    ctx.bind_texture(0, &src.sampled, SamplerState::DEFAULT);
    ctx.render_pass(&FrameBuffer::new("Depth Copy", dst.size).depth(dst), |p| {
        p.set_shader(&shader);
        p.set_state((DrawState::WRITE_DEPTH | DrawState::DEPTH_ALWAYS).to_gpu());
        p.draw_procedural(PrimType::Tris, 0..3, 0..1);
    });
    ctx.unbind_all();
}
