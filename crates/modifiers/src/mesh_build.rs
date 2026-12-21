// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh.cc and blenkernel/intern/attribute_legacy_convert.cc (v5.3.1).

//! Making meshes out of the elements of others.

use crate::attribute_math::{Groups, gather, gather_runs, gather_single, mix_groups};
use crate::runs::Runs;
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute};
use bmesh::array::Array;
use bmesh::bmesh_class::BMesh;
use bmesh::bmesh_mesh_convert::{FromMeshParams, MeshData};
use bmesh::customdata::{CustomData, CustomDataLayer};
use std::borrow::Cow;

/// The domains of a mesh in the order its sizes are given.
pub const DOMAINS: [AttrDomain; 4] = [AttrDomain::Point, AttrDomain::Edge, AttrDomain::Face, AttrDomain::Corner];

/// An index as the arrays of a mesh hold it.
#[must_use]
pub fn at(i: i32) -> usize {
    usize::try_from(i).unwrap_or(usize::MAX)
}

/// `BKE_mesh_copy_parameters_for_eval`: an empty mesh with the names and settings of another.
#[must_use]
pub fn new_for_eval(template: &MeshData) -> MeshData {
    MeshData {
        active_uv_map: template.active_uv_map.clone(),
        default_uv_map: template.default_uv_map.clone(),
        active_color: template.active_color.clone(),
        default_color: template.default_color.clone(),
        vertex_group_names: template.vertex_group_names.clone(),
        materials: template.materials.clone(),
        uv_select_sync_valid: template.uv_select_sync_valid,
        ..MeshData::default()
    }
}

/// The layers of a domain that are no attributes.
#[must_use]
pub fn layers(mesh: &MeshData, domain: AttrDomain) -> &CustomData {
    match domain {
        AttrDomain::Edge => &mesh.edge_data,
        AttrDomain::Face => &mesh.face_data,
        AttrDomain::Corner => &mesh.corner_data,
        _ => &mesh.vert_data,
    }
}

pub fn layers_mut(mesh: &mut MeshData, domain: AttrDomain) -> &mut CustomData {
    match domain {
        AttrDomain::Edge => &mut mesh.edge_data,
        AttrDomain::Face => &mut mesh.face_data,
        AttrDomain::Corner => &mut mesh.corner_data,
        _ => &mut mesh.vert_data,
    }
}

/// Whether the elements of a domain have anything besides the mesh's shape.
#[must_use]
pub fn has_data(mesh: &MeshData, domain: AttrDomain) -> bool {
    mesh.attributes.iter().any(|a| a.domain == domain) || !layers(mesh, domain).layers.is_empty()
}

/// Gives `dst` the attributes and layers of one domain of `src`, for elements that each come from the one
/// `from` names.
pub fn gather_domain(src: &MeshData, dst: &mut MeshData, domain: AttrDomain, from: &[usize]) {
    // A mesh made after another has a value for each element, also where that has a single one for all.
    let size = domain_size(src, domain);
    let of_single: Vec<usize> = from.iter().map(|&i| if i < size { 0 } else { usize::MAX }).collect();
    for attr in src.attributes.iter().filter(|a| a.domain == domain) {
        let data = AttrData::Array(match &attr.data {
            AttrData::Single(v) => gather(v, &of_single),
            AttrData::Array(v) => gather(v, from),
        });
        dst.attributes.add(Attribute { name: attr.name.clone(), domain, data });
    }
    gather_layers(src, dst, domain, from);
}

/// The same for elements most of which stay next to each other.
pub fn gather_domain_runs(src: &MeshData, dst: &mut MeshData, domain: AttrDomain, from: &Runs) {
    let size = domain_size(src, domain);
    for attr in src.attributes.iter().filter(|a| a.domain == domain) {
        let data = AttrData::Array(match &attr.data {
            AttrData::Single(v) => gather_single(v, from, size),
            AttrData::Array(v) => gather_runs(v, from),
        });
        dst.attributes.add(Attribute { name: attr.name.clone(), domain, data });
    }
    gather_layers_runs(src, dst, domain, from);
}

