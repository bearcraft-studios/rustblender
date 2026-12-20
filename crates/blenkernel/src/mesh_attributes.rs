// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenkernel/intern/mesh_attributes.cc and the mixers of
// BKE_attribute_math.hh (v5.3.1): the same values added in the same order. The original has a function
// for each pair of domains; here each pair is a list of who gives to whom.

//! Attribute values of one part of a mesh seen from another: a vertex gets the mean of its corners, a
//! face of its vertices, and so on.

use crate::Mesh;
use crate::attribute_math::{Kind, map_attr_values};
use crate::attribute_storage::{AttrDomain, AttrValues};

/// Calls `give(to, from)` for every element of `to` and everything of `from` it takes part in, in the
/// original's order; `None` for domains a mesh doesn't have.
fn for_each_pair(mesh: &Mesh<'_>, from: AttrDomain, to: AttrDomain, mut give: impl FnMut(i32, i32)) -> Option<()> {
    use AttrDomain::{Corner, Edge, Face, Point};
    let corners = |mut f: Box<dyn FnMut(i32, i32, i32, i32) + '_>| {
        // Face, corner, the one after it and the one before it.
        for face in 0..mesh.faces_num() {
            let r = mesh.face(face);
            let (start, end) = (r.start as i32, r.end as i32);
            for c in start..end {
                let next = if c + 1 == end { start } else { c + 1 };
                f(face as i32, c, next, if c == start { end - 1 } else { c - 1 });
            }
        }
    };
    let vert = |c: i32| mesh.corner_verts.get(c.cast_unsigned() as usize).copied().unwrap_or(-1);
    let edge = |c: i32| mesh.corner_edges.get(c.cast_unsigned() as usize).copied().unwrap_or(-1);
    match (from, to) {
        (Corner, Point) => corners(Box::new(|_, c, _, _| give(vert(c), c))),
        (Corner, Face) => corners(Box::new(|f, c, _, _| give(f, c))),
        (Corner, Edge) => corners(Box::new(|_, c, next, _| {
            give(edge(c), c);
            give(edge(c), next);
        })),
        (Point, Corner) => corners(Box::new(|_, c, _, _| give(c, vert(c)))),
        (Point, Face) => corners(Box::new(|f, c, _, _| give(f, vert(c)))),
        (Point, Edge) => {
            for (i, &[a, b]) in (0i32..).zip(mesh.edges.iter()) {
                give(i, a);
                give(i, b);
            }
        }
        (Face, Point) => corners(Box::new(|f, c, _, _| give(vert(c), f))),
        (Face, Corner) => corners(Box::new(|f, c, _, _| give(c, f))),
        (Face, Edge) => corners(Box::new(|f, c, _, _| give(edge(c), f))),
        (Edge, Corner) => corners(Box::new(|_, c, _, prev| {
            give(c, edge(c));
            give(c, edge(prev));
        })),
        (Edge, Point) => {
            for (i, &[a, b]) in (0i32..).zip(mesh.edges.iter()) {
                give(a, i);
                give(b, i);
            }
        }
        (Edge, Face) => corners(Box::new(|f, c, _, _| give(f, edge(c)))),
        _ => return None,
    }
    Some(())
}

/// The number of elements of a domain (`Mesh::attributes().domain_size`).
#[must_use]
pub fn domain_size(mesh: &Mesh<'_>, domain: AttrDomain) -> usize {
    match domain {
        AttrDomain::Point => mesh.verts_num(),
        AttrDomain::Edge => mesh.edges.len(),
        AttrDomain::Face => mesh.faces_num(),
        AttrDomain::Corner => mesh.corners_num(),
        _ => 0,
    }
}

/// Values of `from` for every element of `to`: corners take those of their vertex or face, edges are between their
/// two vertices, and all others get the mean of what is on them, or the type's default if that is nothing.
fn mixed<K: Kind>(mesh: &Mesh<'_>, src: &[K::Value], from: AttrDomain, to: AttrDomain) -> Option<Vec<K::Value>> {
    use AttrDomain::{Corner, Edge, Face, Point};
    let at = |i: i32| src.get(usize::try_from(i).ok()?).copied();
    let size = domain_size(mesh, to);
    match (from, to) {
        (Point, Edge) => mesh.edges.iter().map(|&[a, b]| Some(K::mix2(0.5, at(a)?, at(b)?))).collect(),
        (Point | Face, Corner) => {
            let mut copies = vec![K::DEFAULT; size];
            for_each_pair(mesh, from, to, |to, from| {
                if let (Some(copy), Some(v)) = (usize::try_from(to).ok().and_then(|to| copies.get_mut(to)), at(from)) {
                    *copy = v;
                }
            })?;
            Some(copies)
        }
        _ => {
            let mut sums = vec![(K::ZERO, 0.0_f32); size];
            for_each_pair(mesh, from, to, |to, from| {
                let sum = usize::try_from(to).ok().and_then(|to| sums.get_mut(to));
                if let (Some((sum, total)), Some(v)) = (sum, at(from)) {
                    (*sum, *total) = (K::add(*sum, v, 1.0), *total + 1.0);
                }
            })?;
            let mean = |(sum, total)| if total > 0.0 { K::finish(sum, 1.0 / total) } else { K::DEFAULT };
            Some(sums.into_iter().map(mean).collect())
        }
    }
}

