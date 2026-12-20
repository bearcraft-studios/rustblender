// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_flip_faces.cc (v5.3.1). Not ported yet: the
// older layers (tangents, grid paint masks, original spaces, multires displacements).

//! Turning faces around.

use crate::Mesh;
use crate::attribute_storage::{AttrData, AttrDomain, AttributeStorage};
use blenlib::index_mask::IndexMask;

/// `mesh_flip_faces`: turns the selected faces around, which keep their first corner. The attributes of
/// their corners (other than those in `mesh` itself) go along.
pub fn flip_faces(mesh: &mut Mesh<'_>, attributes: &mut AttributeStorage<'_>, selection: &IndexMask) {
    let faces: Vec<_> = selection.iter().map(|f| mesh.face(f)).filter(|f| f.len() > 1).collect();
    let verts = mesh.corner_verts.to_mut();
    for f in &faces {
        if let Some(verts) = verts.get_mut(f.start + 1..f.end) {
            verts.reverse();
        }
    }
    // An edge follows its corner, so these turn around with one fewer on the other side.
    let edges = mesh.corner_edges.to_mut();
    for f in &faces {
        if let Some(edges) = edges.get_mut(f.clone()) {
            edges.reverse();
        }
    }
    if let Some(normals) = &mut mesh.custom_normals {
        let normals = normals.to_mut();
        for f in &faces {
            if let Some(normals) = normals.get_mut(f.start + 1..f.end) {
                normals.reverse();
            }
        }
    }
    for a in attributes.iter_mut() {
        if a.domain != AttrDomain::Corner || a.name == ".corner_vert" || a.name == ".corner_edge" {
            continue;
        }
        if let AttrData::Array(values) = &mut a.data {
            for f in &faces {
                values.reverse_range(f.start + 1..f.end);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attribute_storage::{AttrValues, Attribute};
    use crate::mesh::tests::mesh_of;
    use crate::mesh_calc_edges::calc_edges;
    use blenlib::offset_indices::OffsetIndices;

    #[test]
    fn only_the_selected_faces_turn() {
        let p = (0..7).map(|i| [i as f32, 0.0, 0.0]).collect();
        let mut m = mesh_of(p, &[vec![0, 1, 2, 3], vec![3, 2, 4], vec![2, 5, 6, 4, 1]]);
        let e = calc_edges(OffsetIndices::new(&m.face_offsets), &m.corner_verts, &[], true);
        (m.edges, m.corner_edges) = (e.edges.into(), e.corner_edges.into());
        let mut a = AttributeStorage::default();
        let data = AttrData::Array(AttrValues::Int32((0..12).collect::<Vec<_>>().into()));
        a.add(Attribute { name: "corner".into(), domain: AttrDomain::Corner, data });
        let before = (m.clone(), a.clone());
        let some = IndexMask::from_indices(&[0, 2]);
        flip_faces(&mut m, &mut a, &some);
        assert_eq!(*m.corner_verts, [0, 3, 2, 1, 3, 2, 4, 2, 1, 4, 6, 5]);
        let want = AttrValues::Int32(vec![0, 3, 2, 1, 4, 5, 6, 7, 11, 10, 9, 8].into());
        assert_eq!(a.lookup("corner").map(|a| a.data.values()), Some(&want));
        // Each corner's edge still goes from its vertex to the next one's.
        for f in 0..3 {
            let r = m.face(f);
            for c in r.clone() {
                let next = if c + 1 == r.end { r.start } else { c + 1 };
                let mut ends = m.edges[m.corner_edges[c] as usize];
                let mut verts = [m.corner_verts[c], m.corner_verts[next]];
                ends.sort_unstable();
                verts.sort_unstable();
                assert_eq!(ends, verts, "{f} {c}");
            }
        }
        flip_faces(&mut m, &mut a, &some);
        assert_eq!((&m.corner_verts, &m.corner_edges, &a), (&before.0.corner_verts, &before.0.corner_edges, &before.1));
    }
}
