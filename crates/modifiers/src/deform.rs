// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/deform.cc and modifiers/intern/MOD_util.cc (v5.3.1).

//! Vertex groups: how much each vertex belongs to which.

use blenlib::string_utils::flip_side_name;
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::customdata::{CdType, DeformWeight, LayerData};

/// The groups of every vertex, if the mesh has any.
#[must_use]
pub fn deform_verts(mesh: &MeshData) -> Option<&[Vec<DeformWeight>]> {
    mesh.vert_data
        .layers
        .iter()
        .find_map(|l| if let LayerData::DeformVert(v) = &l.data { Some(v.as_slice()) } else { None })
}

pub fn deform_verts_mut(mesh: &mut MeshData) -> Option<&mut Vec<Vec<DeformWeight>>> {
    let data = mesh.vert_data.layers.iter_mut();
    data.map(|l| &mut l.data).find_map(|d| if let LayerData::DeformVert(v) = d { Some(v) } else { None })
}

/// Gives a mesh a list of groups for every vertex, empty ones, if it has none (`deform_verts_for_write`).
pub fn ensure_deform_verts(mesh: &mut MeshData) {
    if deform_verts(mesh).is_none() {
        mesh.vert_data.add_layer(CdType::DeformVert, "", mesh.positions.len());
    }
}

/// `BKE_id_defgroup_name_index`: the number of the group with a name.
#[must_use]
pub fn defgroup_name_index(mesh: &MeshData, name: &str) -> Option<u32> {
    if name.is_empty() {
        return None;
    }
    mesh.vertex_group_names.iter().position(|n| n == name).and_then(|i| u32::try_from(i).ok())
}

/// `BKE_defvert_find_weight`: 0 if the vertex isn't in the group.
#[must_use]
pub fn defvert_find_weight(dvert: &[DeformWeight], group: u32) -> f32 {
    dvert.iter().find(|dw| dw.def_nr == group).map_or(0.0, |dw| dw.weight)
}

/// `BKE_defvert_array_find_weight_safe`: 1 without a group; 0 if there is one but no vertex in any.
#[must_use]
pub fn find_weight_safe(mesh: &MeshData, group: Option<u32>, v: i32, invert: bool) -> f32 {
    let Some(group) = group else { return 1.0 };
    let dvert = deform_verts(mesh).and_then(|d| d.get(usize::try_from(v).ok()?));
    let weight = dvert.map_or(0.0, |d| defvert_find_weight(d, group));
    if invert { 1.0 - weight } else { weight }
}

/// A vertex group a modifier is limited to: its weights, turned round if the setting says so.
#[derive(Clone, Copy, Debug)]
pub struct VertexGroup<'a> {
    pub dverts: &'a [Vec<DeformWeight>],
    pub index: u32,
    pub invert: bool,
}

impl<'a> VertexGroup<'a> {
    /// `MOD_get_vgroup`: `None` when the mesh doesn't have the group or no vertex is in any.
    #[must_use]
    pub fn find(mesh: &'a MeshData, name: &str, invert: bool) -> Option<Self> {
        let index = defgroup_name_index(mesh, name)?;
        Some(Self { dverts: deform_verts(mesh)?, index, invert })
    }

    /// The weight of a vertex.
    #[must_use]
    pub fn weight(&self, v: usize) -> f32 {
        let weight = self.dverts.get(v).map_or(0.0, |d| defvert_find_weight(d, self.index));
        if self.invert { 1.0 - weight } else { weight }
    }
}

/// `mix_deform_verts`: the average of the groups of some vertices.
#[must_use]
pub fn mix_deform_verts(src: &[Vec<DeformWeight>], from: &[usize]) -> Vec<DeformWeight> {
    if let &[i] = from {
        return src.get(i).cloned().unwrap_or_default();
    }
    let factor = 1.0 / from.len() as f32;
    let mut out: Vec<DeformWeight> = Vec::new();
    for dw in from.iter().filter_map(|&i| src.get(i)).flatten() {
        match out.iter_mut().find(|o| o.def_nr == dw.def_nr) {
            Some(o) => o.weight += dw.weight * factor,
            None => out.push(DeformWeight { def_nr: dw.def_nr, weight: 0.0 + dw.weight * factor }),
        }
    }
    out.sort_by_key(|dw| dw.def_nr);
    out
}

