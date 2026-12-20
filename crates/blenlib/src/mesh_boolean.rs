// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/mesh_boolean.cc (v5.3.1), with tests of
// tests/BLI_mesh_boolean_test.cc.

//! Booleans of meshes, exactly (after Zhou, Grinspun, Zorin and Jacobson, "Mesh Arrangements for
//! Solid Geometry"): the meshes are cut where they cross, the space between the pieces is sorted into
//! cells, and the pieces between a cell that belongs to the result and one that doesn't are it.

use crate::Float3;
use crate::fraction::{Fraction, Fraction3, cross3, dot3, orient3d, sub3};
use crate::hash_tables::{hash_pair, map_order};
use crate::kdopbvh::BVHTree;
use crate::math_geom::{closest_on_tri_to_point_v3, isect_ray_tri_epsilon_v3};
use crate::math_matrix::Float4x4;
use crate::math_vector::len_squared_v3v3;
use crate::mesh_intersect::{
    BoundingBox, Face, IMesh, IMeshArena, NO_INDEX, Place, triangulate_polymesh, trimesh_nary_intersect,
};
use crate::offset_indices::OffsetIndices;
use crate::threading::parallel_map;
use rustc_hash::{FxHashMap, FxHashSet};
use std::cmp::Ordering;

type Double3 = [f64; 3];

/// `BoolOpType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoolOpType {
    /// Only cut where they cross.
    None = -1,
    Intersect = 0,
    Union = 1,
    /// The first shape without the others.
    Difference = 2,
}

/// `Edge`: two vertices of the arena, the lower number first.
type Edge = [usize; 2];

fn edge(a: usize, b: usize) -> Edge {
    [a.min(b), a.max(b)]
}

/// The vertices of triangle `t` of a mesh.
fn tri_verts(tm: &IMesh, arena: &IMeshArena, t: usize) -> [usize; 3] {
    let face = tm.faces.get(t).and_then(|&f| arena.face(f));
    face.and_then(|f| f.verts.first_chunk().copied()).unwrap_or([usize::MAX; 3])
}

fn sides([a, b, c]: [usize; 3]) -> [[usize; 2]; 3] {
    [[a, b], [b, c], [c, a]]
}

/// The triangles at an edge, in order. Mostly there are two.
#[derive(Clone, Debug, Default)]
struct EdgeTris {
    near: [usize; 2],
    count: usize,
    /// All of them, when there are more.
    more: Vec<usize>,
    /// How many go along the edge, less those that go against it.
    balance: i32,
}

impl EdgeTris {
    fn tris(&self) -> &[usize] {
        if self.more.is_empty() { self.near.get(..self.count).unwrap_or(&[]) } else { &self.more }
    }

    fn add(&mut self, t: usize) {
        if self.tris().contains(&t) {
            return;
        }
        if let Some(near) = self.near.get_mut(self.count) {
            *near = t;
        } else {
            if self.more.is_empty() {
                self.more.extend(self.near);
            }
            self.more.push(t);
        }
        self.count += 1;
    }
}

/// `TriMeshTopology`: the triangles of each edge and the edges of each vertex.
struct TriMeshTopology {
    /// The vertices of each triangle, and the numbers of its edges.
    tris: Vec<[usize; 3]>,
    tri_edges: Vec<[usize; 3]>,
    edges: Vec<EdgeTris>,
    edge_numbers: FxHashMap<Edge, usize>,
    /// Where the edges of each vertex start in `vert_edges`.
    vert_starts: Vec<usize>,
    vert_edges: Vec<Edge>,
}

impl TriMeshTopology {
    fn new(tm: &IMesh, arena: &IMeshArena) -> Self {
        let tris: Vec<[usize; 3]> = (0..tm.faces.len()).map(|t| tri_verts(tm, arena, t)).collect();
        let mut edges: Vec<EdgeTris> = Vec::with_capacity(tris.len() * 3 / 2);
        let mut edge_numbers = FxHashMap::with_capacity_and_hasher(tris.len() * 3 / 2, Default::default());
        let mut add = |t: usize, side: [usize; 2]| {
            let [a, b] = side;
            let e = edge(a, b);
            let number = *edge_numbers.entry(e).or_insert(edges.len());
            if number == edges.len() {
                edges.push(EdgeTris::default());
            }
            if let Some(tris) = edges.get_mut(number) {
                tris.add(t);
                tris.balance += if side == e { 1 } else { -1 };
            }
            number
        };
        let tri_edges = tris.iter().enumerate().map(|(t, &tri)| sides(tri).map(|side| add(t, side))).collect();

        // The edges of each vertex that it is the first of in some triangle. (A closed surface has all of them.)
        let verts_num = arena.verts().len();
        let mut vert_starts = vec![0; verts_num + 2];
        let corners = || tris.iter().flat_map(|&tri| sides(tri)).filter(|&[v, _]| v < verts_num);
        for [v, _] in corners() {
            if let Some(count) = vert_starts.get_mut(v + 2) {
                *count += 1;
            }
        }
        let mut sum = 0;
        for start in &mut vert_starts {
            sum += *start;
            *start = sum;
        }
        let mut vert_edges = vec![[0; 2]; sum];
        for [v, next] in corners() {
            if let Some(at) = vert_starts.get_mut(v + 1) {
                if let Some(to) = vert_edges.get_mut(*at) {
                    *to = edge(v, next);
                }
                *at += 1;
            }
        }
        TriMeshTopology { tris, tri_edges, edges, edge_numbers, vert_starts, vert_edges }
    }

    fn tri(&self, t: usize) -> [usize; 3] {
        self.tris.get(t).copied().unwrap_or([usize::MAX; 3])
    }

    /// The triangles at the edge with a number.
    fn tris_at(&self, number: usize) -> &[usize] {
        self.edges.get(number).map_or(&[], EdgeTris::tris)
    }

    fn edge_tris(&self, e: Edge) -> &[usize] {
        self.edge_numbers.get(&e).map_or(&[], |&number| self.tris_at(number))
    }

    /// The edges of a vertex, some twice.
    fn vert_edges(&self, v: usize) -> &[Edge] {
        let range = self.vert_starts.get(v).zip(self.vert_starts.get(v + 1));
        range.and_then(|(&start, &end)| self.vert_edges.get(start..end)).unwrap_or(&[])
    }

    /// `is_pwn`: whether the surface is closed, so that it has an inside: as many triangles on each edge
    /// one way round as the other.
    fn is_pwn(&self) -> bool {
        self.edges.iter().all(|e| e.balance == 0)
    }
}

/// `Patch`: triangles joined by edges that only two triangles share.
#[derive(Clone, Debug, Default)]
struct Patch {
    tris: Vec<usize>,
    /// On the side the triangles face.
    cell_above: Option<usize>,
    cell_below: Option<usize>,
    component: Option<usize>,
}

/// `PatchesInfo`.
struct PatchesInfo {
    patches: Vec<Patch>,
    tri_patch: Vec<Option<usize>>,
    /// An edge two patches meet at, for each pair, both ways round.
    patch_patch_edge: FxHashMap<(usize, usize), Edge>,
    /// The pairs in the order they were found.
    pairs: Vec<(usize, usize)>,
}

impl PatchesInfo {
    /// `find_patches`.
    fn new(topo: &TriMeshTopology) -> Self {
        let mut info = PatchesInfo {
            patches: Vec::new(),
            tri_patch: vec![None; topo.tris.len()],
            patch_patch_edge: FxHashMap::default(),
            pairs: Vec::new(),
        };
        let mut grow = Vec::new();
        for first in 0..topo.tris.len() {
            if info.tri_patch(first).is_some() {
                continue;
            }
            let p = info.patches.len();
            info.patches.push(Patch::default());
            grow.push(first);
            while let Some(t) = grow.pop() {
                if info.tri_patch(t).is_some() {
                    continue;
                }
                if let (Some(of), Some(patch)) = (info.tri_patch.get_mut(t), info.patches.get_mut(p)) {
                    *of = Some(p);
                    patch.tris.push(t);
                }
                let numbers = topo.tri_edges.get(t).copied().unwrap_or_default();
                for ([a, b], number) in sides(topo.tri(t)).into_iter().zip(numbers) {
                    let e = edge(a, b);
                    let around = topo.tris_at(number);
                    // `other_tri_if_manifold`.
                    if let &[t1, t2] = around {
                        let other = if t1 == t { t2 } else { t1 };
                        if info.tri_patch(other).is_none() {
                            grow.push(other);
                        }
                        continue;
                    }
                    for &other in around.iter().filter(|&&other| other != t) {
                        let Some(q) = info.tri_patch(other).filter(|&q| q != p) else { continue };
                        if !info.patch_patch_edge.contains_key(&(p, q)) {
                            for pair in [(p, q), (q, p)] {
                                info.patch_patch_edge.insert(pair, e);
                                info.pairs.push(pair);
                            }
                        }
                    }
                }
            }
        }
        info
    }

    fn tri_patch(&self, t: usize) -> Option<usize> {
        self.tri_patch.get(t).copied().flatten()
    }

    fn patch(&self, p: usize) -> Option<&Patch> {
        self.patches.get(p)
    }

    fn first_tri(&self, p: usize) -> Option<usize> {
        self.patches.get(p)?.tris.first().copied()
    }
}

/// `Cell`: a part of space that patches surround.
#[derive(Clone, Debug, Default)]
struct Cell {
    /// The patches around it, in the order they were added.
    patches: Vec<usize>,
    /// For each shape how many times it goes around the cell.
    winding: Vec<i32>,
    winding_assigned: bool,
    merged_to: Option<usize>,
    in_output_volume: bool,
    /// Between two triangles in the same place.
    zero_volume: bool,
}

impl Cell {
    fn add_patch(&mut self, p: usize) {
        if !self.patches.contains(&p) {
            self.patches.push(p);
        }
        self.zero_volume = false;
    }

