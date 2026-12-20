// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1). Waiting for corner normal spaces
// (`BM_lnorspace_update`): hardening normals does nothing yet. Waiting for curve profiles: every
// profile is a superellipse.

//! Bevelling edges and vertices.
//!
//! First every vertex with bevelled edges gets a border: new vertices on the faces and edges around it
//! (`boundary`, at the places `offset` works out). Widths that depend on each other are evened out over
//! the whole mesh. Then each corner is filled (`corner`, its inner vertices placed by `grid`), then come
//! the faces along the edges, and the old faces are made again with the new vertices (`rebuild`).

mod boundary;
mod construct;
mod corner;
mod grid;
mod offset;
mod profile;
mod rebuild;
mod types;
mod uv;

pub use types::{Affect, BevelSettings, FaceStrength, Miter, OffsetType, VMeshMethod};

use crate::array::Array;
use crate::bmesh_bevel::types::{
    Bevel, EDGE_OUT, ELEM_LONG_TAG, FKind, PRO_CIRCLE_R, PRO_LINE_R, PRO_SQUARE_IN_R, PRO_SQUARE_R, ProfileSpacing,
    VERT_OUT,
};
use crate::bmesh_bevel::uv::UvState;
use crate::bmesh_class::{BM_ELEM_TAG, BM_FACE, BMesh, EdgeId, ElemId, FaceId, LoopId, VertId};
use crate::customdata::CdType;
use rustc_hash::FxHashMap;

/// `MOD_WEIGHTEDNORMALS_FACEWEIGHT_CDLAYER_ID`: the layer of the strengths of faces.
const FACE_WEIGHT_LAYER: &str = "__mod_weightednormals_faceweight";
/// `FACE_STRENGTH_*`.
const FACE_STRENGTH_WEAK: i32 = -16384;
const FACE_STRENGTH_MEDIUM: i32 = 0;
const FACE_STRENGTH_STRONG: i32 = 16384;

/// The superellipse's exponent for a shape from 0 to 1.
fn profile_exponent(profile: f32) -> f32 {
    let r = -2.0_f32.ln() / profile.sqrt().ln();
    let near = |to: f32| f64::from((r - to).abs()) < 1e-4;
    if profile >= 0.950 {
        PRO_SQUARE_R
    } else if near(PRO_CIRCLE_R) {
        PRO_CIRCLE_R
    } else if near(PRO_LINE_R) {
        PRO_LINE_R
    } else if f64::from(r) < 1e-4 {
        PRO_SQUARE_IN_R
    } else {
        r
    }
}

