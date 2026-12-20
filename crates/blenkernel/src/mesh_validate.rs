// SPDX-FileCopyrightText: 2011 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_validate.cc (v5.3.1). Not ported yet: vertex groups,
// the selection history and multires displacements, which meshes here don't have yet.

//! Finds what is wrong with a mesh and takes it out: numbers of vertices that don't exist, edges and
//! faces that are there twice, faces without edges, values that are no numbers.

use crate::Mesh;
use crate::attribute_storage::{AttrData, AttrDomain, AttrValues, AttributeStorage};
use blenlib::math_vector::is_finite;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// `OrderedEdge`.
fn ordered(a: i32, b: i32) -> [i32; 2] {
    [a.min(b), a.max(b)]
}

/// What is valid so far, and what was found.
struct Validation<'m, 'a> {
    mesh: &'m Mesh<'a>,
    errors: Vec<String>,
    edges: Vec<bool>,
    faces: Vec<bool>,
}

impl Validation<'_, '_> {
    fn has_vert(&self, v: i32) -> bool {
        usize::try_from(v).is_ok_and(|v| v < self.mesh.verts_num())
    }

    /// The vertices of a face; the offsets are fine by now.
    fn verts(&self, f: usize) -> &[i32] {
        self.mesh.corner_verts.get(self.mesh.face(f)).unwrap_or(&[])
    }

    /// The sides of a face, as edges, with their corners.
    fn sides(&self, f: usize) -> impl Iterator<Item = (usize, [i32; 2])> + '_ {
        let verts = self.verts(f);
        let nexts = verts.iter().skip(1).chain(verts.first());
        self.mesh.face(f).zip(verts.iter().zip(nexts).map(|(&a, &b)| ordered(a, b)))
    }

    /// `find_edges_bad_verts` and `find_edges_duplicates`. Gives the edges that are there, with their numbers.
    fn check_edges(&mut self) -> HashMap<[i32; 2], usize> {
        let mut unique = HashMap::with_capacity(self.mesh.edges.len());
        for (i, &[a, b]) in self.mesh.edges.iter().enumerate() {
            let error = if a == b {
                format!("Edge {i} has equal vertex indices {a}")
            } else if !self.has_vert(a) || !self.has_vert(b) {
                format!("Edge {i} has out of range vertex ({a}, {b})")
            } else {
                match *unique.entry(ordered(a, b)).or_insert(i) {
                    first if first == i => continue,
                    first => format!("Edge {i} is a duplicate of {first}"),
                }
            };
            self.errors.push(error);
            if let Some(valid) = self.edges.get_mut(i) {
                *valid = false;
            }
        }
        unique
    }

    /// `find_faces_bad_offsets`: when the faces don't cover the corners in order, all are wrong.
    fn check_offsets(&mut self) {
        let offsets = &self.mesh.face_offsets;
        let corners = self.mesh.corners_num();
        let last = offsets.last().copied().unwrap_or(0);
        let all_wrong = if self.faces.is_empty() {
            return;
        } else if usize::try_from(last) != Ok(corners) {
            Some(format!("Face offsets last value is {last}, expected {corners}. Considering all faces invalid"))
        } else if offsets.first() != Some(&0) {
            Some("Faces offsets do not start at 0. Considering all faces invalid".into())
        } else if !offsets.is_sorted() {
            Some("Face offsets must be monotonically increasing. Considering all faces invalid".into())
        } else {
            None
        };
        if let Some(error) = all_wrong {
            self.errors.push(error);
            self.faces.fill(false);
            return;
        }
        self.check_faces(|v, f| {
            let size = v.mesh.face(f).len();
            (size < 3).then(|| format!("Face {f} has invalid size {size}"))
        });
    }

    /// Takes the faces out that `error` finds something wrong with.
    fn check_faces(&mut self, mut error: impl FnMut(&Self, usize) -> Option<String>) {
        for f in 0..self.faces.len() {
            if self.faces.get(f) != Some(&true) {
                continue;
            }
            if let Some(error) = error(self, f) {
                self.errors.push(error);
                if let Some(valid) = self.faces.get_mut(f) {
                    *valid = false;
                }
            }
        }
    }

    /// `find_duplicate_faces`: the same vertices in the same order, from any of them on and either way
    /// round.
    fn check_duplicate_faces(&mut self) {
        let mut seen: HashMap<Vec<i32>, usize> = HashMap::new();
        self.check_faces(|v, f| {
            let first = *seen.entry(canonical(v.verts(f))).or_insert(f);
            (first != f).then(|| format!("Face {f} is a duplicate of {first}"))
        });
    }
}