/// The same with weights.
#[must_use]
pub fn mix_deform_verts_weighted(src: &[Vec<DeformWeight>], from: &[usize], weights: &[f32]) -> Vec<DeformWeight> {
    let mut out: Vec<DeformWeight> = Vec::new();
    for (&i, &factor) in from.iter().zip(weights) {
        for dw in src.get(i).into_iter().flatten() {
            let weight = dw.weight * factor;
            match out.iter_mut().find(|o| o.def_nr == dw.def_nr) {
                Some(o) => o.weight += weight,
                None => out.push(DeformWeight { def_nr: dw.def_nr, weight }),
            }
        }
    }
    out.sort_by_key(|dw| dw.def_nr);
    out
}

/// `BKE_object_defgroup_flip_map`: for each group the one of the other side, if there is one.
#[must_use]
pub fn defgroup_flip_map(names: &[String]) -> Vec<Option<u32>> {
    let mut map = vec![None; names.len()];
    for (i, name) in names.iter().enumerate() {
        if map.get(i).is_some_and(Option::is_some) {
            continue;
        }
        let flipped = flip_side_name(name, false);
        let other = names.iter().position(|n| *n == flipped).filter(|_| flipped != *name);
        if let Some(other) = other {
            if let Some(m) = map.get_mut(i) {
                *m = u32::try_from(other).ok();
            }
            if let Some(m) = map.get_mut(other) {
                *m = u32::try_from(i).ok();
            }
        }
    }
    map
}

fn flipped(map: &[Option<u32>], group: u32) -> Option<u32> {
    map.get(usize::try_from(group).ok()?).copied().flatten()
}

/// `BKE_defvert_flip`: puts a vertex into the groups of the other side.
pub fn defvert_flip(dvert: &mut [DeformWeight], map: &[Option<u32>]) {
    for dw in dvert {
        dw.def_nr = flipped(map, dw.def_nr).unwrap_or(dw.def_nr);
    }
}

/// `BKE_defvert_flip_merged`: for a vertex in the middle, which belongs to both sides.
pub fn defvert_flip_merged(dvert: &mut Vec<DeformWeight>, map: &[Option<u32>]) {
    for i in 0..dvert.len() {
        let Some(&dw) = dvert.get(i) else { break };
        let Some(other) = flipped(map, dw.def_nr) else { continue };
        let at = dvert.iter().position(|d| d.def_nr == other).unwrap_or_else(|| {
            dvert.push(DeformWeight { def_nr: other, weight: 0.0 });
            dvert.len() - 1
        });
        let weight = 0.5 * (dvert.get(at).map_or(0.0, |d| d.weight) + dw.weight);
        for i in [at, i] {
            if let Some(d) = dvert.get_mut(i) {
                d.weight = weight;
            }
        }
    }
}

/// `BKE_object_defgroup_index_map_create`: the groups of one mesh as those with the same names in
/// another.
#[must_use]
pub fn defgroup_index_map(src: &[String], dst: &[String]) -> Vec<Option<u32>> {
    src.iter().map(|n| dst.iter().position(|d| d == n).and_then(|i| u32::try_from(i).ok())).collect()
}

/// `BKE_object_defgroup_index_map_apply`; groups the other mesh doesn't have are dropped.
pub fn defgroup_index_map_apply(dvert: &mut Vec<DeformWeight>, map: &[Option<u32>]) {
    // From the end: the last one takes the place of one that goes.
    let mut i = dvert.len();
    while i > 0 {
        i -= 1;
        let Some(dw) = dvert.get_mut(i) else { break };
        match flipped(map, dw.def_nr) {
            Some(to) => dw.def_nr = to,
            None => {
                dvert.swap_remove(i);
            }
        }
    }
}