    /// The patches in the order the original's `Set` has them.
    fn patches_in_order(&self) -> Vec<usize> {
        const INLINE_CAPACITY: usize = 4;
        let hashes: Vec<u64> = self.patches.iter().map(|&p| p as u64).collect();
        map_order(&hashes, INLINE_CAPACITY).iter().filter_map(|&i| self.patches.get(i).copied()).collect()
    }

    fn patch_other(&self, p: usize) -> Option<usize> {
        match *self.patches {
            [a, b] => Some(if a == p { b } else { a }),
            _ => None,
        }
    }

    /// `Cell::check_for_zero_volume`.
    fn check_for_zero_volume(&mut self, pinfo: &PatchesInfo, topo: &TriMeshTopology) {
        let tris = |p: usize| pinfo.patch(p).map_or(&[][..], |p| &p.tris);
        if let [p1, p2] = *self.patches
            && let (&[t1], &[t2]) = (tris(p1), tris(p2))
        {
            let sorted = |t: usize| {
                let mut verts = topo.tri(t);
                verts.sort_unstable();
                verts
            };
            self.zero_volume |= sorted(t1) == sorted(t2);
        }
    }
}

/// `find_flap_vert`: the vertex of a triangle that isn't on edge `e`, and whether the triangle goes
/// along the edge backwards.
fn find_flap_vert(tri: [usize; 3], e: Edge) -> Option<(usize, bool)> {
    let [a, b, c] = tri;
    [([a, b], c), ([b, c], a), ([c, a], b)].into_iter().find_map(|(side, flap)| {
        let [from, to] = side;
        (edge(from, to) == e).then_some((flap, side != e))
    })
}

/// Stands for the triangle that is being sorted in, which isn't in the mesh.
const EXTRA_TRI_INDEX: i32 = i32::MAX;

/// The triangles around an edge.
struct AroundEdge<'a> {
    topo: &'a TriMeshTopology,
    arena: &'a IMeshArena,
    e: Edge,
    extra_tri: [usize; 3],
}

impl AroundEdge<'_> {
    fn tri(&self, t: i32) -> [usize; 3] {
        match usize::try_from(t) {
            Ok(i) if t != EXTRA_TRI_INDEX => self.topo.tri(i),
            _ => self.extra_tri,
        }
    }

    /// `sort_tris_class`: where a triangle is as seen from another: 1 in the same place, 2 opposite in
    /// the same plane, 3 and 4 above and below.
    fn class(&self, tri: i32, tri0: i32) -> usize {
        let (Some((flap, _)), Some((flap0, rev0))) =
            (find_flap_vert(self.tri(tri), self.e), find_flap_vert(self.tri(tri0), self.e))
        else {
            return 1;
        };
        let co = |v: usize| self.arena.vert(v).map(|v| &v.co_exact);
        let [a0, a1, a2] = self.tri(tri0).map(co);
        let (Some(a0), Some(a1), Some(a2), Some(flap_co)) = (a0, a1, a2, co(flap)) else { return 1 };
        match orient3d(a0, a1, a2, flap_co) {
            Ordering::Greater => 3 + usize::from(rev0),
            Ordering::Less => 4 - usize::from(rev0),
            Ordering::Equal if flap == flap0 => 1,
            Ordering::Equal => 2,
        }
    }

    /// `sort_by_signed_triangle_index`.
    fn sort_by_signed_index(&self, group: &mut [i32]) {
        let signed = |&t: &i32| {
            let backwards = find_flap_vert(self.tri(t), self.e).is_some_and(|(_, rev)| rev);
            if backwards { -t } else { t }
        };
        let mut sorted: Vec<i32> = group.iter().map(signed).collect();
        sorted.sort_unstable();
        for (t, s) in group.iter_mut().zip(sorted) {
            *t = s.abs();
        }
    }

    /// `sort_tris_around_edge`: in the order one meets them going around the edge.
    fn sort(&self, tris: &[i32], t0: i32) -> Vec<i32> {
        let Some((&first, rest)) = tris.split_first() else { return Vec::new() };
        let mut groups: [Vec<i32>; 4] = [vec![first], Vec::new(), Vec::new(), Vec::new()];
        for &t in rest {
            if let Some(group) = groups.get_mut(self.class(t, first) - 1) {
                group.push(t);
            }
        }
        let [mut g1, mut g2, mut g3, mut g4] = groups;
        self.sort_by_signed_index(&mut g1);
        self.sort_by_signed_index(&mut g2);
        for group in [&mut g3, &mut g4] {
            if group.len() > 1 {
                *group = self.sort(group, t0);
            }
        }
        if first == t0 { [g1, g4, g2, g3].concat() } else { [g3, g1, g4, g2].concat() }
    }
}

/// The work on the cells.
struct Boolean<'a> {
    tm: &'a IMesh,
    topo: &'a TriMeshTopology,
    pinfo: PatchesInfo,
    cells: Vec<Cell>,
}

