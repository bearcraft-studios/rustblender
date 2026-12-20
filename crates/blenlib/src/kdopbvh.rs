// SPDX-FileCopyrightText: 2006 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/BLI_kdopbvh.cc (v5.3.1): the tree is built from the same
// splits, so queries meet the leaves in the original's order and ties come out the same. The
// original keeps the leaves where they were inserted and sorts pointers to them; here the leaves
// themselves are sorted, so neighbours in the tree are neighbours in memory. Not ported yet: the
// nearest item on the screen (`BLI_bvhtree_find_nearest_projected`) and plane intersection.

//! Bounding volume hierarchies of k-DOPs: boxes (`A` = 6 numbers per volume) or volumes cut on more
//! axes (8, 14 or 26). Insert items, [`BVHTree::balance`], then ask for rays, nearest points,
//! ranges and overlaps.

use crate::Float3;
use crate::heap_simple::HeapSimple;
use crate::math_base::{max_ff, std_max, std_min};
use crate::math_geom::IsectRayPrecalc;
use crate::math_vector::{dot_v3, len_squared_v3v3, madd_v3_fl};
use rayon::prelude::*;

/// `bvhtree_kdop_axes`.
const KDOP_AXES: [Float3; 13] = [
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0],
    [1.0, 1.0, 1.0],
    [1.0, -1.0, 1.0],
    [1.0, 1.0, -1.0],
    [1.0, -1.0, -1.0],
    [1.0, 1.0, 0.0],
    [1.0, 0.0, 1.0],
    [0.0, 1.0, 1.0],
    [1.0, -1.0, 0.0],
    [1.0, 0.0, -1.0],
    [0.0, 1.0, -1.0],
];

/// `bvhtree_kdop_axes_length`.
const SQRT_3: f32 = 1.732_050_8;
const KDOP_AXES_LENGTH: [f32; 13] = [
    1.0,
    1.0,
    1.0,
    SQRT_3,
    SQRT_3,
    SQRT_3,
    SQRT_3,
    std::f32::consts::SQRT_2,
    std::f32::consts::SQRT_2,
    std::f32::consts::SQRT_2,
    std::f32::consts::SQRT_2,
    std::f32::consts::SQRT_2,
    std::f32::consts::SQRT_2,
];

/// `KDOPBVH_THREAD_LEAF_THRESHOLD`.
const THREAD_LEAF_THRESHOLD: usize = 1024;

/// `BVH_RAYCAST_DIST_MAX`.
pub const BVH_RAYCAST_DIST_MAX: f32 = f32::MAX / 2.0;

/// `BVHNode`. A leaf holds the caller's index, a branch how many children it has.
#[derive(Clone, Copy, Debug)]
struct Node<const A: usize> {
    /// Smallest and biggest value on each axis.
    bv: [f32; A],
    index: i32,
    /// For a leaf: its number in order of insertion. For a branch: where its children start.
    link: u32,
    node_num: u8,
    main_axis: u8,
}

/// `BVHTreeNearest`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BVHTreeNearest {
    pub index: i32,
    pub co: Float3,
    pub no: Float3,
    pub dist_sq: f32,
}

impl Default for BVHTreeNearest {
    fn default() -> Self {
        Self { index: -1, co: [0.0; 3], no: [0.0; 3], dist_sq: f32::MAX }
    }
}

/// `BVHTreeRay`: the ray a callback tests its item with.
#[derive(Clone, Copy, Debug)]
pub struct BVHTreeRay {
    pub origin: Float3,
    pub direction: Float3,
    pub radius: f32,
    pub isect_precalc: IsectRayPrecalc,
}

/// `BVHTreeRayHit`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BVHTreeRayHit {
    pub index: i32,
    pub co: Float3,
    pub no: Float3,
    pub dist: f32,
}

impl Default for BVHTreeRayHit {
    fn default() -> Self {
        Self { index: -1, co: [0.0; 3], no: [0.0; 3], dist: BVH_RAYCAST_DIST_MAX }
    }
}

/// `BVHTree`.
#[derive(Clone, Debug)]
pub struct BVHTree<const A: usize = 6> {
    /// The leaves, in the order of the tree once balanced, then the branches, root first.
    nodes: Vec<Node<A>>,
    /// `tree_type` places per branch, holding indices into `nodes`.
    children: Vec<u32>,
    /// Where each leaf went, by number of insertion.
    leaf_at: Vec<u32>,
    leaf_num: usize,
    epsilon: f32,
    tree_type: usize,
}

#[inline(always)]
fn bv_get(bv: &[f32], i: usize) -> f32 {
    bv.get(i).copied().unwrap_or(0.0)
}

/// `node_minmax_init`.
fn bv_empty<const A: usize>() -> [f32; A] {
    let mut bv = [f32::MAX; A];
    for pair in bv.as_chunks_mut::<2>().0 {
        pair[1] = -f32::MAX;
    }
    bv
}

/// One volume grown to hold another.
#[inline]
fn bv_join<const A: usize>(bv: &mut [f32; A], other: &[f32; A]) {
    for (a, b) in bv.as_chunks_mut::<2>().0.iter_mut().zip(other.as_chunks::<2>().0) {
        a[0] = std_min(b[0], a[0]);
        a[1] = std_max(b[1], a[1]);
    }
}

/// `create_kdop_hull`.
fn bv_add_points<const A: usize>(bv: &mut [f32; A], co: &[Float3]) {
    for &p in co {
        for (pair, axis) in bv.as_chunks_mut::<2>().0.iter_mut().zip(KDOP_AXES) {
            let v = dot_v3(p, axis);
            pair[0] = std_min(v, pair[0]);
            pair[1] = std_max(v, pair[1]);
        }
    }
}

