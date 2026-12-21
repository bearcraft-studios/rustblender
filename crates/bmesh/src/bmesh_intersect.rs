// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_intersect.cc (v5.3.1), with the settings of the original's build
// (`USE_SPLICE`, `USE_NET`, `USE_SEPARATE`, `USE_DISSOLVE`, `USE_NET_ISLAND_CONNECT`, `USE_BVH` and the watertight ray
// test of `USE_KDOPBVH_WATERTIGHT`); the debug prints (`USE_DUMP`) and `USE_PARANOID` asserts are left out.
//
// The original keeps a few tables in `GHash`es whose iteration order decides in which order edges are split and
// faces cut, and so the order of the elements that come out. [`GHash`] below has the original's buckets. The
// pointer-keyed one (`edge_verts`) hashes addresses, which no run of Blender repeats: here an edge's address is
// modelled from its place in the arena (`edge_address`), so the order is fixed but is one of those Blender may
// choose.

//! Cutting a mesh along its own intersections, and with it the boolean operations of the Boolean modifier's
//! Float solver: which pieces of each side lie inside the other.

use crate::bmesh_class::{
    BM_EDGE, BM_ELEM_SELECT_UV, BM_ELEM_TAG, BM_FACE, BM_VERT, BMesh, EdgeId, ElemId, FLAG_WALK, FLAG_WALK_ALT, FaceId,
    LoopId, VertId,
};
use crate::bmesh_core::NOP;
use crate::sort::std_sort;
use blenlib::kdopbvh::{BVHTree, BVHTreeRayHit};
use blenlib::math_geom::{
    IsectRayPrecalc, isect_point_tri_v3, isect_ray_tri_watertight_v3, line_point_factor_v3, normal_tri_v3,
};
use blenlib::math_vector::{dot_v3, interp_v3, len_squared_v3v3, normalize_v3, sub_v3};
use std::collections::{HashMap, HashSet};

type Float3 = [f32; 3];

/// `BMESH_ISECT_BOOLEAN_NONE`.
pub const BMESH_ISECT_BOOLEAN_NONE: i32 = -1;
/// `BMESH_ISECT_BOOLEAN_ISECT`, aligned with `BooleanModifierOp`.
pub const BMESH_ISECT_BOOLEAN_ISECT: i32 = 0;
/// `BMESH_ISECT_BOOLEAN_UNION`.
pub const BMESH_ISECT_BOOLEAN_UNION: i32 = 1;
/// `BMESH_ISECT_BOOLEAN_DIFFERENCE`.
pub const BMESH_ISECT_BOOLEAN_DIFFERENCE: i32 = 2;

/// `BM_FACE_TAG` of `MOD_boolean.cc`: has no meaning for faces, so it tells which face is which.
pub const BM_FACE_TAG: u8 = BM_ELEM_SELECT_UV;

// `ISectType`.
const IX_NONE: i32 = -1;
const IX_EDGE_TRI_EDGE0: i32 = 0;
const IX_EDGE_TRI_EDGE2: i32 = 2;
const IX_EDGE_TRI: i32 = 3;
const IX_TOT: usize = 4;

/// `VERT_VISIT_A`, `VERT_VISIT_B`.
const VERT_VISIT_A: u8 = FLAG_WALK;
const VERT_VISIT_B: u8 = FLAG_WALK_ALT;

// ------------------------------------------------------------------------------------------------------------
// `GHash`

/// The sizes of `BLI_ghash.cc`'s `hashsizes`: the next prime after `2^n`.
const HASHSIZES: [usize; 27] = [
    5,
    11,
    17,
    37,
    67,
    131,
    257,
    521,
    1031,
    2053,
    4099,
    8209,
    16411,
    32771,
    65537,
    131_101,
    262_147,
    524_309,
    1_048_583,
    2_097_169,
    4_194_319,
    8_388_617,
    16_777_259,
    33_554_467,
    67_108_879,
    134_217_757,
    268_435_459,
];

struct GHashEntry<K, V> {
    key: K,
    val: V,
    next: Option<usize>,
}

/// `GHash` with modulo buckets: entries are put at the head of their bucket, and a walk goes bucket by bucket.
/// Only what `BM_mesh_intersect` needs of it (`BLI_ghash_ensure_p` and the iterator).
struct GHash<K: Copy + PartialEq, V> {
    hash: fn(K) -> u32,
    buckets: Vec<Option<usize>>,
    entries: Vec<GHashEntry<K, V>>,
    cursize: usize,
    limit_grow: usize,
}

