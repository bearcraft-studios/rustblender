// SPDX-FileCopyrightText: 2008-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_grid.hh, `view3d_grid_steps_ex` from
// source/blender/editors/space_view3d/view3d_draw.cc and the lengths of
// source/blender/blenkernel/intern/unit.cc (v5.3.1).

//! The floor, the grid of views along an axis, and the axes. The UV editor's grid comes with it.

use super::overlay_private::{Resources, State, grid_flag, unit_system, view_axis};
use super::overlay_shader as shaders;
use super::overlay_shader_shared::{
    GridData, OVERLAY_GRID_ITER_LEN, OVERLAY_GRID_STEPS_DRAW, OVERLAY_GRID_STEPS_LEN, grid_bits,
};
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use blenlib::math_base::interpf;
use blenlib::sub_v3;
use gpu::{Context, PrimType, UniformBuffer};

/// Units of length, the largest first, and which is the base one.
const METRIC: (&[f64], usize) = (&[1000.0, 100.0, 10.0, 1.0, 0.1, 0.01, 0.001, 0.000_001], 3);
const IMPERIAL: (&[f64], usize) = (&[1609.344, 201.168, 20.1168, 0.9144, 0.3048, 0.0254, 0.000_025_4], 4);

/// Vertices each line is drawn with.
const LINE_CORNERS: u32 = 6;

#[derive(Debug)]
pub struct Grid {
    pub ps: Pass,
    grid_buf: Option<UniformBuffer<GridData>>,
    grid_flag: i32,
    axis_flag: i32,
    num_iters: u32,
}

impl Default for Grid {
    fn default() -> Self {
        Self { ps: Pass::simple("grid_ps_"), grid_buf: None, grid_flag: 0, axis_flag: 0, num_iters: 0 }
    }
}

/// `ED_view3d_grid_steps`: the spacings of the grid's levels, from the scene's units.
#[must_use]
pub fn view3d_grid_steps(state: &State) -> [f32; OVERLAY_GRID_STEPS_LEN] {
    let s = &state.settings;
    let mut steps = [0.0; OVERLAY_GRID_STEPS_LEN];
    let units = match s.unit_system {
        unit_system::METRIC => Some(METRIC),
        unit_system::IMPERIAL => Some(IMPERIAL),
        _ => None,
    };
    if let Some((scalars, base)) = units {
        // Small units are of use in views along an axis only.
        let len = if s.view == view_axis::USER { base + 1 } else { scalars.len() };
        let grid_scale = s.grid / s.unit_scale;
        let mut last = 0.0;
        let mut from_small = scalars.iter().take(len).rev();
        for step in &mut steps {
            if let Some(scalar) = from_small.next() {
                last = *scalar as f32 * grid_scale;
            }
            *step = last;
        }
    } else {
        let mut scale = s.grid;
        if s.view != view_axis::USER {
            // Three more subdivisions.
            scale /= (s.gridsubdiv as f32).powi(3);
        }
        let mut subdiv = 1i32;
        for step in &mut steps {
            *step = scale * subdiv as f32;
            subdiv = subdiv.wrapping_mul(s.gridsubdiv as i32);
        }
    }
    steps
}

fn safe_divide(a: f32, b: f32) -> f32 {
    if b == 0.0 { 0.0 } else { a / b }
}

