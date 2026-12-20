// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/fcurve_test.cc (v5.3.1). Here and not in `blenkernel`
// as the tests insert keys.

//! The original's own tests of F-Curves.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]

use animrig::fcurve::{KeyframeSettings, insert_vert_fcurve};
use blenkernel::anim_enums::*;
use blenkernel::fcurve::*;
use dna::{BezTriple, rctf};

fn curve(keys: &[[f32; 2]]) -> FCurve {
    let mut fcu = FCurve::new();
    let settings = KeyframeSettings::new(None);
    for k in keys {
        insert_vert_fcurve(&mut fcu, *k, &settings, INSERTKEY_NOFLAGS);
    }
    for (b, k) in fcu.bezt.iter().zip(keys) {
        assert_eq!([b.vec[1][0], b.vec[1][1]], *k);
    }
    fcu
}

fn near(fcu: &FCurve, values: &[(f32, f32)]) {
    for &(x, y) in values {
        let got = evaluate_fcurve(fcu, x);
        assert!((got - y).abs() < 1e-5 * y.abs().max(1.0), "at {x}: {got} instead of {y}");
    }
}

/// `EXPECT_FLOAT_EQ`: within four floats of each other.
fn eq(a: f32, b: f32) {
    assert!(a == b || (a.to_bits().abs_diff(b.to_bits())) <= 4, "{a} instead of {b}");
}

/// Handles of a curve made by hand in the original's Graph Editor.
fn with_free_handles(fcu: &mut FCurve) {
    fcu.bezt[0].vec[0] = [0.71855, 6.22482, 0.0];
    fcu.bezt[0].vec[2] = [1.35148, 7.96806, 0.0];
    fcu.bezt[1].vec[0] = [1.66667, 10.4136, 0.0];
    fcu.bezt[1].vec[2] = [2.33333, 15.5864, 0.0];
}

#[test]
fn on_keys() {
    let fcu = curve(&[[1.0, 7.0], [2.0, 13.0], [3.0, 19.0]]);
    near(&fcu, &[(1.0, 7.0), (2.0, 13.0), (3.0, 19.0)]);
    // Within the threshold of a key, it is the key's value.
    near(&fcu, &[(2.0 - 0.00008, 13.0), (2.0 + 0.00008, 13.0)]);
}

#[test]
fn interpolations() {
    let mut fcu = curve(&[[1.0, 7.0], [2.0, 13.0]]);
    assert_eq!((fcu.bezt[0].ipo, fcu.bezt[1].ipo), (BEZT_IPO_BEZ, BEZT_IPO_BEZ));
    near(&fcu, &[(1.25, 7.8297067), (1.5, 10.0), (1.75, 12.170294)]);
    let mut free = fcu.clone();
    with_free_handles(&mut free);
    near(&free, &[(1.25, 7.945497), (1.5, 9.349541), (1.75, 11.088551)]);

    fcu.bezt.iter_mut().for_each(|b| b.ipo = BEZT_IPO_CONST);
    near(&fcu, &[(1.25, 7.0), (1.5, 7.0)]);
    fcu.bezt.iter_mut().for_each(|b| b.ipo = BEZT_IPO_LIN);
    near(&fcu, &[(1.25, 8.5), (1.5, 10.0), (1.75, 11.5)]);
    fcu.bezt.iter_mut().for_each(|b| b.ipo = BEZT_IPO_BOUNCE);
    fcu.bezt[0].easing = BEZT_IPO_EASE_IN;
    near(&fcu, &[(1.4, 8.365), (1.5, 8.40625), (1.8, 11.184999)]);
}

#[test]
fn extrapolations() {
    let mut fcu = curve(&[[1.0, 7.0], [2.0, 13.0]]);
    let mut free = fcu.clone();
    fcu.bezt.iter_mut().for_each(|b| b.ipo = BEZT_IPO_LIN);
    fcu.extend = FCURVE_EXTRAPOLATE_LINEAR;
    near(&fcu, &[(0.75, 5.5), (0.5, 4.0), (-1.5, -8.0), (2.75, 17.5), (3.5, 22.0)]);
    with_free_handles(&mut free);
    free.extend = FCURVE_EXTRAPOLATE_LINEAR;
    near(&free, &[(0.75, 6.311441), (-0.5, 2.8686447), (2.75, 18.81946), (3.5, 24.63892)]);
    for mut f in [fcu, free] {
        f.extend = FCURVE_EXTRAPOLATE_CONSTANT;
        near(&f, &[(0.75, 7.0), (-1.5, 7.0), (2.75, 13.0), (3.5, 13.0)]);
    }
}

