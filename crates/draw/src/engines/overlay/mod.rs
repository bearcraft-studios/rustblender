// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What is drawn over the engines' picture. **Until the original's overlay engine
//! (`source/blender/draw/engines/overlay`) is ported** there are stand-ins for the parts a view
//! cannot do without: the theme's background, the floor grid, and outlines of selected objects.

use crate::engines::workbench::ViewportTextures;
use crate::intern::draw_manager::Manager;
use crate::intern::draw_shader_shared::DRW_OBJ_INFOS_SLOT;
use crate::intern::draw_state::DrawState;
use crate::intern::draw_view::View;
use crate::theme;
use blenlib::Float4x4;
use bytemuck::{Pod, Zeroable};
use gpu::UniformBuffer;
use gpu::state::DepthTest;
use gpu::{Context, FrameBuffer, Frequency, PrimType, PushType, SamplerState, ShaderCreateInfo, Texture, TextureType};

pub const SOURCES: &[(&str, &str)] = &[
    ("overlay_grid.wgsl", include_str!("shaders/overlay_grid.wgsl")),
    ("overlay_until_ported.wgsl", include_str!("shaders/overlay_until_ported.wgsl")),
];

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
struct GridData {
    inv_view_proj: [[f32; 4]; 4],
    view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    grid: [f32; 4],
    emphasis: [f32; 4],
    axis_x: [f32; 4],
    axis_y: [f32; 4],
    params: [f32; 4],
}

const FILE: &str = "overlay_until_ported.wgsl";

fn grid() -> ShaderCreateInfo {
    ShaderCreateInfo::new("overlay_grid")
        .vertex("overlay_grid.wgsl", "grid_vert")
        .fragment("overlay_grid.wgsl", "grid_frag", 1)
        .uniform(0, "g", "GridData")
}

fn background() -> ShaderCreateInfo {
    ShaderCreateInfo::new("overlay_background")
        .vertex(FILE, "fullscreen_vertex")
        .fragment(FILE, "background_frag", 1)
        .define("BACKGROUND")
        .push_constant("color", PushType::Vec4, 0)
}

fn outline_select() -> ShaderCreateInfo {
    ShaderCreateInfo::new("overlay_outline_select")
        .vertex(FILE, "fullscreen_vertex")
        .fragment(FILE, "outline_select_frag", 1)
        .define("OUTLINE_SELECT")
        .texture(0, "object_id_tx", TextureType::Uint2D, Frequency::Pass)
        .storage(DRW_OBJ_INFOS_SLOT, "infos_buf", "array<ObjectInfos>", Frequency::Pass)
        .push_constant("active_color", PushType::Vec4, 0)
        .push_constant("selected", PushType::Vec4, 0)
}

fn output() -> ShaderCreateInfo {
    ShaderCreateInfo::new("viewport_output")
        .vertex(FILE, "fullscreen_vertex")
        .fragment(FILE, "output_frag", 1)
        .define("OUTPUT")
        .texture(0, "color_tx", TextureType::Float2D, Frequency::Pass)
}

/// Every shader here, to check them all.
#[must_use]
pub fn all() -> Vec<ShaderCreateInfo> {
    vec![grid(), background(), outline_select(), output()]
}

/// The stand-ins' state.
#[derive(Debug)]
pub struct Overlays {
    grid_buf: UniformBuffer<GridData>,
}

impl Overlays {
    #[must_use]
    pub fn new(device: &wgpu::Device) -> Self {
        Self { grid_buf: UniformBuffer::new(device, "overlay grid") }
    }

    /// Fills what the engines left transparent with `color` (linear).
    pub fn draw_background(&self, ctx: &mut Context, vt: &ViewportTextures, color: [f32; 3]) {
        let Some(shader) = ctx.shaders.get("overlay_background", background) else { return };
        let fb = FrameBuffer::new("Overlay.Background", vt.size).color(&vt.color);
        let state = DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA_UNDER_PREMUL;
        ctx.render_pass(&fb, |p| {
            p.set_shader(&shader);
            p.set_state(state.to_gpu());
            p.push_constant("color", bytemuck::bytes_of(&[color[0], color[1], color[2], 1.0]));
            p.draw_procedural(PrimType::Tris, 0..3, 0..1);
        });
    }

