// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenkernel/intern/mesh_attributes.cc and the mixers of
// BKE_attribute_math.hh (v5.3.1): the same values added in the same order. The original has a function
// for each pair of domains; here each pair is a list of who gives to whom. Not ported yet: matrices
// and rotations, whose mean is taken of their parts.

//! Attribute values of one part of a mesh seen from another: a vertex gets the mean of its corners, a
//! face of its vertices, and so on.

use crate::Mesh;
use crate::attribute_storage::{AttrDomain, AttrValues};

/// Calls `give(to, from)` for every element of `to` and everything of `from` it takes part in, in the
/// original's order; `None` for domains a mesh doesn't have.
pub(crate) fn for_each_pair(
    mesh: &Mesh<'_>,
    from: AttrDomain,
    to: AttrDomain,
    mut give: impl FnMut(i32, i32),
) -> Option<()> {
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

/// The mean of what each element gets (`SimpleMixer`, `SimpleMixerWithAccumulationType`): `N` numbers
/// of type `A` are added up, then scaled. An element that gets nothing has the value of zeros.
macro_rules! mean {
    ($src:expr, $size:expr, $pairs:expr, $acc:ty, $n:literal, $wide:expr, $narrow:expr) => {{
        let (wide, narrow) = ($wide, $narrow);
        let mut sums = vec![([0.0 as $acc; $n], 0.0f32); $size];
        $pairs(&mut |to: i32, from: i32| {
            let (Ok(to), Ok(from)) = (usize::try_from(to), usize::try_from(from)) else { return };
            if let (Some((sum, weight)), Some(&v)) = (sums.get_mut(to), $src.get(from)) {
                let v: [$acc; $n] = wide(v);
                for (s, x) in sum.iter_mut().zip(v) {
                    *s += x;
                }
                *weight += 1.0;
            }
        })?;
        sums.into_iter()
            .map(|(sum, weight)| {
                let scale = <$acc>::from(1.0 / weight);
                narrow(if weight > 0.0 { sum.map(|s| s * scale) } else { [0.0; $n] }, weight > 0.0)
            })
            .collect::<Vec<_>>()
            .into()
    }};
}

/// `adapt_mesh_attribute_domain`: `values` of the domain `from` for every element of the domain `to`.
/// `None` for domains a mesh doesn't have, the wrong number of values, and types not ported yet.
#[must_use]
pub fn adapt_domain(
    mesh: &Mesh<'_>,
    values: &AttrValues<'_>,
    from: AttrDomain,
    to: AttrDomain,
) -> Option<AttrValues<'static>> {
    use AttrDomain::{Corner, Edge, Face, Point};
    if values.len() != domain_size(mesh, from) {
        return None;
    }
    if from == to {
        return Some(values.clone().into_owned());
    }
    let size = domain_size(mesh, to);
    let pairs = |give: &mut dyn FnMut(i32, i32)| for_each_pair(mesh, from, to, give);
    Some(match values {
        AttrValues::Bool(src) => {
            // A selection of faces reaches everything on them, of edges both their ends; the other ways
            // around, all parts must be selected.
            let any = matches!((from, to), (Edge, Point) | (Face, _));
            let mut counts = vec![[0u32; 2]; size];
            pairs(&mut |to, from| {
                let (Ok(to), Ok(from)) = (usize::try_from(to), usize::try_from(from)) else { return };
                if let (Some([set, all]), Some(&v)) = (counts.get_mut(to), src.get(from)) {
                    *set += u32::from(v != 0);
                    *all += 1;
                }
            })?;
            if (from, to) == (Corner, Point) {
                // The original starts with every vertex selected and only clears those of unselected
                // corners and those without edges: one on an edge but in no face stays selected.
                for v in mesh.edges.iter().flatten().filter_map(|&v| usize::try_from(v).ok()) {
                    if let Some(c @ [0, 0]) = counts.get_mut(v) {
                        *c = [1, 1];
                    }
                }
            }
            let of = |[set, all]: [u32; 2]| u8::from(set > 0 && (any || set == all));
            AttrValues::Bool(counts.into_iter().map(of).collect::<Vec<_>>().into())
        }
        AttrValues::Int8(src) => {
            AttrValues::Int8(mean!(src, size, pairs, f32, 1, |v: i8| [f32::from(v)], |v: [f32; 1], _| {
                v[0].round() as i8
            }))
        }
        AttrValues::Int32(src) => {
            AttrValues::Int32(mean!(src, size, pairs, f64, 1, |v: i32| [f64::from(v)], |v: [f64; 1], _| {
                v[0].round() as i32
            }))
        }
        AttrValues::Int32_2D(src) => {
            AttrValues::Int32_2D(mean!(src, size, pairs, f64, 2, |v: [i32; 2]| v.map(f64::from), |v: [f64; 2], _| {
                v.map(|x| x.round() as i32)
            }))
        }
        AttrValues::Int16_2D(src) => {
            AttrValues::Int16_2D(mean!(src, size, pairs, f32, 2, |v: [i16; 2]| v.map(f32::from), |v: [f32; 2], _| {
                v.map(|x| x.round() as i16)
            }))
        }
        AttrValues::Float(src) => {
            AttrValues::Float(mean!(src, size, pairs, f32, 1, |v: f32| [v], |v: [f32; 1], _| v[0]))
        }
        AttrValues::Float2(src) => {
            AttrValues::Float2(mean!(src, size, pairs, f32, 2, |v: [f32; 2]| v, |v: [f32; 2], _| v))
        }
        AttrValues::Float3(src) => {
            AttrValues::Float3(mean!(src, size, pairs, f32, 3, |v: [f32; 3]| v, |v: [f32; 3], _| v))
        }
        AttrValues::Float4(src) => {
            AttrValues::Float4(mean!(src, size, pairs, f32, 4, |v: [f32; 4]| v, |v: [f32; 4], _| v))
        }
        // Colours that get nothing are black, not clear.
        AttrValues::ColorFloat(src) => {
            AttrValues::ColorFloat(mean!(src, size, pairs, f32, 4, |v: [f32; 4]| v, |v: [f32; 4], any| {
                if any { v } else { [0.0, 0.0, 0.0, 1.0] }
            }))
        }
        AttrValues::ColorByte(src) => {
            AttrValues::ColorByte(mean!(src, size, pairs, f32, 4, |v: [u8; 4]| v.map(f32::from), |v: [f32; 4], any| {
                if any { v.map(|x| x as u8) } else { [0, 0, 0, 255] }
            }))
        }
        AttrValues::Float4x4(_) | AttrValues::Quaternion(_) => return None,
    })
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
