// SPDX-FileCopyrightText: 2021 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from extract_mesh_vbo_weights.cc and extract_mesh_vbo_skin_roots.cc in
// source/blender/draw/intern/mesh_extractors (v5.3.1).

//! Weights of the active vertex group, and the roots of skins.
//!
//! Waiting for weight painting: several groups at once, and weights relative to locked ones.

use crate::intern::draw_attributes::attribute_values;
use blenkernel::Mesh;
use blenkernel::customdata::{self, cd};
use blenkernel::id_read::IdReader;
use blenloader::{BlockRef, StructRef};
use dna::{MDeformVert, MDeformWeight};
use rayon::prelude::*;

/// `ToolSettings.weightuser`
mod alert_mode {
    pub const NONE: i64 = 0;
    pub const ACTIVE: i64 = 1;
    pub const ALL: i64 = 2;
}

/// A place and, in `w`, a radius.
pub type SkinRoot = [f32; 4];

/// `evaluate_vertex_weight`: -1 for a vertex to warn of, -2 when no group is active.
fn vertex_weight(weights: &[MDeformWeight], active: i64, groups: usize, alert: i64) -> f32 {
    if active < 0 && groups > 0 {
        return -2.0;
    }
    let found = weights.iter().find(|w| i64::from(w.def_nr) == active);
    let weight = found.map_or(0.0, |w| w.weight);
    if weight == 0.0 {
        let all_zero = || !weights.iter().any(|w| (w.def_nr as usize) < groups && w.weight != 0.0);
        if alert == alert_mode::ACTIVE || (alert == alert_mode::ALL && all_zero()) {
            return -1.0;
        }
    }
    weight.clamp(0.0, 1.0)
}

/// `extract_weights`: a weight for each corner of the mesh's faces.
#[must_use]
pub fn extract_weights(block: BlockRef<'_>, me: &StructRef<'_>, mesh: &Mesh<'_>, alert: i64) -> Vec<f32> {
    const CD_MDEFORMVERT: i64 = 2;
    let corners = mesh.corner_verts.len();
    let nothing = if alert == alert_mode::NONE { 0.0 } else { -1.0 };
    // The first group has number 1.
    let active = me.int("vertex_group_active_index").unwrap_or(0) - 1;
    let groups = me.list("vertex_group_names").count();
    let layer = customdata::find_layer(me, "vdata", CD_MDEFORMVERT, None);
    let verts = layer.as_ref().and_then(|l| l.block.typed::<MDeformVert>());
    let Some(verts) = verts.filter(|_| active != -1) else { return vec![nothing; corners] };
    let r = IdReader::new(block);
    let of_vert: Vec<f32> =
        verts.iter().map(|v| vertex_weight(&r.structs(v.dw, v.totweight), active, groups, alert)).collect();
    let at = |v: &i32| of_vert.get((*v).max(0) as usize).copied().unwrap_or(nothing);
    mesh.corner_verts.par_iter().with_min_len(4096).map(at).collect()
}

/// `extract_skin_roots`
#[must_use]
pub fn extract_skin_roots(me: &StructRef<'_>, mesh: &Mesh<'_>) -> Vec<SkinRoot> {
    const POINT: i64 = 0;
    const CD_MVERT_SKIN: i64 = 36;
    const MVERT_SKIN_ROOT: i64 = 1;
    let root = |p: &[f32; 3], [a, b]: [f32; 2]| [p[0], p[1], p[2], (a + b) * 0.5];
    let radius = attribute_values(me, "skin_modifier_radius", POINT, "vdata", cd::PROP_FLOAT2);
    let is_root = attribute_values(me, "skin_modifier_root", POINT, "vdata", cd::PROP_BOOL);
    if let (Some(radius), Some(is_root)) = (radius, is_root) {
        let roots = mesh.positions.iter().enumerate().filter(|(i, _)| is_root.get::<u8>(*i).is_some_and(|v| v != 0));
        return roots.filter_map(|(i, p)| Some(root(p, radius.get::<[f32; 2]>(i)?))).collect();
    }
    // Older files have both in a layer of its own kind.
    let Some(layer) = customdata::find_layer(me, "vdata", CD_MVERT_SKIN, None) else { return Vec::new() };
    let skin = |(i, p): (usize, &[f32; 3])| {
        let v = layer.block.get(i).filter(|v| v.int("flag").unwrap_or(0) & MVERT_SKIN_ROOT != 0)?;
        let [a, b, _] = v.floats::<3>("radius")?;
        Some(root(p, [a, b]))
    };
    mesh.positions.iter().enumerate().filter_map(skin).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertices_without_a_weight_are_marked_when_asked() {
        let w = |def_nr, weight| MDeformWeight { def_nr, weight };
        let weights = [w(0, 0.25), w(2, 0.0)];
        assert_eq!(vertex_weight(&weights, 0, 3, alert_mode::ACTIVE), 0.25);
        assert_eq!(vertex_weight(&weights, 2, 3, alert_mode::NONE), 0.0);
        assert_eq!(vertex_weight(&weights, 2, 3, alert_mode::ACTIVE), -1.0);
        // Another group has some.
        assert_eq!(vertex_weight(&weights, 2, 3, alert_mode::ALL), 0.0);
        assert_eq!(vertex_weight(&[w(2, 0.0)], 2, 3, alert_mode::ALL), -1.0);
        assert_eq!(vertex_weight(&weights, -2, 3, alert_mode::NONE), -2.0);
    }
}