impl<K: Copy + PartialEq, V> GHash<K, V> {
    /// `BLI_ghash_new` without a reserve.
    fn new(hash: fn(K) -> u32) -> Self {
        Self {
            hash,
            buckets: vec![None; HASHSIZES[0]],
            entries: Vec::new(),
            cursize: 0,
            limit_grow: HASHSIZES[0] * 3 / 4,
        }
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    /// `ghash_bucket_index`.
    fn bucket_of(&self, key: K) -> usize {
        (self.hash)(key) as usize % self.buckets.len()
    }

    /// `ghash_lookup_entry_ex`: the index of the entry of `key`.
    fn find(&self, key: K) -> Option<usize> {
        let mut at = self.buckets.get(self.bucket_of(key)).copied().flatten();
        while let Some(i) = at {
            let e = self.entries.get(i)?;
            if e.key == key {
                return Some(i);
            }
            at = e.next;
        }
        None
    }

    /// `BLI_ghash_ensure_p`: the entry of `key`, made with `make` if there was none, and whether there was one.
    fn ensure(&mut self, key: K, make: impl FnOnce() -> V) -> (usize, bool) {
        if let Some(i) = self.find(key) {
            return (i, true);
        }
        let b = self.bucket_of(key);
        let i = self.entries.len();
        let next = self.buckets.get(b).copied().flatten();
        self.entries.push(GHashEntry { key, val: make(), next });
        if let Some(head) = self.buckets.get_mut(b) {
            *head = Some(i);
        }
        self.expand();
        (i, false)
    }

    /// `ghash_buckets_expand`, after one more entry.
    fn expand(&mut self) {
        let nentries = self.entries.len();
        if nentries < self.limit_grow {
            return;
        }
        let mut new_nbuckets = self.buckets.len();
        while nentries > self.limit_grow && self.cursize < HASHSIZES.len() - 1 {
            self.cursize += 1;
            new_nbuckets = HASHSIZES.get(self.cursize).copied().unwrap_or(new_nbuckets);
            self.limit_grow = new_nbuckets * 3 / 4;
        }
        if new_nbuckets == self.buckets.len() {
            return;
        }
        self.limit_grow = new_nbuckets * 3 / 4;
        // `ghash_buckets_resize`: the entries of each old bucket in turn, each put at the head of its new one.
        let old = std::mem::replace(&mut self.buckets, vec![None; new_nbuckets]);
        for head in old {
            let mut at = head;
            while let Some(i) = at {
                let Some(e) = self.entries.get(i) else { break };
                let (key, next) = (e.key, e.next);
                let b = self.bucket_of(key);
                let new_next = self.buckets.get(b).copied().flatten();
                if let Some(e) = self.entries.get_mut(i) {
                    e.next = new_next;
                }
                if let Some(slot) = self.buckets.get_mut(b) {
                    *slot = Some(i);
                }
                at = next;
            }
        }
    }

    /// The entries in the order of `GHASH_ITER`.
    fn order(&self) -> Vec<usize> {
        let mut out = Vec::with_capacity(self.entries.len());
        for head in &self.buckets {
            let mut at = *head;
            while let Some(i) = at {
                out.push(i);
                at = self.entries.get(i).and_then(|e| e.next);
            }
        }
        out
    }
}

/// `BLI_ghashutil_ptrhash`.
fn ptrhash(y: u64) -> u32 {
    ((y >> 4) as u32) | ((y as u32) << 28)
}

/// `BLI_ghashutil_inthash_p`.
fn inthash_p(key: i32) -> u32 {
    let mut key = i64::from(key) as u64;
    key = key.wrapping_add(!(key << 16));
    key ^= key >> 5;
    key = key.wrapping_add(key << 3);
    key ^= key >> 13;
    key = key.wrapping_add(!(key << 9));
    key ^= key >> 17;
    (key & 0xffff_ffff) as u32
}

/// Where the edge would be in memory: its place in an arena of `BMEdge`s (72 bytes each) that starts at an address
/// of the kind `malloc` gives.
fn edge_address(e: EdgeId) -> u64 {
    0x0000_0201_9c3a_6010 + e.slot() as u64 * 72
}

fn edge_hash(e: EdgeId) -> u32 {
    ptrhash(edge_address(e))
}

/// `LinkBase`: the list of a key, in the order of the `LinkNode`s (newest first, as they are prepended).
type LinkBase<T> = Vec<T>;

/// `ghash_insert_link`: whether it was added (`use_test` leaves a value out that is in the list already).
fn ghash_insert_link<K: Copy + PartialEq, T: PartialEq>(
    gh: &mut GHash<K, LinkBase<T>>,
    key: K,
    val: T,
    use_test: bool,
) -> bool {
    let (i, found) = gh.ensure(key, Vec::new);
    let Some(entry) = gh.entries.get_mut(i) else { return false };
    if found && use_test && entry.val.contains(&val) {
        return false;
    }
    entry.val.insert(0, val);
    true
}

// ------------------------------------------------------------------------------------------------------------
// Geometry that `blenlib` doesn't have yet

/// `mid_v3_v3v3v3`.
fn mid_v3_v3v3v3(a: Float3, b: Float3, c: Float3) -> Float3 {
    [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0]
}

/// `tri_v3_scale`: the triangle shrunk towards its middle.
fn tri_v3_scale(v: &mut [Float3; 3], t: f32) {
    let p = mid_v3_v3v3v3(v[0], v[1], v[2]);
    for c in v.iter_mut() {
        *c = interp_v3(p, *c, t);
    }
}

fn cross(a: Float3, b: Float3) -> Float3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn add(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn mul_fl(a: Float3, f: f32) -> Float3 {
    [a[0] * f, a[1] * f, a[2] * f]
}

/// `project_v3_v3v3`.
fn project_v3_v3v3(p: Float3, n: Float3) -> Float3 {
    let mul = dot_v3(p, n) / dot_v3(n, n);
    mul_fl(n, mul)
}

/// `isect_line_line_epsilon_v3` (blenlib's `isect_line_line_v3` with another epsilon, which also tells whether there
/// are one or two nearest points): 0 for no intersection, 1 for one point (both results are it), 2 for two nearest
/// points. Until blenlib has it.
fn isect_line_line_epsilon_v3(v1: Float3, v2: Float3, v3: Float3, v4: Float3, epsilon: f32) -> (i32, Float3, Float3) {
    let c = sub_v3(v3, v1);
    let a = sub_v3(v2, v1);
    let b = sub_v3(v4, v3);
    let ab = cross(a, b);
    let d = dot_v3(c, ab);
    let div = dot_v3(ab, ab);
    // Important not to use an epsilon here, see #45919: a zero length line.
    if div == 0.0 {
        return (0, [0.0; 3], [0.0; 3]);
    }
    // The two lines are coplanar.
    if d.abs() <= epsilon {
        let cb = cross(c, b);
        let a = mul_fl(a, dot_v3(cb, ab) / div);
        let r1 = add(v1, a);
        return (1, r1, r1);
    }
    // Offset between both planes where the lines lie.
    let n = cross(a, b);
    let t = project_v3_v3v3(sub_v3(v1, v3), n);
    // For the first line, offset the second line until it is coplanar.
    let v3t = add(v3, t);
    let v4t = add(v4, t);
    let c = sub_v3(v3t, v1);
    let a = sub_v3(v2, v1);
    let b = sub_v3(v4t, v3t);
    let ab = cross(a, b);
    let cb = cross(c, b);
    let a = mul_fl(a, dot_v3(cb, ab) / dot_v3(ab, ab));
    let r1 = add(v1, a);
    // For the second line, just subtract the offset from the first intersection point.
    (2, r1, sub_v3(r1, t))
}

/// `isect_line_segment_tri_epsilon_v3`: the factor along the segment where it meets the triangle widened by
/// `epsilon`. Until blenlib has it.
#[allow(clippy::manual_range_contains)]
fn isect_line_segment_tri_epsilon_v3(
    p1: Float3,
    p2: Float3,
    v0: Float3,
    v1: Float3,
    v2: Float3,
    epsilon: f32,
) -> Option<f32> {
    let e1 = sub_v3(v1, v0);
    let e2 = sub_v3(v2, v0);
    let d = sub_v3(p2, p1);
    let p = cross(d, e2);
    let a = dot_v3(e1, p);
    if a == 0.0 {
        return None;
    }
    let f = 1.0 / a;
    let s = sub_v3(p1, v0);
    let u = f * dot_v3(s, p);
    if u < -epsilon || u > 1.0 + epsilon {
        return None;
    }
    let q = cross(s, e1);
    let v = f * dot_v3(d, q);
    if v < -epsilon || (u + v) > 1.0 + epsilon {
        return None;
    }
    let lambda = f * dot_v3(e2, q);
    if lambda < 0.0 || lambda > 1.0 {
        return None;
    }
    Some(lambda)
}

// ------------------------------------------------------------------------------------------------------------

/// `ISectEpsilon`.
struct ISectEpsilon {
    eps: f32,
    eps2x: f32,
    eps_margin: f32,
    eps2x_sq: f32,
    eps_margin_sq: f32,
}

/// `ISectState`. The lists of `edge_verts` and `face_edges` are in the order of the original's linked lists.
struct ISectState {
    /// `edgetri_cache`: only looked up, so its order doesn't matter.
    edgetri_cache: HashMap<[i32; 4], VertId>,
    /// `edge_verts`: the vertices to put into each edge.
    edge_verts: GHash<EdgeId, LinkBase<VertId>>,
    /// `face_edges`: the edges to cut each original face along, by the face's index.
    face_edges: GHash<i32, LinkBase<EdgeId>>,
    wire_edges: HashSet<EdgeId>,
    /// `vert_dissolve`, newest first.
    vert_dissolve: Vec<VertId>,
    epsilon: ISectEpsilon,
}

impl ISectState {
    /// `edge_verts_add`.
    fn edge_verts_add(&mut self, e: EdgeId, v: VertId, use_test: bool) {
        ghash_insert_link(&mut self.edge_verts, e, v, use_test);
    }

    /// `face_edges_add`.
    fn face_edges_add(&mut self, f_index: i32, e: EdgeId, use_test: bool) {
        ghash_insert_link(&mut self.face_edges, f_index, e, use_test);
    }
}

/// `intersect_line_tri`: where the segment meets the triangle, and at which of its edges or inside it.
fn intersect_line_tri(p0: Float3, p1: Float3, t_cos: [Float3; 3], t_nor: Float3, e: &ISectEpsilon) -> (i32, Float3) {
    let p_dir = normalize_v3(sub_v3(p0, p1)).0;
    for (i_t0, (c0, c1)) in (0_i32..).zip(tri_edges(t_cos)) {
        let te_dir = normalize_v3(sub_v3(c0, c1)).0;
        if dot_v3(p_dir, te_dir).abs() >= 1.0 - e.eps {
            // Co-linear.
            continue;
        }
        let (ix_pair_type, ix0, mut ix1) = isect_line_line_epsilon_v3(p0, p1, c0, c1, 0.0);
        if ix_pair_type == 0 {
            continue;
        }
        if ix_pair_type == 1 {
            ix1 = ix0;
        }
        if ix_pair_type == 1 || len_squared_v3v3(ix0, ix1) <= e.eps_margin_sq {
            let fac = line_point_factor_v3(ix1, c0, c1);
            if fac >= e.eps_margin && fac <= 1.0 - e.eps_margin {
                let fac = line_point_factor_v3(ix0, p0, p1);
                if fac >= e.eps_margin && fac <= 1.0 - e.eps_margin {
                    return (IX_EDGE_TRI_EDGE0 + i_t0, ix0);
                }
            }
        }
    }
    let [t0, t1, t2] = t_cos;
    // Check the ray isn't planar with the triangle.
    if dot_v3(p_dir, t_nor).abs() >= e.eps
        && let Some(fac) = isect_line_segment_tri_epsilon_v3(p0, p1, t0, t1, t2, 0.0)
        && fac >= e.eps_margin
        && fac <= 1.0 - e.eps_margin
    {
        let ix = interp_v3(p0, p1, fac);
        let least = len_squared_v3v3(t0, ix).min(len_squared_v3v3(t1, ix)).min(len_squared_v3v3(t2, ix));
        if least >= e.eps_margin_sq {
            return (IX_EDGE_TRI, ix);
        }
    }
    (IX_NONE, [0.0; 3])
}

/// The three edges of a triangle, as pairs of its corners: 0-1, 1-2, 2-0.
fn tri_edges<T: Copy>(t: [T; 3]) -> [(T, T); 3] {
    let [a, b, c] = t;
    [(a, b), (b, c), (c, a)]
}

/// A triangle's vertices with their positions.
fn tri_points(v: [VertId; 3], co: [Float3; 3]) -> [(VertId, Float3); 3] {
    let ([v0, v1, v2], [c0, c1, c2]) = (v, co);
    [(v0, c0), (v1, c1), (v2, c2)]
}

/// `bm_isect_edge_tri`'s `KEY_EDGE_TRI_ORDER`: the triangle's two vertices in order, then the pairs in order.
fn key_edge_tri_order(k: &mut [i32; 4]) {
    if k[2] > k[3] {
        k.swap(2, 3);
    }
    if k[0] > k[2] {
        k.swap(0, 2);
        k.swap(1, 3);
    }
}

impl BMesh {
    /// `bm_isect_edge_tri`: the vertex where the edge between `e_v0` and `e_v1` meets the triangle `t`, made (or found
    /// where an earlier pair made it), and the side it is at. `None` if they don't meet.
    #[allow(clippy::too_many_arguments)]
    fn isect_edge_tri(
        &mut self,
        s: &mut ISectState,
        e_v0: VertId,
        e_v1: VertId,
        t: [VertId; 3],
        t_index: i32,
        t_cos: [Float3; 3],
        t_nor: Float3,
    ) -> Option<(VertId, i32)> {
        let (mut e_v0, mut e_v1) = (e_v0, e_v1);
        let ti = t.map(|v| self.verts[v].index());
        if self.verts[e_v0].index() > self.verts[e_v1].index() {
            std::mem::swap(&mut e_v0, &mut e_v1);
        }
        let (i0, i1) = (self.verts[e_v0].index(), self.verts[e_v1].index());
        let [t0, t1, t2] = ti;
        // In the order of `ISectType`; the three edges' keys need ordering.
        let mut k_arr: [[i32; 4]; IX_TOT] =
            [[i0, i1, t0, t1], [i0, i1, t1, t2], [i0, i1, t2, t0], [i0, i1, t_index, -1]];
        for k in k_arr.iter_mut().take(3) {
            key_edge_tri_order(k);
        }
        for (i, k) in k_arr.iter().enumerate() {
            if let Some(&iv) = s.edgetri_cache.get(k) {
                return Some((iv, i as i32));
            }
        }
        let (side, ix) = intersect_line_tri(self.verts[e_v0].co, self.verts[e_v1].co, t_cos, t_nor, &s.epsilon);
        if side == IX_NONE {
            return None;
        }
        let iv = self.vert_create(ix, None, NOP);
        if let Some(e) = self.edge_exists(e_v0, e_v1) {
            s.edge_verts_add(e, iv, false);
        } else {
            self.verts[iv].enable(BM_ELEM_TAG);
            s.vert_dissolve.insert(0, iv);
        }
        if (IX_EDGE_TRI_EDGE0..=IX_EDGE_TRI_EDGE2).contains(&side) {
            let i = (side - IX_EDGE_TRI_EDGE0) as usize;
            if let Some(&(t_a, t_b)) = tri_edges(t).get(i)
                && let Some(e) = self.edge_exists(t_a, t_b)
            {
                s.edge_verts_add(e, iv, false);
            }
        }
        if let Some(&k) = k_arr.get(side as usize) {
            s.edgetri_cache.insert(k, iv);
        }
        Some((iv, side))
    }

    /// `bm_isect_tri_tri`: the cuts two triangles make in each other, put in `s`: new vertices where an edge of one
    /// goes through the other, and the edge between two of them in the face it lies in.
    #[allow(clippy::too_many_lines)]
    fn isect_tri_tri(
        &mut self,
        s: &mut ISectState,
        a_index: i32,
        b_index: i32,
        a: [LoopId; 3],
        b: [LoopId; 3],
        no_shared: bool,
    ) {
        let f_a = self.loops[a[0]].f;
        let f_b = self.loops[b[0]].f;
        let fv_a = a.map(|l| self.loops[l].v);
        let fv_b = b.map(|l| self.loops[l].v);
        let f_a_cos = fv_a.map(|v| self.verts[v].co);
        let f_b_cos = fv_b.map(|v| self.verts[v].co);

        if no_shared {
            if fv_a.iter().any(|v| fv_b.contains(v)) {
                return;
            }
        } else if self.face_share_edge_check(f_a, f_b) {
            return;
        }

        let mut iv_ls_a: Vec<VertId> = Vec::with_capacity(8);
        let mut iv_ls_b: Vec<VertId> = Vec::with_capacity(8);
        macro_rules! push_test {
            ($ls:ident, $flag:ident, $v:expr) => {{
                let v = $v;
                if !self.verts[v].api_test($flag) {
                    self.verts[v].api_enable($flag);
                    $ls.push(v);
                }
            }};
        }

        let (pts_a, pts_b) = (tri_points(fv_a, f_a_cos), tri_points(fv_b, f_b_cos));
        let eps = s.epsilon.eps;
        let eps2x_sq = s.epsilon.eps2x_sq;

        // vert-vert: first check if any verts are touching (any case where we won't create new verts).
        for (va, ca) in pts_a {
            for (vb, cb) in pts_b {
                if len_squared_v3v3(ca, cb) <= eps2x_sq {
                    push_test!(iv_ls_a, VERT_VISIT_A, va);
                    push_test!(iv_ls_b, VERT_VISIT_B, vb);
                }
            }
        }

        // vert-edge: a vertex of one on an edge of the other.
        for (va, ca) in pts_a {
            if self.verts[va].api_test(VERT_VISIT_A) {
                continue;
            }
            for ((vb0, cb0), (vb1, cb1)) in tri_edges(pts_b) {
                if self.verts[vb0].api_test(VERT_VISIT_B) || self.verts[vb1].api_test(VERT_VISIT_B) {
                    continue;
                }
                let fac = line_point_factor_v3(ca, cb0, cb1);
                if fac > 0.0 - eps && fac < 1.0 + eps {
                    let ix = interp_v3(cb0, cb1, fac);
                    if len_squared_v3v3(ix, ca) <= eps2x_sq {
                        push_test!(iv_ls_b, VERT_VISIT_B, va);
                        if let Some(e) = self.edge_exists(vb0, vb1) {
                            s.edge_verts_add(e, va, true);
                        }
                        break;
                    }
                }
            }
        }
        for (vb, cb) in pts_b {
            if self.verts[vb].api_test(VERT_VISIT_B) {
                continue;
            }
            for ((va0, ca0), (va1, ca1)) in tri_edges(pts_a) {
                if self.verts[va0].api_test(VERT_VISIT_A) || self.verts[va1].api_test(VERT_VISIT_A) {
                    continue;
                }
                let fac = line_point_factor_v3(cb, ca0, ca1);
                if fac > 0.0 - eps && fac < 1.0 + eps {
                    let ix = interp_v3(ca0, ca1, fac);
                    if len_squared_v3v3(ix, cb) <= eps2x_sq {
                        push_test!(iv_ls_a, VERT_VISIT_A, vb);
                        if let Some(e) = self.edge_exists(va0, va1) {
                            s.edge_verts_add(e, vb, true);
                        }
                        break;
                    }
                }
            }
        }

        // vert-tri: a second check for verts intersecting the triangle (shrunk a little).
        let mut t_scale = f_b_cos;
        tri_v3_scale(&mut t_scale, 1.0 - s.epsilon.eps2x);
        let [s0, s1, s2] = t_scale;
        for (va, ca) in pts_a {
            if self.verts[va].api_test(VERT_VISIT_A) {
                continue;
            }
            if let Some(ix) = isect_point_tri_v3(ca, s0, s1, s2)
                && len_squared_v3v3(ix, ca) <= eps2x_sq
            {
                push_test!(iv_ls_a, VERT_VISIT_A, va);
                push_test!(iv_ls_b, VERT_VISIT_B, va);
            }
        }
        let mut t_scale = f_a_cos;
        tri_v3_scale(&mut t_scale, 1.0 - s.epsilon.eps2x);
        let [s0, s1, s2] = t_scale;
        for (vb, cb) in pts_b {
            if self.verts[vb].api_test(VERT_VISIT_B) {
                continue;
            }
            if let Some(ix) = isect_point_tri_v3(cb, s0, s1, s2)
                && len_squared_v3v3(ix, cb) <= eps2x_sq
            {
                push_test!(iv_ls_a, VERT_VISIT_A, vb);
                push_test!(iv_ls_b, VERT_VISIT_B, vb);
            }
        }

        // The original jumps to `finally` when the triangles overlap.
        if iv_ls_a.len() < 3 || iv_ls_b.len() < 3 {
            let [a0, a1, a2] = f_a_cos;
            let [b0, b1, b2] = f_b_cos;
            let f_a_nor = normal_tri_v3(a0, a1, a2);
            let f_b_nor = normal_tri_v3(b0, b1, b2);

            // edge-tri & edge-edge.
            for (va0, va1) in tri_edges(fv_a) {
                if self.verts[va0].api_test(VERT_VISIT_A) || self.verts[va1].api_test(VERT_VISIT_A) {
                    continue;
                }
                if let Some((iv, _side)) = self.isect_edge_tri(s, va0, va1, fv_b, b_index, f_b_cos, f_b_nor) {
                    push_test!(iv_ls_a, VERT_VISIT_A, iv);
                    push_test!(iv_ls_b, VERT_VISIT_B, iv);
                }
            }
            for (vb0, vb1) in tri_edges(fv_b) {
                if self.verts[vb0].api_test(VERT_VISIT_B) || self.verts[vb1].api_test(VERT_VISIT_B) {
                    continue;
                }
                if let Some((iv, _side)) = self.isect_edge_tri(s, vb0, vb1, fv_a, a_index, f_a_cos, f_a_nor) {
                    push_test!(iv_ls_a, VERT_VISIT_A, iv);
                    push_test!(iv_ls_b, VERT_VISIT_B, iv);
                }
            }

            for (ie_vs, f) in [(&iv_ls_a, f_a), (&iv_ls_b, f_b)] {
                let &[v0, v1] = ie_vs.as_slice() else { continue };
                // Possible but unlikely we get this: for edge-edge intersection.
                let (ie, ie_exists) = match self.edge_exists(v0, v1) {
                    None => {
                        let ie = self.edge_create(v0, v1, None, NOP);
                        s.wire_edges.insert(ie);
                        (ie, false)
                    }
                    Some(ie) => {
                        // May already exist.
                        s.wire_edges.insert(ie);
                        if self.edge_in_face(ie, f) {
                            continue;
                        }
                        (ie, true)
                    }
                };
                s.face_edges_add(self.faces[f].index(), ie, ie_exists);
            }
        }

        for &v in &iv_ls_a {
            self.verts[v].api_disable(VERT_VISIT_A);
        }
        for &v in &iv_ls_b {
            self.verts[v].api_disable(VERT_VISIT_B);
        }
    }

    /// `bm_loop_filter_fn`: a loop on a boundary that `test_fn` doesn't find faces of two sides around.
    fn isect_loop_filter(&self, l: LoopId, test_fn: &dyn Fn(&Self, FaceId) -> i32) -> bool {
        let this = &self.loops[l];
        if self.edges[this.e].test(BM_ELEM_TAG) {
            return false;
        }
        if this.radial_next != l {
            let face_side = test_fn(self, this.f);
            let mut l_iter = this.radial_next;
            loop {
                let face_side_other = test_fn(self, self.loops[l_iter].f);
                if face_side_other != -1 && face_side_other != face_side {
                    return false;
                }
                l_iter = self.loops[l_iter].radial_next;
                if l_iter == l {
                    break;
                }
            }
            return true;
        }
        false
    }

    /// `edge_verts_sort`: the vertices of an edge by their distance from `co`.
    fn isect_edge_verts_sort(&self, co: Float3, list: &mut LinkBase<VertId>) {
        let mut vert_sort: Vec<(f32, VertId)> =
            list.iter().map(|&v| (len_squared_v3v3(co, self.verts[v].co), v)).collect();
        std_sort(&mut vert_sort, |a, b| a.0 < b.0);
        for (node, sorted) in list.iter_mut().zip(vert_sort) {
            *node = sorted.1;
        }
    }

    /// `face_edges_split`: cuts a face along the edges that were found in it.
    fn isect_face_edges_split(
        &mut self,
        f: FaceId,
        edges: &[EdgeId],
        use_island_connect: bool,
        use_partial_connect: bool,
    ) -> Result<(), &'static str> {
        let mut edge_arr: Vec<EdgeId> = edges.to_vec();
        if use_island_connect
            && let Some(holes) = self.face_split_edgenet_connect_islands(f, &edge_arr, use_partial_connect)?
        {
            edge_arr = holes;
        }
        self.face_split_edgenet(f, &edge_arr);
        Ok(())
    }

    /// `BM_mesh_intersect`: cuts the faces along the lines where triangles of `looptris` meet, as told by `test_fn`
    /// which gives each face the side 0 or 1 it is on (or -1 for neither), and with `boolean_mode` removes what is on
    /// the wrong side. Whether anything was done; an error names what isn't ported (`use_partial_connect`).
    #[allow(clippy::too_many_arguments, clippy::too_many_lines)]
    pub fn mesh_intersect(
        &mut self,
        looptris: &[[LoopId; 3]],
        test_fn: &dyn Fn(&Self, FaceId) -> i32,
        use_self: bool,
        use_separate: bool,
        use_dissolve: bool,
        use_island_connect: bool,
        use_partial_connect: bool,
        use_edge_tag: bool,
        boolean_mode: i32,
        eps: f32,
    ) -> Result<bool, &'static str> {
        let mut has_edit_boolean = false;
        let eps2x = eps * 2.0;
        let eps_margin = eps2x * 10.0;
        let mut s = ISectState {
            edgetri_cache: HashMap::new(),
            edge_verts: GHash::new(edge_hash),
            face_edges: GHash::new(inthash_p),
            wire_edges: HashSet::new(),
            vert_dissolve: Vec::new(),
            epsilon: ISectEpsilon {
                eps,
                eps2x,
                eps_margin,
                eps2x_sq: eps2x * eps2x,
                eps_margin_sq: eps_margin * eps_margin,
            },
        };

        self.elem_index_ensure(BM_VERT | BM_EDGE | BM_FACE);
        self.elem_table_ensure(BM_EDGE | BM_FACE);
        if use_dissolve {
            self.elem_hflag_disable_all(BM_EDGE | BM_VERT, BM_ELEM_TAG, false);
        }

        // The corners of the triangles, for the boolean's ray casts (the original keeps pointers to the vertices'
        // coordinates).
        let tri_verts: Vec<[VertId; 3]> = looptris.iter().map(|t| t.map(|l| self.loops[l].v)).collect();
        let tri_cos = |bm: &Self, i: usize| -> [Float3; 3] {
            tri_verts.get(i).map_or([[0.0; 3]; 3], |t| t.map(|v| bm.verts[v].co))
        };

        let mut tree_a = BVHTree::<8>::new(looptris.len(), s.epsilon.eps_margin, 8);
        for (i, t) in looptris.iter().enumerate() {
            if test_fn(self, self.loops[t[0]].f) == 0 {
                tree_a.insert(i as i32, &tri_cos(self, i));
            }
        }
        tree_a.balance();
        let mut tree_b_own = None;
        if !use_self {
            let mut tree_b = BVHTree::<8>::new(looptris.len(), s.epsilon.eps_margin, 8);
            for (i, t) in looptris.iter().enumerate() {
                if test_fn(self, self.loops[t[0]].f) == 1 {
                    tree_b.insert(i as i32, &tri_cos(self, i));
                }
            }
            tree_b.balance();
            tree_b_own = Some(tree_b);
        }
        let tree_b = tree_b_own.as_ref().unwrap_or(&tree_a);

        // For self intersection this can be useful, sometimes users generate geometry where surfaces that seem
        // disconnected happen to share an edge. So when performing intersection calculation allow shared vertices,
        // just not shared edges. See #75946.
        let isect_tri_tri_no_shared = boolean_mode != BMESH_ISECT_BOOLEAN_NONE;
        for (index_a, index_b) in tree_b.overlap(&tree_a, |_, _| true) {
            let (Some(&a), Some(&b)) = (looptris.get(index_a as usize), looptris.get(index_b as usize)) else {
                continue;
            };
            self.isect_tri_tri(&mut s, index_a, index_b, a, b, isect_tri_tri_no_shared);
        }

        // USE_SPLICE: put the new vertices into the edges they lie on.
        for i in s.edge_verts.order() {
            let Some(entry) = s.edge_verts.entries.get_mut(i) else { continue };
            let e = entry.key;
            let mut list = std::mem::take(&mut entry.val);
            // Direction is arbitrary, could be swapped.
            let v_start = self.edges[e].v1;
            if list.len() > 1 {
                self.isect_edge_verts_sort(self.verts[v_start].co, &mut list);
            }
            let is_wire = s.wire_edges.contains(&e);
            let mut v_prev = v_start;
            for &vi in &list {
                let (c1, c2) = (self.verts[self.edges[e].v1].co, self.verts[self.edges[e].v2].co);
                let fac = line_point_factor_v3(self.verts[vi].co, c1, c2);
                if self.edges[e].has_vert(v_prev) {
                    let (v_new, e_split) = self.edge_split(e, v_prev, fac.clamp(0.0, 1.0));
                    v_prev = v_new;
                    if self.edge_exists(v_prev, vi).is_none()
                        && !self.vert_pair_share_face_check(v_prev, vi)
                        && !self.vert_splice_check_double_edge(v_prev, vi)
                        && !self.vert_splice_check_double_face(v_prev, vi)
                    {
                        self.vert_splice(vi, v_prev);
                    } else {
                        self.verts[v_prev].co = self.verts[vi].co;
                    }
                    v_prev = vi;
                    if is_wire {
                        s.wire_edges.insert(e_split);
                    }
                }
            }
            if let Some(entry) = s.edge_verts.entries.get_mut(i) {
                entry.val = list;
            }
        }

        // USE_DISSOLVE, important to handle before the edge net.
        if use_dissolve && boolean_mode == BMESH_ISECT_BOOLEAN_NONE {
            self.isect_dissolve_first_pass(&mut s);
        }

        // USE_NET: now split faces.
        for i in s.face_edges.order() {
            let Some(entry) = s.face_edges.entries.get(i) else { continue };
            let edges = entry.val.clone();
            let f = usize::try_from(entry.key).ok().and_then(|i| self.ftable.get(i).copied()).unwrap_or_default();
            if f.is_none() {
                continue;
            }
            self.isect_face_edges_split(f, &edges, use_island_connect, use_partial_connect)?;
        }

        // USE_SEPARATE.
        if use_separate {
            self.elem_hflag_disable_all(BM_EDGE, BM_ELEM_TAG, false);
            for &e in &s.wire_edges {
                self.edges[e].enable(BM_ELEM_TAG);
            }
            self.edgesplit(false, true, false);
        } else if boolean_mode != BMESH_ISECT_BOOLEAN_NONE || use_edge_tag {
            // No need to clear for boolean.
            for &e in &s.wire_edges {
                self.edges[e].enable(BM_ELEM_TAG);
            }
        }

        if boolean_mode != BMESH_ISECT_BOOLEAN_NONE {
            has_edit_boolean =
                self.isect_boolean(&s, boolean_mode, test_fn, [&tree_a, tree_b], &tri_verts, use_dissolve);
        }

        let has_edit_isect = s.face_edges.len() != 0;
        // It's unlikely the selection history is useful at this point; if this is not called the array would need
        // to be validated, see #86799.
        self.select_history_clear();
        Ok(has_edit_isect || has_edit_boolean)
    }

