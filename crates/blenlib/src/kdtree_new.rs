// SPDX-FileCopyrightText: 2008-2009 Marius Muja, David G. Lowe.
// SPDX-FileCopyrightText: 2011-2026 Jose Luis Blanco-Claraco.
// SPDX-FileCopyrightText: 2026 Blender Authors.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later AND BSD-2-Clause
//
// Ported from source/blender/blenlib/BLI_kdtree_new.hh and the second half of intern/kdtree.cc (v5.3.1). The points
// come to lie in the same order as there, which decides between points equally far away. Unlike there the tree keeps
// a copy of the points in its own order, so that a search reads them one after another; nodes lie in one list, the
// left child right behind its parent; and where few points have neighbors, merging by distance looks for those that
// have none on all threads first.

//! The newer kd-tree: built at once from points that stay where they are, much faster to build and to search than
//! [`crate::kdtree`]. Distances are squared, and results are numbers of points.

use rayon::prelude::*;

/// How many points a leaf has at most, unless asked otherwise (`LEAF_SIZE_DEFAULT`).
pub const LEAF_SIZE_DEFAULT: usize = 32;

/// Trees from this size on are built on several threads.
const PARALLEL_BUILD_THRESHOLD: usize = 10_000;
/// Subtrees up to this size are built by one thread.
const PARALLEL_SUBTREE_GRAIN: usize = 4096;
/// Points that make a block worth giving a thread of its own within a single node.
const NODE_BLOCK_SIZE: usize = 8192;
const NODE_MAX_BLOCKS: usize = 64;
/// Nodes with more than this part of the tree are split a block at a time, whether there are threads or not: that
/// shows in the order of the points.
const NODE_BLOCK_FRACTION: usize = 8;
const PARTITION_BLOCK_SIZE: usize = 128;
/// Searches that one thread does at a time.
const SEARCH_GRAIN: usize = 1024;
/// Points that are merged at a time, and how many of them tell whether most are alone.
const MERGE_BLOCK_SIZE: usize = 1 << 16;
const MERGE_SAMPLE_NUM: usize = 64;

/// A point and its number.
#[derive(Clone, Copy, Debug)]
struct Point<const D: usize> {
    co: [f32; D],
    index: i32,
}

/// What `dim` of a leaf is.
const LEAF: u32 = u32::MAX;

/// A node: a leaf with a range of points, or two halves. The left one is the next node.
#[derive(Clone, Copy, Debug)]
struct Node {
    /// The dimension it is split in, or [`LEAF`].
    dim: u32,
    /// How many nodes further the right half is.
    right: u32,
    /// The highest coordinate on the left and the lowest on the right: there is nothing between them. Of leaves, the
    /// bits are where their points start and end.
    low: f32,
    high: f32,
}

/// `Nearest`: a point found, and the square of how far away it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nearest {
    pub index: i32,
    pub distance_sq: f32,
}

/// What a search looks for: it keeps what it wants of the points it is shown.
pub trait Query {
    /// Points exactly [`Self::max_distance_sq`] away count.
    const INCLUSIVE: bool;
    /// A point near enough. `false` ends the search.
    fn add_point(&mut self, distance_sq: f32, index: i32) -> bool;
    /// How far away points can still be.
    fn max_distance_sq(&self) -> f32;
}

#[inline(always)]
fn axis<const D: usize>(co: &[f32; D], dim: usize) -> f32 {
    co.get(dim).copied().unwrap_or(0.0)
}

/// `math::distance_squared`.
#[inline(always)]
fn distance_squared<const D: usize>(a: &[f32; D], b: &[f32; D]) -> f32 {
    let mut pairs = a.iter().zip(b).map(|(x, y)| (x - y) * (x - y));
    let first = pairs.next().unwrap_or(0.0);
    pairs.fold(first, |s, x| s + x)
}

/// The smallest and the largest coordinates.
#[derive(Clone, Copy, Debug)]
struct Bounds<const D: usize> {
    min: [f32; D],
    max: [f32; D],
}