    pub fn draw_grid(
        &mut self,
        ctx: &mut Context,
        vt: &ViewportTextures,
        viewmat: &Float4x4,
        winmat: &Float4x4,
        far: f32,
    ) {
        let (grid_color, emphasis, axis_x, axis_y) = theme::grid_colors();
        let view_proj = winmat.mul(viewmat);
        let eye = blenkernel::view3d::view_location(viewmat);
        let [.., w] = winmat.0;
        let forward_z = viewmat.inverted().map_or(1.0, |m| {
            let [_, _, z, _] = m.0;
            z[2]
        });
        *self.grid_buf = GridData {
            inv_view_proj: view_proj.inverted().unwrap_or(Float4x4::IDENTITY).0,
            view_proj: view_proj.0,
            eye: [eye[0], eye[1], eye[2], if w[3] == 0.0 { 1.0 } else { 0.0 }],
            grid: theme::linear_rgb(grid_color),
            emphasis: theme::linear_rgb(emphasis),
            axis_x: theme::linear_rgb(axis_x),
            axis_y: theme::linear_rgb(axis_y),
            params: [far, far, forward_z, 0.0],
        };
        self.grid_buf.push_update(&ctx.queue);
        let Some(shader) = ctx.shaders.get("overlay_grid", grid) else { return };
        ctx.bind_uniform(0, self.grid_buf.buffer());
        let fb = FrameBuffer::new("Overlay.Grid", vt.size).depth(&vt.depth).color(&vt.color);
        let mut state = (DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA).to_gpu();
        state.depth_test = DepthTest::LessEqual;
        ctx.render_pass(&fb, |p| {
            p.set_shader(&shader);
            p.set_state(state);
            p.draw_procedural(PrimType::Tris, 0..3, 0..1);
        });
    }

    /// Outlines of selected objects from the workbench's object ids.
    pub fn draw_outlines(
        &self,
        ctx: &mut Context,
        vt: &ViewportTextures,
        object_id: &Texture,
        manager: &Manager,
        view: &mut View,
    ) {
        let Some(shader) = ctx.shaders.get("overlay_outline_select", outline_select) else { return };
        manager.bind(ctx, view);
        ctx.bind_texture(0, &object_id.sampled, SamplerState::DEFAULT);
        let linear = |c: theme::Rgba8| theme::linear_rgb(theme::shade(c, 0));
        let fb = FrameBuffer::new("Overlay.Outline", vt.size).color(&vt.color);
        ctx.render_pass(&fb, |p| {
            p.set_shader(&shader);
            p.set_state((DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA).to_gpu());
            p.push_constant("active_color", bytemuck::bytes_of(&linear(theme::ACTIVE)));
            p.push_constant("selected", bytemuck::bytes_of(&linear(theme::SELECT)));
            p.draw_procedural(PrimType::Tris, 0..3, 0..1);
        });
        ctx.unbind_all();
    }
}

/// Copies the finished picture to `output`, the right way up. An sRGB format makes the display
/// values of the "Standard" view transform.
pub fn draw_output(
    ctx: &mut Context,
    vt: &ViewportTextures,
    output_view: &wgpu::TextureView,
    format: wgpu::TextureFormat,
) {
    let Some(shader) = ctx.shaders.get("viewport_output", output) else { return };
    ctx.bind_texture(0, &vt.color.sampled, SamplerState::DEFAULT);
    let fb = FrameBuffer::new("Output", vt.size).color_view(output_view, format).clear_color(0, [0.0, 0.0, 0.0, 1.0]);
    ctx.render_pass(&fb, |p| {
        p.set_shader(&shader);
        p.set_state(DrawState::WRITE_COLOR.to_gpu());
        p.draw_procedural(PrimType::Tris, 0..3, 0..1);
    });
    ctx.unbind_all();
}
