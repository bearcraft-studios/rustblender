// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/modifiers/intern/MOD_bevel.cc (v5.3.1). Waiting for `CurveProfile`: custom profiles.

//! Rounds edges or corners of a mesh.

use crate::deform::{defgroup_name_index, find_weight_safe};
use crate::dna_modifier_types::*;
use crate::mesh_build::{float_attribute, mesh_from_bmesh_for_eval, mesh_to_bmesh};
use crate::modifier::ModifierEvalContext;
use blenkernel::attribute_storage::AttrDomain;
use blenlib::math_vector::dot_v3;
use bmesh::bmesh_bevel::{Affect, BevelSettings, FaceStrength, Miter, OffsetType, VMeshMethod};
use bmesh::bmesh_class::{BM_ELEM_TAG, EdgeId, VertId};
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::customdata::CdType;
use dna::{BevelModifierData, str_of};

#[must_use]
pub fn is_disabled(bmd: &BevelModifierData) -> bool {
    bmd.value == 0.0
}

#[must_use]
pub fn modify_mesh(bmd: &BevelModifierData, ctx: &ModifierEvalContext<'_>, mesh: MeshData) -> MeshData {
    if mesh.positions.is_empty() {
        return mesh;
    }
    let names = [str_of(&bmd.vertex_weight_name), str_of(&bmd.edge_weight_name)];
    let [vert_weights, edge_weights] = {
        let [v, e] = &names;
        [float_attribute(&mesh, v, AttrDomain::Point), float_attribute(&mesh, e, AttrDomain::Edge)]
    };
    let limit = |flag| bmd.lim_flags & flag != 0;
    let (by_weight, by_angle) = (limit(MOD_BEVEL_WEIGHT), limit(MOD_BEVEL_ANGLE));
    let is_vertex = bmd.affect_type == MOD_BEVEL_AFFECT_VERTICES;
    let invert = bmd.flags & MOD_BEVEL_INVERT_VGROUP != 0;
    let group = limit(MOD_BEVEL_VGROUP).then(|| defgroup_name_index(&mesh, &str_of(&bmd.defgrp_name))).flatten();
    let group_weight = |v: i32| find_weight_safe(&mesh, group, v, invert);

    let mut bm = mesh_to_bmesh(&mesh, true, true);
    if is_vertex {
        let verts: Vec<VertId> = bm.verts.ids().collect();
        for (i, v) in verts.into_iter().enumerate() {
            let is_selected = if by_weight {
                vert_weights.as_ref().is_some_and(|w| w[i] != 0.0)
            } else {
                group_weight(i32::try_from(i).unwrap_or(-1)) >= 0.5
            };
            if is_selected {
                bm.verts[v].enable(BM_ELEM_TAG);
            }
        }
    } else {
        let threshold = (bmd.bevel_angle + 0.000_000_175).cos();
        let edges: Vec<EdgeId> = bm.edges.ids().collect();
        for (i, e) in edges.into_iter().enumerate() {
            let ends = bm.verts_of_edge(e);
            let is_selected = if by_angle {
                bm.edge_loop_pair(e)
                    .is_some_and(|(a, b)| dot_v3(bm.faces[bm.loops[a].f].no, bm.faces[bm.loops[b].f].no) < threshold)
            } else if !bm.edge_is_manifold(e) {
                false
            } else if by_weight {
                edge_weights.as_ref().is_some_and(|w| w[i] != 0.0)
            } else {
                ends.iter().all(|&v| group_weight(bm.verts[v].index()) >= 0.5)
            };
            if is_selected {
                bm.edges[e].enable(BM_ELEM_TAG);
                for v in ends {
                    bm.verts[v].enable(BM_ELEM_TAG);
                }
            }
        }
    }

    let [vert_layer, edge_layer] = {
        let [v, e] = &names;
        [bm.vdata.named_layer_index(CdType::Float, v), bm.edata.named_layer_index(CdType::Float, e)]
    };
    let layer = bm.vdata.layer_index(CdType::DeformVert);
    let miter = |m: i16| match m {
        MOD_BEVEL_MITER_PATCH => Miter::Patch,
        MOD_BEVEL_MITER_ARC => Miter::Arc,
        _ => Miter::Sharp,
    };
    bm.bevel(&BevelSettings {
        offset: bmd.value,
        offset_type: match bmd.val_flags {
            MOD_BEVEL_AMT_WIDTH => OffsetType::Width,
            MOD_BEVEL_AMT_DEPTH => OffsetType::Depth,
            MOD_BEVEL_AMT_PERCENT => OffsetType::Percent,
            MOD_BEVEL_AMT_ABSOLUTE => OffsetType::Absolute,
            _ => OffsetType::Offset,
        },
        segments: usize::try_from(bmd.res).unwrap_or(1),
        profile: bmd.profile,
        affect: if is_vertex { Affect::Vertices } else { Affect::Edges },
        use_weights: by_weight,
        limit_offset: bmd.flags & MOD_BEVEL_OVERLAP_OK == 0,
        vertex_group: group.and_then(|g| Some((layer?, g))),
        mat: i32::from(bmd.mat).clamp(-1, ctx.object.totcol - 1),
        loop_slide: bmd.flags & MOD_BEVEL_EVEN_WIDTHS == 0,
        mark_seam: bmd.edge_flags & MOD_BEVEL_MARK_SEAM != 0,
        mark_sharp: bmd.edge_flags & MOD_BEVEL_MARK_SHARP != 0,
        harden_normals: bmd.flags & MOD_BEVEL_HARDEN_NORMALS != 0,
        face_strength_mode: match bmd.face_str_mode {
            MOD_BEVEL_FACE_STRENGTH_NEW => FaceStrength::New,
            MOD_BEVEL_FACE_STRENGTH_AFFECTED => FaceStrength::Affected,
            MOD_BEVEL_FACE_STRENGTH_ALL => FaceStrength::All,
            _ => FaceStrength::None,
        },
        miter_outer: miter(bmd.miter_outer),
        miter_inner: miter(bmd.miter_inner),
        spread: bmd.spread,
        vmesh_method: if bmd.vmesh_method == MOD_BEVEL_VMESH_CUTOFF { VMeshMethod::Cutoff } else { VMeshMethod::Adj },
        bweight_vert: vert_layer,
        bweight_edge: edge_layer,
    });
    mesh_from_bmesh_for_eval(&mut bm, &mesh)
}
