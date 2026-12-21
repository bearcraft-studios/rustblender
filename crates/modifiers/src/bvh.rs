// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/bvh.cc (v5.3.1). Until blenkernel has it: only
// `Mesh::bvh_tris` and `Tree::closest_point`.

//! The point of a mesh's surface that is closest to another.
//!
//! The original asks Embree. Its answer is the closest triangle, and of several exactly as far the one with the
//! least index, so any tree gives the same one.

use blenlib::kdopbvh::{BVHTree, BVHTreeNearest};
use blenlib::math_geom::closest_on_tri_to_point_v3;
use blenlib::math_vector::len_squared_v3v3;

type Float3 = [f32; 3];

/// The triangles of a mesh by where they are.
pub struct TrisTree<'a> {
    tree: BVHTree<6>,
    positions: &'a [Float3],
    /// The vertices of each triangle.
    tris: Vec<[usize; 3]>,
}

impl<'a> TrisTree<'a> {
    /// `Mesh::bvh_tris`.
    #[must_use]
    pub fn new(positions: &'a [Float3], tris: Vec<[usize; 3]>) -> Self {
        // The boxes are a little larger than their triangles, so that rounding never leaves out one that is as
        // close as the closest.
        let size = positions.as_flattened().iter().fold(1.0f32, |m, x| m.max(x.abs()));
        let mut tree = BVHTree::new(tris.len(), size * 8.0 * f32::EPSILON, 4);
        for (i, tri) in tris.iter().enumerate() {
            tree.insert(i32::try_from(i).unwrap_or(-1), &tri.map(|v| point(positions, v)));
        }
        tree.balance();
        Self { tree, positions, tris }
    }

    /// `Tree::closest_point`: the index of the closest triangle; `None` without triangles, or for a point that
    /// isn't finite.
    #[must_use]
    pub fn closest_tri(&self, co: Float3) -> Option<usize> {
        let mut best: Option<(f32, i32)> = None;
        let mut nearest = BVHTreeNearest::default();
        self.tree.find_nearest(co, &mut nearest, |index, co, nearest| {
            let Some(&tri) = usize::try_from(index).ok().and_then(|i| self.tris.get(i)) else { return };
            let [a, b, c] = tri.map(|v| point(self.positions, v));
            let dist_sq = len_squared_v3v3(co, closest_on_tri_to_point_v3(co, a, b, c).0);
            let is_closer = match best {
                None => dist_sq < f32::MAX,
                Some((d, i)) => dist_sq < d || dist_sq == d && index < i,
            };
            if is_closer {
                best = Some((dist_sq, index));
                nearest.index = index;
                // Just above it: triangles exactly as far are looked at too.
                nearest.dist_sq = dist_sq.next_up();
            }
        });
        best.and_then(|(_, i)| usize::try_from(i).ok())
    }
}

fn point(positions: &[Float3], v: usize) -> Float3 {
    positions.get(v).copied().unwrap_or_default()
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    /// Of triangles exactly as far the least index, wherever it stands in the tree; and the closest one of many,
    /// as looking at each of them finds it.
    #[test]
    fn the_closest_triangle_and_the_least_index_of_equals() {
        let n = 12usize;
        let co = |i: usize| [(i % (n + 1)) as f32, (i / (n + 1)) as f32, 0.0];
        let positions: Vec<Float3> = (0..(n + 1) * (n + 1)).map(co).collect();
        let quad = |i: usize| {
            let v = i / n * (n + 1) + i % n;
            [[v, v + 1, v + n + 2], [v, v + n + 2, v + n + 1]]
        };
        let tris: Vec<[usize; 3]> = (0..n * n).flat_map(quad).collect();
        let tree = TrisTree::new(&positions, tris.clone());
        for k in 0..500usize {
            // Many of them are above vertices and edges, where several triangles are equally far.
            let at = [(k * 7 % 53) as f32 * 0.25, (k * 11 % 57) as f32 * 0.25, (k % 5) as f32 * 0.5];
            let dist = |tri: &[usize; 3]| {
                let [a, b, c] = tri.map(|v| positions.get(v).copied().expect("a vertex"));
                len_squared_v3v3(at, closest_on_tri_to_point_v3(at, a, b, c).0)
            };
            let least = tris.iter().map(dist).fold(f32::MAX, f32::min);
            assert_eq!(tree.closest_tri(at), tris.iter().position(|t| dist(t) == least), "at {at:?}");
        }
        assert_eq!(TrisTree::new(&[], Vec::new()).closest_tri([0.0; 3]), None);
    }
}
