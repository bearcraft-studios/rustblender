// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_bevel.cc (v5.3.1). Waiting for curve profiles: the slots
// `profile_type` and `custom_profile` aren't read.

//! Bevelling edges and vertices.

use crate::bmesh_bevel::{Affect, BevelSettings, FaceStrength, Miter, OffsetType, VMeshMethod};
use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BM_VERT, BMesh, Elem};
use crate::bmesh_operators::BMOperator;
use crate::customdata::CdType;

fn miter(v: i32) -> Miter {
    match v {
        1 => Miter::Patch,
        2 => Miter::Arc,
        _ => Miter::Sharp,
    }
}

pub(crate) fn bmo_bevel_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    let settings = BevelSettings {
        offset: s.float("offset"),
        offset_type: match s.int("offset_type") {
            1 => OffsetType::Width,
            2 => OffsetType::Depth,
            3 => OffsetType::Percent,
            4 => OffsetType::Absolute,
            _ => OffsetType::Offset,
        },
        segments: usize::try_from(s.int("segments")).unwrap_or(1),
        profile: s.float("profile"),
        affect: if s.int("affect") == 0 { Affect::Vertices } else { Affect::Edges },
        use_weights: false,
        limit_offset: s.bool("clamp_overlap"),
        vertex_group: None,
        mat: s.int("material"),
        loop_slide: s.bool("loop_slide"),
        mark_seam: s.bool("mark_seam"),
        mark_sharp: s.bool("mark_sharp"),
        harden_normals: s.bool("harden_normals"),
        face_strength_mode: match s.int("face_strength_mode") {
            1 => FaceStrength::New,
            2 => FaceStrength::Affected,
            3 => FaceStrength::All,
            _ => FaceStrength::None,
        },
        miter_outer: miter(s.int("miter_outer")),
        miter_inner: miter(s.int("miter_inner")),
        spread: s.float("spread"),
        vmesh_method: if s.int("vmesh_method") == 1 { VMeshMethod::Cutoff } else { VMeshMethod::Adj },
        bweight_vert: bm.vdata.named_layer_index(CdType::Float, "bevel_weight_vert"),
        bweight_edge: bm.edata.named_layer_index(CdType::Float, "bevel_weight_edge"),
    };
    if settings.offset <= 0.0 {
        return;
    }
    bm.elem_hflag_disable_all(BM_VERT | BM_EDGE | BM_FACE, BM_ELEM_TAG, false);
    for &ele in s.elems("geom") {
        match ele {
            Elem::Vert(v) => bm.verts[v].enable(BM_ELEM_TAG),
            Elem::Edge(e) if bm.edge_is_manifold(e) => {
                // Together with its vertices.
                bm.edges[e].enable(BM_ELEM_TAG);
                for v in bm.verts_of_edge(e) {
                    bm.verts[v].enable(BM_ELEM_TAG);
                }
            }
            _ => {}
        }
    }
    bm.bevel(&settings);
    for (name, htype) in [("faces.out", BM_FACE), ("edges.out", BM_EDGE), ("verts.out", BM_VERT)] {
        op.slots_out.set_elems(name, bm.elems_with_hflag(htype, BM_ELEM_TAG, true));
    }
}
