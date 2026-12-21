// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_uvproject.cc (v5.3.1). Not ported: projectors that are cameras
// (the modifiers' `Object` has no camera data yet: `BKE_camera_params_*` for perspective and orthographic ones,
// `BKE_uvproject_camera_info` for panoramic ones; the modifier then answers "not ported" and leaves the mesh), the panel,
// `update_depsgraph` and `foreach_ID_link` (the dependency graph builds those, `depsgraph/src/mesh_data_update.rs`).

//! Sets the UV map of a mesh by projecting it from other objects.

use crate::mesh_build::{at, uv_map_mut};
use crate::modifier::ModifierEvalContext;
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute};
use blenkernel::mesh_evaluate::face_normal_calc;
use blenlib::Float3;
use blenlib::math_matrix::Float4x4;
use blenlib::math_vector::dot_v3;
use bmesh::bmesh_mesh_convert::MeshData;
use dna::{UVProjectModifierData, str_of};
use std::borrow::Cow;

/// `Projector` (the `uci` of panoramic cameras is not ported).
struct Projector {
    /// Projection matrix.
    projmat: Float4x4,
    /// Projector normal in world space.
    normal: Float3,
}

/// Whether `name` is taken on `mesh`, and if so whether by a corner attribute of float2. Beside the attributes the
/// mesh keeps, its accessor also answers for the topology it keeps as attributes (`position` and so on, here fields
/// of [`MeshData`]) and for its vertex groups (point attributes of floats).
fn lookup_meta_data(mesh: &MeshData, name: &str) -> Option<bool> {
    if let Some(attr) = mesh.attributes.lookup(name) {
        return Some(attr.domain == AttrDomain::Corner && matches!(attr.data.values(), AttrValues::Float2(_)));
    }
    let builtin = matches!(name, "position" | ".edge_verts" | ".corner_vert" | ".corner_edge");
    (builtin || mesh.vertex_group_names.iter().any(|g| g == name)).then_some(false)
}

/// `BKE_attribute_calc_unique_name` for a mesh: `name`, or `name.001` and so on, past attributes and vertex groups.
fn calc_unique_name(mesh: &MeshData, name: &str) -> String {
    let name = if name.is_empty() { "Attribute" } else { name };
    blenlib::string_utils::uniquename(name, '.', |n| lookup_meta_data(mesh, n).is_some())
}

/// `get_uv_attribute`: the name of the UV map to write, added if there is none. `None` where the original has no
/// attribute to write.
fn get_uv_attribute(mesh: &mut MeshData, md_name: &str) -> Option<String> {
    let mut name = if md_name.is_empty() {
        let active = mesh.active_uv_map.clone().unwrap_or_default();
        if active.is_empty() { "Float2".to_owned() } else { active }
    } else {
        md_name.to_owned()
    };
    // `lookup_or_add_for_write_span<float2>`: what is there has to be a corner attribute of float2.
    match lookup_meta_data(mesh, &name) {
        Some(true) => return Some(name),
        Some(false) if md_name.is_empty() => return None,
        Some(false) => name = calc_unique_name(mesh, md_name),
        None => {}
    }
    let zeros = vec![[0.0f32; 2]; mesh.corner_verts.len()];
    let data = AttrData::Array(AttrValues::Float2(Cow::Owned(zeros)));
    mesh.attributes.add(Attribute { name: name.clone(), domain: AttrDomain::Corner, data });
    Some(name)
}