/// A face's vertices from the lowest one on, towards its lower neighbour.
fn canonical(verts: &[i32]) -> Vec<i32> {
    let start = (0..verts.len()).min_by_key(|&i| verts.get(i).copied()).unwrap_or(0);
    let (before, after) = verts.split_at(start);
    let mut sorted = [after, before].concat();
    if let [_, next, .., prev] = *sorted
        && next > prev
        && let Some(rest) = sorted.get_mut(1..)
    {
        rest.reverse();
    }
    sorted
}

/// `find_duplicate_faces`, for a mesh whose faces are fine otherwise: for each face the first one like it.
#[must_use]
pub fn duplicate_faces(mesh: &Mesh<'_>) -> Vec<Option<usize>> {
    let mut seen: HashMap<Vec<i32>, usize> = HashMap::new();
    let first = |f: usize| {
        let first = *seen.entry(canonical(mesh.corner_verts.get(mesh.face(f)).unwrap_or(&[]))).or_insert(f);
        (first != f).then_some(first)
    };
    (0..mesh.faces_num()).map(first).collect()
}

/// Checks the topology. Gives what it found, what is valid, the faces that only lack edges (which can be
/// made) among the others, and whether corners name the wrong edges.
fn check_topology<'m, 'a>(mesh: &'m Mesh<'a>, allow_missing_edges: bool) -> (Validation<'m, 'a>, Vec<bool>, bool) {
    let mut v = Validation {
        mesh,
        errors: Vec::new(),
        edges: vec![true; mesh.edges.len()],
        faces: vec![true; mesh.faces_num()],
    };
    let unique = v.check_edges();
    v.check_offsets();
    v.check_faces(|v, f| {
        let bad = v.verts(f).iter().find(|&&vert| !v.has_vert(vert))?;
        Some(format!("Face {f} has invalid vertex {bad}"))
    });
    v.check_faces(|v, f| {
        let mut seen = HashSet::new();
        let twice = v.verts(f).iter().find(|&&vert| !seen.insert(vert))?;
        Some(format!("Face {f} has duplicate vertex {twice}"))
    });
    v.check_duplicate_faces();

    let with_missing_edges = v.faces.clone();
    let found = v.errors.len();
    v.check_faces(|v, f| {
        let (_, [a, b]) = v.sides(f).find(|(_, side)| !unique.contains_key(side))?;
        Some(format!("Face {f} has missing edge ({a}, {b})"))
    });
    if allow_missing_edges {
        v.errors.truncate(found);
        return (v, with_missing_edges, false);
    }
    let found = v.errors.len();
    let valid = v.faces.clone();
    v.check_faces(|v, f| {
        v.sides(f).find_map(|(corner, side)| {
            let edge = mesh.corner_edges.get(corner).copied().unwrap_or(-1);
            match usize::try_from(edge).ok().and_then(|e| mesh.edges.get(e)) {
                None => Some(format!("Corner {corner} has out of range edge index {edge}")),
                Some(&[a, b]) if ordered(a, b) != side => {
                    Some(format!("Corner {corner} has incorrect edge index {edge}"))
                }
                Some(_) => None,
            }
        })
    });
    let corner_edges_bad = v.errors.len() > found;
    v.faces = valid;
    (v, with_missing_edges, corner_edges_bad)
}

/// The numbers of what is `true`.
fn numbers(valid: &[bool]) -> Vec<i32> {
    (0..).zip(valid).filter(|&(_, &v)| v).map(|(i, _)| i).collect()
}

fn gather<T: Copy>(values: &[T], indices: &[i32]) -> Vec<T> {
    indices.iter().filter_map(|&i| values.get(usize::try_from(i).ok()?).copied()).collect()
}

/// Keeps some elements of a domain of an attribute storage.
fn gather_attributes(attributes: &mut AttributeStorage<'_>, domain: AttrDomain, indices: &[i32]) {
    for a in attributes.iter_mut().filter(|a| a.domain == domain) {
        if let AttrData::Array(values) = &a.data {
            a.data = AttrData::Array(values.gather(indices));
        }
    }
}

/// `remove_invalid_faces`.
fn remove_faces(mesh: &mut Mesh<'_>, attributes: &mut AttributeStorage<'_>, valid: &[bool]) {
    let faces = numbers(valid);
    let mut offsets = vec![0];
    let mut corners = Vec::with_capacity(mesh.corners_num());
    for &f in &faces {
        corners.extend(mesh.face(f.cast_unsigned() as usize).map(|c| c as i32));
        offsets.push(corners.len() as i32);
    }
    mesh.face_offsets = Cow::Owned(offsets);
    mesh.corner_verts = gather(&mesh.corner_verts, &corners).into();
    mesh.corner_edges = gather(&mesh.corner_edges, &corners).into();
    if let Some(normals) = &mut mesh.custom_normals {
        *normals = gather(normals, &corners).into();
    }
    if let Some(sharp) = &mut mesh.sharp_faces {
        *sharp = gather(sharp, &faces);
    }
    if let Some(materials) = &mut mesh.material_indices {
        *materials = gather(materials, &faces).into();
    }
    gather_attributes(attributes, AttrDomain::Face, &faces);
    gather_attributes(attributes, AttrDomain::Corner, &corners);
}

