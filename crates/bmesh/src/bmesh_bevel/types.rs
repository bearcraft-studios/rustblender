// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): its structures and the small
// functions on them.

//! What bevelling keeps of the vertices and edges it works on.

use crate::array::Array;
use crate::bmesh_bevel::uv::UvState;
use crate::bmesh_class::{BM_ELEM_TAG, BMesh, EdgeId, ElemId, FaceId, VertId};
use crate::bmesh_core::NOP;
use crate::math_extra::Float3;
use blenlib::math_vector::{angle_v3v3, dot_v3};
use rustc_hash::FxHashMap;

pub(super) const EPSILON_D: f64 = 1e-6;
pub(super) const EPSILON: f32 = 1e-6;
pub(super) const EPSILON_SQ: f32 = 1e-12;
pub(super) const EPSILON_BIG: f32 = 1e-4;
/// 2 and 10 degrees.
pub(super) const EPSILON_ANG: f32 = 2.0 * (std::f64::consts::PI / 180.0) as f32;
pub(super) const SMALL_ANG: f32 = 10.0 * (std::f64::consts::PI / 180.0) as f32;

pub(super) const PRO_SQUARE_R: f32 = 1e4;
pub(super) const PRO_CIRCLE_R: f32 = 2.0;
pub(super) const PRO_LINE_R: f32 = 1.0;
pub(super) const PRO_SQUARE_IN_R: f32 = 0.0;

pub(super) const EDGE_OUT: i16 = 4;
pub(super) const VERT_OUT: i16 = 8;
/// `BM_ELEM_LONG_TAG`: an edge or vertex the modifier's caller should look at again.
pub(super) const ELEM_LONG_TAG: u8 = 1 << 6;

/// `BEVEL_AMT_*`: what the width is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OffsetType {
    /// From the old edge to the new ones, along the faces.
    #[default]
    Offset,
    /// Of the new face.
    Width,
    /// From the old edge to the new face.
    Depth,
    /// Of the length of the edges beside.
    Percent,
    /// Along the edges beside.
    Absolute,
}

/// `BEVEL_AFFECT_*`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Affect {
    Vertices,
    #[default]
    Edges,
}

/// `BEVEL_MITER_*`: what is made where two bevelled edges meet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Miter {
    #[default]
    Sharp,
    Patch,
    Arc,
}

/// `BEVEL_FACE_STRENGTH_*`: which faces get a strength for weighted normals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FaceStrength {
    #[default]
    None,
    New,
    Affected,
    All,
}

/// `BEVEL_VMESH_*`: how the corner at a vertex is filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VMeshMethod {
    #[default]
    Adj,
    Cutoff,
}

/// `NewVert`: a new vertex, and where it is before it is made.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct NewVert {
    pub v: VertId,
    pub co: Float3,
}

/// `EdgeHalf`: the end of an edge at a bevelled vertex. They go round the vertex counterclockwise.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct EdgeHalf {
    /// The places of those beside it among the vertex's edges.
    pub next: usize,
    pub prev: usize,
    pub e: EdgeId,
    /// The faces between it and those beside it.
    pub fprev: FaceId,
    pub fnext: FaceId,
    /// The border vertices on both sides, looking along the edge from the vertex.
    pub leftv: usize,
    pub rightv: usize,
    /// The point of an arc it goes to, when it is between two bevelled edges.
    pub profile_index: usize,
    pub seg: usize,
    /// The width on both sides, and as asked for.
    pub offset_l: f32,
    pub offset_r: f32,
    pub offset_l_spec: f32,
    pub offset_r_spec: f32,
    pub is_bev: bool,
    /// The vertex is the edge's second.
    pub is_rev: bool,
    pub is_seam: bool,
}

/// `Profile`: the curve between two border vertices.
#[derive(Clone, Debug, Default)]
pub(super) struct Profile {
    /// The exponent of the superellipse.
    pub super_r: f32,
    /// How high it is, for corners that are cut off.
    pub height: f32,
    pub start: Float3,
    pub middle: Float3,
    pub end: Float3,
    /// The plane it is in, and the direction it is projected in.
    pub plane_no: Float3,
    pub plane_co: Float3,
    pub proj_dir: Float3,
    /// Its points for the number of segments, and for the next power of two when that is another.
    pub prof_co: Array<Float3>,
    pub prof_co_2: Array<Float3>,
    /// Set apart from the way it usually is.
    pub special_params: bool,
}

