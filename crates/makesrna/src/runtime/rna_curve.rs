// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_curve.cc and, for the knots,
// source/blender/blenkernel/intern/curve.cc (v5.3.1): the updates that write data.

//! Curves.

use crate::consts;
use blenkernel::curve_bevlist::calcknots;
use dna::{Nurb, Ptr};
use rna::{Func, PointerRna, Registry, Res, Rna, RnaError};
use std::mem::offset_of;

/// `rna_Curve_update_data_id`.
fn update_data(r: &mut Rna, p: &PointerRna) -> Res<()> {
    let id = p.owner_id.ok_or(RnaError::NoData)?;
    r.id_tag_update(id, 0);
    r.add_notifier(consts::NC_GEOM | consts::ND_DATA, p.owner_id);
    Ok(())
}

/// `nurb_check_valid`: whether a direction of a spline has the points its order and kind need.
fn check_valid(points: i32, order: i32, flag: i32, kind: i32) -> bool {
    if points <= 1 {
        return false;
    }
    if kind != consts::CU_NURBS {
        return true;
    }
    if points < order {
        return false;
    }
    if flag & consts::CU_NURB_BEZIER == 0 {
        return true;
    }
    if flag & consts::CU_NURB_CYCLIC != 0 {
        return points.checked_rem(order - 1).is_none_or(|left| left <= 0);
    }
    flag & consts::CU_NURB_ENDPOINT != 0 || points > order
}

/// `BKE_nurb_order_clamp_u` and `BKE_nurb_knot_calc_u`, or those of `v`: the order never above the
/// number of points nor under 2, and the knots made again.
fn update_knots(r: &mut Rna, p: &PointerRna, v: bool) -> Res<()> {
    let at = p.dna()?;
    let nu: &mut Nurb = r.dna_mut(p)?;
    let (points, order) = if v { (nu.pntsv, &mut nu.orderv) } else { (nu.pntsu, &mut nu.orderu) };
    if points < i32::from(*order) {
        *order = points.max(2) as i16;
    }
    let order = i32::from(*order);
    let kind = i32::from(nu.r#type);
    if kind == consts::CU_NURBS {
        let flag = if v { nu.flagv } else { nu.flagu };
        let cyclic = i32::from(flag) & consts::CU_NURB_CYCLIC != 0;
        let count = order + points + if cyclic { order - 1 } else { 0 };
        let member = at.offset(if v { offset_of!(Nurb, knotsv) } else { offset_of!(Nurb, knotsu) });
        let main = r.main_mut()?;
        if let Some(old) = main.follow(member)? {
            main.free(old);
        }
        let valid = check_valid(points, order, i32::from(flag), kind);
        let knots = if valid {
            let size = |n: i32| usize::try_from(n).unwrap_or(0);
            let mut knots = calcknots(size(points), size(order), flag, size(count));
            // `makeknots` allocates one more, and zeroes them.
            knots.push(0.0);
            main.alloc(at, 0, bytemuck::cast_slice(&knots)).addr
        } else {
            Ptr::NULL
        };
        main.write(member, knots)?;
        if valid {
            let nu: &mut Nurb = r.dna_mut(p)?;
            *(if v { &mut nu.flagv } else { &mut nu.flagu }) &= !(consts::CU_NURB_CUSTOM as i16);
        }
    }
    update_data(r, p)
}

static FUNCS: &[(&str, Func)] = &[
    ("rna_Curve_update_data", Func::Update(|r, p, _| update_data(r, p))),
    (
        "rna_Curve_update_deps",
        Func::Update(|r, p, _| {
            r.relations_tag_update();
            update_data(r, p)
        }),
    ),
    ("rna_Nurb_update_knot_u", Func::Update(|r, p, _| update_knots(r, p, false))),
    ("rna_Nurb_update_knot_v", Func::Update(|r, p, _| update_knots(r, p, true))),
];

pub fn register(r: &mut Registry) {
    r.add(FUNCS);
}