/// The layers alone.
pub fn gather_layers_runs(src: &MeshData, dst: &mut MeshData, domain: AttrDomain, from: &Runs) {
    if !layers(src, domain).layers.is_empty() {
        gather_layers(src, dst, domain, &from.to_indices());
    }
}

/// The attributes alone, but for some. A single value for all elements stays one, for new ones too.
pub fn gather_attributes(src: &MeshData, dst: &mut MeshData, domain: AttrDomain, from: &[usize], skip: &[String]) {
    for attr in src.attributes.iter().filter(|a| a.domain == domain && !skip.contains(&a.name)) {
        let data = match &attr.data {
            AttrData::Single(v) => AttrData::Single(v.clone()),
            AttrData::Array(v) => AttrData::Array(gather(v, from)),
        };
        dst.attributes.add(Attribute { name: attr.name.clone(), domain, data });
    }
}

/// The layers alone.
pub fn gather_layers(src: &MeshData, dst: &mut MeshData, domain: AttrDomain, from: &[usize]) {
    let to = layers_mut(dst, domain);
    for layer in &layers(src, domain).layers {
        to.layers.push(CustomDataLayer { data: layer.data.gather(from), ..layer.clone() });
    }
}

/// The same, with the elements of `mixed` averaged (`LegacyMeshInterpolator::mix`).
pub fn gather_mixed(src: &MeshData, dst: &mut MeshData, domain: AttrDomain, from: &[usize], mixed: &Groups) {
    for attr in src.attributes.iter().filter(|a| a.domain == domain) {
        let data = match &attr.data {
            AttrData::Single(v) => AttrData::Single(v.clone()),
            AttrData::Array(v) => {
                let mut values = gather(v, from);
                mix_groups(v, mixed, &mut values);
                AttrData::Array(values)
            }
        };
        dst.attributes.add(Attribute { name: attr.name.clone(), domain, data });
    }
    // Layers are averaged within themselves: the sources go to the end for that.
    let with_sources: Vec<usize> = from.iter().chain(&mixed.indices).copied().collect();
    let first = layers(dst, domain).layers.len();
    gather_layers(src, dst, domain, &with_sources);
    let cd = layers_mut(dst, domain);
    for layer in first..cd.layers.len() {
        let mut at = from.len();
        for (to, (sources, weights)) in mixed.iter() {
            let places: Vec<usize> = (at..at + sources.len()).collect();
            at += sources.len();
            let same = vec![1.0 / sources.len() as f32; sources.len()];
            cd.interp_n(layer, &places, weights.unwrap_or(&same), to);
        }
        if let Some(layer) = cd.layers.get_mut(layer) {
            layer.data.resize(from.len());
        }
    }
}

/// Sets all values of an attribute, adding it if it isn't there.
pub fn set_attribute(mesh: &mut MeshData, name: &str, domain: AttrDomain, values: AttrValues<'static>) {
    let data = AttrData::Array(values);
    match mesh.attributes.lookup_mut(name) {
        Some(attr) => (attr.domain, attr.data) = (domain, data),
        None => {
            mesh.attributes.add(Attribute { name: name.to_owned(), domain, data });
        }
    }
}

/// How many elements of a domain there are.
#[must_use]
pub fn domain_size(mesh: &MeshData, domain: AttrDomain) -> usize {
    match domain {
        AttrDomain::Edge => mesh.edges.len(),
        AttrDomain::Face => mesh.faces_num(),
        AttrDomain::Corner => mesh.corner_verts.len(),
        _ => mesh.positions.len(),
    }
}

/// The values of a boolean attribute, all false if there is none.
#[must_use]
pub fn bool_attribute(mesh: &MeshData, name: &str, domain: AttrDomain) -> Array<bool> {
    let n = domain_size(mesh, domain);
    match mesh.attributes.lookup(name).filter(|a| a.domain == domain).map(|a| &a.data) {
        Some(AttrData::Array(AttrValues::Bool(v))) => v.iter().map(|&b| b != 0).collect(),
        Some(AttrData::Single(AttrValues::Bool(v))) => Array::filled(n, v.first().is_some_and(|&b| b != 0)),
        _ => Array::filled(n, false),
    }
}