/// `bvhtree_node_inflate`.
fn bv_inflate<const A: usize>(bv: &mut [f32; A], dist: f32) {
    for (pair, len) in bv.as_chunks_mut::<2>().0.iter_mut().zip(KDOP_AXES_LENGTH) {
        pair[0] -= dist * len;
        pair[1] += dist * len;
    }
}

/// `get_largest_axis`: the place of that axis' biggest value in a volume.
fn largest_axis(bv: &[f32]) -> usize {
    let size = [bv_get(bv, 1) - bv_get(bv, 0), bv_get(bv, 3) - bv_get(bv, 2), bv_get(bv, 5) - bv_get(bv, 4)];
    if size[0] > size[1] {
        if size[0] > size[2] { 1 } else { 5 }
    } else if size[1] > size[2] {
        3
    } else {
        5
    }
}

/// `tree_overlap_test`.
#[inline]
fn bv_overlap<const A: usize>(a: &[f32; A], b: &[f32; A]) -> bool {
    !a.as_chunks::<2>().0.iter().zip(b.as_chunks::<2>().0).any(|(a, b)| a[0] > b[1] || b[0] > a[1])
}

/// `calc_nearest_point_squared`: the point of a box closest to `proj`, and how far it is.
#[inline]
fn nearest_point_squared<const A: usize>(proj: Float3, bv: &[f32; A]) -> (Float3, f32) {
    let f = |v: f32, i: usize| std_min(bv_get(bv, i + 1), std_max(bv_get(bv, i), v));
    let nearest = [f(proj[0], 0), f(proj[1], 2), f(proj[2], 4)];
    (nearest, len_squared_v3v3(proj, nearest))
}

/// `isect_aabb_v3`.
#[inline]
fn point_inside<const A: usize>(co: Float3, bv: &[f32; A]) -> bool {
    co.iter().zip(bv.as_chunks::<2>().0).all(|(&c, b)| c > b[0] && c < b[1])
}

// Building.

/// `partition_nth_element`: the `n`th item by `bv[axis]` in its place, smaller ones before it. The
/// same steps as the original's, so the same order.
fn partition_nth_element<const A: usize>(a: &mut [Node<A>], mut begin: usize, mut end: usize, n: usize, axis: usize) {
    let key = |a: &[Node<A>], i: usize| a.get(i).map_or(f32::NAN, |x| bv_get(&x.bv, axis));
    while end.saturating_sub(begin) > 3 {
        // `bvh_medianof3`.
        let (lo, mid, hi) = (key(a, begin), key(a, usize::midpoint(begin, end)), key(a, end - 1));
        let x = if mid < lo {
            if hi < mid {
                mid
            } else if hi < lo {
                hi
            } else {
                lo
            }
        } else if hi < mid {
            if hi < lo { lo } else { hi }
        } else {
            mid
        };
        // `bvh_partition`.
        let (mut i, mut j) = (begin, end);
        let cut = loop {
            while key(a, i) < x {
                i += 1;
            }
            j = j.saturating_sub(1);
            while j > begin && x < key(a, j) {
                j -= 1;
            }
            if i >= j {
                break i;
            }
            a.swap(i, j);
            i += 1;
        };
        if cut <= n {
            begin = cut;
        } else {
            end = cut;
        }
    }
    // `bvh_insertionsort`.
    for i in begin..end {
        let mut j = i;
        while j > begin && key(a, j) < key(a, j - 1) {
            a.swap(j, j - 1);
            j -= 1;
        }
    }
}

/// `BVHBuildHelper`: how many leaves go under each branch of a level.
struct BuildHelper {
    leafs_num: usize,
    leafs_per_child: [usize; 34],
    branches_on_level: [usize; 34],
    remain_leafs: usize,
}

impl BuildHelper {
    /// `build_implicit_tree_helper`.
    fn new(tree_type: usize, leafs_num: usize) -> Self {
        let mut per_child = 1usize;
        while per_child < leafs_num {
            per_child *= tree_type;
        }
        let (mut leafs_per_child, mut branches_on_level) = ([0; 34], [0; 34]);
        let mut branches = 1usize;
        let mut second = 0;
        for (depth, (l, b)) in leafs_per_child.iter_mut().zip(&mut branches_on_level).enumerate() {
            (*l, *b) = (per_child, branches);
            if depth == 1 {
                second = per_child;
            }
            if per_child == 0 {
                break;
            }
            per_child /= tree_type;
            branches = branches.saturating_mul(tree_type);
        }
        let remain = leafs_num.saturating_sub(second);
        let nnodes = (remain + tree_type).saturating_sub(2) / (tree_type - 1);
        Self { leafs_num, leafs_per_child, branches_on_level, remain_leafs: remain + nnodes }
    }

    /// `implicit_leafs_index`: the first leaf under a branch.
    fn leafs_index(&self, depth: usize, child_index: usize) -> usize {
        let at = |a: &[usize; 34], i: usize| a.get(i).copied().unwrap_or(0);
        let min_leaf_index = child_index * at(&self.leafs_per_child, depth - 1);
        if min_leaf_index <= self.remain_leafs {
            return min_leaf_index;
        }
        let per_child = at(&self.leafs_per_child, depth);
        if per_child != 0 {
            let after = at(&self.branches_on_level, depth - 1).saturating_sub(child_index) * per_child;
            return self.leafs_num.saturating_sub(after);
        }
        self.remain_leafs
    }
}