impl Boolean<'_> {
    fn add_cell(&mut self) -> usize {
        self.cells.push(Cell::default());
        self.cells.len() - 1
    }

    fn add_patches_to_cell(&mut self, c: usize, patches: &[usize]) {
        if let Some(cell) = self.cells.get_mut(c) {
            patches.iter().for_each(|&p| cell.add_patch(p));
            cell.check_for_zero_volume(&self.pinfo, self.topo);
        }
    }

    fn cell_of(&self, p: usize, above: bool) -> Option<usize> {
        self.pinfo.patch(p).and_then(|p| if above { p.cell_above } else { p.cell_below })
    }

    fn set_cell_of(&mut self, p: usize, above: bool, c: usize) {
        if let Some(patch) = self.pinfo.patches.get_mut(p) {
            *(if above { &mut patch.cell_above } else { &mut patch.cell_below }) = Some(c);
        }
    }

    /// `merge_cells`.
    fn merge_cells(&mut self, merge_to: usize, merge_from: usize) {
        if merge_to == merge_from {
            return;
        }
        // Where that cell was merged itself the original copies the one it became into it.
        let mut final_merge_to = merge_to;
        while let Some(next) = self.cells.get(merge_to).and_then(|c| c.merged_to) {
            final_merge_to = next;
            let Some(cell) = self.cells.get(next).filter(|_| next != merge_to).cloned() else { break };
            if let Some(to) = self.cells.get_mut(merge_to) {
                *to = cell;
            }
        }
        let patches = self.cells.get(merge_from).map(Cell::patches_in_order).unwrap_or_default();
        for p in patches {
            if let Some(to) = self.cells.get_mut(merge_to) {
                to.add_patch(p);
            }
            for above in [true, false] {
                if self.cell_of(p, above) == Some(merge_from) {
                    self.set_cell_of(p, above, merge_to);
                }
            }
        }
        if let Some(from) = self.cells.get_mut(merge_from) {
            from.merged_to = Some(final_merge_to);
        }
    }

    /// `find_cells_from_edge`: between each two triangles that are next to each other around an edge is a
    /// cell.
    fn find_cells_from_edge(&mut self, e: Edge, arena: &IMeshArena) {
        let tris: Vec<i32> = self.topo.edge_tris(e).iter().map(|&t| t as i32).collect();
        let Some(&first) = tris.first() else { return };
        let around = AroundEdge { topo: self.topo, arena, e, extra_tri: [usize::MAX; 3] };
        let sorted = around.sort(&tris, first);
        let nexts = sorted.iter().skip(1).chain(sorted.first());
        for (&t, &next) in sorted.iter().zip(nexts) {
            let of = |t: i32| {
                let flipped = find_flap_vert(around.tri(t), e).is_some_and(|(_, rev)| rev);
                Some((self.pinfo.tri_patch(usize::try_from(t).ok()?)?, flipped))
            };
            let (Some((r, r_flipped)), Some((r_next, next_flipped))) = (of(t), of(next)) else { continue };
            let (follow_above, prev_above) = (!r_flipped, next_flipped);
            match (self.cell_of(r, follow_above), self.cell_of(r_next, prev_above)) {
                (None, None) => {
                    let c = self.add_cell();
                    self.set_cell_of(r, follow_above, c);
                    self.set_cell_of(r_next, prev_above, c);
                    self.add_patches_to_cell(c, &[r, r_next]);
                }
                (Some(c), None) => {
                    self.set_cell_of(r_next, prev_above, c);
                    self.add_patches_to_cell(c, &[r_next]);
                }
                (None, Some(c)) => {
                    self.set_cell_of(r, follow_above, c);
                    self.add_patches_to_cell(c, &[r]);
                }
                (Some(follow), Some(prev)) => {
                    let size = |c: usize| self.cells.get(c).map_or(0, |c| c.patches.len());
                    if size(follow) >= size(prev) {
                        self.merge_cells(follow, prev);
                    } else {
                        self.merge_cells(prev, follow);
                    }
                }
            }
        }
    }

    /// `find_cells`.
    fn find_cells(&mut self, arena: &IMeshArena) {
        const MAX_EXPECTED_PATCH_PATCH_INCIDENCES: usize = 100;
        let pairs = std::mem::take(&mut self.pinfo.pairs);
        let hashes: Vec<u64> = pairs.iter().map(|&(p, q)| hash_pair(p as i32, q as i32)).collect();
        let mut processed = FxHashSet::default();
        let order = map_order(&hashes, MAX_EXPECTED_PATCH_PATCH_INCIDENCES);
        for &(p, q) in order.iter().filter_map(|&i| pairs.get(i)) {
            let Some(&e) = self.pinfo.patch_patch_edge.get(&(p, q)) else { continue };
            if p < q && processed.insert(e) {
                self.find_cells_from_edge(e, arena);
            }
        }
        // Where a side of a patch meets no other it has a cell of its own.
        for p in 0..self.pinfo.patches.len() {
            for above in [true, false] {
                if self.cell_of(p, above).is_none() {
                    let c = self.add_cell();
                    self.set_cell_of(p, above, c);
                    if let Some(cell) = self.cells.get_mut(c) {
                        cell.add_patch(p);
                    }
                }
            }
        }
    }

    /// `find_patch_components`: the patches that cells join.
    fn find_patch_components(&mut self) -> Vec<Vec<usize>> {
        let mut processed = vec![false; self.cells.len()];
        let mut components: Vec<Vec<usize>> = Vec::new();
        for start in 0..self.pinfo.patches.len() {
            let current = components.len();
            match self.pinfo.patches.get_mut(start) {
                Some(patch) if patch.component.is_none() => patch.component = Some(current),
                _ => continue,
            }
            let mut component = vec![start];
            let mut stack = vec![start];
            while let Some(p) = stack.pop() {
                for c in [self.cell_of(p, true), self.cell_of(p, false)].into_iter().flatten() {
                    match processed.get_mut(c) {
                        Some(done @ false) => *done = true,
                        _ => continue,
                    }
                    for neighbor in self.cells.get(c).map(Cell::patches_in_order).unwrap_or_default() {
                        if let Some(patch) = self.pinfo.patches.get_mut(neighbor)
                            && patch.component.is_none()
                        {
                            patch.component = Some(current);
                            stack.push(neighbor);
                            component.push(neighbor);
                        }
                    }
                }
            }
            components.push(component);
        }
        components
    }

    /// `find_cell_for_point_near_edge`: the cell that a point is in, as seen from an edge near it.
    fn cell_near_edge(&self, p: Fraction3, e: Edge, arena: &mut IMeshArena) -> Option<usize> {
        let [v0, v1] = e;
        let dummy = arena.add_or_find_vert(p, NO_INDEX);
        let around = AroundEdge { topo: self.topo, arena, e, extra_tri: [v0, v1, dummy] };
        let mut tris: Vec<i32> = self.topo.edge_tris(e).iter().map(|&t| t as i32).collect();
        tris.push(EXTRA_TRI_INDEX);
        let sorted = around.sort(&tris, *tris.first()?);
        let at = sorted.iter().position(|&t| t == EXTRA_TRI_INDEX)?;
        let before = *sorted.get(at.checked_sub(1).unwrap_or(sorted.len() - 1))?;
        let flipped = find_flap_vert(around.tri(before), e).is_some_and(|(_, rev)| rev);
        self.cell_of(self.pinfo.tri_patch(usize::try_from(before).ok()?)?, !flipped)
    }

    /// `find_ambient_cell`: the cell outside of some patches, or of all.
    fn find_ambient_cell(&self, patches: Option<&[usize]>, arena: &mut IMeshArena) -> Option<usize> {
        let tris: Vec<usize> = match patches {
            None => (0..self.tm.faces.len()).collect(),
            Some(patches) => {
                patches.iter().filter_map(|&p| self.pinfo.patch(p)).flat_map(|p| p.tris.iter().copied()).collect()
            }
        };
        // The vertex the furthest along x is on the outside. (Rounding never turns an order around, so that the exact
        // numbers only decide where the rounded ones are the same.)
        let beyond = |v: usize, best: usize| match (arena.vert(v), arena.vert(best)) {
            (Some(v), Some(best)) => match v.co[0].partial_cmp(&best.co[0]) {
                Some(Ordering::Equal) | None => v.co_exact[0] > best.co_exact[0],
                Some(order) => order == Ordering::Greater,
            },
            (v, best) => v.is_some() && best.is_none(),
        };
        let mut extreme: Option<usize> = None;
        for v in tris.into_iter().flat_map(|t| self.topo.tri(t)) {
            if extreme.is_none_or(|best| v != best && beyond(v, best)) {
                extreme = Some(v);
            }
        }
        let extreme = extreme?;
        // Of its edges the steepest one is on the hull.
        let [ex, ey, ez] = &arena.vert(extreme)?.co_exact;
        let mut best: Option<(Edge, Fraction)> = None;
        for &e in self.topo.vert_edges(extreme) {
            let [a, b] = e;
            let [ox, oy, _] = &arena.vert(if a == extreme { b } else { a })?.co_exact;
            let delta_x = ox - ex;
            if delta_x.is_zero() {
                best = Some((e, delta_x));
                break;
            }
            let slope = (&(oy - ey) / &delta_x).abs();
            if best.as_ref().is_none_or(|(_, s)| slope > *s) {
                best = Some((e, slope));
            }
        }
        let beside = [ex + &Fraction::from(1), ey.clone(), ez.clone()];
        self.cell_near_edge(beside, best?.0, arena)
    }

    /// `find_good_sorting_edge`: the edge at `closest` that lies the steepest to the way to `test`.
    fn find_good_sorting_edge(&self, test: usize, closest: usize, arena: &IMeshArena) -> Option<Edge> {
        let co_closest = &arena.vert(closest)?.co_exact;
        let abscissa = sub3(&arena.vert(test)?.co_exact, co_closest);
        let [x, y, z] = &abscissa;
        let zero = Fraction::default;
        // At a right angle to it.
        let ordinate = if !x.is_zero() {
            [y.clone(), -x, zero()]
        } else if !y.is_zero() {
            [zero(), z.clone(), -y]
        } else {
            [-z, zero(), x.clone()]
        };
        let normal = cross3(&abscissa, &ordinate);
        let nlen2 = dot3(&normal, &normal);
        let mut best: Option<(Edge, Fraction)> = None;
        for &e in self.topo.vert_edges(closest) {
            let [a, b] = e;
            let evec = sub3(&arena.vert(if a == closest { b } else { a })?.co_exact, co_closest);
            let by = &dot3(&evec, &normal) / &nlen2;
            let projected = sub3(&evec, &normal.each_ref().map(|n| &by * n));
            let along = dot3(&projected, &abscissa);
            if along.is_zero() {
                return Some(e);
            }
            let slope = (&dot3(&projected, &ordinate) / &along).abs();
            if best.as_ref().is_none_or(|(_, s)| slope > *s) {
                best = Some((e, slope));
            }
        }
        best.map(|(e, _)| e)
    }

    /// `find_containing_cell`: the cell vertex `v` is in, by the triangle nearest to it and where on that
    /// the nearest place is.
    fn find_containing_cell(&self, v: usize, t: usize, nearest: OnTri, arena: &mut IMeshArena) -> Option<usize> {
        let tri = self.topo.tri(t);
        let e = match nearest {
            OnTri::Vert(i) => {
                let mut vert = *tri.get(i)?;
                if vert == v {
                    vert = *tri.get((i + 1) % 3)?;
                }
                self.find_good_sorting_edge(v, vert, arena)?
            }
            OnTri::Edge(i) => {
                let [a, b] = *sides(tri).get(i)?;
                edge(a, b)
            }
            OnTri::Inside => {
                let [[a, b], ..] = sides(tri);
                edge(a, b)
            }
        };
        let p = arena.vert(v)?.co_exact.clone();
        self.cell_near_edge(p, e, arena)
    }

    /// `populate_comp_bbs`: the components' boxes, a little bigger.
    fn component_bounds(&self, components: &[Vec<usize>], arena: &IMeshArena) -> Vec<BoundingBox> {
        let mut max_abs = 0.0_f64;
        let mut bounds = Vec::with_capacity(components.len());
        for component in components {
            let mut bb = BoundingBox::EMPTY;
            let tris = component.iter().filter_map(|&p| self.pinfo.patch(p)).flat_map(|p| &p.tris);
            for v in tris.flat_map(|&t| self.topo.tri(t)).filter_map(|v| arena.vert(v)) {
                let co = v.co.map(|x| x as f32);
                bb.combine(&BoundingBox { min: co, max: co });
                max_abs = v.co.iter().fold(max_abs, |m, x| m.max(x.abs()));
            }
            bounds.push(bb);
        }
        let pad = BoundingBox::pad_for(max_abs);
        bounds.iter_mut().for_each(|bb| bb.expand(pad));
        bounds
    }

    /// `find_component_containers`, and of those the nearest: the cell of another component this one is in.
    fn find_container(
        &self,
        comp: usize,
        components: &[Vec<usize>],
        ambient: &[Option<usize>],
        bounds: &[BoundingBox],
        arena: &mut IMeshArena,
    ) -> Option<usize> {
        let first = self.pinfo.first_tri(*components.get(comp)?.first()?)?;
        let [test, ..] = self.topo.tri(first);
        let mut container: Option<(usize, Fraction)> = None;
        for (other, patches) in components.iter().enumerate() {
            if other == comp || !bounds.get(comp)?.might_intersect(bounds.get(other)?) {
                continue;
            }
            let test_vert = arena.vert(test)?;
            let test_f = test_vert.co.map(|x| x as f32);
            // The nearest triangle, in floats where that is enough to tell that it isn't.
            let mut nearest: Option<(usize, OnTri, Fraction)> = None;
            let mut nearest_f = f32::MAX;
            for &t in patches.iter().filter_map(|&p| self.pinfo.patch(p)).flat_map(|p| &p.tris) {
                let [a, b, c] = self.topo.tri(t).map(|v| arena.vert(v));
                let (a, b, c) = (a?, b?, c?);
                let [fa, fb, fc] = [a, b, c].map(|v| v.co.map(|x| x as f32));
                let d2_f = len_squared_v3v3(test_f, closest_on_tri_to_point_v3(test_f, fa, fb, fc).0);
                if d2_f - f32::EPSILON > nearest_f {
                    continue;
                }
                let (d2, at) = closest_on_tri_to_point(&test_vert.co_exact, &a.co_exact, &b.co_exact, &c.co_exact);
                if nearest.as_ref().is_none_or(|(_, _, best)| d2 < *best) {
                    nearest = Some((t, at, d2));
                    nearest_f = d2_f;
                }
            }
            let (t, at, d2) = nearest?;
            let cell = self.find_containing_cell(test, t, at, arena);
            if cell != ambient.get(other).copied().flatten()
                && let Some(cell) = cell
                && container.as_ref().is_none_or(|(_, best)| d2 < *best)
            {
                container = Some((cell, d2));
            }
        }
        container.map(|(cell, _)| cell)
    }

    /// `finish_patch_cell_graph`: joins the cells of components that are within others, and the outsides
    /// of the rest.
    fn finish_patch_cell_graph(&mut self, arena: &mut IMeshArena) {
        let components = self.find_patch_components();
        if components.len() <= 1 {
            return;
        }
        let ambient: Vec<Option<usize>> = components.iter().map(|c| self.find_ambient_cell(Some(c), arena)).collect();
        let bounds = self.component_bounds(&components, arena);
        let containers: Vec<Option<usize>> =
            (0..components.len()).map(|c| self.find_container(c, &components, &ambient, &bounds, arena)).collect();
        let mut outer = Vec::new();
        for (container, ambient) in containers.into_iter().zip(ambient) {
            match (container, ambient) {
                (Some(cell), Some(ambient)) => self.merge_cells(cell, ambient),
                (None, Some(ambient)) => outer.push(ambient),
                (_, None) => {}
            }
        }
        if let Some((&first, rest)) = outer.split_first() {
            rest.iter().for_each(|&cell| self.merge_cells(first, cell));
        }
    }

    /// `patch_cell_graph_ok`.
    fn graph_is_ok(&self) -> bool {
        let there = |c: Option<usize>| c.is_some_and(|c| c < self.cells.len());
        let mut cells = self.cells.iter().filter(|c| c.merged_to.is_none());
        cells.all(|c| !c.patches.is_empty() && c.patches.iter().all(|&p| p < self.pinfo.patches.len()))
            && self.pinfo.patches.iter().all(|p| there(p.cell_above) && there(p.cell_below))
    }

    /// `propagate_windings_and_in_output_volume`: from the outside in, how often each shape goes around
    /// each cell.
    fn propagate_windings(&mut self, ambient: usize, op: BoolOpType, nshapes: usize, shape_of: impl Fn(usize) -> i32) {
        for cell in &mut self.cells {
            cell.winding = vec![0; nshapes];
        }
        if let Some(cell) = self.cells.get_mut(ambient) {
            cell.winding_assigned = true;
        }
        let mut queue = vec![ambient];
        let mut head = 0;
        while let Some(&c) = queue.get(head) {
            head += 1;
            let Some(cell) = self.cells.get(c) else { continue };
            let winding = cell.winding.clone();
            for p in cell.patches_in_order() {
                let above = self.cell_of(p, false) == Some(c);
                let Some(neighbor) = self.cell_of(p, above) else { continue };
                let shape = self.pinfo.first_tri(p).map_or(NO_INDEX, &shape_of);
                let Some(cell) = self.cells.get_mut(neighbor).filter(|c| !c.winding_assigned) else { continue };
                cell.winding.clone_from(&winding);
                if let Some(w) = usize::try_from(shape).ok().and_then(|s| cell.winding.get_mut(s)) {
                    *w += if above { -1 } else { 1 };
                }
                cell.winding_assigned = true;
                cell.in_output_volume = apply_bool_op(op, &cell.winding);
                queue.push(neighbor);
            }
        }
    }

    fn cell(&self, p: usize, above: bool) -> Option<(usize, &Cell)> {
        let c = self.cell_of(p, above)?;
        Some((c, self.cells.get(c)?))
    }

    /// `extract_from_in_output_volume_diffs`: the triangles between inside and outside, facing out.
    fn extract(&self, arena: &mut IMeshArena) -> IMesh {
        let mut out = Vec::with_capacity(self.tm.faces.len());
        let mut any_zero_volume_cell = false;
        for (t, &f) in self.tm.faces.iter().enumerate() {
            let Some(p) = self.pinfo.tri_patch(t) else { continue };
            let (Some((_, above)), Some((_, below))) = (self.cell(p, true), self.cell(p, false)) else { continue };
            if above.zero_volume || below.zero_volume {
                any_zero_volume_cell = true;
            } else if above.in_output_volume != below.in_output_volume {
                out.push(if above.in_output_volume { add_flipped(arena, f) } else { f });
            }
        }
        if any_zero_volume_cell {
            self.extract_zero_volume_cell_tris(&mut out, arena);
        }
        IMesh::new(out)
    }

    /// `extract_zero_volume_cell_tris`: of triangles lying on each other one, if any.
    fn extract_zero_volume_cell_tris(&self, out: &mut Vec<usize>, arena: &mut IMeshArena) {
        let mut allocated = vec![false; self.pinfo.patches.len()];
        for p in 0..self.pinfo.patches.len() {
            let flat = [true, false].into_iter().any(|above| self.cell(p, above).is_some_and(|(_, c)| c.zero_volume));
            if !flat || allocated.get(p) != Some(&false) {
                continue;
            }
            // The patches on each other, and whether each faces the other way than the first.
            let mut stack = vec![(p, false)];
            let mut ends = [false; 2];
            for (end, upwards) in ends.iter_mut().zip([true, false]) {
                let (mut walk, mut above) = (p, upwards);
                while let Some((c, cell)) = self.cell(walk, above) {
                    let other = cell.patch_other(walk).filter(|_| cell.zero_volume);
                    let Some(other) = other.filter(|_| stack.len() <= self.pinfo.patches.len()) else {
                        *end = cell.in_output_volume;
                        break;
                    };
                    let flipped = self.cell_of(other, upwards) == Some(c);
                    stack.push((other, flipped));
                    (walk, above) = (other, upwards != flipped);
                }
            }
            for &(p, _) in &stack {
                if let Some(a) = allocated.get_mut(p) {
                    *a = true;
                }
            }
            let [above, below] = ends;
            if above == below {
                continue;
            }
            let face = |p: usize| self.tm.faces.get(self.pinfo.first_tri(p)?).copied();
            if let Some(f) = stack.iter().find(|(_, flipped)| *flipped == above).and_then(|&(p, _)| face(p)) {
                out.push(f);
            } else if let Some(f) = face(p) {
                out.push(add_flipped(arena, f));
            }
        }
    }
}