/// The same of a selection: one of faces reaches everything on them, one of edges both their ends; the other ways
/// around, all parts must be selected.
fn selected(mesh: &Mesh<'_>, src: &[u8], from: AttrDomain, to: AttrDomain) -> Option<Vec<u8>> {
    use AttrDomain::{Corner, Edge, Face, Point};
    let any = matches!((from, to), (Edge, Point) | (Face, _));
    let mut counts = vec![[0_u32; 2]; domain_size(mesh, to)];
    for_each_pair(mesh, from, to, |to, from| {
        let (Ok(to), Ok(from)) = (usize::try_from(to), usize::try_from(from)) else { return };
        if let (Some([set, all]), Some(&v)) = (counts.get_mut(to), src.get(from)) {
            *set += u32::from(v != 0);
            *all += 1;
        }
    })?;
    if (from, to) == (Corner, Point) {
        // The original starts with every vertex selected and only clears those of unselected corners and those
        // without edges: one on an edge but in no face stays selected.
        for v in mesh.edges.iter().flatten().filter_map(|&v| usize::try_from(v).ok()) {
            if let Some(c @ [0, 0]) = counts.get_mut(v) {
                *c = [1, 1];
            }
        }
    }
    Some(counts.into_iter().map(|[set, all]| u8::from(set > 0 && (any || set == all))).collect())
}

/// `adapt_mesh_attribute_domain`: `values` of the domain `from` for every element of the domain `to`.
/// `None` for domains a mesh doesn't have and the wrong number of values.
#[must_use]
pub fn adapt_domain(
    mesh: &Mesh<'_>,
    values: &AttrValues<'_>,
    from: AttrDomain,
    to: AttrDomain,
) -> Option<AttrValues<'static>> {
    if values.len() != domain_size(mesh, from) {
        return None;
    }
    if from == to {
        return Some(values.clone().into_owned());
    }
    if let AttrValues::Bool(src) = values {
        return Some(AttrValues::Bool(selected(mesh, src, from, to)?.into()));
    }
    Some(map_attr_values!(values, K, src => mixed::<K>(mesh, src, from, to)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::mesh_of;
    use crate::mesh_calc_edges::calc_edges;
    use blenlib::offset_indices::OffsetIndices;

    /// Two quads side by side and a loose vertex.
    fn mesh() -> Mesh<'static> {
        let p = (0..7).map(|i| [i as f32, 0.0, 0.0]).collect();
        let mut m = mesh_of(p, &[vec![0, 1, 4, 3], vec![1, 2, 5, 4]]);
        let e = calc_edges(OffsetIndices::new(&m.face_offsets), &m.corner_verts, &[], true);
        (m.edges, m.corner_edges) = (e.edges.into(), e.corner_edges.into());
        m
    }

    #[test]
    fn means_and_selections() {
        use AttrDomain::{Corner, Edge, Face, Point};
        let m = mesh();
        let to = |v: AttrValues<'static>, a, b| adapt_domain(&m, &v, a, b).unwrap();
        assert_eq!(
            to(AttrValues::Float(vec![1.0, 3.0].into()), Face, Point),
            AttrValues::Float(vec![1.0, 2.0, 3.0, 1.0, 2.0, 3.0, 0.0].into())
        );
        assert_eq!(to(AttrValues::Int32(vec![1, 2].into()), Face, Edge).len(), 7);
        assert_eq!(
            to(AttrValues::Int32(vec![1, 2, 3, 4, 5, 6, 7].into()), Point, Face),
            AttrValues::Int32(vec![3, 4].into())
        );
        // Both faces' vertices, but only the first face's corners.
        let faces = AttrValues::Bool(vec![1, 0].into());
        assert_eq!(to(faces.clone(), Face, Point), AttrValues::Bool(vec![1, 1, 0, 1, 1, 0, 0].into()));
        assert_eq!(to(faces, Face, Corner), AttrValues::Bool(vec![1, 1, 1, 1, 0, 0, 0, 0].into()));
        let points = AttrValues::Bool(vec![1, 1, 0, 1, 1, 0, 1].into());
        assert_eq!(to(points, Point, Face), AttrValues::Bool(vec![1, 0].into()));
        let black = to(AttrValues::ColorByte(vec![[10; 4], [20; 4]].into()), Face, Point);
        assert!(matches!(black, AttrValues::ColorByte(c) if c[1] == [15; 4] && c[6] == [0, 0, 0, 255]));
        assert!(adapt_domain(&m, &AttrValues::Float(vec![1.0].into()), Face, Point).is_none());
        assert!(adapt_domain(&m, &AttrValues::Float(vec![1.0, 2.0].into()), Face, AttrDomain::Curve).is_none());
        for (a, n) in [(Point, 7), (Edge, 7), (Face, 2), (Corner, 8)] {
            for b in [Point, Edge, Face, Corner] {
                let v = to(AttrValues::Float3(vec![[0.5; 3]; n].into()), a, b);
                assert_eq!(v.len(), domain_size(&m, b));
            }
        }
    }
}
