// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/BLI_kdtree.hh (v5.3.1). Balancing splits its work over
// threads, which the original doesn't; the tree comes out the same. Where the original sorts with
// `qsort` (results at exactly the same distance in an order of the C library's choosing), ours
// keeps the order the tree is walked in.

//! The kd-tree over points of 1 to 4 dimensions: insert all points, [`KDTree::balance`], then
//! search.

use crate::stack::Stack;

/// No child.
const UNSET: u32 = u32::MAX;

/// Below this many points, balancing a half isn't worth another thread.
const PARALLEL_MIN: usize = 4096;

#[derive(Clone, Copy, Debug)]
struct Node<const D: usize> {
    left: u32,
    right: u32,
    co: [f32; D],
    index: i32,
    /// The axis this node splits on.
    d: u32,
}

impl<const D: usize> Node<D> {
    #[inline]
    fn split(&self) -> f32 {
        axis_get(&self.co, self.d)
    }
}

/// `axis_get`.
#[inline(always)]
fn axis_get<const D: usize>(co: &[f32; D], axis: u32) -> f32 {
    co.get(axis as usize).copied().unwrap_or(f32::NAN)
}

/// `math::distance_squared`.
#[inline(always)]
fn distance_squared<const D: usize>(a: &[f32; D], b: &[f32; D]) -> f32 {
    let mut pairs = a.iter().zip(b).map(|(x, y)| (x - y) * (x - y));
    let first = pairs.next().unwrap_or(0.0);
    pairs.fold(first, |s, x| s + x)
}

/// `KDTreeNearest`: a point found.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KDTreeNearest<const D: usize> {
    pub index: i32,
    pub dist: f32,
    pub co: [f32; D],
}

/// What a filter says about a point (the original's return value 1, 0 or -1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Accept,
    Skip,
    Stop,
}

/// `KDTree`.
#[derive(Clone, Debug, Default)]
pub struct KDTree<const D: usize> {
    nodes: Vec<Node<D>>,
    root: Option<u32>,
    max_node_index: i32,
}

