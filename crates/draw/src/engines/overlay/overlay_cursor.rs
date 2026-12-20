// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_cursor.hh (v5.3.1).

//! The 3D cursor: a ring of constant size and the cursor's axes through it.

use super::overlay_private::{Resources, State, overlay_flag};
use super::overlay_shader as shaders;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use blenlib::Float4x4;
use blenlib::math_rotation::quat_to_mat3;
use gpu::{Context, PrimType};

#[derive(Debug)]
pub struct Cursor {
    pub ps: Pass,
}

impl Default for Cursor {
    fn default() -> Self {
        Self { ps: Pass::simple("Cursor") }
    }
}

impl Cursor {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        self.ps.init();
        let s = &state.settings;
        // Shown while painting only where it is of use there, which comes with the paint modes.
        let is_visible = !state.hide_overlays && !state.has(overlay_flag::HIDE_CURSOR) && !state.is_paint_mode;
        if !is_visible || state.is_viewport_image_render {
            return;
        }
        let [x, y, z] = s.cursor_location;
        let persmat = state.winmat.mul(&state.viewmat);
        let [cx, cy, _, cw] = persmat.mul_v4([x, y, z, 1.0]);
        // `ED_view3d_project_int_global` with the near plane.
        let [_, _, vz, _] = state.viewmat.mul_v4([x, y, z, 1.0]);
        if cw <= 0.0 || (state.is_persp && -vz <= 0.0) {
            return;
        }
        let (w, h) = (state.size.0 as f32, state.size.1 as f32);
        let pixel = [((cx / cw) * 0.5 + 0.5) * w, ((cy / cw) * 0.5 + 0.5) * h].map(|v| v.floor() + 0.5);
        let unit = state.prefs.widget_unit;
        // The window's pixels as the region's overlay projection has them.
        let ofs = -0.01;
        let [px, py] = pixel;
        let circle = Float4x4([
            [2.0 * unit / w, 0.0, 0.0, 0.0],
            [0.0, 2.0 * unit / h, 0.0, 0.0],
            [0.0, 0.0, -0.01, 0.0],
            [(px - ofs) * 2.0 / w - 1.0, (py - ofs) * 2.0 / h - 1.0, 0.0, 1.0],
        ]);
        let [_, _, _, [_, _, _, zfac_w]] = persmat.0;
        let zfac = {
            let [a, b, c, _] = persmat.0;
            a[3] * x + b[3] * y + c[3] * z + zfac_w
        };
        let scale = super::overlay_private::pixel_size(state) * zfac.abs().max(1.0e-6) * unit;
        let [rx, ry, rz] = quat_to_mat3(s.cursor_rotation).0;
        let axis = |[a, b, c]: [f32; 3]| [a * scale, b * scale, c * scale, 0.0];
        let lines = persmat.mul(&Float4x4([axis(rx), axis(ry), axis(rz), [x, y, z, 1.0]]));

        let Some(shader) = ctx.shaders.get("gpu_shader_3D_polyline_flat_color", shaders::polyline_flat_color) else {
            return;
        };
        self.ps.state_set(Pass::ROOT, DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA);
        self.ps.shader_set(Pass::ROOT, &shader);
        self.ps.push_constant(Pass::ROOT, "viewportSize", [w, h]);
        self.ps.push_constant(Pass::ROOT, "lineWidth", state.prefs.pixelsize);
        for (matrix, shape) in [(circle, &res.shapes.cursor_circle), (lines, &res.shapes.cursor_lines)] {
            self.ps.push_constant(Pass::ROOT, "ModelViewProjectionMatrix", matrix.0);
            self.ps.draw_shape(Pass::ROOT, shape, (PrimType::Tris, 2), 1);
        }
    }
}