impl<const D: usize> Bounds<D> {
    fn new(co: [f32; D]) -> Self {
        Self { min: co, max: co }
    }

    /// (As `std::min` and `std::max` choose, if something isn't a number.)
    #[inline(always)]
    fn merge(&mut self, min: &[f32; D], max: &[f32; D]) {
        self.min.iter_mut().zip(min).for_each(|(a, &b)| *a = if b < *a { b } else { *a });
        self.max.iter_mut().zip(max).for_each(|(a, &b)| *a = if *a < b { b } else { *a });
    }

    /// `min_max_lanes`: several at once, which don't wait for each other.
    fn of(points: &[Point<D>]) -> Self {
        let mut lanes = [Self::new(points.first().map_or([0.0; D], |p| p.co)); 4];
        let (fours, rest) = points.as_chunks::<4>();
        for four in fours {
            for (lane, p) in lanes.iter_mut().zip(four) {
                lane.merge(&p.co, &p.co);
            }
        }
        let [mut all, others @ ..] = lanes;
        others.iter().for_each(|b| all.merge(&b.min, &b.max));
        rest.iter().for_each(|p| all.merge(&p.co, &p.co));
        all
    }

    /// The same with a block for each thread.
    fn of_blocks(points: &[Point<D>]) -> Self {
        let blocks = block_num(points.len());
        if blocks < 2 {
            return Self::of(points);
        }
        let each = points.par_chunks(points.len().div_ceil(blocks)).map(Self::of);
        let merged = each.reduce_with(|mut a, b| {
            a.merge(&b.min, &b.max);
            a
        });
        merged.unwrap_or(Self::new([0.0; D]))
    }
}

fn block_num(count: usize) -> usize {
    (count / NODE_BLOCK_SIZE).min(NODE_MAX_BLOCKS)
}

/// The offsets of the points that are in the wrong half, written without asking.
#[inline(always)]
fn misplaced<'p, const D: usize>(
    points: impl Iterator<Item = &'p Point<D>>,
    offsets: &mut [u8; PARTITION_BLOCK_SIZE],
    is_wrong: impl Fn(&Point<D>) -> bool,
) -> usize {
    let mut num = 0;
    for (i, p) in (0_u8..).zip(points) {
        if let Some(offset) = offsets.get_mut(num) {
            *offset = i;
        }
        num += usize::from(is_wrong(p));
    }
    num
}

/// `partition_points`: puts the points below `split` first and returns how many there are. Which point goes where
/// doesn't follow from which are below alone, so each step is the original's.
fn partition<const D: usize>(points: &mut [Point<D>], dim: usize, split: f32) -> usize {
    const BLOCK: usize = PARTITION_BLOCK_SIZE;
    let is_below = |p: &Point<D>| axis(&p.co, dim) < split;
    let (mut offsets_l, mut offsets_r) = ([0_u8; BLOCK], [0_u8; BLOCK]);
    let (mut num_l, mut num_r, mut first_l, mut first_r) = (0, 0, 0, 0);
    let (mut l, mut r) = (0, points.len());
    while r - l > 2 * BLOCK {
        if num_l == 0 {
            first_l = 0;
            num_l = misplaced(points.get(l..l + BLOCK).into_iter().flatten(), &mut offsets_l, |p| !is_below(p));
        }
        if num_r == 0 {
            first_r = 0;
            num_r = misplaced(points.get(r - BLOCK..r).into_iter().flatten().rev(), &mut offsets_r, is_below);
        }
        let num = num_l.min(num_r);
        let pairs = offsets_l.iter().skip(first_l).zip(offsets_r.iter().skip(first_r)).take(num);
        for (&a, &b) in pairs {
            points.swap(l + usize::from(a), r - 1 - usize::from(b));
        }
        (num_l, num_r) = (num_l - num, num_r - num);
        (first_l, first_r) = (first_l + num, first_r + num);
        if num_l == 0 {
            l += BLOCK;
        }
        if num_r == 0 {
            r -= BLOCK;
        }
    }
    l + points.get_mut(l..r).map_or(0, |rest| partition_small(rest, dim, split))
}