impl<const D: usize> KDTree<D> {
    /// `kdtree_new`.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self { nodes: Vec::with_capacity(capacity), root: None, max_node_index: -1 }
    }

    /// A balanced tree of all points, each with its position in the slice as its index.
    #[must_use]
    pub fn from_points(points: &[[f32; D]]) -> Self {
        let mut t = Self::new(points.len());
        for (i, &co) in points.iter().enumerate() {
            t.insert(i as i32, co);
        }
        t.balance();
        t
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// `kdtree_insert`. The tree must be balanced again before the next search.
    pub fn insert(&mut self, index: i32, co: [f32; D]) {
        self.nodes.push(Node { left: UNSET, right: UNSET, co, index, d: 0 });
        self.max_node_index = self.max_node_index.max(index);
        self.root = None;
    }

    /// `kdtree_balance`.
    pub fn balance(&mut self) {
        for n in &mut self.nodes {
            (n.left, n.right) = (UNSET, UNSET);
        }
        let root = balance(&mut self.nodes, 0, 0);
        self.root = (root != UNSET).then_some(root);
    }

    #[inline(always)]
    fn node(&self, i: u32) -> Option<&Node<D>> {
        self.nodes.get(i as usize)
    }

    /// `kdtree_find_nearest`.
    #[must_use]
    pub fn find_nearest(&self, co: [f32; D]) -> Option<KDTreeNearest<D>> {
        self.find_nearest_cb(co, |_, _, _| Filter::Accept)
    }

    /// `kdtree_find_nearest_cb`: the nearest point the filter (index, position, squared distance)
    /// accepts.
    pub fn find_nearest_cb(
        &self,
        co: [f32; D],
        mut filter: impl FnMut(i32, &[f32; D], f32) -> Filter,
    ) -> Option<KDTreeNearest<D>> {
        let mut min_dist = f32::MAX;
        let mut min_node: Option<&Node<D>> = None;
        let mut stack = Stack::<u32, 100>::new();
        stack.push(self.root?);
        while let Some(node) = stack.pop().and_then(|i| self.node(i)) {
            let d = node.split() - axis_get(&co, node.d);
            // The side the point is on is looked at first, so it is pushed last.
            let (near, far) = if d < 0.0 { (node.right, node.left) } else { (node.left, node.right) };
            if d * d < min_dist {
                let dist_sq = distance_squared(&node.co, &co);
                if dist_sq < min_dist {
                    match filter(node.index, &node.co, dist_sq) {
                        Filter::Accept => (min_dist, min_node) = (dist_sq, Some(node)),
                        Filter::Skip => {}
                        Filter::Stop => break,
                    }
                }
                if far != UNSET {
                    stack.push(far);
                }
            }
            if near != UNSET {
                stack.push(near);
            }
        }
        min_node.map(|n| KDTreeNearest { index: n.index, dist: min_dist.sqrt(), co: n.co })
    }

    /// `kdtree_find_nearest_n`: the `n` nearest points, nearest first.
    #[must_use]
    pub fn find_nearest_n(&self, co: [f32; D], n: usize) -> Vec<KDTreeNearest<D>> {
        let mut nearest = Vec::with_capacity(n.min(self.len()));
        self.find_nearest_n_into(co, n, &mut nearest);
        nearest
    }

    /// [`Self::find_nearest_n`] into a list that is kept between searches.
    pub fn find_nearest_n_into(&self, co: [f32; D], n: usize, nearest: &mut Vec<KDTreeNearest<D>>) {
        nearest.clear();
        let Some(root) = self.root.and_then(|r| self.node(r)) else { return };
        if n == 0 {
            return;
        }
        let test = |nearest: &mut Vec<KDTreeNearest<D>>, node: &Node<D>| {
            let dist = distance_squared(&co, &node.co);
            if nearest.len() < n || nearest.last().is_some_and(|l| dist < l.dist) {
                // `nearest_ordered_insert`: after everything not farther.
                let at = nearest.iter().rposition(|x| !(dist < x.dist)).map_or(0, |i| i + 1);
                if nearest.len() >= n {
                    nearest.pop();
                }
                nearest.insert(at.min(nearest.len()), KDTreeNearest { index: node.index, dist, co: node.co });
            }
        };
        test(nearest, root);
        let mut stack = Stack::<u32, 100>::new();
        let before = axis_get(&co, root.d) < root.split();
        let order = if before { [root.right, root.left] } else { [root.left, root.right] };
        order.into_iter().filter(|&c| c != UNSET).for_each(|c| stack.push(c));
        while let Some(node) = stack.pop().and_then(|i| self.node(i)) {
            let d = node.split() - axis_get(&co, node.d);
            let (near, far) = if d < 0.0 { (node.right, node.left) } else { (node.left, node.right) };
            if nearest.len() < n || nearest.last().is_some_and(|l| d * d < l.dist) {
                test(nearest, node);
                if far != UNSET {
                    stack.push(far);
                }
            }
            if near != UNSET {
                stack.push(near);
            }
        }
        nearest.iter_mut().for_each(|x| x.dist = x.dist.sqrt());
    }

    /// `kdtree_range_search`: every point within `range`, nearest first.
    #[must_use]
    pub fn range_search(&self, co: [f32; D], range: f32) -> Vec<KDTreeNearest<D>> {
        let mut found = Vec::new();
        self.range_search_cb(co, range, |index, co, dist_sq| {
            found.push(KDTreeNearest { index, dist: dist_sq.sqrt(), co: *co });
            true
        });
        found.sort_by(|a, b| a.dist.total_cmp(&b.dist));
        found
    }

    /// The points' indices in the order the balanced tree keeps them, which some searches go by.
    pub fn node_indices(&self) -> impl Iterator<Item = i32> + '_ {
        self.nodes.iter().map(|n| n.index)
    }

    /// `kdtree_range_search_cb`: calls `f` with every point within `range` (index, position,
    /// squared distance) until it returns `false`.
    pub fn range_search_cb(&self, co: [f32; D], range: f32, mut f: impl FnMut(i32, &[f32; D], f32) -> bool) {
        let Some(root) = self.root else { return };
        let range_sq = range * range;
        let mut stack = Stack::<u32, 100>::new();
        stack.push(root);
        while let Some(node) = stack.pop().and_then(|i| self.node(i)) {
            let (at, split) = (axis_get(&co, node.d), node.split());
            let (mut left, mut right) = (node.left, node.right);
            if at + range < split {
                right = UNSET;
            } else if at - range > split {
                left = UNSET;
            } else {
                let dist_sq = distance_squared(&node.co, &co);
                if dist_sq <= range_sq && !f(node.index, &node.co, dist_sq) {
                    return;
                }
            }
            if left != UNSET {
                stack.push(left);
            }
            if right != UNSET {
                stack.push(right);
            }
        }
    }

    /// `deduplicate_recursive`: marks every free point within range of `search` as its duplicate.
    fn deduplicate_recursive(&self, i: u32, search: i32, co: &[f32; D], range: f32, duplicates: &mut [i32]) -> usize {
        let Some(node) = self.node(i) else { return 0 };
        let (at, split) = (axis_get(co, node.d), node.split());
        let (mut left, mut right) = (node.left, node.right);
        let mut found = 0;
        if at + range <= split {
            right = UNSET;
        } else if at - range >= split {
            left = UNSET;
        } else if search != node.index
            && let Some(slot) = usize::try_from(node.index).ok().and_then(|i| duplicates.get_mut(i))
            && *slot == -1
            && distance_squared(&node.co, co) <= range * range
        {
            *slot = search;
            found = 1;
        }
        for child in [left, right] {
            if child != UNSET {
                found += self.deduplicate_recursive(child, search, co, range, duplicates);
            }
        }
        found
    }

    /// `kdtree_calc_duplicates_fast`: for each point index the point it is a duplicate of, its own
    /// index when others are duplicates of it, or -1; and how many duplicates there are. `duplicates`
    /// holds -1 for points that take part and something else for points that don't. With
    /// `use_index_order` the points are looked at from the lowest index up (stable, slower).
    pub fn calc_duplicates_fast(&self, range: f32, use_index_order: bool, duplicates: &mut [i32]) -> usize {
        let Some(root) = self.root else { return 0 };
        let mut order: Vec<&Node<D>> = self.nodes.iter().collect();
        if use_index_order {
            order.sort_by_key(|n| n.index);
        }
        let mut found = 0;
        for node in order {
            let index = node.index;
            let Some(at) = usize::try_from(index).ok().filter(|&i| i < duplicates.len()) else { continue };
            if !duplicates.get(at).is_some_and(|&d| d == -1 || d == index) {
                continue;
            }
            let new = self.deduplicate_recursive(root, index, &node.co, range, duplicates);
            if new != 0
                && let Some(d) = duplicates.get_mut(at)
            {
                *d = index;
            }
            found += new;
        }
        found
    }

    /// `kdtree_deduplicate`: points at exactly the same place as another are dropped, the others
    /// sorted by position; the tree needs to be balanced again.
    pub fn deduplicate(&mut self) -> usize {
        let key = |a: &Node<D>, b: &Node<D>| {
            let by_co = a.co.iter().zip(&b.co).map(|(x, y)| x.total_cmp(y)).find(|o| o.is_ne());
            by_co.unwrap_or_else(|| a.index.cmp(&b.index))
        };
        self.nodes.sort_by(key);
        self.nodes.dedup_by(|b, a| a.co == b.co);
        self.root = None;
        self.nodes.len()
    }
}

