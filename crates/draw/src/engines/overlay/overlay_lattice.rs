// SPDX-FileCopyrightText: 2023-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_lattice.hh and
// source/blender/draw/intern/draw_cache_impl_lattice.cc (v5.3.1).

//! Lattices: their lines, and in edit mode their points and the weights of the active group.

use super::overlay_object::OverlayData;
use super::overlay_private::{PrimitiveBuf, Resources, State};
use super::overlay_shader as shaders;
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_pass::Pass;
use crate::intern::draw_state::DrawState;
use blenloader::StructRef;
use gpu::{Context, SamplerState};

/// What the shader takes for "no group is active".
const NO_ACTIVE_WEIGHT: f32 = 666.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct LatticeData {
    pub dims: [usize; 3],
    pub show_only_outside: bool,
    pub points: Vec<[f32; 3]>,
    pub selected: Vec<bool>,
    pub active: Option<usize>,
    /// The weights in the active group; empty when there is none.
    pub weights: Vec<f32>,
}

impl LatticeData {
    /// Reads a lattice's block. In edit mode it has what the edit lattice had when it was saved.
    #[must_use]
    pub fn read(lt: &StructRef<'_>) -> Self {
        const LT_OUTSIDE: i64 = 1 << 1;
        const SELECT: i64 = 1;
        let size = |name: &str| lt.int(name).and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
        let dims = [size("pntsu"), size("pntsv"), size("pntsw")];
        let len = dims.iter().product::<usize>();
        let def = lt.deref("def");
        let points: Vec<([f32; 3], bool)> = (0..len)
            .map_while(|i| {
                let bp = def.as_ref()?.get(i)?;
                let [x, y, z, _] = bp.floats::<4>("vec")?;
                Some(([x, y, z], bp.int("f1").unwrap_or(0) & SELECT != 0))
            })
            .collect();
        let (points, selected) = points.into_iter().unzip();
        // The first group has number 1.
        let group = lt.int("vertex_group_active_index").unwrap_or(0) - 1;
        let has_groups = lt.list("vertex_group_names").next().is_some();
        let weights = lt.deref("dvert").filter(|_| has_groups && group >= 0).map_or_else(Vec::new, |dvert| {
            let weight = |i: usize| {
                let vert = dvert.get(i)?;
                let count = usize::try_from(vert.int("totweight")?).ok()?;
                let dw = vert.deref("dw")?;
                let found = (0..count).filter_map(|j| dw.get(j)).find(|w| w.int("def_nr") == Some(group))?;
                found.float("weight")
            };
            (0..len).map(|i| weight(i).unwrap_or(0.0)).collect()
        });
        let active = lt.int("actbp").and_then(|a| usize::try_from(a).ok());
        let show_only_outside = lt.int("flag").unwrap_or(0) & LT_OUTSIDE != 0;
        Self { dims, show_only_outside, points, selected, active, weights }
    }

    /// `lattice_batch_cache_get_edges`: the lines between neighbours.
    #[must_use]
    pub fn edges(&self) -> Vec<[usize; 2]> {
        let [nu, nv, nw] = self.dims;
        let index = |u: usize, v: usize, w: usize| (w * nv + v) * nu + u;
        let is_outer = |i: usize, n: usize| i == 0 || i + 1 == n;
        let all = !self.show_only_outside;
        let mut edges = Vec::new();
        for w in 0..nw {
            let wxt = is_outer(w, nw);
            for v in 0..nv {
                let vxt = is_outer(v, nv);
                for u in 0..nu {
                    let uxt = is_outer(u, nu);
                    if w > 0 && (uxt || vxt || all) {
                        edges.push([index(u, v, w - 1), index(u, v, w)]);
                    }
                    if v > 0 && (uxt || wxt || all) {
                        edges.push([index(u, v - 1, w), index(u, v, w)]);
                    }
                    if u > 0 && (vxt || wxt || all) {
                        edges.push([index(u - 1, v, w), index(u, v, w)]);
                    }
                }
            }
        }
        edges
    }
}