/// `remove_invalid_edges`.
fn remove_edges(mesh: &mut Mesh<'_>, attributes: &mut AttributeStorage<'_>, valid: &[bool]) {
    let edges = numbers(valid);
    mesh.edges = gather(&mesh.edges, &edges).into();
    if let Some(sharp) = &mut mesh.sharp_edges {
        *sharp = gather(sharp, &edges);
    }
    gather_attributes(attributes, AttrDomain::Edge, &edges);
}

/// Sets the values that aren't all numbers to `default`; whether there were any.
fn fix_floats<const N: usize>(values: &mut Cow<'_, [[f32; N]]>, default: [f32; N]) -> bool {
    if values.iter().all(|&v| is_finite(v)) {
        return false;
    }
    for v in values.to_mut().iter_mut().filter(|v| !is_finite(**v)) {
        *v = default;
    }
    true
}

/// `validate_generic_attributes`: the attributes with values that can't be. They are set to the type's
/// default.
fn fix_attributes(attributes: &mut AttributeStorage<'_>, errors: &mut Vec<String>) {
    for a in attributes.iter_mut() {
        let (AttrData::Array(values) | AttrData::Single(values)) = &mut a.data;
        let invalid = match values {
            AttrValues::Bool(v) => {
                let invalid = v.iter().any(|&b| b > 1);
                if invalid {
                    v.to_mut().iter_mut().for_each(|b| *b = u8::from(*b != 0));
                }
                invalid
            }
            AttrValues::Float(v) => {
                let invalid = v.iter().any(|x| !x.is_finite());
                if invalid {
                    v.to_mut().iter_mut().filter(|x| !x.is_finite()).for_each(|x| *x = 0.0);
                }
                invalid
            }
            AttrValues::Float2(v) => fix_floats(v, [0.0; 2]),
            AttrValues::Float3(v) => fix_floats(v, [0.0; 3]),
            AttrValues::Float4(v) | AttrValues::ColorFloat(v) => fix_floats(v, [0.0; 4]),
            AttrValues::Quaternion(v) => fix_floats(v, [1.0, 0.0, 0.0, 0.0]),
            AttrValues::Float4x4(v) => {
                let invalid = v.iter().any(|m| !m.as_flattened().iter().all(|x| x.is_finite()));
                if invalid {
                    let identity = std::array::from_fn(|i| std::array::from_fn(|k| f32::from(u8::from(i == k))));
                    let bad = |m: &&mut [[f32; 4]; 4]| !m.as_flattened().iter().all(|x| x.is_finite());
                    v.to_mut().iter_mut().filter(bad).for_each(|m| *m = identity);
                }
                invalid
            }
            _ => false,
        };
        if invalid {
            errors.push(format!("Attribute {} has invalid values", a.name));
        }
    }
}

/// `mesh_validate`: repairs a mesh and its other attributes. Gives what was wrong, in order; nothing when it
/// was valid. With `allow_missing_edges` faces may lack edges, which are made.
pub fn validate(mesh: &mut Mesh<'_>, attributes: &mut AttributeStorage<'_>, allow_missing_edges: bool) -> Vec<String> {
    let (v, with_missing_edges, corner_edges_bad) = check_topology(mesh, allow_missing_edges);
    let Validation { mut errors, edges, faces, .. } = v;
    let missing_edges = faces != with_missing_edges;
    let remove_bad_edges = edges.contains(&false);
    if with_missing_edges.contains(&false) {
        remove_faces(mesh, attributes, &with_missing_edges);
    }
    if remove_bad_edges {
        remove_edges(mesh, attributes, &edges);
    }
    if corner_edges_bad || remove_bad_edges || missing_edges || allow_missing_edges {
        // (Where all edges are there, this only fills in the corners' edges.)
        mesh.calc_edges(attributes, true, false);
    }

    // `validate_material_indices`: only negative ones are wrong here.
    if mesh.material_indices.as_ref().is_some_and(|m| m.iter().any(|&i| i < 0)) {
        let materials = mesh.material_indices.get_or_insert_default().to_mut();
        for (f, i) in materials.iter_mut().enumerate().filter(|(_, i)| **i < 0) {
            errors.push(format!("Face {f} has invalid material index {i}"));
            *i = 0;
        }
    }
    if fix_floats(&mut mesh.positions, [0.0; 3]) {
        errors.push("Attribute position has invalid values".into());
    }
    fix_attributes(attributes, &mut errors);
    errors.sort_unstable();
    errors
}