    /// The first pass of `USE_DISSOLVE` in `BM_mesh_intersect`: merges the vertices that only lie on a line across a
    /// face.
    fn isect_dissolve_first_pass(&mut self, s: &mut ISectState) {
        for &v in &s.vert_dissolve {
            if self.verts[v].test(BM_ELEM_TAG) && !self.vert_is_edge_pair(v) {
                self.verts[v].disable(BM_ELEM_TAG);
            }
        }
        let mut splice_ls: Vec<[VertId; 2]> = Vec::with_capacity(s.wire_edges.len());
        for &v in &s.vert_dissolve {
            if !self.verts[v].test(BM_ELEM_TAG) {
                continue;
            }
            // Get the chain.
            let e0 = self.verts[v].e;
            let e1 = self.disk_edge_next(e0, v);
            let e_pair = [e0, e1];
            if self.edges[e0].test(BM_ELEM_TAG) || self.edges[e1].test(BM_ELEM_TAG) {
                continue;
            }
            // It's possible the vertex to dissolve is an edge on an existing face that doesn't divide the face,
            // therefore the edges are not wire and shouldn't be handled here, see: #63787.
            if !s.wire_edges.contains(&e0) || !s.wire_edges.contains(&e1) {
                continue;
            }
            let mut v_a = self.edges[e0].other_vert(v);
            let mut v_b = self.edges[e1].other_vert(v);
            let (tag_a, tag_b) = (self.verts[v_a].test(BM_ELEM_TAG), self.verts[v_b].test(BM_ELEM_TAG));
            if tag_a && tag_b {
                // Simple case: only start on an edge-case.
            } else if !tag_a && !tag_b {
                // Simple case, single edge spans face.
                self.edges[e1].enable(BM_ELEM_TAG);
                splice_ls.push([v, v_b]);
            } else {
                // Walk the chain!
                let e = if tag_a {
                    e_pair[0]
                } else {
                    std::mem::swap(&mut v_a, &mut v_b);
                    e_pair[1]
                };
                let (mut v_step, mut e_step) = (v, e);
                loop {
                    let v_next = self.edges[e_step].other_vert(v_step);
                    self.edges[e_step].enable(BM_ELEM_TAG);
                    if !self.verts[v_next].test(BM_ELEM_TAG) {
                        splice_ls.push([v, v_next]);
                        break;
                    }
                    // `bm_vert_other_edge`: the other edge when a vertex only has two.
                    e_step = if self.verts[v_next].e != e_step {
                        self.verts[v_next].e
                    } else {
                        self.disk_edge_next(self.verts[v_next].e, v_next)
                    };
                    v_step = v_next;
                    self.edges[e_step].enable(BM_ELEM_TAG);
                }
            }
        }

        // Remove edges!
        for i in s.face_edges.order() {
            if let Some(entry) = s.face_edges.entries.get_mut(i) {
                entry.val.retain(|&e| !self.edges[e].test(BM_ELEM_TAG));
            }
        }
        let mut walk = self.edges.iter_mutable();
        while let Some(e) = walk.step(&self.edges) {
            if !self.edges[e].test(BM_ELEM_TAG) {
                continue;
            }
            // In rare and annoying cases, there can be faces from `face_edges` removed by the edges. These are
            // degenerate cases, so just make sure we don't reference the faces again.
            let faces: Vec<FaceId> = self.loops_of_edge(e).map(|l| self.loops[l].f).collect();
            for f in faces {
                if let Ok(f_index) = usize::try_from(self.faces[f].index())
                    && let Some(slot) = self.ftable.get_mut(f_index)
                {
                    *slot = FaceId::NONE;
                }
            }
            s.wire_edges.remove(&e);
            self.edge_kill(e);
        }

        // Remove verts!
        let mut verts_invalid: HashSet<VertId> = HashSet::new();
        for &v in &s.vert_dissolve {
            if self.verts[v].test(BM_ELEM_TAG) && self.verts[v].e.is_none() {
                verts_invalid.insert(v);
                self.vert_kill(v);
            }
        }
        for &[v0, v1] in &splice_ls {
            if !verts_invalid.contains(&v0)
                && !verts_invalid.contains(&v1)
                && self.edge_exists(v0, v1).is_none()
                && !self.vert_splice_check_double_edge(v0, v1)
                && !self.vert_splice_check_double_face(v0, v1)
            {
                self.vert_splice(v1, v0);
            }
        }
    }