/// `partition_points_small`: the same with room beside for all of them. Those that aren't below get turned around.
fn partition_small<const D: usize>(points: &mut [Point<D>], dim: usize, split: f32) -> usize {
    let mut buffer = [Point { co: [0.0; D], index: 0 }; 2 * PARTITION_BLOCK_SIZE];
    let (mut l, mut r) = (0, points.len());
    for &p in &*points {
        // Written to both ends, of which one is kept: nothing to guess for the processor.
        if let Some(to) = buffer.get_mut(l) {
            *to = p;
        }
        if let Some(to) = buffer.get_mut(r.wrapping_sub(1)) {
            *to = p;
        }
        let below = usize::from(axis(&p.co, dim) < split);
        l += below;
        r -= 1 - below;
    }
    points.iter_mut().zip(&buffer).for_each(|(p, &b)| *p = b);
    l
}

/// `partition_points_in_blocks`: each block by itself, then what is on the wrong side of the split is exchanged.
fn partition_in_blocks<const D: usize>(points: &mut [Point<D>], dim: usize, split: f32) -> usize {
    let count = points.len();
    let blocks = block_num(count);
    if blocks < 2 {
        return partition(points, dim, split);
    }
    let begin = |block: usize| count * block / blocks;
    let mut rest = &mut *points;
    let mut own = Vec::with_capacity(blocks);
    for block in 0..blocks {
        let (first, others) = std::mem::take(&mut rest).split_at_mut(begin(block + 1) - begin(block));
        own.push(first);
        rest = others;
    }
    let below: Vec<usize> = own.into_par_iter().map(|block| partition(block, dim, split)).collect();
    let middle: usize = below.iter().sum();

    // The points on the wrong side: before the split those that aren't below it, after it those that are.
    let (mut high, mut low) = (Vec::new(), Vec::new());
    for (block, below) in below.into_iter().enumerate() {
        let (start, end) = (begin(block), begin(block + 1));
        let own = start + below;
        if own < middle {
            high.push(own..end.min(middle));
        } else if own > middle {
            low.push(start.max(middle)..own);
        }
    }
    // They are as many as each other, and are exchanged in pieces that don't touch.
    let (left, right) = points.split_at_mut(middle);
    let mut high = cut(left, 0, high.into_iter().filter(|r| !r.is_empty())).into_iter();
    let mut low = cut(right, middle, low.into_iter().filter(|r| !r.is_empty())).into_iter();
    let mut swaps = Vec::new();
    let (mut a, mut b) = (high.next(), low.next());
    while let (Some(from), Some(to)) = (a, b) {
        let num = from.len().min(to.len());
        let ((from, from_rest), (to, to_rest)) = (from.split_at_mut(num), to.split_at_mut(num));
        swaps.push((from, to));
        a = if from_rest.is_empty() { high.next() } else { Some(from_rest) };
        b = if to_rest.is_empty() { low.next() } else { Some(to_rest) };
    }
    swaps.into_par_iter().for_each(|(from, to)| from.swap_with_slice(to));
    middle
}

/// The parts of a slice that are at `ranges`, which go up; it starts at `start` itself.
fn cut<T>(mut slice: &mut [T], start: usize, ranges: impl Iterator<Item = std::ops::Range<usize>>) -> Vec<&mut [T]> {
    let mut at = start;
    let mut parts = Vec::new();
    for range in ranges {
        let (_, rest) = std::mem::take(&mut slice).split_at_mut(range.start - at);
        let (part, rest) = rest.split_at_mut(range.len());
        parts.push(part);
        (slice, at) = (rest, range.end);
    }
    parts
}

/// What stays the same while a tree is built.
#[derive(Clone, Copy)]
struct Build {
    size: usize,
    leaf_size: usize,
}