/// `apply_bool_op`: whether a cell that the shapes go around so often belongs to the result.
fn apply_bool_op(op: BoolOpType, winding: &[i32]) -> bool {
    match op {
        BoolOpType::Intersect => winding.iter().all(|&w| w != 0),
        BoolOpType::Union => winding.iter().any(|&w| w != 0),
        BoolOpType::Difference => {
            winding.split_first().is_some_and(|(&first, rest)| first != 0 && rest.iter().all(|&w| w < 1))
        }
        BoolOpType::None => false,
    }
}

/// The face turned around, as a new one.
fn add_flipped(arena: &mut IMeshArena, f: usize) -> usize {
    let Some(face) = arena.face(f).cloned() else { return f };
    let Face { mut verts, mut edge_orig, mut is_intersect, orig, .. } = face;
    if let Some(rest) = verts.get_mut(1..) {
        rest.reverse();
    }
    edge_orig.reverse();
    is_intersect.reverse();
    arena.add_face(verts, orig, edge_orig, is_intersect)
}

/// Where on a triangle a place is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OnTri {
    Vert(usize),
    Edge(usize),
    Inside,
}

/// `closest_on_tri_to_point`: the squared distance of a point from a triangle, and where on it the
/// nearest place is (after Ericson, "Real-Time Collision Detection").
fn closest_on_tri_to_point(p: &Fraction3, a: &Fraction3, b: &Fraction3, c: &Fraction3) -> (Fraction, OnTri) {
    use Ordering::{Greater, Less};
    let distance_to = |q: &Fraction3| {
        let d = sub3(p, q);
        dot3(&d, &d)
    };
    let along = |from: &Fraction3, dir: &Fraction3, by: &Fraction| {
        let [x, y, z] = from;
        let [dx, dy, dz] = dir;
        [x + &(dx * by), y + &(dy * by), z + &(dz * by)]
    };
    let (ab, ac, ap) = (sub3(b, a), sub3(c, a), sub3(p, a));
    let (d1, d2) = (dot3(&ab, &ap), dot3(&ac, &ap));
    if d1.sign() != Greater && d2.sign() != Greater {
        return (distance_to(a), OnTri::Vert(0));
    }
    let bp = sub3(p, b);
    let (d3, d4) = (dot3(&ab, &bp), dot3(&ac, &bp));
    if d3.sign() != Less && d4 <= d3 {
        return (distance_to(b), OnTri::Vert(1));
    }
    let vc = &(&d1 * &d4) - &(&d3 * &d2);
    if vc.sign() != Greater && d1.sign() != Less && d3.sign() != Greater {
        let v = &d1 / &(&d1 - &d3);
        return (distance_to(&along(a, &ab, &v)), OnTri::Edge(0));
    }
    let cp = sub3(p, c);
    let (d5, d6) = (dot3(&ab, &cp), dot3(&ac, &cp));
    if d6.sign() != Less && d5 <= d6 {
        return (distance_to(c), OnTri::Vert(2));
    }
    let vb = &(&d5 * &d2) - &(&d1 * &d6);
    if vb.sign() != Greater && d2.sign() != Less && d6.sign() != Greater {
        let w = &d2 / &(&d2 - &d6);
        return (distance_to(&along(a, &ac, &w)), OnTri::Edge(2));
    }
    let va = &(&d3 * &d6) - &(&d5 * &d4);
    let (d43, d56) = (&d4 - &d3, &d5 - &d6);
    if va.sign() != Greater && d43.sign() != Less && d56.sign() != Less {
        let w = &d43 / &(&d43 + &d56);
        return (distance_to(&along(b, &sub3(c, b), &w)), OnTri::Edge(1));
    }
    let sum = &(&va + &vb) + &vc;
    let inside = along(&along(a, &ab, &(&vb / &sum)), &ac, &(&vc / &sum));
    (distance_to(&inside), OnTri::Inside)
}