impl Grid {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        self.ps.init();
        let Some(data) = self.init_v3d(state) else { return };
        let buf = self.grid_buf.get_or_insert_with(|| UniformBuffer::new(&ctx.device, "overlay grid"));
        **buf = data;
        buf.push_update(&ctx.queue);
        let Some(shader) = ctx.shaders.get("overlay_grid", shaders::grid) else { return };
        res.bind(&mut self.ps, Pass::ROOT);
        let sub = self.ps.sub(Pass::ROOT, "grid");
        self.ps.shader_set(sub, &shader);
        self.ps.bind_uniform(sub, shaders::GRID_SLOT, buf.buffer());
        let draw_state = DrawState::WRITE_COLOR | DrawState::BLEND_ALPHA | DrawState::DEPTH_LESS_EQUAL;
        let axis_vertices = 3 * LINE_CORNERS;
        let grid_vertices = 2 * LINE_CORNERS * OVERLAY_GRID_STEPS_DRAW * data.num_lines;
        for grid_iter in 0..self.num_iters {
            let depth = if grid_iter == 0 { DrawState::WRITE_DEPTH } else { DrawState::NO_DRAW };
            self.ps.state_set(sub, draw_state | depth);
            self.ps.push_constant(sub, "grid_iter", grid_iter as i32);
            for (flag, vertices) in [(self.axis_flag, axis_vertices), (self.grid_flag, grid_vertices)] {
                if flag != 0 {
                    self.ps.push_constant(sub, "grid_flag", flag);
                    self.ps.draw_procedural(sub, PrimType::Tris, 1, vertices);
                }
            }
        }
    }

    /// Which grid and axes this view shows, and where their lines are.
    fn init_v3d(&mut self, state: &State) -> Option<GridData> {
        use grid_bits::{AXIS_X, AXIS_Y, AXIS_Z, GRID_ALIGNED, GRID_BEHIND_GEOMETRY, GRID_CAMERA};
        (self.grid_flag, self.axis_flag) = (0, 0);
        let s = &state.settings;
        if state.hide_overlays {
            return None;
        }
        let shows = |flag: i64, bits: i32| if s.gridflag & flag != 0 { bits } else { 0 };
        let (x, y, z) = (shows(grid_flag::X, AXIS_X), shows(grid_flag::Y, AXIS_Y), shows(grid_flag::Z, AXIS_Z));
        let all_axes = x | y | z;
        if state.is_persp || s.view == view_axis::USER {
            self.axis_flag = all_axes;
            self.grid_flag = shows(grid_flag::FLOOR, grid_bits::PLANE_XY);
            if self.axis_flag != 0 {
                self.axis_flag |= grid_bits::SHOW_AXES;
            }
            if self.grid_flag != 0 {
                self.grid_flag |= grid_bits::SHOW_GRID | all_axes;
            }
        } else {
            let (axes, plane) = match s.view {
                view_axis::RIGHT | view_axis::LEFT => (y | z, grid_bits::PLANE_YZ),
                view_axis::TOP | view_axis::BOTTOM => (x | y, grid_bits::PLANE_XY),
                view_axis::FRONT | view_axis::BACK => (x | z, grid_bits::PLANE_XZ),
                _ => (0, 0),
            };
            if axes != 0 {
                self.axis_flag = axes | GRID_ALIGNED | grid_bits::SHOW_AXES | GRID_BEHIND_GEOMETRY;
            }
            if plane != 0 && s.gridflag & grid_flag::ORTHO_GRID != 0 {
                self.grid_flag = plane | GRID_ALIGNED | grid_bits::SHOW_GRID | GRID_BEHIND_GEOMETRY | all_axes;
            }
        }
        if self.grid_flag == 0 && self.axis_flag == 0 {
            return None;
        }

        // Levels without a step of their own go on in tens.
        let mut steps = view3d_grid_steps(state);
        let mut before: Option<(f32, f32)> = None;
        for step in &mut steps {
            let own = *step;
            if let Some((own_before, shown_before)) = before
                && (own == 0.0 || own == own_before)
            {
                *step = shown_before * 10.0;
            }
            before = Some((own, *step));
        }
        let [first_step, ..] = steps;

        let ([px, py, pz], [fx, fy, fz]) = state.camera();
        let [win_x, win_y, ..] = state.winmat.0;
        let is_aligned = (self.grid_flag | self.axis_flag) & GRID_ALIGNED != 0;
        // How far away the grid is looked at from, which says how fine it has to be.
        let dist = if state.is_persp {
            interpf(pz.abs(), (pz / fz).abs(), 1.0 - fz.abs())
        } else if is_aligned {
            (10.0 * 12.0 / (state.size.0 as f32 * win_x[0])).max(first_step)
        } else {
            s.dist
        };
        let offset = match s.view {
            view_axis::RIGHT | view_axis::LEFT => [py, pz],
            view_axis::TOP | view_axis::BOTTOM => [px, py],
            view_axis::FRONT | view_axis::BACK => [px, pz],
            _ if state.is_persp => {
                let [x, y, _] = sub_v3([px, py, pz], [dist * fx, dist * fy, dist * fz]);
                [x, y]
            }
            _ if fz.abs() > 1e-6 => [px - fx * safe_divide(pz, fz), py - fy * safe_divide(pz, fz)],
            _ => [px, py],
        };

        let mut level = 0.0;
        let next_steps = steps.iter().skip(1).copied().map(Some).chain([None]);
        for (i, (curr, next)) in steps.iter().zip(next_steps).enumerate() {
            let next = next.unwrap_or(curr * 10.0);
            if next >= dist || i == OVERLAY_GRID_STEPS_LEN - 1 {
                level = i as f32 + safe_divide(dist - curr, next - curr);
                break;
            }
        }

        let clip_rect = match s.camera_clip_end.filter(|_| s.through_camera) {
            Some(clip_end) => {
                for flag in [&mut self.grid_flag, &mut self.axis_flag] {
                    if *flag != 0 {
                        *flag |= GRID_CAMERA;
                    }
                }
                clip_end
            }
            None if state.is_persp => s.clip_end,
            None => (4.0 / win_x[0]).max(4.0 / win_y[1]),
        };

        let num_lines;
        (num_lines, self.num_iters) = if state.is_persp {
            (151, OVERLAY_GRID_ITER_LEN)
        } else if self.grid_flag & GRID_ALIGNED != 0 {
            let lowest = steps.get((level.max(0.0) as usize).min(OVERLAY_GRID_STEPS_LEN - 1)).copied();
            let lines = |scale: f32| 2 * ((1.0 / scale) / lowest.unwrap_or(1.0)).ceil() as u32 + 1;
            (lines(win_x[0]).max(lines(win_y[1])).min(8192), 1)
        } else {
            (301, 1)
        };
        Some(GridData {
            steps: steps.map(|v| [v; 4]),
            offset,
            clip_rect: [clip_rect; 2],
            level,
            num_lines,
            _pad: [0; 2],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::overlay_private::OverlaySettings;
    use super::super::overlay_shader_shared::OverlayPreferences;
    use super::*;
    use blenlib::Float4x4;

    fn steps(system: i64, view: i64) -> [f32; 8] {
        let settings = OverlaySettings { unit_system: system, view, ..OverlaySettings::default() };
        let i = Float4x4::IDENTITY;
        view3d_grid_steps(&State::new(&settings, &OverlayPreferences::default(), &i, &i, (64, 64), None))
    }

    #[test]
    fn steps_follow_the_units() {
        let near = |steps: [f32; 8], expected: &[f32]| {
            steps.iter().zip(expected).all(|(a, b)| (a - b).abs() <= b.abs() * 1e-6)
        };
        // A free view has no steps smaller than the base unit, and repeats the largest.
        let kilometre = [1.0, 10.0, 100.0, 1000.0, 1000.0, 1000.0, 1000.0, 1000.0];
        assert!(near(steps(unit_system::METRIC, view_axis::USER), &kilometre));
        assert!(near(steps(unit_system::METRIC, view_axis::TOP), &[0.000_001, 0.001, 0.01, 0.1, 1.0]));
        assert!(near(steps(unit_system::IMPERIAL, view_axis::USER), &[0.3048, 0.9144, 20.1168]));
        assert!(near(steps(0, view_axis::USER), &[1.0, 10.0, 100.0]));
        assert!(near(steps(0, view_axis::FRONT), &[0.001, 0.01, 0.1, 1.0]));
    }
}