impl Build {
    /// `build_node`, of the points from `start` on.
    fn node<const D: usize>(
        self,
        points: &mut [Point<D>],
        start: usize,
        bounds: Bounds<D>,
        threaded: bool,
    ) -> Vec<Node> {
        let mut nodes = Vec::with_capacity(points.len() * 3 / self.leaf_size.max(1) + 1);
        self.node_into(points, start, bounds, threaded, &mut nodes);
        nodes
    }

    fn node_into<const D: usize>(
        self,
        points: &mut [Point<D>],
        start: usize,
        bounds: Bounds<D>,
        threaded: bool,
        nodes: &mut Vec<Node>,
    ) {
        let len = points.len();
        if len <= self.leaf_size {
            let [low, high] = [start, start + len].map(|i| f32::from_bits(i as u32));
            nodes.push(Node { dim: LEAF, right: 0, low, high });
            return;
        }
        // In the middle of the widest side.
        let mut widest = (0, f32::NAN);
        for (dim, (min, max)) in bounds.min.iter().zip(&bounds.max).enumerate() {
            let extent = max - min;
            if dim == 0 || extent > widest.1 {
                widest = (dim, extent);
            }
        }
        let (dim, extent) = widest;
        let split = axis(&bounds.min, dim) + extent / 2.0;
        let in_blocks = len * NODE_BLOCK_FRACTION > self.size;
        let mut middle =
            if in_blocks { partition_in_blocks(points, dim, split) } else { partition(points, dim, split) };
        if middle == 0 || middle == len {
            // All points are as good as in one place.
            middle = len / 2;
        }
        let (left, right) = points.split_at_mut(middle);
        let bounds_of = |part: &[Point<D>]| if in_blocks { Bounds::of_blocks(part) } else { Bounds::of(part) };
        let (left_bounds, right_bounds) = (bounds_of(left), bounds_of(right));
        let this = nodes.len();
        let (low, high) = (axis(&left_bounds.max, dim), axis(&right_bounds.min, dim));
        nodes.push(Node { dim: dim as u32, right: 0, low, high });
        let right_start = start + middle;
        let right_at;
        if threaded && len > PARALLEL_SUBTREE_GRAIN {
            let ((), right_nodes) = rayon::join(
                || self.node_into(left, start, left_bounds, true, nodes),
                || self.node(right, right_start, right_bounds, true),
            );
            right_at = nodes.len();
            nodes.extend(right_nodes);
        } else {
            self.node_into(left, start, left_bounds, false, nodes);
            right_at = nodes.len();
            self.node_into(right, right_start, right_bounds, false, nodes);
        }
        if let Some(node) = nodes.get_mut(this) {
            node.right = (right_at - this) as u32;
        }
    }
}

/// `KDTreeNew`.
#[derive(Clone, Debug)]
pub struct KDTreeNew<'a, const D: usize> {
    /// What it was built from.
    points: &'a [[f32; D]],
    /// The same in the order of the tree.
    own: Vec<Point<D>>,
    nodes: Vec<Node>,
    bounds: Bounds<D>,
}

impl<'a, const D: usize> KDTreeNew<'a, D> {
    /// A tree of all points.
    #[must_use]
    pub fn new(points: &'a [[f32; D]]) -> Self {
        Self::with_leaf_size(points, None, LEAF_SIZE_DEFAULT)
    }

    /// A tree of the points with the given numbers.
    #[must_use]
    pub fn of(points: &'a [[f32; D]], indices: &[i32]) -> Self {
        Self::with_leaf_size(points, Some(indices), LEAF_SIZE_DEFAULT)
    }