/// The way for meshes that aren't closed: a triangle counts as inside another shape when most rays from
/// it leave that shape through its back.
struct Raycast<'a> {
    tm: &'a IMesh,
    tree: BVHTree<6>,
    op: BoolOpType,
    nshapes: usize,
    shape_fn: &'a (dyn Fn(i32) -> i32 + Sync),
}

impl<'a> Raycast<'a> {
    /// `raycast_tree`.
    fn new(
        tm: &'a IMesh,
        arena: &IMeshArena,
        op: BoolOpType,
        nshapes: usize,
        shape_fn: &'a (dyn Fn(i32) -> i32 + Sync),
    ) -> Self {
        let mut tree = BVHTree::new(tm.faces.len(), f32::EPSILON, 4);
        for t in 0..tm.faces.len() {
            tree.insert(t as i32, &tri_floats(tm, arena, t));
        }
        tree.balance();
        Raycast { tm, tree, op, nshapes, shape_fn }
    }

    fn shape(&self, arena: &IMeshArena, t: usize) -> i32 {
        let orig = self.tm.faces.get(t).and_then(|&f| arena.face(f)).map(|f| f.orig);
        orig.map_or(NO_INDEX, self.shape_fn)
    }

    /// `test_tri_inside_shapes`: for each shape the part of the rays that say triangle `t` is inside.
    fn inside(&self, arena: &IMeshArena, t: usize, shape: i32) -> Vec<f32> {
        const R1: f32 = 0.998_702_5;
        const RA: f32 = 0.049_935_126;
        const RB: f32 = 0.009_987_025_3;
        const RAYS: [[f32; 3]; 6] =
            [[R1, RA, RB], [-R1, -RA, -RB], [RB, R1, RA], [-RB, -R1, -RA], [RA, RB, R1], [-RA, -RB, -R1]];
        let [a, b, c] = tri_verts(self.tm, arena, t).map(|v| arena.vert(v).map_or([0.0; 3], |v| v.co));
        // From a little above its middle.
        let normal = normalized(normal_of(a, b, c));
        let middle = add(add(a.map(|x| x / 3.0), b.map(|x| x / 3.0)), c.map(|x| x / 3.0));
        let from = add(middle, normal.map(|n| 1e-5 * n)).map(|x| x as f32);
        let mut insides = vec![0; self.nshapes];
        for ray in RAYS {
            let mut parity = vec![0; self.nshapes];
            self.tree.ray_cast_all(from, ray, 0.0, f32::MAX, |hit, ray, _| {
                let Ok(hit) = usize::try_from(hit) else { return };
                let Some(parity) = usize::try_from(self.shape(arena, hit)).ok().and_then(|s| parity.get_mut(s)) else {
                    return;
                };
                let [fa, fb, fc] = tri_floats(self.tm, arena, hit);
                if isect_ray_tri_epsilon_v3(ray.origin, ray.direction, fa, fb, fc, f32::EPSILON).is_some() {
                    let verts = tri_verts(self.tm, arena, hit).map(|v| arena.vert(v).map_or([0.0; 3], |v| v.co));
                    *parity += orient3d_sign(verts, ray.origin.map(f64::from));
                }
            });
            for (inside, parity) in insides.iter_mut().zip(parity) {
                *inside += i32::from(parity > 0);
            }
        }
        let of = |(s, inside): (i32, i32)| if s == shape { 1.0 } else { inside as f32 / RAYS.len() as f32 };
        (0..).zip(insides).map(of).collect()
    }

    /// `raycast_test_remove`: `None` when triangles like `t` aren't in the result, else whether they are
    /// turned around in it.
    fn test(&self, arena: &IMeshArena, t: usize) -> Option<bool> {
        let shape = self.shape(arena, t);
        let own = usize::try_from(shape).ok().filter(|&s| s < self.nshapes)?;
        let sure = (self.op == BoolOpType::Difference && shape != 0) || self.op == BoolOpType::Intersect;
        let limit = if sure { 0.5 } else { 0.1 };
        let mut winding: Vec<i32> = self.inside(arena, t, shape).iter().map(|&i| i32::from(i >= limit)).collect();
        let mut with = |w: i32| {
            if let Some(own) = winding.get_mut(own) {
                *own = w;
            }
            apply_bool_op(self.op, &winding)
        };
        (with(0) != with(1)).then_some(self.op == BoolOpType::Difference && shape != 0)
    }

    fn add(&self, arena: &mut IMeshArena, out: &mut Vec<usize>, t: usize, flip: bool) {
        if let Some(&f) = self.tm.faces.get(t) {
            out.push(if flip { add_flipped(arena, f) } else { f });
        }
    }

    /// `raycast_tris_boolean`: triangle by triangle. (The original adds them in the order the threads
    /// come; here in their own. Triangles of no shape are left out.)
    fn tris(&self, arena: &mut IMeshArena) -> IMesh {
        let shared: &IMeshArena = arena;
        let keep = parallel_map(self.tm.faces.len(), 256, |t| self.test(shared, t));
        let mut out = Vec::with_capacity(keep.len());
        for (t, flip) in keep.into_iter().enumerate() {
            if let Some(flip) = flip {
                self.add(arena, &mut out, t, flip);
            }
        }
        IMesh::new(out)
    }

    /// `raycast_patches_boolean`: the triangle in the middle of each patch speaks for all.
    fn patches(&self, pinfo: &PatchesInfo, arena: &mut IMeshArena) -> IMesh {
        let mut out = Vec::with_capacity(self.tm.faces.len());
        for patch in &pinfo.patches {
            let middle = patch.tris.get(patch.tris.len() / 2);
            if let Some(flip) = middle.and_then(|&t| self.test(arena, t)) {
                patch.tris.iter().for_each(|&t| self.add(arena, &mut out, t, flip));
            }
        }
        IMesh::new(out)
    }
}

fn tri_floats(tm: &IMesh, arena: &IMeshArena, t: usize) -> [[f32; 3]; 3] {
    tri_verts(tm, arena, t).map(|v| arena.vert(v).map_or([0.0; 3], |v| v.co.map(|x| x as f32)))
}

fn add([ax, ay, az]: Double3, [bx, by, bz]: Double3) -> Double3 {
    [ax + bx, ay + by, az + bz]
}

fn sub([ax, ay, az]: Double3, [bx, by, bz]: Double3) -> Double3 {
    [ax - bx, ay - by, az - bz]
}

fn dot([ax, ay, az]: Double3, [bx, by, bz]: Double3) -> f64 {
    ax * bx + ay * by + az * bz
}

/// `math::normalize` of doubles.
fn normalized(a: Double3) -> Double3 {
    let len_sq = dot(a, a);
    if len_sq > 1.0e-35 {
        let len = len_sq.sqrt();
        a.map(|x| x / len)
    } else {
        [0.0; 3]
    }
}