/// `implicit_needed_branches`.
fn needed_branches(tree_type: usize, leafs: usize) -> usize {
    ((leafs + tree_type).saturating_sub(3) / (tree_type - 1)).max(1)
}

impl<const A: usize> BVHTree<A> {
    /// `BLI_bvhtree_new`: every volume is grown by `epsilon`; a branch has up to `tree_type`
    /// children (2 to 32).
    #[must_use]
    pub fn new(maxsize: usize, epsilon: f32, tree_type: usize) -> Self {
        const { assert!(A == 6 || A == 8 || A == 14 || A == 26) };
        let tree_type = tree_type.clamp(2, 32);
        Self {
            nodes: Vec::with_capacity(maxsize + needed_branches(tree_type, maxsize)),
            children: Vec::new(),
            leaf_at: Vec::new(),
            leaf_num: 0,
            epsilon: max_ff(f32::EPSILON, epsilon),
            tree_type,
        }
    }

    /// `BLI_bvhtree_insert`: an item around some points. Call [`Self::balance`] after the last one.
    pub fn insert(&mut self, index: i32, co: &[Float3]) {
        if self.nodes.len() > self.leaf_num {
            self.unbalance();
        }
        let mut bv = bv_empty::<A>();
        bv_add_points(&mut bv, co);
        bv_inflate(&mut bv, self.epsilon);
        self.nodes.push(Node { bv, index, link: self.leaf_num as u32, node_num: 0, main_axis: 0 });
        self.leaf_num += 1;
    }

    /// The leaves alone, in the order they were inserted.
    fn unbalance(&mut self) {
        self.nodes.truncate(self.leaf_num);
        self.nodes.sort_by_key(|n| n.link);
    }

    /// `BLI_bvhtree_balance` (`non_recursive_bvh_div_nodes`): an implicit tree, level by level; the
    /// branches of one level on many threads when there are more than 1024 leaves.
    pub fn balance(&mut self) {
        self.unbalance();
        let (tt, n) = (self.tree_type, self.leaf_num);
        self.children.clear();
        self.leaf_at.clear();
        if n == 0 {
            return;
        }
        let branches_num = needed_branches(tt, n);
        self.children.resize(branches_num * tt, u32::MAX);
        let mut branches =
            vec![Node { bv: bv_empty::<A>(), index: 0, link: 0, node_num: 0, main_axis: 0 }; branches_num];
        let leafs = self.nodes.as_mut_slice();
        if n == 1 {
            if let (Some(root), Some(leaf), Some(c)) = (branches.first_mut(), leafs.first(), self.children.first_mut())
            {
                bv_join(&mut root.bv, &leaf.bv);
                root.main_axis = (largest_axis(&root.bv) / 2) as u8;
                root.node_num = 1;
                *c = 0;
            }
        } else {
            let data = BuildHelper::new(tt, n);
            // Branches are numbered from 1 here: branch `j`'s children are `j * tt + 2 - tt + k`.
            let (mut first, mut depth) = (1, 1);
            while first <= branches_num {
                let first_of_next = first * tt + 2 - tt;
                let stop = first_of_next.min(branches_num + 1);
                let level = branches.get_mut(first - 1..stop - 1).unwrap_or_default();
                let links = self.children.get_mut((first - 1) * tt..(stop - 1) * tt).unwrap_or_default();
                // Each branch owns the leaves between its first one and the next branch's.
                let mut tasks = Vec::with_capacity(level.len());
                let (mut rest, mut at) = (&mut *leafs, 0);
                for (i, (branch, links)) in level.iter_mut().zip(links.chunks_exact_mut(tt)).enumerate() {
                    let begin = data.leafs_index(depth, i).clamp(at, n);
                    let end = data.leafs_index(depth, i + 1).clamp(begin, n);
                    let (_, tail) = std::mem::take(&mut rest).split_at_mut(begin - at);
                    let (own, tail) = tail.split_at_mut(end - begin);
                    (rest, at) = (tail, end);
                    tasks.push((first + i, branch, links, own, begin));
                }
                let divide =
                    |(j, branch, links, own, begin): (usize, &mut Node<A>, &mut [u32], &mut [Node<A>], usize)| {
                        div_node(&data, tt, depth, first_of_next, n, j, branch, links, own, begin);
                    };
                if n > THREAD_LEAF_THRESHOLD {
                    tasks.into_par_iter().for_each(divide);
                } else {
                    tasks.into_iter().for_each(divide);
                }
                (first, depth) = (first_of_next, depth + 1);
            }
        }
        for (i, b) in branches.iter_mut().enumerate() {
            b.link = (i * tt) as u32;
        }
        self.leaf_at.resize(n, 0);
        for (i, leaf) in self.nodes.iter().enumerate() {
            if let Some(at) = self.leaf_at.get_mut(leaf.link as usize) {
                *at = i as u32;
            }
        }
        self.nodes.append(&mut branches);
    }

    /// `BLI_bvhtree_update_node`: new points for the item inserted as number `leaf`, between two
    /// places when it moves. Call [`Self::update_tree`] after the last one.
    pub fn update_node(&mut self, leaf: usize, co: &[Float3], co_moving: Option<&[Float3]>) -> bool {
        let epsilon = self.epsilon;
        let at = self.leaf_at.get(leaf).copied().unwrap_or(u32::MAX);
        let Some(node) = self.nodes.get_mut(at as usize) else { return false };
        node.bv = bv_empty();
        bv_add_points(&mut node.bv, co);
        bv_add_points(&mut node.bv, co_moving.unwrap_or(&[]));
        bv_inflate(&mut node.bv, epsilon);
        true
    }