/// `ProfileSpacing`: where the points of a profile are, in a square from 0 to 1.
#[derive(Clone, Debug, Default)]
pub(super) struct ProfileSpacing {
    pub xvals: Array<f64>,
    pub yvals: Array<f64>,
    pub xvals_2: Array<f64>,
    pub yvals_2: Array<f64>,
    /// The next power of two.
    pub seg_2: usize,
    /// How far the middle of a corner is pulled towards the old vertex.
    pub fullness: f32,
}

/// `BoundVert`: a vertex on the border of the new corner. They go round it counterclockwise.
#[derive(Clone, Debug, Default)]
pub(super) struct BoundVert {
    pub next: usize,
    pub prev: usize,
    pub nv: NewVert,
    /// The first and last edge between this one and the next bevelled edge.
    pub efirst: Option<usize>,
    pub elast: Option<usize>,
    /// The edge this one is on.
    pub eon: Option<usize>,
    /// The bevelled edge between this one and the next.
    pub ebev: Option<usize>,
    /// The sine of the angle between `eon` and `elast` by that between `efirst` and `eon`.
    pub sinratio: f32,
    /// The next in a chain of widths that depend on each other: the vertex and its border vertex.
    pub adjchain: Option<(usize, usize)>,
    pub profile: Profile,
    pub any_seam: bool,
    pub visited: bool,
    pub is_arc_start: bool,
    pub is_patch_start: bool,
    /// How many border vertices on from here a seam and a sharp edge go.
    pub seam_len: usize,
    pub sharp_len: usize,
}

/// `MeshKind`: what fills a corner.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum MeshKind {
    /// Nothing: one or two border vertices.
    #[default]
    None,
    /// One polygon.
    Poly,
    /// A grid that goes on from the edges' segments.
    Adj,
    /// A fan of triangles.
    TriFan,
    /// Polygons that cut the corner off.
    Cutoff,
}

/// The vertices of a corner's grid: for each border vertex a part with rings from the outside in.
#[derive(Clone, Debug, Default)]
pub(super) struct Grid {
    pub mesh: Array<NewVert>,
    pub count: usize,
    pub seg: usize,
}

impl Grid {
    /// `new_adj_vmesh`.
    pub fn new(count: usize, seg: usize) -> Self {
        Self { mesh: Array::new(count * (seg / 2 + 1) * (seg + 1)), count, seg }
    }

    fn place(&self, i: usize, j: usize, k: usize) -> usize {
        let (nj, nk) = (self.seg / 2 + 1, self.seg + 1);
        i * nk * nj + j * nk + k
    }

    /// `mesh_vert`.
    pub fn at(&self, i: usize, j: usize, k: usize) -> NewVert {
        self.mesh[self.place(i, j, k)]
    }

    pub fn at_mut(&mut self, i: usize, j: usize, k: usize) -> &mut NewVert {
        let place = self.place(i, j, k);
        &mut self.mesh[place]
    }

    pub fn co(&self, i: usize, j: usize, k: usize) -> Float3 {
        self.at(i, j, k).co
    }

    pub fn set_co(&mut self, i: usize, j: usize, k: usize, co: Float3) {
        self.at_mut(i, j, k).co = co;
    }

    /// `copy_mesh_vert`.
    pub fn copy(&mut self, to: (usize, usize, usize), from: (usize, usize, usize)) {
        *self.at_mut(to.0, to.1, to.2) = self.at(from.0, from.1, from.2);
    }
}

/// `VMesh`: the corner that takes the place of a vertex.
#[derive(Clone, Debug, Default)]
pub(super) struct VMesh {
    pub grid: Grid,
    /// The border; the first is `boundstart`.
    pub bounds: Array<BoundVert>,
    pub kind: MeshKind,
}

impl VMesh {
    pub fn count(&self) -> usize {
        self.bounds.len()
    }

    /// `add_new_bound_vert`.
    pub fn add_bound_vert(&mut self, co: Float3) -> usize {
        let i = self.bounds.len();
        self.bounds.push(BoundVert {
            nv: NewVert { v: VertId::NONE, co },
            next: 0,
            prev: i.saturating_sub(1),
            sinratio: 1.0,
            profile: Profile { super_r: PRO_LINE_R, ..Profile::default() },
            ..BoundVert::default()
        });
        if i > 0 {
            self.bounds[i - 1].next = i;
        }
        self.bounds[0].prev = i;
        i
    }
}