/// `mesh_is_valid`, of the mesh itself.
#[must_use]
pub fn is_valid(mesh: &Mesh<'_>) -> bool {
    check_topology(mesh, false).0.errors.is_empty()
        && mesh.positions.iter().all(|&p| is_finite(p))
        && mesh.material_indices.as_ref().is_none_or(|m| m.iter().all(|&i| i >= 0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attribute_storage::Attribute;
    use crate::mesh::tests::mesh_of;

    fn quads() -> Mesh<'static> {
        let p = (0..6).map(|i| [(i % 3) as f32, (i / 3) as f32, 0.0]).collect();
        let mut m = mesh_of(p, &[vec![0, 1, 4, 3], vec![1, 2, 5, 4]]);
        m.calc_edges(&mut AttributeStorage::default(), true, false);
        m
    }

    #[test]
    fn a_good_mesh_stays() {
        let (mut m, mut a) = (quads(), AttributeStorage::default());
        let before = m.clone();
        assert!(is_valid(&m));
        assert_eq!(validate(&mut m, &mut a, false), [""; 0]);
        assert_eq!(
            (&m.edges, &m.corner_edges, &m.corner_verts),
            (&before.edges, &before.corner_edges, &before.corner_verts)
        );
        let mut none = mesh_of(Vec::new(), &[]);
        assert!(validate(&mut none, &mut a, false).is_empty() && is_valid(&none));
    }

    #[test]
    fn what_is_broken_goes() {
        let mut a = AttributeStorage::default();
        let faces = AttrData::Array(AttrValues::Int32((0..7).collect::<Vec<_>>().into()));
        a.add(Attribute { name: "face".into(), domain: AttrDomain::Face, data: faces });
        let p = (0..6).map(|i| [(i % 3) as f32, (i / 3) as f32, 0.0]).collect();
        let mut m = mesh_of(
            p,
            &[
                vec![0, 1, 4, 3],
                vec![0, 1],
                vec![4, 1, 0, 3],
                vec![1, 2, 9],
                vec![1, 2, 5, 4],
                vec![1, 2, 1, 4],
                vec![5, 4, 1, 2],
            ],
        );
        m.edges = vec![[0, 0], [0, 1], [1, 0], [4, 7], [1, 4]].into();
        m.material_indices = Some(vec![0, 0, 0, 0, -3, 0, 0].into());
        m.positions.to_mut()[5][2] = f32::NAN;
        assert!(!is_valid(&m));
        let errors = validate(&mut m, &mut a, false);
        assert_eq!(
            errors,
            [
                "Attribute position has invalid values",
                "Edge 0 has equal vertex indices 0",
                "Edge 2 is a duplicate of 1",
                "Edge 3 has out of range vertex (4, 7)",
                "Face 0 has missing edge (3, 4)",
                "Face 1 has invalid material index -3",
                "Face 1 has invalid size 2",
                "Face 2 is a duplicate of 0",
                "Face 3 has invalid vertex 9",
                "Face 4 has missing edge (1, 2)",
                "Face 5 has duplicate vertex 1",
                "Face 6 is a duplicate of 4",
            ]
        );
        assert!(is_valid(&m));
        assert_eq!((m.faces_num(), m.edges.len(), m.positions[5]), (2, 7, [0.0; 3]));
        assert_eq!(a.lookup("face").map(|a| a.data.values()), Some(&AttrValues::Int32(vec![0, 4].into())));
        assert_eq!(duplicate_faces(&m), [None, None]);
    }

    #[test]
    fn broken_offsets_lose_all_faces() {
        for offsets in [vec![0, 4, 9], vec![1, 4, 8], vec![0, 9, 8]] {
            let mut m = quads();
            m.face_offsets = offsets.into();
            assert_eq!(validate(&mut m, &mut AttributeStorage::default(), false).len(), 1);
            assert_eq!((m.faces_num(), m.corners_num(), m.edges.len()), (0, 0, 7));
        }
    }

    #[test]
    fn missing_edges_are_made() {
        for allow in [true, false] {
            let mut m = quads();
            m.edges.to_mut().truncate(3);
            assert_eq!(validate(&mut m, &mut AttributeStorage::default(), allow).is_empty(), allow);
            assert!(is_valid(&m) && m.edges.len() == 7, "{allow}");
        }
    }
}