    /// The same with at most `leaf_size` points in a leaf.
    #[must_use]
    pub fn with_leaf_size(points: &'a [[f32; D]], indices: Option<&[i32]>, leaf_size: usize) -> Self {
        let mut own: Vec<Point<D>> = match indices {
            None => points.par_iter().enumerate().map(|(i, &co)| Point { co, index: i as i32 }).collect(),
            Some(indices) => {
                let point = |&index: &i32| Some(Point { co: *points.get(usize::try_from(index).ok()?)?, index });
                indices.par_iter().filter_map(point).collect()
            }
        };
        let threaded = own.len() >= PARALLEL_BUILD_THRESHOLD && rayon::current_num_threads() > 1;
        let build = Build { size: own.len(), leaf_size: leaf_size.max(1) };
        let bounds = if threaded { Bounds::of_blocks(&own) } else { Bounds::of(&own) };
        let nodes = if own.is_empty() { Vec::new() } else { build.node(&mut own, 0, bounds, threaded) };
        Self { points, own, nodes, bounds }
    }

    /// The number of points in the tree.
    #[must_use]
    pub fn len(&self) -> usize {
        self.own.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.own.is_empty()
    }

    /// The numbers of the points in the order the tree has them, where points near each other are near each other.
    /// (It can change with every point: results shouldn't depend on it.)
    pub fn tree_indices(&self) -> impl ExactSizeIterator<Item = i32> + '_ {
        self.own.iter().map(|p| p.index)
    }

    /// The point nearest to `position`.
    #[must_use]
    pub fn find_nearest(&self, position: &[f32; D]) -> Option<Nearest> {
        self.find_nearest_filtered(position, |_| true)
    }

    /// The nearest point that `filter` lets through.
    #[must_use]
    pub fn find_nearest_filtered(&self, position: &[f32; D], filter: impl Fn(i32) -> bool) -> Option<Nearest> {
        let mut query = NearestQuery { filter, found: None };
        self.search(&mut query, position);
        query.found
    }

    /// The nearest points, nearest first, as many as `found` has room for; returns how many there are.
    pub fn find_nearest_n(&self, position: &[f32; D], found: &mut [Nearest]) -> usize {
        if found.is_empty() {
            return 0;
        }
        let mut query = NearestNQuery { found, count: 0 };
        self.search(&mut query, position);
        query.count
    }

    /// Calls `f` with every point within `radius` and the square of its distance, in no order.
    pub fn foreach_in_radius(&self, position: &[f32; D], radius: f32, mut f: impl FnMut(i32, f32)) {
        let call = |index, distance_sq| {
            f(index, distance_sq);
            true
        };
        self.search(&mut RadiusQuery { radius_sq: radius * radius, f: call }, position);
    }

    /// The points within `radius` from the nearest to the farthest, in place of what is in `found`.
    pub fn find_in_radius(&self, position: &[f32; D], radius: f32, found: &mut Vec<Nearest>) {
        found.clear();
        self.foreach_in_radius(position, radius, |index, distance_sq| found.push(Nearest { index, distance_sq }));
        found.sort_unstable_by(|a, b| a.distance_sq.total_cmp(&b.distance_sq).then(a.index.cmp(&b.index)));
    }

    /// How many points are within `radius`.
    #[must_use]
    pub fn count_in_radius(&self, position: &[f32; D], radius: f32) -> usize {
        let mut count = 0;
        self.foreach_in_radius(position, radius, |_, _| count += 1);
        count
    }

    /// Whether a point of the tree has another one within `radius`.
    fn has_neighbor(&self, index: i32, radius: f32) -> bool {
        let Some(position) = usize::try_from(index).ok().and_then(|i| self.points.get(i)) else { return false };
        let is_alone = |other, _| other == index;
        !self.search(&mut RadiusQuery { radius_sq: radius * radius, f: is_alone }, position)
    }

    /// Shows `query` the points that could be near enough. Returns whether it wanted to see all.
    pub fn search<Q: Query>(&self, query: &mut Q, position: &[f32; D]) -> bool {
        // The squared distance to the bounds in each dimension, of which the walk replaces one at a time.
        let mut offsets = [0.0; D];
        let mut distance_sq = 0.0;
        for ((offset, &x), (&min, &max)) in
            offsets.iter_mut().zip(position).zip(self.bounds.min.iter().zip(&self.bounds.max))
        {
            if x < min {
                *offset = (min - x) * (min - x);
            } else if x > max {
                *offset = (x - max) * (x - max);
            }
            distance_sq += *offset;
        }
        self.search_node(query, position, 0, distance_sq, &mut offsets)
    }

    fn search_node<Q: Query>(
        &self,
        query: &mut Q,
        position: &[f32; D],
        at: usize,
        distance_sq: f32,
        offsets: &mut [f32; D],
    ) -> bool {
        let keeps = |distance_sq: f32, max: f32| if Q::INCLUSIVE { distance_sq <= max } else { distance_sq < max };
        let Some(node) = self.nodes.get(at) else { return true };
        if node.dim == LEAF {
            let range = node.low.to_bits() as usize..node.high.to_bits() as usize;
            for p in self.own.get(range).into_iter().flatten() {
                let distance_sq = distance_squared(position, &p.co);
                if keeps(distance_sq, query.max_distance_sq()) && !query.add_point(distance_sq, p.index) {
                    return false;
                }
            }
            return true;
        }
        // First the side the position is on: what is found there can spare the other one.
        let dim = node.dim as usize;
        let value = axis(position, dim);
        let (to_low, to_high) = (value - node.low, value - node.high);
        let (low, high) = (at + 1, at + node.right as usize);
        let (near, far, far_offset) =
            if to_low + to_high < 0.0 { (low, high, to_high * to_high) } else { (high, low, to_low * to_low) };
        if !self.search_node(query, position, near, distance_sq, offsets) {
            return false;
        }
        let previous = axis(offsets, dim);
        let far_distance_sq = distance_sq + far_offset - previous;
        if !keeps(far_distance_sq, query.max_distance_sq()) {
            return true;
        }
        if let Some(offset) = offsets.get_mut(dim) {
            *offset = far_offset;
        }
        let keep_searching = self.search_node(query, position, far, far_distance_sq, offsets);
        if let Some(offset) = offsets.get_mut(dim) {
            *offset = previous;
        }
        keep_searching
    }

    /// `kdtree::calc_duplicates`: points within `range` of each other become one, the first in `visit_order` that
    /// claims them, which must have all points of the tree. `duplicates` has -1 for each point that may go; points
    /// with their own number stay, and others can still go into them. Afterwards a point that goes has the number of
    /// the one it goes into (which never goes itself), one that others go into its own, and the rest still -1.
    /// Returns how many go.
    ///
    /// To visit the points as the tree has them is faster, for when it doesn't matter which of them stays.
    pub fn calc_duplicates(&self, range: f32, visit_order: &[i32], duplicates: &mut [i32]) -> usize {
        let threaded = rayon::current_num_threads() > 1;
        let merge = |block: &[i32]| {
            if !threaded || block.len() < SEARCH_GRAIN || !self.are_many_alone(range, block) {
                return self.claim_duplicates(range, block, duplicates);
            }
            // Points alone claim nothing, and which they are can be found out by all threads.
            let near = block.par_iter().with_min_len(SEARCH_GRAIN).copied();
            let with_neighbors: Vec<i32> = near.filter(|&i| self.has_neighbor(i, range)).collect();
            self.claim_duplicates(range, &with_neighbors, duplicates)
        };
        visit_order.chunks(MERGE_BLOCK_SIZE).map(merge).sum()
    }

    /// Whether at least a quarter of the points have no other one within `radius`, judged by some of them.
    fn are_many_alone(&self, radius: f32, indices: &[i32]) -> bool {
        let sample = || indices.iter().step_by((indices.len() / MERGE_SAMPLE_NUM).max(1));
        sample().filter(|&&i| !self.has_neighbor(i, radius)).count() * 4 >= sample().count()
    }

    /// The points of `order` claim those around them one after another. Returns how many they get.
    fn claim_duplicates(&self, range: f32, order: &[i32], duplicates: &mut [i32]) -> usize {
        let mut found = 0;
        for &index in order {
            let Ok(i) = usize::try_from(index) else { continue };
            let (Some(position), Some(&own)) = (self.points.get(i), duplicates.get(i)) else { continue };
            if own != -1 && own != index {
                continue;
            }
            let before = found;
            self.foreach_in_radius(position, range, |other, _| {
                let target = usize::try_from(other).ok().and_then(|other| duplicates.get_mut(other));
                if let Some(target) = target.filter(|target| other != index && **target == -1) {
                    *target = index;
                    found += 1;
                }
            });
            if let Some(own) = duplicates.get_mut(i).filter(|_| found != before) {
                *own = index;
            }
        }
        found
    }
}