#[derive(Debug)]
pub struct Lattices {
    pub ps: Pass,
    show_extras: bool,
    /// Lines with a weight at each end, and points with what is selected, where colours would be.
    edit_wires: PrimitiveBuf,
    edit_points: PrimitiveBuf,
    wires: PrimitiveBuf,
}

impl Default for Lattices {
    fn default() -> Self {
        Self {
            ps: Pass::simple("Lattice"),
            show_extras: false,
            edit_wires: PrimitiveBuf::lines("edit_lattice_wire"),
            edit_points: PrimitiveBuf::points("edit_lattice_points"),
            wires: PrimitiveBuf::lines("lattice"),
        }
    }
}

impl Lattices {
    pub fn begin_sync(&mut self, state: &State) {
        self.show_extras = state.show_extras();
        self.ps.init();
        for buf in [&mut self.edit_wires, &mut self.edit_points, &mut self.wires] {
            buf.clear();
        }
    }

    /// `edit_object_sync` in edit mode, else `object_sync`.
    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources) {
        let OverlayData::Lattice(lt) = &ob.overlay.data else { return };
        let in_edit_mode = ob.is_in_edit_mode();
        let is_shown = self.show_extras && ob.dt != draw_type::BOUNDBOX;
        if !in_edit_mode && !is_shown {
            return;
        }
        let world: Vec<[f32; 3]> = lt.points.iter().map(|p| ob.object_to_world.transform_point(*p)).collect();
        let color = res.object_wire_color(ob);
        for [a, b] in lt.edges() {
            let (Some(from), Some(to)) = (world.get(a), world.get(b)) else { continue };
            if in_edit_mode {
                let weight = |i: usize| [lt.weights.get(i).copied().unwrap_or(NO_ACTIVE_WEIGHT), 0.0, 0.0, 0.0];
                self.edit_wires.line_with_colors(*from, weight(a), *to, weight(b));
            } else {
                self.wires.line(*from, *to, color);
            }
        }
        if in_edit_mode {
            for (i, (p, selected)) in world.iter().zip(&lt.selected).enumerate() {
                let flag = match (selected, lt.active == Some(i)) {
                    (false, _) => 0.0,
                    (true, false) => 1.0,
                    (true, true) => 2.0,
                };
                self.edit_points.point(*p, [flag, 0.0, 0.0, 0.0]);
            }
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        let pass_state = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL;
        self.ps.state_set(Pass::ROOT, pass_state | state.clip_state());
        res.bind(&mut self.ps, Pass::ROOT);
        let parts = [
            ("overlay_edit_lattice_wire", &mut self.edit_wires),
            ("overlay_edit_lattice_point", &mut self.edit_points),
            ("overlay_extra_wire_object", &mut self.wires),
        ];
        for (name, buf) in parts {
            if buf.is_empty() {
                continue;
            }
            let Some(shader) = ctx.shaders.get(name, || shaders::edit_object(name)) else { continue };
            let sub = self.ps.sub(Pass::ROOT, name);
            self.ps.shader_set(sub, &shader);
            if name == "overlay_edit_lattice_wire" {
                let sampler = SamplerState { linear: true, ..SamplerState::DEFAULT };
                self.ps.bind_texture(sub, 0, &res.weight_ramp_tx.sampled, sampler);
            }
            buf.end_sync(ctx, &mut self.ps, sub);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inner_lines_can_be_left_out() {
        let mut lt = LatticeData { dims: [3, 3, 3], ..LatticeData::default() };
        // `edge_len_calc`
        assert_eq!(lt.edges().len(), (2 * 3 + 2 * 3) * 3 + 2 * 9);
        lt.show_only_outside = true;
        // Those from the middle to the six faces are gone.
        assert_eq!(lt.edges().len(), 54 - 6);
        lt.dims = [2, 1, 1];
        assert_eq!(lt.edges(), [[0, 1]]);
    }
}