/// The normal `Face::populate_plane` gives a triangle.
fn normal_of(a: Double3, b: Double3, c: Double3) -> Double3 {
    let ([ax, ay, az], [bx, by, bz]) = (sub(a, c), sub(b, c));
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

/// `orient3d` of doubles: 1, 0 or -1.
fn orient3d_sign([a, b, c]: [Double3; 3], d: Double3) -> i32 {
    let co = |[x, y, z]: Double3| robust::Coord3D { x, y, z };
    let det = robust::orient3d(co(a), co(b), co(c), co(d));
    i32::from(det > 0.0) - i32::from(det < 0.0)
}

/// `MergeEdge`.
#[derive(Clone, Copy, Debug)]
struct MergeEdge {
    len_squared: f64,
    v1: usize,
    left_face: Option<usize>,
    right_face: Option<usize>,
    orig: i32,
    /// Nothing needs it: it only came from cutting into triangles.
    dissolvable: bool,
    is_intersect: bool,
}

/// `MergeFace`.
#[derive(Clone, Debug)]
struct MergeFace {
    verts: Vec<usize>,
    /// Numbers of the state's edges.
    edges: Vec<usize>,
    merged: bool,
    orig: i32,
}

/// `FaceMergeState`: triangles of one face of the input on their way back to polygons.
#[derive(Default)]
struct FaceMergeState {
    faces: Vec<MergeFace>,
    edges: Vec<MergeEdge>,
    edge_map: FxHashMap<Edge, usize>,
}

impl FaceMergeState {
    /// `init_face_merge_state`: of the triangles that face the way of `norm`.
    fn new(tris: &[usize], arena: &IMeshArena, norm: Double3) -> Self {
        let mut s = Self::default();
        for face in tris.iter().filter_map(|&f| arena.face(f)) {
            let Some(verts) = face.verts.first_chunk::<3>().copied() else { continue };
            if !(dot(norm, face_normal(arena, verts)) > 0.0) {
                continue;
            }
            let f = s.faces.len();
            let mut edges = Vec::with_capacity(3);
            let of_sides = face.edge_orig.iter().zip(&face.is_intersect);
            for ([from, to], (&orig, &is_intersect)) in sides(verts).into_iter().zip(of_sides) {
                let e = edge(from, to);
                let i = *s.edge_map.entry(e).or_insert_with(|| {
                    let co = |v: usize| arena.vert(v).map_or([0.0; 3], |v| v.co);
                    let [v1, v2] = e;
                    let along = sub(co(v2), co(v1));
                    s.edges.push(MergeEdge {
                        len_squared: dot(along, along),
                        v1,
                        left_face: None,
                        right_face: None,
                        orig,
                        dissolvable: orig == NO_INDEX && !is_intersect,
                        is_intersect,
                    });
                    s.edges.len() - 1
                });
                edges.push(i);
                let Some(me) = s.edges.get_mut(i) else { continue };
                if me.dissolvable && orig != NO_INDEX {
                    me.dissolvable = false;
                    me.orig = orig;
                }
                if me.dissolvable && is_intersect {
                    me.dissolvable = false;
                    me.is_intersect = true;
                }
                let own = if me.v1 == from { &mut me.left_face } else { &mut me.right_face };
                if own.is_some() {
                    me.dissolvable = false;
                } else {
                    *own = Some(f);
                }
            }
            s.faces.push(MergeFace { verts: verts.to_vec(), edges, merged: false, orig: face.orig });
        }
        s
    }

    /// `dissolve_leaves_valid_bmesh`: whether the faces on the sides of an edge touch nowhere else.
    fn can_dissolve(&self, i: usize, left: usize, right: usize) -> bool {
        let (Some(a), Some(b)) = (self.faces.get(left), self.faces.get(right)) else { return false };
        let ends = |f: &MergeFace| {
            let at = f.edges.iter().position(|&e| e == i)?;
            Some([*f.verts.get(at)?, *f.verts.get((at + 1) % f.verts.len())?])
        };
        let Some(ends) = ends(a) else { return false };
        let meets_again = |e: &usize| *e != i && self.edges.get(*e).is_some_and(|e| e.right_face == Some(right));
        !a.edges.iter().any(meets_again) && !a.verts.iter().any(|v| !ends.contains(v) && b.verts.contains(v))
    }

    /// `splice_faces`: puts the right face of an edge into the left one.
    fn splice(&mut self, i: usize, left: usize, right: usize) {
        let (Some(a), Some(b)) = (self.faces.get(left), self.faces.get(right)) else { return };
        let at = |f: &MergeFace| f.edges.iter().position(|&e| e == i);
        let (Some(a_at), Some(b_at)) = (at(a), at(b)) else { return };
        // The right one's corners after the edge, around to it.
        let turned = |v: &[usize]| [v.get(b_at + 1..).unwrap_or(&[]), v.get(..b_at).unwrap_or(&[])].concat();
        let (b_verts, b_edges) = (turned(&b.verts), turned(&b.edges));
        let spliced =
            |v: &[usize], b: &[usize]| [v.get(..a_at).unwrap_or(&[]), b, v.get(a_at + 1..).unwrap_or(&[])].concat();
        let (verts, edges) = (spliced(&a.verts, &b_verts), spliced(&a.edges, &b_edges));
        for (v, e) in b_verts.iter().zip(&b_edges) {
            if let Some(me) = self.edges.get_mut(*e) {
                *(if me.v1 == *v { &mut me.left_face } else { &mut me.right_face }) = Some(left);
            }
        }
        if let Some(b) = self.faces.get_mut(right) {
            b.merged = true;
        }
        if let Some(a) = self.faces.get_mut(left) {
            (a.verts, a.edges) = (verts, edges);
        }
        if let Some(me) = self.edges.get_mut(i) {
            (me.left_face, me.right_face) = (None, None);
        }
    }

    /// `do_dissolve`: the longest edges first.
    fn dissolve(&mut self) {
        let of = |(i, e): (usize, &MergeEdge)| e.dissolvable.then_some((i, e.len_squared));
        let mut edges: Vec<(usize, f64)> = self.edges.iter().enumerate().filter_map(of).collect();
        edges.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));
        for (i, _) in edges {
            if let Some((left, right)) = self.edges.get(i).and_then(|e| e.left_face.zip(e.right_face))
                && self.can_dissolve(i, left, right)
            {
                self.splice(i, left, right);
            }
        }
    }
}

fn face_normal(arena: &IMeshArena, verts: [usize; 3]) -> Double3 {
    let [a, b, c] = verts.map(|v| arena.vert(v).map_or([0.0; 3], |v| v.co));
    normal_of(a, b, c)
}

/// `Face::cyclic_equal`: the same vertices in the same order, from any of them on.
fn cyclic_equal(a: &[usize], b: &[usize]) -> bool {
    a.len() == b.len() && (a.is_empty() || (0..b.len()).any(|i| a.iter().eq(b.iter().cycle().skip(i).take(b.len()))))
}

/// `merge_tris_for_face`: the polygons that triangles of one face of the input make.
fn merge_tris_for_face(tris: &[usize], in_mesh: &IMesh, arena: &mut IMeshArena) -> Vec<usize> {
    let normal = |arena: &IMeshArena, f: usize| {
        let verts = arena.face(f).and_then(|f| f.verts.first_chunk::<3>().copied());
        verts.map_or([0.0; 3], |v| face_normal(arena, v))
    };
    let &[first, ..] = tris else { return Vec::new() };
    if tris.len() == 1 {
        return vec![first];
    }
    let first_normal = normal(arena, first);
    // A quad that came out as it went in stays.
    if let &[t1, t2] = tris
        && dot(first_normal, normal(arena, t2)) > 0.0
        && let Some(quad) = uncut_quad(t1, t2, in_mesh, arena)
    {
        return vec![quad];
    }
    let mut out = Vec::new();
    for norm in [first_normal, first_normal.map(|x| -x)] {
        let mut state = FaceMergeState::new(tris, arena, norm);
        state.dissolve();
        for face in state.faces.iter().filter(|f| !f.merged) {
            let edges: Vec<&MergeEdge> = face.edges.iter().filter_map(|&e| state.edges.get(e)).collect();
            let edge_orig = edges.iter().map(|e| e.orig).collect();
            let is_intersect = edges.iter().map(|e| e.is_intersect).collect();
            out.push(arena.add_face(face.verts.clone(), face.orig, edge_orig, is_intersect));
        }
    }
    out
}

/// The quad of the input that two triangles are.
fn uncut_quad(t1: usize, t2: usize, in_mesh: &IMesh, arena: &IMeshArena) -> Option<usize> {
    let (tri1, tri2) = (arena.face(t1)?, arena.face(t2)?);
    let in_face = *in_mesh.faces.get(usize::try_from(tri1.orig).ok()?)?;
    let quad = &arena.face(in_face)?.verts;
    if quad.len() != 4 {
        return None;
    }
    let [a, b] = [tri1, tri2].map(|t| t.verts.first_chunk::<3>().copied());
    let (a, b) = (a?, b?);
    // `find_tris_common_edge`.
    let same = |[i, j]: [usize; 2]| sides(b).iter().position(|&[k, l]| i == l && j == k);
    let (i, j) = sides(a).into_iter().enumerate().find_map(|(i, side)| Some((i, same(side)?)))?;
    if tri1.edge_orig.get(i) != Some(&NO_INDEX) {
        return None;
    }
    let around = [*a.get((i + 1) % 3)?, *a.get((i + 2) % 3)?, *a.get(i)?, *b.get((j + 2) % 3)?];
    cyclic_equal(&around, quad).then_some(in_face)
}

/// `find_dissolve_verts` and `dissolve_verts`: takes out new vertices that only are a stop on a straight
/// edge.
fn dissolve_verts(mesh: &mut IMesh, arena: &mut IMeshArena) {
    let new = |v: usize| arena.vert(v).is_some_and(|v| v.orig == NO_INDEX);
    // The vertices beside each, as long as they are the same in all faces.
    let mut neighbors: FxHashMap<usize, Option<[usize; 2]>> = FxHashMap::default();
    for face in mesh.faces.iter().filter_map(|&f| arena.face(f)) {
        let n = face.verts.len();
        for (i, &v) in face.verts.iter().enumerate().filter(|&(_, &v)| new(v)) {
            let at = |i: usize| face.verts.get(i % n).copied().unwrap_or(v);
            let beside = [at(i + 1), at(i + n - 1)];
            let known = neighbors.entry(v).or_insert(Some(beside));
            let [n1, n2] = beside;
            if known.is_some_and(|k| k != beside && k != [n2, n1]) {
                *known = None;
            }
        }
    }
    let straight = |v: usize, [n1, n2]: [usize; 2]| {
        let [a, b, c] = [n1, v, n2].map(|v| arena.vert(v).map_or([0.0; 3], |v| v.co));
        // `approx_in_line`.
        (dot(normalized(sub(b, a)), normalized(sub(c, b))) - 1.0).abs() < 1e-4
    };
    let of = |(&v, beside): (&usize, &Option<[usize; 2]>)| beside.filter(|&b| straight(v, b)).map(|_| v);
    let dissolve: FxHashSet<usize> = neighbors.iter().filter_map(of).collect();
    if dissolve.is_empty() {
        return;
    }
    let mut faces: Vec<Option<usize>> = mesh.faces.iter().map(|&f| Some(f)).collect();
    for i in 0..faces.len() {
        let face = faces.get(i).copied().flatten().and_then(|f| arena.face(f));
        let erase: Vec<bool> = face.iter().flat_map(|f| &f.verts).map(|v| dissolve.contains(v)).collect();
        if erase.contains(&true) {
            IMesh::erase_face_positions(&mut faces, i, &erase, arena);
        }
    }
    *mesh = IMesh::new(faces.into_iter().flatten().collect());
}

/// `polymesh_from_trimesh_with_dissolve`: puts the triangles of each face of the input together again.
fn polymesh_from_trimesh(tris: &IMesh, in_mesh: &IMesh, arena: &mut IMeshArena) -> IMesh {
    let mut by_face: Vec<Vec<usize>> = vec![Vec::new(); in_mesh.faces.len()];
    for &f in &tris.faces {
        let orig = arena.face(f).and_then(|f| usize::try_from(f.orig).ok());
        if let Some(own) = orig.and_then(|orig| by_face.get_mut(orig)) {
            own.push(f);
        }
    }
    let mut out = IMesh::new(by_face.iter().flat_map(|tris| merge_tris_for_face(tris, in_mesh, arena)).collect());
    dissolve_verts(&mut out, arena);
    out
}