/// `BevVert`: a vertex with bevelled edges.
#[derive(Clone, Debug, Default)]
pub(super) struct BevVert {
    pub v: VertId,
    /// How many of its edges are bevelled.
    pub selcount: usize,
    pub any_seam: bool,
    pub edges: Array<EdgeHalf>,
    /// Edges without faces, apart from the others.
    pub wire_edges: Vec<EdgeId>,
    pub vmesh: VMesh,
}

impl BevVert {
    pub fn edgecount(&self) -> usize {
        self.edges.len()
    }

    /// `find_edge_half`.
    pub fn find_edge_half(&self, e: EdgeId) -> Option<usize> {
        self.edges.iter().position(|h| h.e == e)
    }

    /// `next_bev`: the first bevelled edge from one on; from the last when none is given.
    pub fn next_bev(&self, from: Option<usize>) -> Option<usize> {
        let first = from.or_else(|| self.edges.len().checked_sub(1))?;
        let mut e = first;
        loop {
            if self.edges[e].is_bev {
                return Some(e);
            }
            e = self.edges[e].next;
            if e == first {
                return None;
            }
        }
    }

    /// `count_ccw_edges_between`.
    pub fn count_ccw_edges_between(&self, e1: usize, e2: usize) -> usize {
        let (mut e, mut count) = (e1, 0);
        while e != e2 && count < self.edges.len() {
            e = self.edges[e].next;
            count += 1;
        }
        count
    }

    /// The border vertices in order.
    pub fn bound_order(&self) -> impl Iterator<Item = usize> + use<> {
        0..self.vmesh.bounds.len()
    }
}

/// `FKind`: where a face comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FKind {
    Orig,
    /// Part of a corner.
    Vert,
    /// Along an edge.
    Edge,
    /// An old one with new corners.
    Recon,
}

/// The settings of [`BMesh::bevel`].
#[derive(Clone, Debug)]
pub struct BevelSettings {
    pub offset: f32,
    pub offset_type: OffsetType,
    pub segments: usize,
    /// The shape, 0 to 1: 0.5 is round.
    pub profile: f32,
    pub affect: Affect,
    /// Scales the width by the bevel weights of vertices and edges.
    pub use_weights: bool,
    /// Keeps the width below where things would overlap.
    pub limit_offset: bool,
    /// A vertex group that scales the width of vertices: the layer, and the group in it.
    pub vertex_group: Option<(usize, u32)>,
    /// The material of new faces; that of the faces beside them when it is -1.
    pub mat: i32,
    pub loop_slide: bool,
    pub mark_seam: bool,
    pub mark_sharp: bool,
    pub harden_normals: bool,
    pub face_strength_mode: FaceStrength,
    pub miter_outer: Miter,
    pub miter_inner: Miter,
    pub spread: f32,
    pub vmesh_method: VMeshMethod,
    /// The layers of the weights.
    pub bweight_vert: Option<usize>,
    pub bweight_edge: Option<usize>,
}

impl Default for BevelSettings {
    fn default() -> Self {
        Self {
            offset: 0.0,
            offset_type: OffsetType::default(),
            segments: 1,
            profile: 0.5,
            affect: Affect::default(),
            use_weights: false,
            limit_offset: false,
            vertex_group: None,
            mat: -1,
            loop_slide: false,
            mark_seam: false,
            mark_sharp: false,
            harden_normals: false,
            face_strength_mode: FaceStrength::default(),
            miter_outer: Miter::default(),
            miter_inner: Miter::default(),
            spread: 0.0,
            vmesh_method: VMeshMethod::default(),
            bweight_vert: None,
            bweight_edge: None,
        }
    }
}