#[test]
fn subdivide_handles() {
    let mut fcu = curve(&[[1.0, 0.0], [13.0, 2.0]]);
    let [prev, next] = fcu.bezt.as_mut_slice() else { panic!() };
    prev.vec = [[-5.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 4.0, 0.0]];
    next.vec = [[13.0, -2.0, 0.0], [13.0, 2.0, 0.0], [16.0, -3.0, 0.0]];
    // A key exactly on the curve.
    let mut new: BezTriple = bytemuck::Zeroable::zeroed();
    new.vec[1] = [7.375, 1.0, 0.0];
    (new.h1, new.h2, new.ipo) = (HD_AUTO_ANIM, HD_AUTO_ANIM, BEZT_IPO_BEZ);
    eq(fcurve_bezt_subdivide_handles(&mut new, prev, next).unwrap(), 0.0);
    let want = [
        (&*prev, [[-5.0, 0.0], [1.0, 0.0], [1.5, 2.0]]),
        (&*next, [[13.0, 0.0], [13.0, 2.0], [16.0, -3.0]]),
        (&new, [[4.5, 1.5], [7.375, 1.0], [10.25, 0.5]]),
    ];
    for (b, want) in want {
        for (v, w) in b.vec.iter().zip(want) {
            eq(v[0], w[0]);
            eq(v[1], w[1]);
        }
    }
}

#[test]
fn active_keyframe() {
    let mut fcu = FCurve::new();
    assert_eq!(fcurve_active_keyframe_index(&fcu), None);
    let settings = KeyframeSettings::new(None);
    for (i, k) in [[1.0, 7.5], [8.0, 15.0], [14.0, 8.2]].into_iter().enumerate() {
        insert_vert_fcurve(&mut fcu, k, &settings, INSERTKEY_NOFLAGS);
        assert_eq!(fcurve_active_keyframe_index(&fcu), Some(i));
    }
    fcurve_active_keyframe_set(&mut fcu, None);
    assert_eq!(fcu.active_keyframe_index, FCURVE_ACTIVE_KEYFRAME_NONE);
    fcurve_active_keyframe_set(&mut fcu, Some(2));
    assert_eq!(fcurve_active_keyframe_index(&fcu), Some(2));
    // Only a selected key counts.
    (fcu.bezt[2].f1, fcu.bezt[2].f2, fcu.bezt[2].f3) = (0, 0, 0);
    assert_eq!(fcurve_active_keyframe_index(&fcu), None);
    fcurve_active_keyframe_set(&mut fcu, Some(4));
    assert_eq!(fcu.active_keyframe_index, FCURVE_ACTIVE_KEYFRAME_NONE);
    for out in [-20, 3] {
        fcu.active_keyframe_index = out;
        assert_eq!(fcurve_active_keyframe_index(&fcu), None);
    }
}

#[test]
fn moving_keys_with_their_handles() {
    let mut fcu = curve(&[[1.0, 7.5], [8.0, 15.0], [14.0, 8.2]]);
    let check = |b: &BezTriple, want: [[f32; 2]; 3]| {
        for (v, w) in b.vec.iter().zip(want) {
            eq(v[0], w[0]);
            eq(v[1], w[1]);
        }
    };
    check(&fcu.bezt[1], [[5.2671194, 15.0], [8.0, 15.0], [10.342469, 15.0]]);
    keyframe_move_value_with_handles(&mut fcu.bezt[1], 47.0);
    check(&fcu.bezt[1], [[5.2671194, 47.0], [8.0, 47.0], [10.342469, 47.0]]);
    keyframe_move_value_with_handles(&mut fcu.bezt[1], 15.0);
    keyframe_move_time_with_handles(&mut fcu.bezt[1], 47.0);
    check(&fcu.bezt[1], [[44.26712, 15.0], [47.0, 15.0], [49.34247, 15.0]]);
}

fn five_keys() -> FCurve {
    let mut fcu = curve(&[[1.0, 7.5], [4.0, -15.0], [8.0, 15.0], [14.0, 8.2], [18.2, -20.0]]);
    fcurve_deselect_all_keys(&mut fcu);
    fcu
}

#[test]
fn ranges() {
    let mut fcu = five_keys();
    assert_eq!(fcurve_calc_range(&fcu, false), Some([1.0, 18.2]));
    assert_eq!(fcurve_calc_range(&fcu, true), None);
    fcu.bezt[1].f2 |= BEZT_FLAG_SELECT;
    fcu.bezt[3].f2 |= BEZT_FLAG_SELECT;
    assert_eq!(fcurve_calc_range(&fcu, true), Some([4.0, 14.0]));
    fcurve_store_samples(&mut fcu, 1, 20);
    assert_eq!(fcurve_calc_range(&fcu, true), Some([1.0, 20.0]));
}

