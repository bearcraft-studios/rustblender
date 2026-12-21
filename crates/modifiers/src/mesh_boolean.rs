// SPDX-FileCopyrightText: 2019 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/geometry/intern/mesh_boolean.cc (v5.3.1): the exact solver, `MeshArr`
// (`mesh_boolean_mesh_arr`), with `join_meshes_with_transforms` of `realize_instances.cc` that it starts from.
// Not ported: the `Float` solver (`mesh_boolean_float`, on `BM_mesh_intersect`), the `Manifold` solver
// (`mesh_boolean_manifold.cc`, on the Manifold library), the list of intersecting edges
// (`r_intersecting_edges`), custom normals and `id` attributes of the operands, and operands whose
// attributes of one name differ in type or domain (`DataTypeConversions`, `adapt_domain`).

//! Booleans of meshes with all their attributes: the operands are joined into one mesh, cut and sorted
//! by [`blenlib::mesh_boolean::boolean_polygons`], and the attributes of the result are taken from the
//! joined mesh (copied where a face or corner stayed, interpolated where it was cut).
//!
//! 5.3.1 counts a vertex in its own operand when it gives it to the exact solver, but takes the number it
//! gets back for one counted through all operands: vertices of later operands get the attributes of
//! the vertex with that number in the joined mesh. That is kept, files have to look the same.

use crate::attribute_math::{Groups, mix_groups};
use crate::mesh_build::{at, domain_size, new_for_eval};
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute};
use blenkernel::mesh_calc_edges::calc_edges;
use blenkernel::mesh_evaluate::face_normal_calc;
use blenlib::math_geom::{axis_dominant_v3_to_m3, interp_weights_poly_v2};
use blenlib::math_matrix::Float4x4;
use blenlib::mesh_boolean::{BoolOpType, Operand, Polygons, boolean_polygons};
use blenlib::offset_indices::OffsetIndices;
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::customdata::{CdType, DeformWeight, LayerData};
use std::borrow::Cow;

/// One shape of a boolean.
pub struct BooleanOperand<'a> {
    pub mesh: &'a MeshData,
    /// Its space to that of the first operand.
    pub transform: Float4x4,
    /// Where each of its material slots goes in the result; the slots of the result.
    pub material_remap: Vec<i16>,
}

/// What the exact solver left out. "not ported: ..." where it is said.
pub type Unported = &'static str;

/// Where the elements of each operand start in the joined mesh (`MeshOffsets`), one more than operands.
struct Offsets {
    verts: Vec<usize>,
    faces: Vec<usize>,
    edges: Vec<usize>,
    corners: Vec<usize>,
}

impl Offsets {
    fn new(meshes: &[&MeshData]) -> Self {
        let cumulative = |count: &dyn Fn(&MeshData) -> usize| {
            let mut out = vec![0];
            for m in meshes {
                out.push(out.last().copied().unwrap_or(0) + count(m));
            }
            out
        };
        Self {
            verts: cumulative(&|m| m.positions.len()),
            faces: cumulative(&MeshData::faces_num),
            edges: cumulative(&|m| m.edges.len()),
            corners: cumulative(&|m| m.corner_verts.len()),
        }
    }

    /// `mesh_id_for_face`.
    fn mesh_for_face(&self, face: i32) -> Option<usize> {
        let face = usize::try_from(face).ok()?;
        self.faces.windows(2).position(|w| matches!(w, [a, b] if (*a..*b).contains(&face)))
    }

    /// Where the vertices of an operand start (or the operands' end).
    fn vert_start(&self, mesh: usize) -> usize {
        self.verts.get(mesh).copied().unwrap_or(0)
    }

    /// `MeshesToIMeshInfo::input_mesh_for_imesh_vert`.
    fn mesh_for_vert(&self, vert: i32) -> usize {
        let n = self.verts.len();
        let vert = usize::try_from(vert).unwrap_or(usize::MAX);
        (0..n.saturating_sub(1))
            .find(|&i| self.verts.get(i + 1).is_some_and(|&end| vert < end))
            .unwrap_or(n.saturating_sub(1))
    }
}