    /// The boolean part of `BM_mesh_intersect`: groups of faces cut apart by the intersection are kept or removed
    /// (or turned round) by which side of the other mesh they are on. Whether any was.
    fn isect_boolean(
        &mut self,
        s: &ISectState,
        boolean_mode: i32,
        test_fn: &dyn Fn(&Self, FaceId) -> i32,
        tree_pair: [&BVHTree<8>; 2],
        tri_verts: &[[VertId; 3]],
        use_dissolve: bool,
    ) -> bool {
        let mut has_edit_boolean = false;
        self.elem_table_ensure(BM_FACE);
        let ftable = self.ftable.clone();

        // The face-test callback wrapped to make it into an edge-loop delimiter.
        let (groups_array, group_index) =
            self.calc_face_groups(|bm, l| bm.isect_loop_filter(l, test_fn), |_, _, _| true, 0, BM_EDGE);

        // Check if each island is inside or outside.
        for &(fg, len) in &group_index {
            let Some(&f) = groups_array.get(fg) else { continue };
            // For now assume this is an OK face to test with (not degenerate!).
            let side = test_fn(self, f);
            if side == -1 {
                continue;
            }
            let side = side == 0;
            let co = self.face_calc_point_in_face(f);
            let hits = self.isect_bvhtree_point_v3(if side { tree_pair[1] } else { tree_pair[0] }, tri_verts, co);
            let (do_remove, do_flip) = match boolean_mode {
                BMESH_ISECT_BOOLEAN_ISECT => ((hits & 1) != 1, false),
                BMESH_ISECT_BOOLEAN_UNION => ((hits & 1) == 1, false),
                _ => (((hits & 1) == 1) == side, !side),
            };
            let members: Vec<FaceId> = groups_array.iter().skip(fg).take(len).copied().collect();
            if do_remove {
                for f in members {
                    // Postpone killing the face since we access below, mark instead.
                    self.faces[f].mat_nr = -1;
                }
            } else if do_flip {
                for f in members {
                    self.face_normal_flip(f);
                }
            }
            has_edit_boolean |= do_flip || do_remove;
        }

        // We have dissolve code above, this is alternative logic, we need to do it after the boolean is executed.
        if use_dissolve {
            for &v in &s.vert_dissolve {
                if !self.vert_is_edge_pair(v) {
                    continue;
                }
                // We won't create degenerate faces from this. If dissolving would create a 2-sided face don't
                // dissolve this since we may want to access the geometry.
                let e = self.verts[v].e;
                let mut ok = self.loops_of_edge(e).all(|l| self.faces[self.loops[l].f].len != 3);
                // If dissolving would create a duplicate face don't dissolve this, otherwise it would be necessary
                // to delete existing geometry (degenerate geometry, exactly overlapping for example).
                if ok && self.vert_collapse_check_double_face(v) {
                    ok = false;
                }
                if ok {
                    self.vert_collapse_edge(e, v, true, false, false);
                }
            }
        }

        for i in 0..self.totface() {
            if let Some(&f) = ftable.get(i)
                && f.is_some()
                && self.faces.contains(f)
                && self.faces[f].mat_nr == -1
            {
                self.face_kill_loose(f);
            }
        }
        has_edit_boolean
    }