    /// `BLI_bvhtree_update_tree`: the branches' volumes again, from the leaves up.
    pub fn update_tree(&mut self) {
        for i in (self.leaf_num..self.nodes.len()).rev() {
            let mut bv = bv_empty::<A>();
            for c in self.nodes.get(i).map(|b| self.children_of(b)).unwrap_or_default() {
                if let Some(c) = self.node(*c) {
                    bv_join(&mut bv, &c.bv);
                }
            }
            if let Some(b) = self.nodes.get_mut(i) {
                b.bv = bv;
            }
        }
    }

    /// `BLI_bvhtree_get_len`.
    #[must_use]
    pub fn len(&self) -> usize {
        self.leaf_num
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.leaf_num == 0
    }

    /// `BLI_bvhtree_get_bounding_box`.
    #[must_use]
    pub fn bounding_box(&self) -> (Float3, Float3) {
        let Some(r) = self.root() else { return ([0.0; 3], [0.0; 3]) };
        let at = |i| bv_get(&r.bv, i);
        ([at(0), at(2), at(4)], [at(1), at(3), at(5)])
    }

    #[inline(always)]
    fn root(&self) -> Option<&Node<A>> {
        self.nodes.get(self.leaf_num)
    }

    #[inline(always)]
    fn node(&self, i: u32) -> Option<&Node<A>> {
        self.nodes.get(i as usize)
    }

    #[inline(always)]
    fn children_of(&self, node: &Node<A>) -> &[u32] {
        let at = node.link as usize;
        self.children.get(at..at + usize::from(node.node_num)).unwrap_or(&[])
    }

    /// The children of a branch, backwards when `reverse`.
    #[inline(always)]
    fn each_child(&self, node: &Node<A>, reverse: bool, mut f: impl FnMut(&Node<A>) -> bool) -> bool {
        let c = self.children_of(node);
        let n = c.len();
        (0..n).any(|i| c.get(if reverse { n - 1 - i } else { i }).and_then(|&c| self.node(c)).is_some_and(&mut f))
    }

    /// Whether `co` lies past the first child of a branch on its main axis: then the last child is
    /// looked at first.
    #[inline(always)]
    fn past_first_child(&self, node: &Node<A>, co: Float3) -> bool {
        let axis = usize::from(node.main_axis);
        let end = self
            .children_of(node)
            .first()
            .and_then(|&c| self.node(c))
            .map_or(f32::MAX, |c| bv_get(&c.bv, axis * 2 + 1));
        !(co.get(axis).copied().unwrap_or(0.0) <= end)
    }

    // Nearest.

    /// `BLI_bvhtree_find_nearest`: the callback gets each item that may be closer than the nearest
    /// so far, and writes a closer point into it.
    pub fn find_nearest(
        &self,
        co: Float3,
        nearest: &mut BVHTreeNearest,
        mut callback: impl FnMut(i32, Float3, &mut BVHTreeNearest),
    ) -> i32 {
        self.find_nearest_with(co, nearest, &mut |leaf, nearest| callback(leaf.index, co, nearest));
        nearest.index
    }

    /// `BLI_bvhtree_find_nearest` without a callback: of the items' boxes.
    #[must_use]
    pub fn find_nearest_box(&self, co: Float3) -> BVHTreeNearest {
        let mut nearest = BVHTreeNearest::default();
        self.find_nearest_with(co, &mut nearest, &mut |leaf, nearest| {
            let (at, dist_sq) = nearest_point_squared(co, &leaf.bv);
            (nearest.index, nearest.co, nearest.dist_sq) = (leaf.index, at, dist_sq);
        });
        nearest
    }

    fn find_nearest_with(
        &self,
        co: Float3,
        nearest: &mut BVHTreeNearest,
        leaf: &mut impl FnMut(&Node<A>, &mut BVHTreeNearest),
    ) {
        if let Some(root) = self.root()
            && nearest_point_squared(co, &root.bv).1 < nearest.dist_sq
        {
            self.dfs_find_nearest(co, root, nearest, leaf);
        }
    }

    /// `dfs_find_nearest_dfs`.
    fn dfs_find_nearest(
        &self,
        co: Float3,
        node: &Node<A>,
        nearest: &mut BVHTreeNearest,
        leaf: &mut impl FnMut(&Node<A>, &mut BVHTreeNearest),
    ) {
        if node.node_num == 0 {
            leaf(node, nearest);
            return;
        }
        self.each_child(node, self.past_first_child(node, co), |c| {
            if nearest_point_squared(co, &c.bv).1 < nearest.dist_sq {
                self.dfs_find_nearest(co, c, nearest, leaf);
            }
            false
        });
    }