/// `NearestQuery` and `FilteredNearestQuery`.
struct NearestQuery<F> {
    filter: F,
    found: Option<Nearest>,
}

impl<F: Fn(i32) -> bool> Query for NearestQuery<F> {
    const INCLUSIVE: bool = false;

    #[inline]
    fn add_point(&mut self, distance_sq: f32, index: i32) -> bool {
        if (self.filter)(index) {
            self.found = Some(Nearest { index, distance_sq });
        }
        true
    }

    #[inline]
    fn max_distance_sq(&self) -> f32 {
        self.found.map_or(f32::MAX, |n| n.distance_sq)
    }
}

/// `NearestNQuery`.
struct NearestNQuery<'f> {
    found: &'f mut [Nearest],
    count: usize,
}

impl Query for NearestNQuery<'_> {
    const INCLUSIVE: bool = false;

    fn add_point(&mut self, distance_sq: f32, index: i32) -> bool {
        // Behind all that aren't farther.
        let kept = self.found.get(..self.count).unwrap_or(&[]);
        let at = kept.iter().rposition(|n| n.distance_sq <= distance_sq).map_or(0, |i| i + 1);
        self.count = (self.count + 1).min(self.found.len());
        if let Some(behind) = self.found.get_mut(at..self.count) {
            behind.rotate_right(usize::from(!behind.is_empty()));
            if let Some(first) = behind.first_mut() {
                *first = Nearest { index, distance_sq };
            }
        }
        true
    }

    fn max_distance_sq(&self) -> f32 {
        if self.count < self.found.len() { f32::MAX } else { self.found.last().map_or(f32::MAX, |n| n.distance_sq) }
    }
}