/// `kdtree_balance`: puts the median of `nodes` along `axis` in the middle, what is smaller before
/// it and what is bigger after it, and does the same with both halves. Returns the middle's index,
/// `ofs` being the index of the first node.
fn balance<const D: usize>(nodes: &mut [Node<D>], axis: u32, ofs: u32) -> u32 {
    let n = nodes.len();
    if n <= 1 {
        return if n == 0 { UNSET } else { ofs };
    }
    let median = n / 2;
    quick_select(nodes, median, axis);
    let next = (axis + 1) % D.max(1) as u32;
    let (left, rest) = nodes.split_at_mut(median);
    let Some((node, right)) = rest.split_first_mut() else { return UNSET };
    let right_ofs = ofs + median as u32 + 1;
    node.d = axis;
    (node.left, node.right) = if n >= PARALLEL_MIN {
        rayon::join(|| balance(left, next, ofs), || balance(right, next, right_ofs))
    } else {
        (balance(left, next, ofs), balance(right, next, right_ofs))
    };
    ofs + median as u32
}

/// The quick-select of the original's `kdtree_balance`: the same swaps, so the same tree.
fn quick_select<const D: usize>(nodes: &mut [Node<D>], median: usize, axis: u32) {
    let (mut left, mut right) = (0, nodes.len().saturating_sub(1));
    while right > left {
        let key = |nodes: &[Node<D>], i: usize| nodes.get(i).map_or(f32::NAN, |n| axis_get(&n.co, axis));
        let co = key(nodes, right);
        // The first unchecked place from the left, the last checked one from the right.
        let (mut i, mut j) = (left, right);
        loop {
            while key(nodes, i) < co {
                i += 1;
            }
            j -= 1;
            while key(nodes, j) > co && j > left {
                j -= 1;
            }
            if i >= j {
                break;
            }
            nodes.swap(i, j);
            i += 1;
        }
        nodes.swap(i, right);
        if i >= median {
            right = i.saturating_sub(1);
        }
        if i <= median {
            left = i + 1;
        }
    }
}