/// `boolean_trimesh`: of triangles. `shape_fn` says which of `nshapes` shapes a face (by its `orig`)
/// belongs to. With `use_self` shapes may cross themselves; with `hole_tolerant` every triangle is
/// judged by itself where the shapes aren't closed.
pub fn boolean_trimesh(
    tm_in: &IMesh,
    op: BoolOpType,
    nshapes: usize,
    shape_fn: &(dyn Fn(i32) -> i32 + Sync),
    use_self: bool,
    hole_tolerant: bool,
    arena: &mut IMeshArena,
) -> IMesh {
    if tm_in.faces.is_empty() {
        return tm_in.clone();
    }
    let tm = trimesh_nary_intersect(tm_in, nshapes as i32, shape_fn, use_self, arena);
    if tm.faces.is_empty() || op == BoolOpType::None {
        return tm;
    }
    let topo = TriMeshTopology::new(&tm, arena);
    if !topo.is_pwn() {
        let raycast = Raycast::new(&tm, arena, op, nshapes, shape_fn);
        return if hole_tolerant {
            raycast.tris(arena)
        } else {
            let pinfo = PatchesInfo::new(&topo);
            raycast.patches(&pinfo, arena)
        };
    }
    let pinfo = PatchesInfo::new(&topo);
    let mut b = Boolean { tm: &tm, topo: &topo, pinfo, cells: Vec::new() };
    b.find_cells(arena);
    b.finish_patch_cell_graph(arena);
    if !b.graph_is_ok() {
        return tm_in.clone();
    }
    let Some(ambient) = b.find_ambient_cell(None, arena) else { return tm.clone() };
    let shapes: Vec<i32> = tm.faces.iter().map(|&f| arena.face(f).map_or(NO_INDEX, |f| shape_fn(f.orig))).collect();
    b.propagate_windings(ambient, op, nshapes, |t| shapes.get(t).copied().unwrap_or(NO_INDEX));
    b.extract(arena)
}

/// `boolean_mesh`: of polygons, whose `orig` is their place in `mesh`.
pub fn boolean_mesh(
    mesh: &IMesh,
    op: BoolOpType,
    nshapes: usize,
    shape_fn: &(dyn Fn(i32) -> i32 + Sync),
    use_self: bool,
    hole_tolerant: bool,
    arena: &mut IMeshArena,
) -> IMesh {
    let tris = triangulate_polymesh(mesh, arena);
    let out = boolean_trimesh(&tris, op, nshapes, shape_fn, use_self, hole_tolerant, arena);
    polymesh_from_trimesh(&out, mesh, arena)
}

/// The polygons of one mesh, and where it is.
#[derive(Clone, Copy, Debug)]
pub struct Operand<'a> {
    pub positions: &'a [Float3],
    pub faces: OffsetIndices<'a>,
    pub corner_verts: &'a [i32],
    pub corner_edges: &'a [i32],
    pub edges_num: usize,
    /// Into the space of the result; `None` when it is there.
    pub transform: Option<Float4x4>,
}

/// The polygons of a result. Faces and edges they come from are counted through all operands.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Polygons {
    pub positions: Vec<Float3>,
    /// The vertex each was, or -1 for new ones. Blender 5.3.1 counts it in the vertex's own operand, but then
    /// takes it for one counted through all of them, so that vertices of later operands get the
    /// attributes of others. Files have to look the same, so whoever carries attributes over does
    /// that as well.
    pub vert_orig: Vec<i32>,
    pub face_offsets: Vec<i32>,
    /// The face each is a part of.
    pub face_orig: Vec<i32>,
    pub corner_verts: Vec<i32>,
    /// The edge that each corner's edge is a part of, or -1.
    pub corner_edge_orig: Vec<i32>,
    /// Whether two faces cross at a corner's edge.
    pub corner_is_intersect: Vec<bool>,
}

/// `clean_transform`: a quarter turn has tiny numbers where zeros should be, which makes faces cross that
/// should lie in one plane.
fn clean_transform(mat: &Float4x4) -> Float4x4 {
    const FUZZ: f32 = 1e-6;
    let clean = |f: f32| [0.0, 1.0, -1.0].into_iter().find(|to| (f - to).abs() <= FUZZ).unwrap_or(f);
    Float4x4(mat.0.map(|col| col.map(clean)))
}