/// `BevelParams`: the settings as they are used, and everything found out so far.
pub(super) struct Bevel<'a> {
    pub bm: &'a mut BMesh,
    /// `offset` and `offset_type` can change.
    pub s: BevelSettings,
    pub seg: usize,
    pub pro_super_r: f32,
    /// Vertices are bevelled, and the number of segments is odd: the middle ones get special care.
    pub affect_vertices_odd: bool,
    /// Widths are made to fit each other.
    pub offset_adjust: bool,
    /// The corners, and which vertex each belongs to. One that is being worked on is taken out.
    pub verts: Array<BevVert>,
    pub vert_hash: FxHashMap<VertId, usize>,
    /// Kept only when something needs it.
    pub face_hash: Option<FxHashMap<FaceId, FKind>>,
    pub uv: UvState,
    pub pro_spacing: ProfileSpacing,
}

/// `nearly_parallel`.
pub(super) fn nearly_parallel(d1: Float3, d2: Float3) -> bool {
    let ang = angle_v3v3(d1, d2);
    ang.abs() < EPSILON_ANG || (ang - std::f32::consts::PI).abs() < EPSILON_ANG
}

/// `nearly_parallel_normalized`.
pub(super) fn nearly_parallel_normalized(d1: Float3, d2: Float3) -> bool {
    (dot_v3(d1, d2).abs() - 1.0).abs() <= 1.0 - EPSILON_ANG.cos()
}

/// `edges_face_connected_at_vert`: some face has both edges next to each other.
pub(super) fn edges_face_connected_at_vert(bm: &BMesh, e1: EdgeId, e2: EdgeId) -> bool {
    bm.loops_of_edge(e1).any(|l| {
        let l = bm.loops[l];
        bm.loops[l.prev].e == e2 || bm.loops[l.next].e == e2
    })
}

impl Bevel<'_> {
    pub fn co(&self, v: VertId) -> Float3 {
        self.bm.verts[v].co
    }

    /// The other end of an edge at a vertex.
    pub fn other_co(&self, e: EdgeId, v: VertId) -> Float3 {
        self.co(self.bm.edges[e].other_vert(v))
    }

    pub fn face_no(&self, f: FaceId) -> Option<Float3> {
        f.opt().map(|f| self.bm.faces[f].no)
    }

    pub fn flag_out_edge(&mut self, e: EdgeId) {
        self.bm.oflag_enable(e, EDGE_OUT);
    }

    pub fn flag_out_vert(&mut self, v: VertId) {
        self.bm.oflag_enable(v, VERT_OUT);
    }

    pub fn disable_flag_out_edge(&mut self, e: EdgeId) {
        self.bm.oflag_disable(e, EDGE_OUT);
    }

    /// `record_face_kind`.
    pub fn record_face_kind(&mut self, f: Option<FaceId>, kind: FKind) {
        if let (Some(hash), Some(f)) = (&mut self.face_hash, f) {
            hash.entry(f).or_insert(kind);
        }
    }

    /// `get_face_kind`.
    pub fn face_kind(&self, f: FaceId) -> FKind {
        self.face_hash.as_ref().and_then(|h| h.get(&f)).copied().unwrap_or(FKind::Orig)
    }

    /// `create_mesh_bmvert`.
    pub fn create_mesh_bmvert(&mut self, grid: &mut Grid, i: usize, j: usize, k: usize, example: VertId) {
        let nv = grid.at_mut(i, j, k);
        nv.v = self.bm.vert_create(nv.co, Some(example), NOP);
        let v = nv.v;
        self.bm.verts[v].disable(BM_ELEM_TAG);
        self.flag_out_vert(v);
    }

    /// `find_bevvert`.
    pub fn find_bevvert(&self, v: VertId) -> Option<usize> {
        self.vert_hash.get(&v).copied()
    }

    /// `find_other_end_edge_half`: the same edge at its other end, if that is bevelled too.
    pub fn find_other_end_edge_half(&self, e: &EdgeHalf) -> Option<(usize, usize)> {
        let edge = &self.bm.edges[e.e];
        let b = self.find_bevvert(if e.is_rev { edge.v1 } else { edge.v2 })?;
        Some((b, self.verts[b].find_edge_half(e.e)?))
    }

    /// An edge's bevel weight.
    pub fn edge_weight(&self, e: EdgeId) -> f32 {
        self.s.bweight_edge.map_or(0.0, |layer| self.bm.edata.get_float(layer, e.slot()))
    }

    /// `offset_type` is percent or absolute.
    pub fn is_along_edges(&self) -> bool {
        matches!(self.s.offset_type, OffsetType::Percent | OffsetType::Absolute)
    }
}
