// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_wireframe.cc (v5.3.1).

//! Turning the edges of faces into bars.

use crate::bmesh_class::{BM_EDGE, BM_ELEM_TAG, BM_FACE, BMesh};
use crate::bmesh_operators::BMOperator;
use crate::bmesh_wireframe::WireframeParams;

pub(crate) fn bmo_wireframe_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let s = &op.slots_in;
    let params = WireframeParams {
        offset: s.float("thickness"),
        offset_fac: s.float("offset"),
        offset_fac_vg: 0.0,
        use_replace: s.bool("use_replace"),
        use_boundary: s.bool("use_boundary"),
        use_even_offset: s.bool("use_even_offset"),
        use_relative_offset: s.bool("use_relative_offset"),
        use_crease: s.bool("use_crease"),
        crease_weight: s.float("crease_weight"),
        defgrp_index: None,
        defgrp_invert: false,
        // As in the original, the operator's own `material_offset` isn't used.
        mat_offset: 0,
        mat_max: i16::MAX,
        use_tag: true,
    };
    bm.elem_hflag_disable_all(BM_EDGE | BM_FACE, BM_ELEM_TAG, false);
    bm.elems_hflag_enable(s.elems("faces"), BM_FACE, BM_ELEM_TAG, false);
    bm.wireframe(&params);
    op.slots_out.set_elems("faces.out", bm.elems_with_hflag(BM_FACE, BM_ELEM_TAG, true));
}