    /// `BLI_bvhtree_find_nearest_ex` with `BVH_NEAREST_OPTIMAL_ORDER`: looks at the closest volume
    /// first, for expensive callbacks.
    pub fn find_nearest_optimal_order(
        &self,
        co: Float3,
        nearest: &mut BVHTreeNearest,
        mut callback: impl FnMut(i32, Float3, &mut BVHTreeNearest),
    ) -> i32 {
        let mut heap = HeapSimple::new();
        let mut visit = |node: &Node<A>, heap: &mut HeapSimple<u32>, nearest: &mut BVHTreeNearest| {
            if node.node_num == 0 {
                callback(node.index, co, nearest);
            }
            for &i in self.children_of(node) {
                if let Some(c) = self.node(i) {
                    let dist_sq = nearest_point_squared(co, &c.bv).1;
                    if dist_sq < nearest.dist_sq {
                        heap.insert(dist_sq, i);
                    }
                }
            }
        };
        if let Some(root) = self.root()
            && nearest_point_squared(co, &root.bv).1 < nearest.dist_sq
        {
            visit(root, &mut heap, nearest);
            while heap.top_value().is_some_and(|v| v < nearest.dist_sq) {
                let Some(node) = heap.pop_min().and_then(|i| self.node(i)) else { break };
                visit(node, &mut heap, nearest);
            }
        }
        nearest.index
    }

    /// `BLI_bvhtree_find_nearest_first`: the first item whose volume holds the point and whose
    /// callback finds something closer than `dist_sq`; for finding duplicates.
    pub fn find_nearest_first(
        &self,
        co: Float3,
        dist_sq: f32,
        mut callback: impl FnMut(i32, Float3, &mut BVHTreeNearest),
    ) -> i32 {
        let mut nearest = BVHTreeNearest { dist_sq, ..BVHTreeNearest::default() };
        if let Some(root) = self.root() {
            self.dfs_find_duplicate_fast(co, root, &mut nearest, &mut callback);
        }
        nearest.index
    }

    /// `dfs_find_duplicate_fast_dfs`.
    fn dfs_find_duplicate_fast(
        &self,
        co: Float3,
        node: &Node<A>,
        nearest: &mut BVHTreeNearest,
        callback: &mut impl FnMut(i32, Float3, &mut BVHTreeNearest),
    ) -> bool {
        if node.node_num == 0 {
            let dist_sq = nearest.dist_sq;
            if point_inside(co, &node.bv) {
                callback(node.index, co, nearest);
            }
            return nearest.dist_sq < dist_sq;
        }
        self.each_child(node, self.past_first_child(node, co), |c| {
            point_inside(co, &c.bv) && self.dfs_find_duplicate_fast(co, c, nearest, callback)
        })
    }

    // Rays.

    /// `BLI_bvhtree_ray_cast`: the callback gets each item whose volume the ray meets before the hit
    /// so far, and writes a closer hit into it.
    pub fn ray_cast(
        &self,
        co: Float3,
        dir: Float3,
        radius: f32,
        hit: &mut BVHTreeRayHit,
        mut callback: impl FnMut(i32, &BVHTreeRay, &mut BVHTreeRayHit),
    ) -> i32 {
        self.ray_cast_with(co, dir, radius, hit, &mut |leaf, _, ray, hit| callback(leaf.index, ray, hit));
        hit.index
    }

    /// `BLI_bvhtree_ray_cast` without a callback: against the items' boxes.
    #[must_use]
    pub fn ray_cast_box(&self, co: Float3, dir: Float3, radius: f32) -> BVHTreeRayHit {
        let mut hit = BVHTreeRayHit::default();
        self.ray_cast_with(co, dir, radius, &mut hit, &mut |leaf, dist, ray, hit| {
            (hit.index, hit.dist) = (leaf.index, dist);
            hit.co = madd_v3_fl(ray.origin, ray.direction, dist);
        });
        hit
    }

    /// `BLI_bvhtree_ray_cast_all`: the callback gets every item whose volume the ray meets within
    /// `hit_dist`.
    pub fn ray_cast_all(
        &self,
        co: Float3,
        dir: Float3,
        radius: f32,
        hit_dist: f32,
        mut callback: impl FnMut(i32, &BVHTreeRay, &mut BVHTreeRayHit),
    ) {
        let mut hit = BVHTreeRayHit { dist: hit_dist, ..BVHTreeRayHit::default() };
        self.ray_cast_with(co, dir, radius, &mut hit, &mut |leaf, _, ray, hit| {
            callback(leaf.index, ray, hit);
            (hit.index, hit.dist) = (-1, hit_dist);
        });
    }

    fn ray_cast_with(
        &self,
        co: Float3,
        dir: Float3,
        radius: f32,
        hit: &mut BVHTreeRayHit,
        leaf: &mut impl FnMut(&Node<A>, f32, &BVHTreeRay, &mut BVHTreeRayHit),
    ) {
        let Some(root) = self.root() else { return };
        let ray = BVHTreeRay { origin: co, direction: dir, radius, isect_precalc: IsectRayPrecalc::new(dir) };
        self.dfs_raycast(&RayData::new(&ray), root, hit, leaf);
    }

    /// `dfs_raycast`.
    fn dfs_raycast(
        &self,
        data: &RayData<'_>,
        node: &Node<A>,
        hit: &mut BVHTreeRayHit,
        leaf: &mut impl FnMut(&Node<A>, f32, &BVHTreeRay, &mut BVHTreeRayHit),
    ) {
        let dist = if data.ray.radius == 0.0 {
            data.fast_nearest_hit(&node.bv, hit.dist)
        } else {
            ray_nearest_hit(data.ray, data.dot_axis, &node.bv, hit.dist)
        };
        if dist >= hit.dist {
            return;
        }
        if node.node_num == 0 {
            leaf(node, dist, data.ray, hit);
            return;
        }
        let along = data.dot_axis.get(usize::from(node.main_axis)).copied().unwrap_or(0.0);
        self.each_child(node, !(along > 0.0), |c| {
            self.dfs_raycast(data, c, hit, leaf);
            false
        });
    }

    // Ranges.