/// `mesh_boolean_mesh_arr` of `geometry/intern/mesh_boolean.cc`: the first operand with the others.
#[must_use]
pub fn boolean_polygons(operands: &[Operand<'_>], op: BoolOpType, use_self: bool, hole_tolerant: bool) -> Polygons {
    // `meshes_to_imesh`.
    let mut arena = IMeshArena::new();
    let (mut faces, mut shape_ends) = (Vec::new(), Vec::new());
    let mut edge_start = 0;
    let mut first_negative = None;
    for operand in operands {
        let transform = clean_transform(&operand.transform.unwrap_or(Float4x4::IDENTITY));
        // Faces of a mirrored mesh are turned around, unless the first one is mirrored as well.
        let negative = transform.is_negative();
        let flip = negative != *first_negative.get_or_insert(negative);
        let places = parallel_map(operand.positions.len(), 512, |i| {
            let co = operand.positions.get(i).copied().unwrap_or_default();
            let mut co = co.map(|x| if x.is_finite() { x } else { 0.0 });
            if !transform.is_identity() {
                co = transform.transform_point(co);
            }
            Place::from(co.map(f64::from))
        });
        let verts: Vec<usize> = (0..).zip(&places).map(|(i, place)| arena.add_or_find_place(place, i)).collect();
        for corners in operand.faces.iter() {
            let own = |from: &[i32]| from.get(corners.clone()).unwrap_or(&[]).to_vec();
            let vert = |&v: &i32| usize::try_from(v).ok().and_then(|v| verts.get(v)).copied();
            let mut face: Vec<usize> = own(operand.corner_verts).iter().filter_map(vert).collect();
            let mut edge_orig: Vec<i32> = own(operand.corner_edges).iter().map(|e| edge_start + e).collect();
            if flip {
                face.reverse();
                edge_orig.reverse();
                edge_orig.rotate_left(1.min(corners.len()));
            }
            faces.push(arena.add_face(face, faces.len() as i32, edge_orig, vec![false; corners.len()]));
        }
        shape_ends.push(faces.len() as i32);
        edge_start += operand.edges_num as i32;
    }
    let shape = |f: i32| shape_ends.iter().position(|&end| f < end).map_or(NO_INDEX, |i| i as i32);
    let shapes = shape_ends.len();
    let mut out = boolean_mesh(&IMesh::new(faces), op, shapes, &shape, use_self, hole_tolerant, &mut arena);

    // `imesh_to_mesh`.
    out.populate_vert(&arena);
    let mut polygons = Polygons { face_offsets: vec![0], ..Polygons::default() };
    for vert in out.verts().iter().filter_map(|&v| arena.vert(v)) {
        polygons.positions.push(vert.co.map(|x| x as f32));
        polygons.vert_orig.push(vert.orig);
    }
    for face in out.faces.iter().filter_map(|&f| arena.face(f)) {
        polygons.face_orig.push(face.orig);
        polygons.corner_verts.extend(face.verts.iter().filter_map(|&v| out.lookup_vert(v)).map(|v| v as i32));
        polygons.corner_edge_orig.extend(&face.edge_orig);
        polygons.corner_is_intersect.extend(&face.is_intersect);
        polygons.face_offsets.push(polygons.corner_verts.len() as i32);
    }
    polygons
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh_intersect::tests::build;

    // The shapes of the original's own tests, `|` between the lines.
    const TETS: &str = "8 8|0 0 0|2 0 0|1 2 0|1 1 2|0 0 1|2 0 1|1 2 1|1 1 3|0 2 1|0 1 3|1 2 3|2 0 3|4 6 5|4 5 7|5 6 7|\
        6 4 7";
    const TETS_2: &str = "8 8|0 1 -1|7/8 -1/2 -1|-7/8 -1/2 -1|0 0 1|0 1 0|7/8 -1/2 0|-7/8 -1/2 0|0 0 2|0 3 1|0 1 2|1 3 2|\
        2 3 0|4 7 5|4 5 6|5 7 6|6 7 4";
    const CUBE_TET: &str = "12 16|-1 -1 -1|-1 -1 1|-1 1 -1|-1 1 1|1 -1 -1|1 -1 1|1 1 -1|1 1 1|0 1/2 1/2|1/2 -1/4 1/2|\
        -1/2 -1/4 1/2|0 0 3/2|0 1 3|0 3 2|2 3 7|2 7 6|6 7 5|6 5 4|4 5 1|4 1 0|2 6 4|2 4 0|7 3 1|7 1 5|\
        8 11 9|8 9 10|9 11 10|10 11 8";
    const TETS_COPLANAR: &str = "8 8|0 1 0|7/8 -1/2 0|-7/8 -1/2 0|0 0 1|0 1 0|7/8 -1/2 0|-7/8 -1/2 0|0 0 -1|0 3 1|0 1 2|1 3 2|2 3 0|\
        4 5 7|4 6 5|5 6 7|6 4 7";
    const TET_INSIDE: &str = "8 8|0 0 0|2 0 0|1 2 0|1 1 2|-1 -3/4 -1/2|3 -3/4 -1/2|1 13/4 -1/2|1 5/4 7/2|0 2 1|0 1 3|1 2 3|2 0 3|\
        4 6 5|4 5 7|5 6 7|6 4 7";
    const TET_BESIDE: &str = "8 8|0 0 0|2 0 0|1 2 0|1 1 2|3 0 0|5 0 0|4 2 0|4 1 2|0 2 1|0 1 3|1 2 3|2 0 3|4 6 5|4 5 7|5 6 7|\
        6 4 7";
    const DEGENERATE: &str = "10 10|0 0 0|2 0 0|1 2 0|1 1 2|0 0 1|2 0 1|1 2 1|1 1 3|0 0 0|1 0 0|0 2 1|0 8 1|0 1 3|1 2 3|2 0 3|\
        4 6 5|4 5 7|5 6 7|6 4 7|0 1 9";
    const CUBES: &str = "16 12|-1 -1 -1|-1 -1 1|-1 1 -1|-1 1 1|1 -1 -1|1 -1 1|1 1 -1|1 1 1|1/2 1/2 1/2|1/2 1/2 5/2|\
        1/2 5/2 1/2|1/2 5/2 5/2|5/2 1/2 1/2|5/2 1/2 5/2|5/2 5/2 1/2|5/2 5/2 5/2|0 1 3 2|6 2 3 7|4 6 7 5|\
        0 4 5 1|0 2 6 4|3 1 5 7|8 9 11 10|14 10 11 15|12 14 15 13|8 12 13 9|8 10 14 12|11 9 13 15";
    const CUBE_CONE: &str = "14 12|-1 -1 -1|-1 -1 1|-1 1 -1|-1 1 1|1 -1 -1|1 -1 1|1 1 -1|1 1 1|0 1/2 3/4|119/250 31/200 3/4|\
        147/500 -81/200 3/4|0 0 7/4|-147/500 -81/200 3/4|-119/250 31/200 3/4|0 1 3 2|2 3 7 6|6 7 5 4|\
        4 5 1 0|2 6 4 0|7 3 1 5|8 11 9|9 11 10|10 11 12|12 11 13|13 11 8|8 9 10 12 13";
    const CUBES_COPLANAR: &str = "16 12|-1 -1 -1|-1 -1 1|-1 1 -1|-1 1 1|1 -1 -1|1 -1 1|1 1 -1|1 1 1|-1/2 -1/2 1|-1/2 -1/2 2|\
        -1/2 1/2 1|-1/2 1/2 2|1/2 -1/2 1|1/2 -1/2 2|1/2 1/2 1|1/2 1/2 2|0 1 3 2|2 3 7 6|6 7 5 4|4 5 1 0|\
        2 6 4 0|7 3 1 5|8 9 11 10|10 11 15 14|14 15 13 12|12 13 9 8|10 14 12 8|15 11 9 13";
    const CUBES_STEP: &str = "16 12|0 -1 0|0 -1 2|0 1 0|0 1 2|2 -1 0|2 -1 2|2 1 0|2 1 2|-1 -1 -1|-1 -1 1|-1 1 -1|-1 1 1|1 -1 -1|\
        1 -1 1|1 1 -1|1 1 1|0 1 3 2|2 3 7 6|6 7 5 4|4 5 1 0|2 6 4 0|7 3 1 5|8 9 11 10|10 11 15 14|\
        14 15 13 12|12 13 9 8|10 14 12 8|15 11 9 13";
    const CUBE_CYLINDER: &str = "16 12|0 1 -1|0 1 1|1 0 -1|1 0 1|0 -1 -1|0 -1 1|-1 0 -1|-1 0 1|-1 -1 -1|-1 -1 1|-1 1 -1|-1 1 1|\
        1 -1 -1|1 -1 1|1 1 -1|1 1 1|0 1 3 2|2 3 5 4|3 1 7 5|4 5 7 6|6 7 1 0|0 2 4 6|8 9 11 10|10 11 15 14|\
        14 15 13 12|12 13 9 8|10 14 12 8|15 11 9 13";
    const CUBE_SUBDIVIDED: &str = "26 22|2 1/3 2|2 -1/3 2|2 -1/3 0|2 1/3 0|0 -1/3 2|0 1/3 2|0 1/3 0|0 -1/3 0|1 1/3 2|1 -1/3 2|1 1/3 0|\
        1 -1/3 0|0 -1/3 1|0 1/3 1|2 1/3 1|2 -1/3 1|1 1/3 1|1 -1/3 1|-1 -1 -1|-1 -1 1|-1 1 -1|-1 1 1|\
        1 -1 -1|1 -1 1|1 1 -1|1 1 1|17 9 4 12|13 6 7 12|15 2 3 14|11 7 6 10|16 13 5 8|9 1 0 8|4 9 8 5|\
        14 16 8 0|2 11 10 3|15 1 9 17|2 15 17 11|3 10 16 14|10 6 13 16|1 15 14 0|5 13 12 4|11 17 12 7|\
        19 21 20 18|21 25 24 20|25 23 22 24|23 19 18 22|18 20 24 22|23 25 21 19";
    const CUBE_PLANE: &str = "12 7|-2 -2 0|2 -2 0|-2 2 0|2 2 0|-1 -1 -1|-1 -1 1|-1 1 -1|-1 1 1|1 -1 -1|1 -1 1|1 1 -1|1 1 1|\
        0 1 3 2|4 5 7 6|6 7 11 10|10 11 9 8|8 9 5 4|6 10 8 4|11 7 5 9";

    /// Vertices and faces of a result; with `polygons` that of `boolean_mesh`. One shape may cross itself.
    fn run(spec: &str, polygons: bool, op: BoolOpType, shapes: usize, shape_fn: fn(i32) -> i32) -> (usize, usize) {
        let (mesh, mut arena) = build(&spec.replace('|', "\n"));
        let boolean = if polygons { boolean_mesh } else { boolean_trimesh };
        let mut out = boolean(&mesh, op, shapes, &shape_fn, shapes == 1, false, &mut arena);
        out.populate_vert(&arena);
        (out.verts().len(), out.faces.len())
    }

    #[test]
    fn triangles_give_the_originals_counts() {
        use BoolOpType::{Difference, Intersect, None, Union};
        let one = |_| 0;
        let first_four = |t| i32::from(t >= 4);
        for (name, spec, op, shapes, shape_fn, want) in [
            ("cut", TETS, None, 1, one as fn(i32) -> i32, (11, 20)),
            ("joined", TETS, Union, 1, one, (10, 16)),
            ("joined as two", TETS, Union, 2, first_four, (10, 16)),
            ("in both", TETS, Intersect, 2, first_four, (4, 4)),
            ("without the second", TETS, Difference, 2, first_four, (6, 8)),
            ("without the first", TETS, Difference, 2, |t| i32::from(t < 4), (8, 12)),
            ("others joined", TETS_2, Union, 1, one, (10, 16)),
            ("with a cube", CUBE_TET, Union, 1, one, (14, 24)),
            ("foot to foot", TETS_COPLANAR, Union, 1, one, (5, 6)),
            ("one in the other", TET_INSIDE, Union, 1, one, (4, 4)),
            ("beside each other", TET_BESIDE, Union, 1, one, (8, 8)),
            ("with flat triangles", DEGENERATE, Intersect, 2, |t| i32::from(t >= 5), (4, 4)),
        ] {
            assert_eq!(run(spec, false, op, shapes, shape_fn), want, "{name}");
        }
        let mut arena = IMeshArena::new();
        let empty = boolean_trimesh(&IMesh::new(Vec::new()), None, 1, &one, true, false, &mut arena);
        assert!(empty.faces.is_empty());
    }

    #[test]
    fn polygons_give_the_originals_counts() {
        use BoolOpType::{Difference, None, Union};
        let one = |_| 0;
        let first_six = |t| i32::from(t >= 6);
        for (name, spec, op, shapes, shape_fn, want) in [
            ("tetrahedra cut", TETS, None, 1, one as fn(i32) -> i32, (11, 13)),
            ("tetrahedra cut as two", TETS, None, 2, |t| i32::from(t >= 4), (11, 13)),
            ("cubes joined", CUBES, Union, 1, one, (20, 12)),
            ("cubes cut", CUBES, None, 2, first_six, (22, 18)),
            ("a cube and a cone", CUBE_CONE, Union, 1, one, (14, 12)),
            ("a cube on a cube", CUBES_COPLANAR, Union, 2, first_six, (16, 12)),
            ("tetrahedra foot to foot", TETS_COPLANAR, Difference, 2, |t| i32::from(t >= 4), (4, 4)),
            ("a step", CUBES_STEP, Difference, 2, first_six, (12, 8)),
            ("a hole", CUBE_CYLINDER, Difference, 2, |t| i32::from(t < 6), (16, 20)),
            ("a hole through the edges", CUBE_SUBDIVIDED, Difference, 2, |t| i32::from(t < 16), (16, 10)),
            ("a plane through a cube", CUBE_PLANE, Difference, 2, |t| i32::from(t < 1), (8, 6)),
        ] {
            assert_eq!(run(spec, true, op, shapes, shape_fn), want, "{name}");
        }
    }

    #[test]
    fn nearest_places_on_triangles() {
        let at = |x: i32, y: i32, z: i32| [x, y, z].map(Fraction::from);
        let (a, b, c) = (at(0, 0, 0), at(4, 0, 0), at(0, 4, 0));
        for (p, d2, on) in [
            (at(-1, -1, 1), 3, OnTri::Vert(0)),
            (at(6, -1, 0), 5, OnTri::Vert(1)),
            (at(-1, 7, 0), 10, OnTri::Vert(2)),
            (at(2, -3, 0), 9, OnTri::Edge(0)),
            (at(4, 4, 1), 9, OnTri::Edge(1)),
            (at(-2, 1, 0), 4, OnTri::Edge(2)),
            (at(1, 1, 5), 25, OnTri::Inside),
        ] {
            assert_eq!(closest_on_tri_to_point(&p, &a, &b, &c), (Fraction::from(d2), on));
        }
    }
}
