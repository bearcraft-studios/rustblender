// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_curve.cc and rna_meta.cc (v5.3.1): the update
// callbacks that change data besides asking for an evaluation.

//! Updates of curves and meta-balls that write data.

use crate::consts;
use blenlib::math_rotation::normalize_qt;
use dna::{MetaElem, Nurb, Tex};
use rna::{Func, PointerRna, Registry, Res, Rna, RnaError};

/// `rna_Curve_update_data_id`.
fn curve_update_data(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    r.id_tag_update(id, 0);
    r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id);
    Ok(())
}

/// `rna_MetaBall_update_data`. The original copies the settings of the group's base meta-ball
/// to the others first (`BKE_mball_properties_copy`); that waits for the meta-ball module.
fn metaball_update_data(r: &mut Rna, p: &PointerRna) -> Res<()> {
    curve_update_data(r, p)
}

/// `BKE_nurb_order_clamp_u` and `_v`: the order never above the number of points, nor under 2.
fn clamp_order(order: &mut i16, points: i32) {
    if i32::from(*order) > points {
        *order = points.max(2) as i16;
    }
}

/// `BKE_nurb_knot_calc_u` and `_v` write the knots, which need an array of their own: that waits
/// for a way to allocate beside the data, so only the order of `rna_Nurb_update_knot_*` is done.
static FUNCS: &[(&str, Func)] = &[
    ("rna_Curve_update_data", Func::Update(|r, p, _| curve_update_data(r, p))),
    (
        "rna_Curve_update_deps",
        Func::Update(|r, p, _| {
            r.relations_tag_update();
            curve_update_data(r, p)
        }),
    ),
    ("rna_MetaBall_update_data", Func::Update(|r, p, _| metaball_update_data(r, p))),
    (
        "rna_MetaBall_update_rotation",
        Func::Update(|r, p, _| {
            let ml: &mut MetaElem = r.dna_mut(p)?;
            ml.quat = normalize_qt(ml.quat);
            metaball_update_data(r, p)
        }),
    ),
    (
        "rna_Nurb_update_knot_u",
        Func::Update(|r, p, _| {
            let nu: &mut Nurb = r.dna_mut(p)?;
            clamp_order(&mut nu.orderu, nu.pntsu);
            curve_update_data(r, p)
        }),
    ),
    (
        "rna_Nurb_update_knot_v",
        Func::Update(|r, p, _| {
            let nu: &mut Nurb = r.dna_mut(p)?;
            clamp_order(&mut nu.orderv, nu.pntsv);
            curve_update_data(r, p)
        }),
    ),
    (
        // `ED_node_texture_default`, which makes the node tree a texture has none of, waits for the
        // node editor's module.
        "rna_Texture_use_nodes_update",
        Func::Update(|r, p, _| {
            let tex: &mut Tex = r.dna_mut(p)?;
            if tex.use_nodes != 0 {
                tex.r#type = 0;
            }
            let id = p.owner_id.ok_or(RnaError::NoData)?;
            r.id_tag_update(id, 0);
            r.id_tag_update(id, consts::ID_RECALC_EDITORS);
            r.add_notifier(consts::NC_TEXTURE | consts::ND_NODES, p.owner_id);
            Ok(())
        }),
    ),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