    /// `BLI_bvhtree_range_query`: calls back with every item whose volume is closer than `radius`
    /// (index and squared distance); returns how many.
    pub fn range_query(&self, co: Float3, radius: f32, mut callback: impl FnMut(i32, f32)) -> usize {
        let radius_sq = radius * radius;
        let mut hits = 0;
        if let Some(root) = self.root()
            && nearest_point_squared(co, &root.bv).1 < radius_sq
        {
            self.dfs_range_query(co, radius_sq, root, &mut |index, dist_sq| {
                hits += 1;
                callback(index, dist_sq);
            });
        }
        hits
    }

    fn dfs_range_query(&self, co: Float3, radius_sq: f32, node: &Node<A>, f: &mut impl FnMut(i32, f32)) {
        self.each_child(node, false, |c| {
            let dist_sq = nearest_point_squared(co, &c.bv).1;
            if dist_sq < radius_sq {
                if c.node_num == 0 {
                    f(c.index, dist_sq);
                } else {
                    self.dfs_range_query(co, radius_sq, c, f);
                }
            }
            false
        });
    }

    // Overlaps.

    /// `BLI_bvhtree_overlap`: the pairs of items whose volumes overlap and the filter accepts, in the
    /// original's order.
    #[must_use]
    pub fn overlap(&self, other: &Self, filter: impl Fn(i32, i32) -> bool + Sync) -> Vec<(i32, i32)> {
        let (Some(root1), Some(root2)) = (self.root(), other.root()) else { return Vec::new() };
        if !bv_overlap(&root1.bv, &root2.bv) {
            return Vec::new();
        }
        let same = std::ptr::eq(self, other);
        let visit = |node: &Node<A>| {
            let mut out = Vec::new();
            self.overlap_traverse(other, node, root2, &mut |a: &Node<A>, b: &Node<A>| {
                if !(same && a.link == b.link) && filter(a.index, b.index) {
                    out.push((a.index, b.index));
                }
            });
            // The original pops the pairs off a stack.
            out.reverse();
            out
        };
        if self.leaf_num <= THREAD_LEAF_THRESHOLD {
            return visit(root1);
        }
        let parts: Vec<Vec<(i32, i32)>> =
            self.children_of(root1).par_iter().filter_map(|&c| self.node(c)).map(visit).collect();
        parts.concat()
    }

    /// `BLI_bvhtree_overlap_self`: as [`Self::overlap`] with itself, each pair once.
    #[must_use]
    pub fn overlap_self(&self, filter: impl Fn(i32, i32) -> bool + Sync) -> Vec<(i32, i32)> {
        let Some(root) = self.root() else { return Vec::new() };
        let roots: Vec<&Node<A>> = self.children_of(root).iter().filter_map(|&c| self.node(c)).collect();
        let visit = |i: usize, node: &Node<A>| {
            let mut out = Vec::new();
            let mut found = |a: &Node<A>, b: &Node<A>| {
                if filter(a.index, b.index) {
                    out.push((a.index, b.index));
                }
            };
            self.overlap_traverse_self(node, &mut found);
            for other in roots.iter().skip(i + 1) {
                self.overlap_traverse(self, node, other, &mut found);
            }
            out
        };
        if self.leaf_num <= THREAD_LEAF_THRESHOLD {
            let mut all: Vec<_> = roots.iter().enumerate().flat_map(|(i, n)| visit(i, n)).collect();
            all.reverse();
            return all;
        }
        let parts: Vec<Vec<(i32, i32)>> = roots
            .par_iter()
            .enumerate()
            .map(|(i, n)| {
                let mut part = visit(i, n);
                part.reverse();
                part
            })
            .collect();
        parts.concat()
    }

    /// `tree_overlap_traverse`.
    fn overlap_traverse(
        &self,
        other: &Self,
        node1: &Node<A>,
        node2: &Node<A>,
        found: &mut impl FnMut(&Node<A>, &Node<A>),
    ) {
        if !bv_overlap(&node1.bv, &node2.bv) {
            return;
        }
        if node1.node_num != 0 {
            self.each_child(node1, false, |c| {
                self.overlap_traverse(other, c, node2, found);
                false
            });
        } else if node2.node_num != 0 {
            other.each_child(node2, false, |c| {
                self.overlap_traverse(other, node1, c, found);
                false
            });
        } else {
            found(node1, node2);
        }
    }

    /// `tree_overlap_traverse_self`.
    fn overlap_traverse_self(&self, node: &Node<A>, found: &mut impl FnMut(&Node<A>, &Node<A>)) {
        let c = self.children_of(node);
        for (i, n1) in c.iter().enumerate().filter_map(|(i, &n)| Some((i, self.node(n)?))) {
            self.overlap_traverse_self(n1, found);
            for n2 in c.iter().skip(i + 1).filter_map(|&n| self.node(n)) {
                self.overlap_traverse(self, n1, n2, found);
            }
        }
    }
}