/// The values of a float attribute, if there is one.
#[must_use]
pub fn float_attribute(mesh: &MeshData, name: &str, domain: AttrDomain) -> Option<Array<f32>> {
    match mesh.attributes.lookup(name).filter(|a| a.domain == domain).map(|a| &a.data)? {
        AttrData::Array(AttrValues::Float(v)) => Some(v.to_vec().into()),
        AttrData::Single(AttrValues::Float(v)) => Some(Array::filled(domain_size(mesh, domain), *v.first()?)),
        _ => None,
    }
}

/// Changes the values of an attribute, one for each element; zeros if there was none
/// (`lookup_or_add_for_write_span`).
macro_rules! edit_attribute {
    ($name:ident, $kind:ident, $t:ty) => {
        pub fn $name(mesh: &mut MeshData, name: &str, domain: AttrDomain, edit: impl FnOnce(&mut [$t])) {
            let n = domain_size(mesh, domain);
            let old = mesh.attributes.lookup(name).filter(|a| a.domain == domain).map(|a| &a.data);
            let mut values = match old {
                Some(AttrData::Array(AttrValues::$kind(v))) => v.to_vec(),
                Some(AttrData::Single(AttrValues::$kind(v))) => vec![v.first().copied().unwrap_or_default(); n],
                _ => vec![<$t>::default(); n],
            };
            edit(&mut values);
            set_attribute(mesh, name, domain, AttrValues::$kind(Cow::Owned(values)));
        }
    };
}
edit_attribute!(edit_int_attribute, Int32, i32);
edit_attribute!(edit_float_attribute, Float, f32);

/// The names of the UV maps: corner attributes of two floats.
#[must_use]
pub fn uv_map_names(mesh: &MeshData) -> Vec<String> {
    let is_uv = |a: &&Attribute<'_>| {
        a.domain == AttrDomain::Corner && matches!(a.data.values(), AttrValues::Float2(_)) && !a.name.starts_with('.')
    };
    mesh.attributes.iter().filter(is_uv).map(|a| a.name.clone()).collect()
}

/// The values of a UV map to change, one for each corner.
pub fn uv_map_mut<'a>(mesh: &'a mut MeshData, name: &str) -> Option<&'a mut Vec<[f32; 2]>> {
    let n = mesh.corner_verts.len();
    let attr = mesh.attributes.lookup_mut(name)?;
    if let AttrData::Single(AttrValues::Float2(v)) = &attr.data {
        let value = v.first().copied().unwrap_or_default();
        attr.data = AttrData::Array(AttrValues::Float2(Cow::Owned(vec![value; n])));
    }
    match &mut attr.data {
        AttrData::Array(AttrValues::Float2(v)) => Some(v.to_mut()),
        _ => None,
    }
}

/// `BKE_mesh_to_bmesh_ex`. An empty BMesh if the mesh is broken.
#[must_use]
pub fn mesh_to_bmesh(mesh: &MeshData, calc_face_normal: bool, calc_vert_normal: bool) -> BMesh {
    let mut bm = BMesh::default();
    let params = FromMeshParams { calc_face_normal, calc_vert_normal, ..FromMeshParams::default() };
    if bm.from_mesh(mesh, &params).is_err() {
        return BMesh::default();
    }
    bm
}

/// `BKE_mesh_from_bmesh_for_eval_nomain`. Then `BKE_mesh_copy_parameters_for_eval`: the template's vertex groups,
/// material slots and flags, and the names of its UV maps where it has them (`copy_attribute_names`).
#[must_use]
pub fn mesh_from_bmesh_for_eval(bm: &mut BMesh, template: &MeshData) -> MeshData {
    let mut mesh = bm.to_mesh();
    mesh.vertex_group_names.clone_from(&template.vertex_group_names);
    mesh.materials.clone_from(&template.materials);
    mesh.uv_select_sync_valid = template.uv_select_sync_valid;
    if template.active_uv_map.is_some() {
        mesh.active_uv_map.clone_from(&template.active_uv_map);
    }
    if template.default_uv_map.is_some() {
        mesh.default_uv_map.clone_from(&template.default_uv_map);
    }
    mesh.mselect.clear();
    mesh
}