    /// `isect_bvhtree_point_v3`: how many of the triangles a ray along +X from `co` goes through, those within
    /// `10 * FLT_EPSILON` of each other counted once.
    fn isect_bvhtree_point_v3(&self, tree: &BVHTree<8>, tri_verts: &[[VertId; 3]], co: Float3) -> i32 {
        let mut z_buffer: Vec<f32> = Vec::new();
        // Need to initialize hit even though it's not used: this makes the tree believe we didn't hit anything and
        // keep calling the callback.
        let mut hit = BVHTreeRayHit::default();
        let dir = [1.0, 0.0, 0.0];
        let precalc = IsectRayPrecalc::new(dir);
        tree.ray_cast(co, dir, 0.0, &mut hit, |index, ray, _hit| {
            let Some(t) = usize::try_from(index).ok().and_then(|i| tri_verts.get(i)) else { return };
            let [v0, v1, v2] = t.map(|v| self.verts[v].co);
            if let Some((dist, _)) = isect_ray_tri_watertight_v3(ray.origin, &precalc, v0, v1, v2)
                && dist >= 0.0
            {
                z_buffer.push(dist);
            }
        });
        let Some(&first) = z_buffer.first() else { return 0 };
        if z_buffer.len() == 1 {
            return 1;
        }
        let eps = f32::EPSILON * 10.0;
        // Always count the first.
        let mut num_isect = 1;
        z_buffer.sort_by(f32::total_cmp);
        let mut depth_last = z_buffer.first().copied().unwrap_or(first);
        for &depth in z_buffer.iter().skip(1) {
            if depth - depth_last > eps {
                depth_last = depth;
                num_isect += 1;
            }
        }
        num_isect
    }
}