/// `non_recursive_bvh_div_nodes_task_cb`: one branch's volume, and its leaves divided among its
/// children.
fn div_node<const A: usize>(
    data: &BuildHelper,
    tt: usize,
    depth: usize,
    first_of_next: usize,
    leaf_num: usize,
    j: usize,
    branch: &mut Node<A>,
    links: &mut [u32],
    leafs: &mut [Node<A>],
    begin: usize,
) {
    for leaf in leafs.iter() {
        bv_join(&mut branch.bv, &leaf.bv);
    }
    let split_axis = largest_axis(&branch.bv);
    branch.main_axis = (split_axis / 2) as u8;
    let end = begin + leafs.len();
    let child = |k: usize| j * tt + 2 - tt + k;
    let first_leaf = |k: usize| data.leafs_index(depth + 1, child(k) - first_of_next).clamp(begin, end);
    // `split_leafs`.
    for k in 0..tt - 1 {
        let from = if k == 0 { begin } else { first_leaf(k) };
        if from >= end {
            break;
        }
        partition_nth_element(leafs, from - begin, end - begin, first_leaf(k + 1) - begin, split_axis);
    }
    for (k, link) in links.iter_mut().enumerate() {
        let (from, to) = (first_leaf(k), first_leaf(k + 1));
        *link = match to.saturating_sub(from) {
            0 => break,
            1 => from as u32,
            _ => (leaf_num + child(k) - 1) as u32,
        };
        branch.node_num += 1;
    }
}

/// `BVHRayCastData`.
struct RayData<'a> {
    ray: &'a BVHTreeRay,
    dot_axis: Float3,
    idot_axis: Float3,
}

impl<'a> RayData<'a> {
    /// `bvhtree_ray_cast_data_precalc`.
    fn new(ray: &'a BVHTreeRay) -> Self {
        let dot_axis = ray.direction.map(|d| if d.abs() < f32::EPSILON { 0.0 } else { d });
        let idot_axis = dot_axis.map(|d| if d == 0.0 { f32::MAX } else { 1.0 / d });
        Self { ray, dot_axis, idot_axis }
    }

    /// `fast_ray_nearest_hit`.
    #[inline]
    fn fast_nearest_hit<const A: usize>(&self, bv: &[f32; A], hit_dist: f32) -> f32 {
        let slab = |i: usize, orig: f32, idot: f32| {
            let (lo, hi) = (bv_get(bv, i), bv_get(bv, i + 1));
            let (near, far) = if idot < 0.0 { (hi, lo) } else { (lo, hi) };
            ((near - orig) * idot, (far - orig) * idot)
        };
        let (o, d) = (self.ray.origin, self.idot_axis);
        let (t1x, t2x) = slab(0, o[0], d[0]);
        let (t1y, t2y) = slab(2, o[1], d[1]);
        let (t1z, t2z) = slab(4, o[2], d[2]);
        if (t1x > t2y || t2x < t1y || t1x > t2z || t2x < t1z || t1y > t2z || t2y < t1z)
            || (t2x < 0.0 || t2y < 0.0 || t2z < 0.0)
            || (t1x > hit_dist || t1y > hit_dist || t1z > hit_dist)
        {
            return f32::MAX;
        }
        std_max(std_max(t1x, t1y), t1z)
    }
}

/// `ray_nearest_hit`: with the ray's radius.
fn ray_nearest_hit(ray: &BVHTreeRay, dot_axis: Float3, bv: &[f32], hit_dist: f32) -> f32 {
    let (mut low, mut upper) = (0.0, hit_dist);
    for ((&d, &o), b) in dot_axis.iter().zip(&ray.origin).zip(bv.as_chunks::<2>().0) {
        if d == 0.0 {
            if o < b[0] - ray.radius || o > b[1] + ray.radius {
                return f32::MAX;
            }
        } else {
            let (ll, lu) = ((b[0] - ray.radius - o) / d, (b[1] + ray.radius - o) / d);
            let (near, far) = if d > 0.0 { (ll, lu) } else { (lu, ll) };
            low = std_max(near, low);
            upper = std_min(far, upper);
            if low > upper {
                return f32::MAX;
            }
        }
    }
    low
}

/// `BLI_bvhtree_bb_raycast`: where a ray enters one box.
#[must_use]
pub fn bb_raycast(bv: &[f32; 6], start: Float3, end: Float3) -> (f32, Float3) {
    let direction = crate::math_vector::normalize_v3(crate::math_vector::sub_v3(end, start)).0;
    let ray = BVHTreeRay { origin: start, direction, radius: 0.0, isect_precalc: IsectRayPrecalc::new(direction) };
    let dist = ray_nearest_hit(&ray, direction, bv, BVH_RAYCAST_DIST_MAX);
    (dist, madd_v3_fl(start, direction, dist))
}

#[cfg(test)]
mod tests {
    // After source/blender/blenlib/tests/BLI_kdopbvh_test.cc (v5.3.1), SPDX-FileCopyrightText:
    // 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;
    use crate::math_vector::sub_v3;

