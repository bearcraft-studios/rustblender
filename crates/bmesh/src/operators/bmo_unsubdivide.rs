// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/operators/bmo_unsubdivide.cc (v5.3.1).

//! Undoing a subdivision.

use crate::bmesh_class::{BM_ELEM_TAG, BMesh};
use crate::bmesh_operators::BMOperator;

pub(crate) fn bmo_unsubdivide_exec(bm: &mut BMesh, op: &mut BMOperator) {
    let iterations = op.slots_in.int("iterations").max(1);
    for v in bm.verts.iter_mut() {
        v.disable(BM_ELEM_TAG);
    }
    for v in op.slots_in.verts("verts") {
        bm.verts[v].enable(BM_ELEM_TAG);
    }
    bm.decimate_unsubdivide(iterations, true);
}