/// `RadiusQuery`.
struct RadiusQuery<F> {
    radius_sq: f32,
    f: F,
}

impl<F: FnMut(i32, f32) -> bool> Query for RadiusQuery<F> {
    const INCLUSIVE: bool = true;

    #[inline]
    fn add_point(&mut self, distance_sq: f32, index: i32) -> bool {
        (self.f)(index, distance_sq)
    }

    #[inline]
    fn max_distance_sq(&self) -> f32 {
        self.radius_sq
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Points spread without order, some twice.
    fn points(n: i64) -> Vec<[f32; 3]> {
        let one = |i: i64, k: i64| ((i / 3 * (7919 + k * 104_729)) % 20_011) as f32 / 997.0;
        (0..n).map(|i| [0, 1, 2].map(|k| one(i, k))).collect()
    }

    #[test]
    fn finds_what_looking_at_every_point_finds() {
        for n in [0, 1, 2, 31, 32, 33, 500, 3000] {
            let points = points(n);
            let tree = KDTreeNew::new(&points);
            let mut order: Vec<i32> = tree.tree_indices().collect();
            order.sort_unstable();
            assert!(order.iter().copied().eq(0..n as i32));
            for position in points.iter().step_by(37).chain(&[[-5.0, 3.0, 40.0]]) {
                let mut all: Vec<Nearest> = (0..)
                    .zip(&points)
                    .map(|(index, p)| Nearest { index, distance_sq: distance_squared(position, p) })
                    .collect();
                all.sort_unstable_by(|a, b| a.distance_sq.total_cmp(&b.distance_sq).then(a.index.cmp(&b.index)));
                let nearest = tree.find_nearest(position).map(|n| n.distance_sq);
                assert_eq!(nearest, all.first().map(|n| n.distance_sq));
                let far = tree.find_nearest_filtered(position, |i| i >= 3).map(|n| n.distance_sq);
                assert_eq!(far, all.iter().find(|n| n.index >= 3).map(|n| n.distance_sq));
                let mut found = [Nearest::default(); 10];
                let count = tree.find_nearest_n(position, &mut found);
                assert_eq!(count, all.len().min(10));
                assert!(found[..count].iter().zip(&all).all(|(a, b)| a.distance_sq == b.distance_sq));
                let mut near = Vec::new();
                tree.find_in_radius(position, 4.0, &mut near);
                all.retain(|n| n.distance_sq <= 16.0);
                assert_eq!(near, all);
                assert_eq!(tree.count_in_radius(position, 4.0), all.len());
            }
        }
    }

    #[test]
    fn some_of_the_points_in_small_leaves() {
        let points = points(700);
        let some: Vec<i32> = (0..700).filter(|i| i % 3 != 1).collect();
        for leaf_size in [1, 4, 100] {
            let tree = KDTreeNew::with_leaf_size(&points, Some(&some), leaf_size);
            assert_eq!(tree.len(), some.len());
            let found = tree.find_nearest(&points[301]).unwrap();
            assert!(found.index % 3 != 1 && found.distance_sq == 0.0);
        }
    }

    #[test]
    fn points_go_into_the_first_that_claims_them() {
        let line: Vec<[f32; 1]> = [0.0, 1.0, 2.0, 3.0, 9.0].map(|x| [x]).to_vec();
        let tree = KDTreeNew::new(&line);
        let mut duplicates = [-1; 5];
        assert_eq!(tree.calc_duplicates(1.0, &[0, 1, 2, 3, 4], &mut duplicates), 2);
        assert_eq!(duplicates, [0, 0, 2, 2, -1]);
        let mut duplicates = [-1, -1, -1, 3, -1];
        assert_eq!(tree.calc_duplicates(1.0, &[3, 2, 1, 0, 4], &mut duplicates), 2);
        assert_eq!(duplicates, [1, 1, 3, 3, -1]);
    }

    /// Enough points for threads, in heaps and then mostly alone, where threads find out beforehand which those are.
    #[test]
    fn threads_change_nothing() {
        let apart = |i: i32| [(i - i32::from(i % 50 == 0)) as f32 + (i % 50) as f32 * 0.001, -50.0, 0.0];
        let points: Vec<[f32; 3]> = points(70_000).into_iter().chain((0..80_000).map(apart)).collect();
        let tree = KDTreeNew::new(&points);
        let one = rayon::ThreadPoolBuilder::new().num_threads(1).build().unwrap();
        let four = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap();
        let alone = one.install(|| KDTreeNew::new(&points));
        assert!(tree.tree_indices().eq(alone.tree_indices()));
        let order: Vec<i32> = (0..points.len() as i32).collect();
        assert!(!tree.are_many_alone(0.2, &order[..MERGE_BLOCK_SIZE]));
        assert!(tree.are_many_alone(0.2, &order[2 * MERGE_BLOCK_SIZE..]));
        let mut want = vec![-1_i32; points.len()];
        for &i in &order {
            if want[i as usize] == -1 || want[i as usize] == i {
                let mut any = false;
                tree.foreach_in_radius(&points[i as usize], 0.2, |other, _| {
                    if other != i && want[other as usize] == -1 {
                        (want[other as usize], any) = (i, true);
                    }
                });
                if any {
                    want[i as usize] = i;
                }
            }
        }
        let go = want.iter().zip(&order).filter(|&(&into, &i)| into != -1 && into != i).count();
        let in_pairs = want[70_000..].iter().filter(|&&into| into != -1).count();
        assert!(go > 40_000 && in_pairs > 3000, "{go} {in_pairs}");
        for pool in [one, four] {
            let mut got = vec![-1; points.len()];
            assert_eq!(pool.install(|| tree.calc_duplicates(0.2, &order, &mut got)), go);
            assert!(got == want);
        }
    }
}