impl Bevel<'_> {
    /// The vertices that are tagged now.
    fn tagged_verts(&self) -> Vec<VertId> {
        self.bm.verts.ids().filter(|&v| self.bm.verts[v].test(BM_ELEM_TAG)).collect()
    }

    /// Makes the border of a vertex, and looks at its UVs before they change.
    fn start_vert(&mut self, b: usize) {
        let mut bv = std::mem::take(&mut self.verts[b]);
        self.build_boundary(&mut bv, true);
        self.determine_uv_vert_connectivity(bv.v);
        self.verts[b] = bv;
    }

    /// `bevel_set_weighted_normal_face_strength`.
    fn set_face_strength(&mut self) {
        let mode = self.s.face_strength_mode;
        let layer = self.bm.data_layer_ensure_named(BM_FACE, CdType::Int32, FACE_WEIGHT_LAYER);
        let faces: Vec<FaceId> = self.bm.faces.ids().collect();
        for f in faces {
            let (strength, is_set) = match self.face_kind(f) {
                FKind::Vert => (FACE_STRENGTH_WEAK, true),
                FKind::Edge => (FACE_STRENGTH_MEDIUM, true),
                FKind::Recon => (FACE_STRENGTH_STRONG, mode != FaceStrength::New),
                FKind::Orig => (FACE_STRENGTH_STRONG, mode == FaceStrength::All),
            };
            if is_set {
                self.bm.pdata.set_int(layer, f.slot(), strength);
            }
        }
    }

    fn run(&mut self) {
        self.set_profile_spacing();
        if self.seg > 1 {
            self.pro_spacing.fullness = self.find_profile_fullness();
        }
        self.math_layer_info_init();
        self.uv_vert_map_init();
        for v in self.tagged_verts() {
            let Some(bv) = self.vert_construct(v) else { continue };
            self.vert_hash.insert(v, self.verts.len());
            self.verts.push(bv);
            if !self.s.limit_offset {
                self.start_vert(self.verts.len() - 1);
            }
        }
        if self.s.limit_offset {
            self.limit_offset();
            for b in 0..self.verts.len() {
                self.start_vert(b);
            }
        }
        // Vertices without anything to bevel aren't tagged any more.
        let verts = self.tagged_verts();
        if self.offset_adjust {
            self.adjust_offsets(&verts);
        }
        for b in 0..self.verts.len() {
            let mut bv = std::mem::take(&mut self.verts[b]);
            self.build_vmesh(&mut bv);
            self.verts[b] = bv;
        }
        if self.s.affect != Affect::Vertices {
            let edges: Vec<EdgeId> = self.bm.edges.ids().filter(|&e| self.bm.edges[e].test(BM_ELEM_TAG)).collect();
            for e in edges {
                self.build_edge_polygons(e);
            }
        }
        for b in 0..self.verts.len() {
            self.extend_edge_data(b);
        }
        // The old faces are removed only when all are made again: they are looked at until then.
        let (mut done, mut seen) = (Vec::new(), FxHashMap::default());
        for &v in &verts {
            self.rebuild_existing_polygons(v, &mut done, &mut seen);
            self.reattach_wires(v);
        }
        for f in done {
            self.bm.face_kill(f);
        }
        for v in verts {
            self.uv_vert_map_pop(v);
            self.bm.vert_kill(v);
        }
        self.merge_uvs();
        if self.s.face_strength_mode != FaceStrength::None {
            self.set_face_strength();
        }

        // New vertices and edges are tagged for the caller.
        let verts: Vec<VertId> = self.bm.verts.ids().filter(|&v| self.bm.oflag_test(v, VERT_OUT)).collect();
        for v in verts {
            self.bm.verts[v].enable(BM_ELEM_TAG);
        }
        let edges: Vec<EdgeId> = self.bm.edges.ids().filter(|&e| self.bm.oflag_test(e, EDGE_OUT)).collect();
        for e in edges {
            self.bm.edges[e].enable(BM_ELEM_TAG);
        }
        let loops: Vec<LoopId> = self
            .bm
            .faces
            .ids()
            .filter(|&f| self.face_kind(f) == FKind::Edge)
            .flat_map(|f| self.bm.loops_of_face(f))
            .collect();
        for l in loops {
            self.bm.loops[l].disable(ELEM_LONG_TAG);
        }
    }
}

impl BMesh {
    /// `BM_mesh_bevel`: bevels the tagged vertices, or the tagged edges whose vertices are tagged too.
    /// New faces, edges and vertices are tagged afterwards.
    pub fn bevel(&mut self, settings: &BevelSettings) {
        if settings.offset <= 0.0 {
            return;
        }
        let mut s = settings.clone();
        if s.vmesh_method == VMeshMethod::Cutoff {
            (s.miter_outer, s.miter_inner) = (Miter::Sharp, Miter::Sharp);
        }
        let seg = s.segments.max(1);
        let is_verts = s.affect == Affect::Vertices;
        let mut bevel = Bevel {
            bm: self,
            seg,
            pro_super_r: profile_exponent(s.profile),
            affect_vertices_odd: is_verts && seg % 2 == 1,
            offset_adjust: !is_verts && !matches!(s.offset_type, OffsetType::Percent | OffsetType::Absolute),
            s,
            verts: Array::default(),
            vert_hash: FxHashMap::default(),
            face_hash: Some(FxHashMap::default()),
            uv: UvState::default(),
            pro_spacing: ProfileSpacing::default(),
        };
        bevel.run();
    }
}