#[test]
fn bounds() {
    let mut fcu = five_keys();
    fcu.bezt[0].vec[0][0] = -5.0;
    fcu.bezt[4].vec[2][0] = 25.0;
    let is = |b: Option<rctf>, x: [f32; 2], y: [f32; 2]| {
        let b = b.expect("bounds");
        for (a, b) in [(b.xmin, x[0]), (b.xmax, x[1]), (b.ymin, y[0]), (b.ymax, y[1])] {
            eq(a, b);
        }
    };
    let key = |fcu: &FCurve, i: usize, p: usize| [fcu.bezt[i].vec[p][0], fcu.bezt[i].vec[p][1]];
    is(fcurve_calc_bounds(&fcu, false, false, None), [1.0, 18.2], [-20.0, 15.0]);
    assert!(fcurve_calc_bounds(&fcu, true, false, None).is_none());
    fcu.bezt[1].f2 |= BEZT_FLAG_SELECT;
    fcu.bezt[3].f2 |= BEZT_FLAG_SELECT;
    is(fcurve_calc_bounds(&fcu, true, false, None), [4.0, 14.0], [-15.0, 8.2]);
    is(fcurve_calc_bounds(&fcu, false, true, None), [-5.0, 25.0], [-20.0, 15.0]);
    // In a range of frames.
    assert!(fcurve_calc_bounds(&fcu, false, false, Some([25.0, 30.0])).is_none());
    is(fcurve_calc_bounds(&fcu, false, false, Some([0.0, 18.2])), [1.0, 14.0], [-15.0, 15.0]);
    is(fcurve_calc_bounds(&fcu, false, true, Some([0.0, 18.2])), [-5.0, key(&fcu, 3, 2)[0]], [-15.0, 15.0]);
    let (left, right) = (key(&fcu, 3, 0), key(&fcu, 3, 2));
    is(fcurve_calc_bounds(&fcu, true, true, Some([8.0, 18.2])), [left[0], right[0]], [right[1], left[1]]);
    fcurve_store_samples(&mut fcu, 1, 20);
    is(fcurve_calc_bounds(&fcu, false, false, None), [1.0, 20.0], [-20.0, 15.0]);
    is(fcurve_calc_bounds(&fcu, false, false, Some([8.0, 20.0])), [8.0, 20.0], [-20.0, 15.0]);
    assert!(fcurve_calc_bounds(&fcu, false, false, Some([20.1, 30.0])).is_none());
}

fn set_key(fcu: &mut FCurve, i: usize, x: f32, y: f32) {
    fcu.bezt[i].vec = [[x - 0.5, y, 0.0], [x, y, 0.0], [x + 0.5, y, 0.0]];
}

/// `testcurve_with_duplicates`.
fn with_duplicates() -> FCurve {
    let mut fcu = FCurve::new();
    fcu.bezt = vec![bytemuck::Zeroable::zeroed(); 10];
    let keys = [
        (1.0, 1.0),
        (327.16, 1.0),
        (7.0, 1.0),
        (47.0, 1.0),
        (7.0, 2.0),
        (47.0, 2.0),
        (47.0 + BEZT_BINARYSEARCH_THRESH, 3.0),
        (7.0, 3.0),
        (3.0, 1.0),
        (2.0, 1.0),
    ];
    for (i, (x, y)) in keys.into_iter().enumerate() {
        set_key(&mut fcu, i, x, y);
    }
    fcu
}

fn are(fcu: &FCurve, want: &[(f32, f32)]) {
    let got: Vec<(f32, f32)> = fcu.bezt.iter().map(|b| (b.vec[1][0], b.vec[1][1])).collect();
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g.0 - w.0).abs() < 1e-3 && (g.1 - w.1).abs() < 1e-3, "{got:?} instead of {want:?}");
    }
}

#[test]
fn sorting_is_stable() {
    let mut fcu = with_duplicates();
    sort_time_fcurve(&mut fcu);
    let close = 47.0 + BEZT_BINARYSEARCH_THRESH;
    let want = [
        (1.0, 1.0),
        (2.0, 1.0),
        (3.0, 1.0),
        (7.0, 1.0),
        (7.0, 2.0),
        (7.0, 3.0),
        (47.0, 1.0),
        (47.0, 2.0),
        (close, 3.0),
        (327.16, 1.0),
    ];
    are(&fcu, &want);
}

#[test]
fn deduplicating() {
    let dedup = |mut fcu: FCurve| {
        sort_time_fcurve(&mut fcu);
        fcurve_deduplicate_keys(&mut fcu);
        fcu
    };
    let want = [(1.0, 1.0), (2.0, 1.0), (3.0, 1.0), (7.0, 3.0), (47.0, 3.0), (327.16, 1.0)];
    are(&dedup(with_duplicates()), &want);
    // At both ends.
    let mut fcu = with_duplicates();
    for (i, x, y) in [(0, 1.0, 1.0), (1, 1.0, 2.0), (8, 327.16, 1.0), (9, 327.16, 2.0)] {
        set_key(&mut fcu, i, x, y);
    }
    are(&dedup(fcu), &[(1.0, 2.0), (7.0, 3.0), (47.0, 3.0), (327.16, 2.0)]);
    // Whole frames are preferred to those beside them.
    let mut fcu = with_duplicates();
    set_key(&mut fcu, 3, 47.0 - BEZT_BINARYSEARCH_THRESH, 1.0);
    are(&dedup(fcu), &want);
}