/// `uvprojectModifier_do`.
fn uvproject_modifier_do(umd: &UVProjectModifierData, ctx: &ModifierEvalContext<'_>, mut mesh: MeshData) -> MeshData {
    // `aspectx`, `aspecty`, `scalex` and `scaley` only shape the view plane of cameras: not ported.
    let count = usize::try_from(umd.projectors_num).unwrap_or(0).min(umd.projectors.len());
    let objects: Vec<_> = umd.projectors.iter().take(count).filter_map(|&p| ctx.object_at(p)).collect();
    let projectors_num = objects.len();
    if projectors_num == 0 {
        return mesh;
    }
    if objects.iter().any(|ob| ob.is_camera) {
        ctx.set_error("not ported: cameras as projectors of the UV Project modifier");
        return mesh;
    }

    let md_name = str_of(&umd.uvlayer_name).into_owned();
    let Some(uv_name) = get_uv_attribute(&mut mesh, &md_name) else { return mesh };

    // Calculate a projection matrix and normal for each projector.
    let projectors: Vec<Projector> = objects
        .iter()
        .map(|ob| {
            // Calculate projection matrix.
            let tmpmat = ob.object_to_world.inverted().unwrap_or(Float4x4::ZERO);
            let mut offsetmat = Float4x4::from_scale([0.5; 3]);
            offsetmat = offsetmat.with_location([0.5; 3]);
            let projmat = offsetmat.mul(&tmpmat);
            // Calculate world-space projector normal (for best projector test).
            let normal = ob.object_to_world.transform_direction([0.0, 0.0, 1.0]);
            Projector { projmat, normal }
        })
        .collect();

    // Convert coords to world-space.
    let mut coords: Vec<Float3> =
        mesh.positions.iter().map(|&p| ctx.object.object_to_world.transform_point(p)).collect();

    // If only one projector, project coords to UVs.
    if let [only] = projectors.as_slice() {
        coords.iter_mut().for_each(|co| *co = only.projmat.project_point(*co));
    }

    // Apply coords as UVs.
    let mut uvs = uv_map_mut(&mut mesh, &uv_name).map(|m| m.to_vec()).unwrap_or_default();
    uvs.resize(mesh.corner_verts.len(), [0.0; 2]);
    for f in 0..mesh.faces_num() {
        let corners = mesh.face(f);
        let coord = |corner: usize| coords.get(at(mesh.corner_verts.get(corner).copied().unwrap_or(0))).copied();
        if projectors_num == 1 {
            // Apply transformed coords as UVs.
            for corner in corners {
                if let (Some([x, y, _]), Some(uv)) = (coord(corner), uvs.get_mut(corner)) {
                    *uv = [x, y];
                }
            }
        } else {
            // Multiple projectors, select the closest to face normal direction.
            // Get the untransformed face normal.
            let face_coords: Vec<Float3> = corners
                .clone()
                .map(|c| {
                    mesh.positions.get(at(mesh.corner_verts.get(c).copied().unwrap_or(0))).copied().unwrap_or_default()
                })
                .collect();
            let face_no = face_normal_calc(&face_coords);
            // Find the projector which the face points at most directly (projector normal with largest dot product
            // is best).
            let mut best = projectors.first();
            let mut best_dot = best.map_or(0.0, |p| dot_v3(p.normal, face_no));
            for projector in projectors.iter().skip(1) {
                let tmp_dot = dot_v3(projector.normal, face_no);
                if tmp_dot > best_dot {
                    best_dot = tmp_dot;
                    best = Some(projector);
                }
            }
            let Some(best) = best else { continue };
            for corner in corners {
                if let (Some(co), Some(uv)) = (coord(corner), uvs.get_mut(corner)) {
                    let [x, y, _] = best.projmat.project_point(co);
                    *uv = [x, y];
                }
            }
        }
    }
    if let Some(uv_map) = uv_map_mut(&mut mesh, &uv_name) {
        *uv_map = uvs;
    }
    mesh
}

/// `modify_mesh`.
#[must_use]
pub fn modify_mesh(umd: &UVProjectModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    uvproject_modifier_do(umd, ctx, mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A name taken by a vertex group or by the positions is no UV map to write: the original adds `name.001`.
    #[test]
    fn uv_layer_named_like_a_vertex_group_or_the_positions() {
        let mut mesh = MeshData {
            positions: vec![[0.0; 3]; 3],
            face_offsets: vec![0, 3],
            corner_verts: vec![0, 1, 2],
            vertex_group_names: vec!["Group".to_owned()],
            ..MeshData::default()
        };
        assert_eq!(get_uv_attribute(&mut mesh, "Group").as_deref(), Some("Group.001"));
        assert_eq!(get_uv_attribute(&mut mesh, "position").as_deref(), Some("position.001"));
        assert_eq!(get_uv_attribute(&mut mesh, "Group").as_deref(), Some("Group.002"));
        assert_eq!(get_uv_attribute(&mut mesh, "Group.001").as_deref(), Some("Group.001"));
        mesh.active_uv_map = Some("Group".to_owned());
        assert_eq!(get_uv_attribute(&mut mesh, ""), None);
    }
}