/// The values of several arrays one after another.
fn concat(parts: &[AttrValues<'_>]) -> Option<AttrValues<'static>> {
    macro_rules! join {
        ($($kind:ident)+) => {
            match parts.first()? {
                $(AttrValues::$kind(_) => {
                    let mut all = Vec::new();
                    for p in parts {
                        let AttrValues::$kind(v) = p else { return None };
                        all.extend_from_slice(v);
                    }
                    AttrValues::$kind(Cow::Owned(all))
                })+
            }
        };
    }
    Some(join!(Bool Int8 Int16_2D Int32 Int32_2D Float Float2 Float3 Float4x4 ColorByte ColorFloat Quaternion Float4))
}

/// `size` copies of the first value, or of zero if there is none.
fn spread(values: &AttrValues<'_>, size: usize) -> AttrValues<'static> {
    values.gather(&vec![0; size]).into_owned()
}

/// `skip_transform` of `realize_instances.cc`: a transform this close to the identity leaves points as they are.
fn skip_transform(transform: &Float4x4) -> bool {
    transform
        .0
        .iter()
        .zip(Float4x4::IDENTITY.0.iter())
        .all(|(a, b)| a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1e-6))
}

/// `join_meshes_with_transforms`, which is `realize_instances`: all operands with vertices as one mesh, their
/// elements one after another and their points in the space of the first. One such operand is copied as it
/// is (`BKE_mesh_copy_for_eval`, values that are one for all elements stay so). Of several, attributes of the
/// same name are joined into arrays, with zeros where an operand has none, and the materials of all are put
/// together (an operand without slots counts as one empty slot). The second value tells whether the joined
/// mesh has `material_index`: when an operand has it or the joined mesh has more than one material. `None`
/// when no operand has a vertex (no mesh is made).
fn join_meshes(operands: &[BooleanOperand<'_>], offsets: &Offsets) -> Result<Option<(MeshData, bool)>, Unported> {
    for op in operands {
        for a in op.mesh.attributes.iter() {
            match a.name.as_str() {
                "custom_normal" => return Err("not ported: custom normals of the operands of a boolean"),
                "id" => return Err("not ported: the id attribute of the operands of a boolean"),
                _ => {}
            }
        }
    }
    // `gather_meshes_to_realize`: meshes without vertices are left out.
    let realized: Vec<&MeshData> = operands.iter().map(|o| o.mesh).filter(|m| !m.positions.is_empty()).collect();
    let Some(&first) = realized.first() else { return Ok(None) };
    if realized.len() == 1 {
        let Some(op) = operands.iter().find(|o| std::ptr::eq(o.mesh, first)) else { return Ok(None) };
        let mut joined = first.clone();
        if !skip_transform(&op.transform) {
            for p in &mut joined.positions {
                *p = op.transform.transform_point(*p);
            }
        }
        let has_material_index = joined.attributes.lookup("material_index").is_some();
        return Ok(Some((joined, has_material_index)));
    }
    let mut joined = MeshData { face_offsets: vec![0], ..MeshData::default() };
    for (i, op) in operands.iter().enumerate() {
        let (vs, es, cs) = (
            offsets.vert_start(i),
            offsets.edges.get(i).copied().unwrap_or(0),
            offsets.corners.get(i).copied().unwrap_or(0),
        );
        let skip = skip_transform(&op.transform);
        joined
            .positions
            .extend(op.mesh.positions.iter().map(|&p| if skip { p } else { op.transform.transform_point(p) }));
        let shift = |v: i32, by: usize| v + by as i32;
        joined.edges.extend(op.mesh.edges.iter().map(|&[a, b]| [shift(a, vs), shift(b, vs)]));
        joined.corner_verts.extend(op.mesh.corner_verts.iter().map(|&v| shift(v, vs)));
        joined.corner_edges.extend(op.mesh.corner_edges.iter().map(|&e| shift(e, es)));
        joined.face_offsets.extend(op.mesh.face_offsets.iter().skip(1).map(|&o| shift(o, cs)));
    }
    // The names of the vertex groups, in the order the meshes have them (`copy_vertex_group_names`).
    for mesh in &realized {
        for name in &mesh.vertex_group_names {
            if !joined.vertex_group_names.contains(name) {
                joined.vertex_group_names.push(name.clone());
            }
        }
    }
    // `BKE_mesh_copy_parameters_for_eval` from the first mesh.
    joined.active_uv_map.clone_from(&first.active_uv_map);
    joined.default_uv_map.clone_from(&first.default_uv_map);
    joined.uv_select_sync_valid = first.uv_select_sync_valid;
    // The materials of all, each once (`AllMeshesInfo::materials`).
    for mesh in &realized {
        let slots: &[Option<u32>] = if mesh.materials.is_empty() { &[None] } else { &mesh.materials };
        for m in slots {
            if !joined.materials.contains(m) {
                joined.materials.push(*m);
            }
        }
    }
    // The weights, group by group.
    if !joined.vertex_group_names.is_empty() {
        let mut dverts: Vec<Vec<DeformWeight>> = vec![Vec::new(); joined.positions.len()];
        for (group, name) in joined.vertex_group_names.iter().enumerate() {
            for (i, op) in operands.iter().enumerate() {
                let Some(index) = op.mesh.vertex_group_names.iter().position(|n| n == name) else { continue };
                let Some(weights) = crate::deform::deform_verts(op.mesh) else { continue };
                for (v, vert) in weights.iter().enumerate() {
                    let Some(dw) = vert.iter().find(|dw| dw.def_nr as usize == index) else { continue };
                    if dw.weight != 0.0
                        && let Some(out) = dverts.get_mut(offsets.vert_start(i) + v)
                    {
                        out.push(DeformWeight { def_nr: group as u32, weight: dw.weight });
                    }
                }
            }
        }
        let layer = joined.vert_data.add_layer(CdType::DeformVert, "", 0);
        if let Some(l) = joined.vert_data.layers.get_mut(layer) {
            l.data = LayerData::DeformVert(dverts);
        }
    }
    // The attributes, in the order they are met.
    let mut order: Vec<(String, AttrDomain, blenkernel::attribute_storage::AttrType)> = Vec::new();
    let mut has_material_index = joined.materials.len() > 1;
    for op in operands {
        for a in op.mesh.attributes.iter() {
            if a.name == "material_index" {
                has_material_index = true;
                continue;
            }
            match order.iter().find(|(n, ..)| *n == a.name) {
                Some((_, domain, kind)) if *domain != a.domain || *kind != a.kind() => {
                    return Err(
                        "not ported: attributes of one name with another type or domain in the operands of a boolean",
                    );
                }
                Some(_) => {}
                None => order.push((a.name.clone(), a.domain, a.kind())),
            }
        }
    }
    for (name, domain, kind) in order {
        let parts: Vec<(Option<&AttrData<'_>>, usize)> = operands
            .iter()
            .map(|o| (o.mesh.attributes.lookup(&name).map(|a| &a.data), domain_size(o.mesh, domain)))
            .collect();
        // `try_join_single_value_attribute`: one value for all elements stays one when every mesh with
        // vertices has that value for all (a mesh without the attribute has zero).
        let zero = AttrValues::zeroed(kind, 1);
        let single = |d: &Option<&AttrData<'_>>| match d {
            Some(AttrData::Single(v)) => Some(v.gather(&[0])),
            None => Some(zero.clone()),
            Some(AttrData::Array(_)) => None,
        };
        let mut tasks = parts.iter().zip(operands).filter(|(_, o)| !o.mesh.positions.is_empty());
        let first = tasks.next().and_then(|((d, _), _)| single(d));
        let all_equal = first.as_ref().is_some_and(|first| tasks.all(|((d, _), _)| single(d).as_ref() == Some(first)));
        let data = match first {
            Some(first) if all_equal => AttrData::Single(first),
            _ => {
                let arrays: Vec<AttrValues<'static>> = parts
                    .iter()
                    .map(|(d, size)| match d {
                        Some(AttrData::Array(v)) => v.clone().into_owned(),
                        Some(AttrData::Single(v)) => spread(v, *size),
                        None => spread(&zero, *size),
                    })
                    .collect();
                AttrData::Array(
                    concat(&arrays).ok_or("not ported: attributes of one name with another type in the operands")?,
                )
            }
        };
        joined.attributes.add(Attribute { name, domain, data });
    }
    Ok(Some((joined, has_material_index)))
}

/// How a corner of the result is made from the corners of one input face: each corner that is
/// interpolated, its sources and their weights.
struct CornerInterpolation {
    groups: Groups,
}

/// `calc_corner_interpolation`: the output corners that no input corner stands behind get the weights of
/// the corners of the input face they lie in.
fn calc_corner_interpolation(
    out: &MeshData,
    input: &MeshData,
    out_to_in_corner: &[i32],
    out_to_in_face: &[i32],
) -> CornerInterpolation {
    let mut groups = Groups::new();
    let pos = |mesh: &MeshData, v: i32| mesh.positions.get(at(v)).copied().unwrap_or_default();
    for out_face in 0..out.faces_num() {
        let corners = out.face(out_face);
        if !corners.clone().any(|c| out_to_in_corner.get(c).is_none_or(|&i| i == -1)) {
            continue;
        }
        let in_face = out_to_in_face.get(out_face).map_or(0, |&f| at(f));
        let in_corners = input.face(in_face);
        let in_verts: Vec<[f32; 3]> =
            in_corners.clone().map(|c| pos(input, input.corner_verts.get(c).copied().unwrap_or(-1))).collect();
        let axis_dominant = face_normal_calc(&in_verts);
        let axis_mat = axis_dominant_v3_to_m3(axis_dominant);
        let cos_2d: Vec<[f32; 2]> = in_verts
            .iter()
            .map(|&co| {
                let [x, y, _] = axis_mat.mul_v3(co);
                [x, y]
            })
            .collect();
        for c in corners {
            if out_to_in_corner.get(c).is_some_and(|&i| i != -1) {
                continue;
            }
            let [x, y, _] = axis_mat.mul_v3(pos(out, out.corner_verts.get(c).copied().unwrap_or(-1)));
            let weights = interp_weights_poly_v2(&cos_2d, [x, y]);
            groups.indices.extend(in_corners.clone());
            groups.weights.extend(weights);
            groups.close(c);
        }
    }
    CornerInterpolation { groups }
}

/// `fill_orig_loops`: for a face of the result that is the same size as the one it is a part of, the corners
/// that have the start and end vertex of one of its corners; -1 for the others.
fn fill_orig_loops(
    polygons: &Polygons,
    face: usize,
    orig_face: std::ops::Range<usize>,
    joined: &MeshData,
    orig_mesh: usize,
    offsets: &Offsets,
    out: &mut [i32],
) {
    out.fill(-1);
    let corners = polygon_corners(polygons, face);
    let size = orig_face.len();
    if corners.len() != size {
        return;
    }
    let start = corners.start;
    let vert_orig = |i: usize| {
        let v = polygons.corner_verts.get(start + i % size).copied().unwrap_or(-1);
        polygons.vert_orig.get(at(v)).copied().unwrap_or(-1)
    };
    let first = vert_orig(0);
    if first == -1 || orig_mesh != offsets.mesh_for_vert(first) {
        return;
    }
    let verts = &joined.corner_verts;
    let Some(shift) = (0..size).find(|&i| verts.get(orig_face.start + i) == Some(&first)) else { return };
    let range = offsets.vert_start(orig_mesh) as i32..offsets.vert_start(orig_mesh + 1) as i32;
    // An original vertex of another operand counts as none.
    let checked = |i: usize| {
        let v = vert_orig(i);
        if v == -1 || !range.contains(&v) { -1 } else { v }
    };
    for k in 0..size {
        let at_corner = (k + shift) % size;
        let vert_i = verts.get(orig_face.start + at_corner).copied().unwrap_or(-2);
        if vert_i == checked(k) {
            let next = verts.get(orig_face.start + (at_corner + 1) % size).copied().unwrap_or(-2);
            if next == checked((k + 1) % size)
                && let Some(o) = out.get_mut(k)
            {
                *o = (orig_face.start + at_corner) as i32;
            }
        }
    }
}

/// The corners of a face of the result.
fn polygon_corners(polygons: &Polygons, face: usize) -> std::ops::Range<usize> {
    let at_offset = |i: usize| polygons.face_offsets.get(i).map_or(0, |&o| at(o));
    at_offset(face)..at_offset(face + 1).max(at_offset(face))
}

/// `imesh_to_mesh`: the attributes of the result.
fn polygons_to_mesh(
    polygons: &Polygons,
    joined: &MeshData,
    has_material_index: bool,
    operands: &[BooleanOperand<'_>],
    offsets: &Offsets,
) -> MeshData {
    // `BKE_mesh_copy_parameters_for_eval`: the materials, vertex groups and UV map names of the joined mesh.
    let mut result = new_for_eval(joined);
    result.positions = polygons.positions.clone();
    result.face_offsets = polygons.face_offsets.clone();
    result.corner_verts = polygons.corner_verts.clone();
    let faces_num = polygons.face_orig.len();

    // `copy_attribute_using_map` for a domain, with `gather_attributes_with_check`.
    let gather = |dst: &mut MeshData, domain: AttrDomain, map: &[i32], skip: &str| {
        for a in joined.attributes.iter().filter(|a| a.domain == domain && a.name != skip) {
            let data = match &a.data {
                AttrData::Single(v) => AttrData::Single(v.clone().into_owned()),
                AttrData::Array(v) => AttrData::Array(v.gather(map)),
            };
            dst.attributes.add(Attribute { name: a.name.clone(), domain, data });
        }
    };

    // Points; the weights of vertex groups with them. Blender writes them group by group as values of an
    // attribute, which leaves out weights of zero and puts the others in the order of the groups.
    gather(&mut result, AttrDomain::Point, &polygons.vert_orig, "");
    if let Some(src) = crate::deform::deform_verts(joined) {
        let groups = joined.vertex_group_names.len();
        let dverts: Vec<Vec<DeformWeight>> = polygons
            .vert_orig
            .iter()
            .map(|&v| {
                let Some(weights) = usize::try_from(v).ok().and_then(|v| src.get(v)) else { return Vec::new() };
                (0..groups)
                    .filter_map(|g| {
                        let dw = weights.iter().find(|dw| dw.def_nr as usize == g)?;
                        (dw.weight != 0.0).then_some(DeformWeight { def_nr: g as u32, weight: dw.weight })
                    })
                    .collect()
            })
            .collect();
        let layer = result.vert_data.add_layer(CdType::DeformVert, "", 0);
        if let Some(l) = result.vert_data.layers.get_mut(layer) {
            l.data = LayerData::DeformVert(dverts);
        }
    }

    // Faces.
    gather(&mut result, AttrDomain::Face, &polygons.face_orig, "material_index");
    if has_material_index {
        let indices: Vec<i32> = polygons
            .face_orig
            .iter()
            .map(|&f| {
                let mesh_id = offsets.mesh_for_face(f).unwrap_or(0);
                let local = at(f) - offsets.faces.get(mesh_id).copied().unwrap_or(0);
                let stored = operands.get(mesh_id).map_or(0, |o| match o.mesh.attributes.lookup("material_index") {
                    Some(Attribute { data: AttrData::Array(AttrValues::Int32(v)), .. }) => {
                        v.get(local).copied().unwrap_or(0)
                    }
                    Some(Attribute { data: AttrData::Single(AttrValues::Int32(v)), .. }) => {
                        v.first().copied().unwrap_or(0)
                    }
                    _ => 0,
                });
                let map = operands.get(mesh_id).map(|o| o.material_remap.as_slice()).unwrap_or(&[]);
                match usize::try_from(stored).ok().and_then(|i| map.get(i)) {
                    Some(&m) => i32::from(m),
                    None => stored,
                }
            })
            .collect();
        result.attributes.add(Attribute {
            name: "material_index".to_owned(),
            domain: AttrDomain::Face,
            data: AttrData::Array(AttrValues::Int32(Cow::Owned(indices))),
        });
    }

    // Corners: copied where the corner stayed, mixed where it was cut.
    let mut corner_map = vec![-1i32; result.corner_verts.len()];
    for (face, &orig) in polygons.face_orig.iter().enumerate() {
        let mesh_id = offsets.mesh_for_face(orig).unwrap_or(0);
        let b = joined.face(at(orig));
        if let Some(slice) = corner_map.get_mut(polygon_corners(polygons, face)) {
            fill_orig_loops(polygons, face, b, joined, mesh_id, offsets, slice);
        }
    }
    let mut interpolation: Option<CornerInterpolation> = None;
    for a in joined.attributes.iter().filter(|a| a.domain == AttrDomain::Corner) {
        let data = match &a.data {
            AttrData::Single(v) => AttrData::Single(v.clone().into_owned()),
            AttrData::Array(v) => {
                let interp = interpolation.get_or_insert_with(|| {
                    calc_corner_interpolation(&result, joined, &corner_map, &polygons.face_orig)
                });
                let mut values = v.gather(&corner_map);
                mix_groups(v, &interp.groups, &mut values);
                AttrData::Array(values)
            }
        };
        result.attributes.add(Attribute { name: a.name.clone(), domain: AttrDomain::Corner, data });
    }

    // Edges: new ones from the faces, with the attributes of the edge each part of an edge came from.
    let faces = OffsetIndices::new(&result.face_offsets);
    let calc = calc_edges(faces, &result.corner_verts, &[], false);
    result.edges = calc.edges;
    result.corner_edges = calc.corner_edges;
    let mut edge_map = vec![-1i32; result.edges.len()];
    for face in 0..faces_num {
        for corner in polygon_corners(polygons, face) {
            let orig = polygons.corner_edge_orig.get(corner).copied().unwrap_or(-1);
            if orig != -1
                && let Some(slot) = result.corner_edges.get(corner).and_then(|&e| edge_map.get_mut(at(e)))
            {
                *slot = orig;
            }
        }
    }
    gather(&mut result, AttrDomain::Edge, &edge_map, "");
    result
}

/// `mesh_boolean_mesh_arr`: the first operand and the others (as one if there are more than two).
/// `Ok(None)` where Blender returns no mesh (nothing to join).
pub fn mesh_boolean_mesh_arr(
    operands: &[BooleanOperand<'_>],
    op: BoolOpType,
    use_self: bool,
    hole_tolerant: bool,
) -> Result<Option<MeshData>, Unported> {
    if operands.is_empty() {
        return Ok(None);
    }
    let meshes: Vec<&MeshData> = operands.iter().map(|o| o.mesh).collect();
    let offsets = Offsets::new(&meshes);
    let Some((joined, has_material_index)) = join_meshes(operands, &offsets)? else { return Ok(None) };
    let inputs: Vec<Operand<'_>> = operands
        .iter()
        .map(|o| Operand {
            positions: &o.mesh.positions,
            faces: OffsetIndices::new(&o.mesh.face_offsets),
            corner_verts: &o.mesh.corner_verts,
            corner_edges: &o.mesh.corner_edges,
            edges_num: o.mesh.edges.len(),
            transform: Some(o.transform),
        })
        .collect();
    let polygons = boolean_polygons(&inputs, op, use_self, hole_tolerant);
    Ok(Some(polygons_to_mesh(&polygons, &joined, has_material_index, operands, &offsets)))
}