#[cfg(test)]
mod tests {
    // After source/blender/blenlib/tests/BLI_kdtree_test.cc (v5.3.1), SPDX-FileCopyrightText:
    // 2023 Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::*;

    /// Points with many equal coordinates, from a small generator of our own.
    fn points(n: usize, steps: u32) -> Vec<[f32; 3]> {
        let mut s = 1u32;
        let mut next = || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((s >> 8) % steps) as f32 / steps as f32
        };
        (0..n).map(|_| [next(), next(), next()]).collect()
    }

    fn brute(points: &[[f32; 3]], co: [f32; 3]) -> Vec<f32> {
        let mut d: Vec<f32> = points.iter().map(|p| distance_squared(p, &co).sqrt()).collect();
        d.sort_by(f32::total_cmp);
        d
    }

    #[test]
    fn searches_match_looking_at_every_point() {
        for (n, steps) in [(0, 8), (1, 8), (2, 8), (100, 4), (1000, 1 << 20), (20_000, 64)] {
            let pts = points(n, steps);
            let tree = KDTree::from_points(&pts);
            for q in points(20, 97) {
                let all = brute(&pts, q);
                assert_eq!(tree.find_nearest(q).map(|x| x.dist), all.first().copied(), "{n}");
                let near: Vec<f32> = tree.find_nearest_n(q, 10).iter().map(|x| x.dist).collect();
                assert_eq!(near, all[..all.len().min(10)], "{n}");
                let range: Vec<f32> = tree.range_search(q, 0.2).iter().map(|x| x.dist).collect();
                let within = all.iter().filter(|&&d| d * d <= 0.2f32 * 0.2).count();
                assert!(range.len().abs_diff(within) <= 1, "{n}: {} {within}", range.len());
            }
        }
    }

    #[test]
    fn the_filter_decides() {
        let pts = points(1000, 1 << 20);
        let tree = KDTree::from_points(&pts);
        let q = [0.5; 3];
        let best = tree.find_nearest(q).unwrap().index;
        let second = tree.find_nearest_cb(q, |i, _, _| if i == best { Filter::Skip } else { Filter::Accept });
        assert_eq!(second.unwrap().index, tree.find_nearest_n(q, 2)[1].index);
        assert!(tree.find_nearest_cb(q, |_, _, _| Filter::Stop).is_none());
    }

    /// `standard_test`, `deduplicate_test`.
    #[test]
    fn duplicates_are_found_in_index_order() {
        let pts = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.05, 0.0, 0.0], [1.05, 0.0, 0.0], [3.0, 0.0, 0.0]];
        let mut tree = KDTree::from_points(&pts);
        let mut dup = [-1; 5];
        assert_eq!(tree.calc_duplicates_fast(0.1, true, &mut dup), 2);
        assert_eq!(dup, [0, 1, 0, 1, -1]);
        for &p in &pts {
            tree.insert(9, p);
        }
        assert_eq!(tree.deduplicate(), 5);
    }

    /// Balancing on many threads or one makes the same tree.
    #[test]
    fn threads_do_not_change_the_tree() {
        let pts = points(50_000, 300);
        let walk = |t: &KDTree<3>| t.nodes.iter().map(|n| (n.left, n.right, n.index, n.d)).collect::<Vec<_>>();
        let many = walk(&KDTree::from_points(&pts));
        let pool = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
        assert_eq!(pool.install(|| walk(&KDTree::from_points(&pts))), many);
    }
}