    fn points(n: usize, steps: u32) -> Vec<Float3> {
        let mut s = 7u32;
        let mut next = || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((s >> 8) % steps) as f32 / steps as f32
        };
        (0..n).map(|_| [next(), next(), next()]).collect()
    }

    fn tree<const A: usize>(pts: &[Float3], tree_type: usize) -> BVHTree<A> {
        let mut t = BVHTree::new(pts.len(), 0.0, tree_type);
        for (i, &p) in pts.iter().enumerate() {
            t.insert(i as i32, &[p]);
        }
        t.balance();
        t
    }

    /// `FindNearest_1`, `_2`, `_500` with and without the optimal order.
    fn find_nearest<const A: usize>(n: usize, steps: u32, tree_type: usize) {
        let pts = points(n, steps);
        let t = tree::<A>(&pts, tree_type);
        assert_eq!(t.len(), n);
        let check = |i: i32, co: Float3, near: &mut BVHTreeNearest| {
            let dist_sq = len_squared_v3v3(co, pts[i as usize]);
            if dist_sq < near.dist_sq {
                (near.index, near.dist_sq) = (i, dist_sq);
            }
        };
        for &p in &pts {
            let (mut a, mut b) = (BVHTreeNearest::default(), BVHTreeNearest::default());
            t.find_nearest(p, &mut a, check);
            t.find_nearest_optimal_order(p, &mut b, check);
            assert!(a.dist_sq == 0.0 && b.dist_sq == 0.0, "{n} {steps} {tree_type} {A}");
        }
        for q in points(50, 89) {
            let mut a = BVHTreeNearest::default();
            t.find_nearest(q, &mut a, check);
            let best = pts.iter().map(|&p| len_squared_v3v3(q, p)).fold(f32::MAX, f32::min);
            assert_eq!(a.dist_sq, best);
            let r = 0.2f32;
            let mut found = Vec::new();
            t.range_query(q, r, |i, _| found.push(i));
            found.retain(|&i| len_squared_v3v3(q, pts[i as usize]) < r * r);
            found.sort_unstable();
            let brute: Vec<i32> = (0..n as i32).filter(|&i| len_squared_v3v3(q, pts[i as usize]) < r * r).collect();
            assert_eq!(found, brute);
        }
    }

    #[test]
    fn nearest_matches_looking_at_every_point() {
        for n in [1, 2, 3, 5, 500, 2000] {
            for tree_type in [2, 4, 8, 13, 32] {
                find_nearest::<6>(n, 1000, tree_type);
                find_nearest::<8>(n, 4, tree_type);
            }
            find_nearest::<14>(n, 1000, 4);
            find_nearest::<26>(n, 10, 4);
        }
        assert_eq!(tree::<6>(&[], 4).find_nearest_box([0.0; 3]).index, -1);
    }

    #[test]
    fn overlaps_match_testing_every_pair() {
        for n in [10usize, 300, 1500] {
            let pts = points(n, 1 << 16);
            let boxes = |shift: f32| -> Vec<[Float3; 2]> {
                pts.iter().map(|&p| [p.map(|x| x + shift), p.map(|x| x + shift + 0.05)]).collect()
            };
            let build = |boxes: &[[Float3; 2]]| {
                let mut t = BVHTree::<6>::new(n, 0.0, 4);
                boxes.iter().enumerate().for_each(|(i, b)| t.insert(i as i32, b));
                t.balance();
                t
            };
            let (a, b) = (boxes(0.0), boxes(0.02));
            let (ta, tb) = (build(&a), build(&b));
            let hit = |x: &[Float3; 2], y: &[Float3; 2]| {
                (0..3).all(|k| x[0][k] <= y[1][k] + 1e-6 && y[0][k] <= x[1][k] + 1e-6)
            };
            let pairs = |same: bool, x: &[[Float3; 2]], y: &[[Float3; 2]]| {
                let all = (0..n).flat_map(|i| (0..n).map(move |j| (i, j)));
                all.filter(|&(i, j)| !(same && i == j) && hit(&x[i], &y[j])).count()
            };
            let got = ta.overlap(&tb, |_, _| true);
            assert!(got.len().abs_diff(pairs(false, &a, &b)) <= 2, "{n}");
            let own = ta.overlap(&ta, |_, _| true);
            assert!(own.len().abs_diff(pairs(true, &a, &a)) <= 2, "{n}");
            assert_eq!(ta.overlap_self(|_, _| true).len() * 2, own.len());
            assert!(ta.overlap(&tb, |i, j| i < j).iter().all(|(i, j)| i < j));
        }
    }

    #[test]
    fn rays_and_moved_leaves() {
        let pts = points(3000, 1 << 16);
        let mut t = BVHTree::<6>::new(3000, 0.0, 4);
        pts.iter().enumerate().for_each(|(i, &p)| t.insert(i as i32, &[p, p.map(|x| x + 0.01)]));
        t.balance();
        let brute = |shift: f32, o: Float3, d: Float3| {
            let pre = crate::math_geom::IsectRayAabbPrecalc::new(o, d);
            pts.iter()
                .filter_map(|p| pre.isect(p.map(|x| x + shift), p.map(|x| x + shift + 0.01)))
                .filter(|&d| d >= 0.0)
                .fold(f32::MAX, f32::min)
        };
        for shift in [0.0, 5.0] {
            if shift != 0.0 {
                for (i, &p) in pts.iter().enumerate() {
                    assert!(t.update_node(i, &[p.map(|x| x + shift), p.map(|x| x + shift + 0.01)], None));
                }
                t.update_tree();
            }
            for q in points(60, 997) {
                let o = [q[0] + shift, q[1] + shift, shift - 3.0];
                let d = crate::normalize_v3(sub_v3([shift + 0.5, shift + 0.5, shift + 0.5], o)).0;
                let (hit, want) = (t.ray_cast_box(o, d, 0.0), brute(shift, o, d));
                assert!((hit.index == -1) == (want == f32::MAX), "{hit:?} {want}");
                assert!(hit.index == -1 || (hit.dist - want).abs() < 1e-4, "{hit:?} {want}");
            }
        }
        assert!(!t.update_node(3000, &[[0.0; 3]], None));
    }

    /// Building on many threads or one makes the same tree.
    #[test]
    fn threads_do_not_change_the_tree() {
        let pts = points(20_000, 200);
        let walk = |t: &BVHTree<6>| (t.nodes.iter().map(|n| n.index).collect::<Vec<_>>(), t.children.clone());
        let many = walk(&tree(&pts, 4));
        let pool = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
        assert_eq!(pool.install(|| walk(&tree(&pts, 4))), many);
    }
}
