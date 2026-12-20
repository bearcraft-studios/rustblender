// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve_nurbs.cc (v5.3.1).

//! NURBS curves: points that each pull at the curve over a stretch of it that the knots give.

use crate::attribute_math::{Kind, mix};

/// `KnotsMode`, with the numbers files have.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnotsMode {
    Normal = 0,
    /// Goes through the first and last point.
    Endpoint = 1,
    /// Knots several times over, which makes pieces of Bezier curves.
    Bezier = 2,
    EndpointBezier = 3,
    Custom = 4,
}

impl KnotsMode {
    #[must_use]
    pub fn from_dna(v: i8) -> Self {
        match v {
            1 => Self::Endpoint,
            2 => Self::Bezier,
            3 => Self::EndpointBezier,
            4 => Self::Custom,
            _ => Self::Normal,
        }
    }

    fn is_bezier(self) -> bool {
        matches!(self, Self::Bezier | Self::EndpointBezier)
    }

    fn is_end_point(self) -> bool {
        matches!(self, Self::Endpoint | Self::EndpointBezier)
    }
}

/// How a curve is made of its points.
#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub points_num: i32,
    pub order: i8,
    pub cyclic: bool,
    pub resolution: i32,
    pub knots_mode: KnotsMode,
}

impl Params {
    fn order(self) -> i32 {
        i32::from(self.order)
    }

    /// `check_valid_eval_params`: curves for which it isn't so are drawn from point to point.
    #[must_use]
    pub fn is_valid(self) -> bool {
        let (points, order) = (self.points_num, self.order());
        if points < order || order < 2 || self.resolution < 1 {
            return false;
        }
        if self.knots_mode.is_bezier() {
            if self.knots_mode == KnotsMode::Bezier && points <= order {
                return false;
            }
            return !self.cyclic || points % (order - 1) == 0;
        }
        true
    }

    /// `knots_num`.
    #[must_use]
    pub fn knots_num(self) -> i32 {
        self.control_points_num() + self.order()
    }

    /// `control_points_num`: with those a cyclic curve has twice.
    #[must_use]
    pub fn control_points_num(self) -> i32 {
        self.points_num + if self.cyclic { self.order() - 1 } else { 0 }
    }

    /// `calc_nonzero_knot_spans`.
    fn nonzero_knot_spans(self) -> i32 {
        let (order, mode) = (self.order(), self.knots_mode);
        let repeat_inner = if mode.is_bezier() { order - 1 } else { 1 };
        let before_geometry = order + i32::from(mode.is_bezier() && !mode.is_end_point() && order > 2);
        let after_geometry = order - 1 + if self.cyclic && mode == KnotsMode::Endpoint { order - 2 } else { 0 };
        let geometry = self.knots_num() - before_geometry - after_geometry;
        (geometry + repeat_inner - 1) / repeat_inner
    }

    /// The spans of `knots` that aren't empty, as the number of the knot before them.
    fn breakpoints(self, knots: &[f32]) -> impl Iterator<Item = usize> {
        let usize = |x: i32| usize::try_from(x).unwrap_or(0);
        (usize(self.order() - 1)..usize(self.control_points_num()))
            .filter(move |&i| matches!((knots.get(i), knots.get(i + 1)), (Some(a), Some(b)) if b - a > 0.0))
    }

    /// `calculate_evaluated_num`. `custom_knots` are those of [`KnotsMode::Custom`], if there are any.
    #[must_use]
    pub fn calculate_evaluated_num(self, custom_knots: &[f32]) -> i32 {
        if !self.is_valid() {
            return self.points_num;
        }
        let spans = if self.knots_mode == KnotsMode::Custom && !custom_knots.is_empty() {
            self.breakpoints(custom_knots).count() as i32
        } else {
            self.nonzero_knot_spans()
        };
        self.resolution * spans + i32::from(!self.cyclic)
    }

    /// `calculate_knots`.
    #[must_use]
    pub fn calculate_knots(self) -> Vec<f32> {
        let order = self.order();
        let usize = |x: i32| usize::try_from(x).unwrap_or(0);
        let (is_bezier, is_end_point) = (self.knots_mode.is_bezier(), self.knots_mode.is_end_point());
        let repeat_inner = if is_bezier { order - 1 } else { 1 };
        let head = match (is_end_point, is_bezier) {
            (true, _) => order - i32::from(self.cyclic),
            (false, true) => repeat_inner.min(2),
            (false, false) => 1,
        };
        let tail = match (self.cyclic, is_end_point) {
            (true, _) => 2 * order - 1,
            (false, true) => order,
            (false, false) => 0,
        };
        let size = usize(self.knots_num());
        let body = size.saturating_sub(usize(tail));
        let mut knots = Vec::with_capacity(size);
        let mut left = head;
        let mut current = 0.0_f32;
        if is_end_point && self.cyclic {
            knots.push(current);
            current += 1.0;
        }
        while knots.len() < body {
            knots.push(current);
            left -= 1;
            if left == 0 {
                current += 1.0;
                left = repeat_inner;
            }
        }
        // The end goes on as the start does.
        let first = knots.first().copied().unwrap_or(0.0);
        for i in 0..usize(tail) {
            knots.push(current + (knots.get(i).copied().unwrap_or(0.0) - first));
        }
        knots
    }

    /// `load_curve_knots`: those of the mode, or the curve's own.
    #[must_use]
    pub fn load_knots(self, custom_knots: &[f32]) -> Vec<f32> {
        if self.knots_mode != KnotsMode::Custom {
            return self.calculate_knots();
        }
        // `copy_custom_knots`: a cyclic curve's last ones follow from the first.
        let mut knots = custom_knots.to_vec();
        knots.resize(usize::try_from(self.knots_num()).unwrap_or(0), 0.0);
        if self.cyclic {
            let order = usize::try_from(self.order).unwrap_or(0);
            let at = |i: usize| knots.get(i).copied().unwrap_or(0.0);
            let shift = custom_knots.last().copied().unwrap_or(0.0) - at(order.saturating_sub(1));
            let tail: Vec<f32> = (0..order.saturating_sub(1)).map(|i| at(order + i) + shift).collect();
            let start = knots.len().saturating_sub(tail.len());
            knots.truncate(start);
            knots.extend(tail);
        }
        knots
    }
}

/// `calculate_multiplicity_sequence`: how often each knot is there.
#[must_use]
pub fn calculate_multiplicity_sequence(knots: &[f32]) -> Vec<i32> {
    knots.chunk_by(|a, b| a == b).map(|same| same.len() as i32).collect()
}

/// `BasisCache`: for each evaluated point how much the points near it have, and which is the first of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BasisCache {
    pub weights: Vec<f32>,
    pub start_indices: Vec<i32>,
}

/// `calculate_basis_for_point` (the Cox-de Boor formula), for `order` points.
fn calculate_basis_for_point(knots: &[f32], order: usize, parameter: f32, span: usize, weights: &mut Vec<f32>) {
    let at = |i: usize| knots.get(i).copied().unwrap_or(0.0);
    let left = |j: usize| parameter - at(span + 1 - j);
    let right = |j: usize| at(span + j) - parameter;
    let start = weights.len();
    weights.push(1.0);
    for j in 1..order {
        let mut saved = 0.0;
        for (r, w) in weights.iter_mut().skip(start).enumerate() {
            let temp = *w / (right(r + 1) + left(j - r));
            *w = saved + right(r + 1) * temp;
            saved = left(j - r) * temp;
        }
        weights.push(saved);
    }
}

/// `calculate_basis_cache`; `None` for curves that aren't valid.
#[must_use]
pub fn calculate_basis_cache(params: Params, evaluated_num: i32, knots: &[f32]) -> Option<BasisCache> {
    let order = usize::try_from(params.order).ok().filter(|_| params.is_valid())?;
    let evaluated_num = usize::try_from(evaluated_num).unwrap_or(0);
    let mut basis = BasisCache {
        weights: Vec::with_capacity(evaluated_num * order),
        start_indices: Vec::with_capacity(evaluated_num),
    };
    let mut add = |parameter: f32, span: usize| {
        calculate_basis_for_point(knots, order, parameter, span, &mut basis.weights);
        basis.start_indices.push((span + 1 - order) as i32);
    };
    let mut last_span = None;
    for span in params.breakpoints(knots) {
        let at = |i: usize| knots.get(i).copied().unwrap_or(0.0);
        let step = (at(span + 1) - at(span)) / params.resolution as f32;
        (0..params.resolution).for_each(|i| add(at(span) + i as f32 * step, span));
        last_span = Some(span);
    }
    if let Some(span) = last_span.filter(|_| !params.cyclic) {
        let end = usize::try_from(params.control_points_num()).ok().and_then(|i| knots.get(i));
        add(end.copied().unwrap_or(0.0), span);
    }
    Some(basis)
}

/// `interpolate_to_evaluated`: with `control_weights`, each point also pulls as much as its weight says.
pub fn interpolate_to_evaluated<K: Kind>(
    basis: Option<&BasisCache>,
    order: i8,
    control_weights: Option<&[f32]>,
    src: &[K::Value],
    dst: &mut [K::Value],
) {
    let order = usize::try_from(order).unwrap_or(1).max(1);
    let Some(basis) = basis else {
        dst.iter_mut().zip(src).for_each(|(d, &s)| *d = s);
        return;
    };
    if src.is_empty() {
        return;
    }
    for ((out, weights), &start) in dst.iter_mut().zip(basis.weights.chunks_exact(order)).zip(&basis.start_indices) {
        let points = (usize::try_from(start).unwrap_or(0)..).map(|i| i % src.len());
        *out = mix::<K>(points.zip(weights).filter_map(|(i, &w)| {
            let w = match control_weights {
                Some(control) => w * control.get(i)?,
                None => w,
            };
            Some((*src.get(i)?, w))
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attribute_math::Float;

    fn params(points_num: i32, order: i8, cyclic: bool, knots_mode: KnotsMode) -> Params {
        Params { points_num, order, cyclic, resolution: 4, knots_mode }
    }

    #[test]
    fn knots_of_each_mode() {
        use KnotsMode::{Bezier, Endpoint, EndpointBezier, Normal};
        for (mode, cyclic, want) in [
            (Normal, false, vec![0, 1, 2, 3, 4, 5, 6, 7, 8]),
            (Endpoint, false, vec![0, 0, 0, 0, 1, 2, 2, 2, 2]),
            (Bezier, false, vec![0, 0, 1, 1, 1, 2, 2, 2, 3]),
            (EndpointBezier, false, vec![0, 0, 0, 0, 1, 1, 1, 1, 1]),
            (Normal, true, vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        ] {
            let knots = params(5, 4, cyclic, mode).calculate_knots();
            assert_eq!(knots, want.iter().map(|&k| k as f32).collect::<Vec<_>>(), "{mode:?}");
        }
        assert_eq!(calculate_multiplicity_sequence(&[0.0, 0.0, 1.0, 2.0, 2.0, 2.0]), [2, 1, 3]);
    }

    #[test]
    fn weights_add_up_to_one() {
        for (points, order, cyclic, mode) in [
            (5, 4, false, KnotsMode::Normal),
            (5, 3, true, KnotsMode::Normal),
            (6, 4, false, KnotsMode::Endpoint),
            (7, 4, false, KnotsMode::EndpointBezier),
            (6, 4, true, KnotsMode::Endpoint),
            (6, 4, true, KnotsMode::EndpointBezier),
        ] {
            let p = params(points, order, cyclic, mode);
            let num = p.calculate_evaluated_num(&[]);
            let basis = calculate_basis_cache(p, num, &p.calculate_knots()).unwrap();
            assert_eq!(basis.start_indices.len(), num as usize, "{p:?}");
            for weights in basis.weights.chunks(order as usize) {
                assert!((weights.iter().sum::<f32>() - 1.0).abs() < 1e-5, "{p:?} {weights:?}");
            }
            if mode == KnotsMode::Endpoint && !cyclic {
                let src: Vec<f32> = (0..points).map(|i| (i * i) as f32 + 1.0).collect();
                let mut dst = vec![0.0; num as usize];
                interpolate_to_evaluated::<Float>(Some(&basis), order, None, &src, &mut dst);
                assert!((dst[0] - src[0]).abs() < 1e-5 && (dst[dst.len() - 1] - src[src.len() - 1]).abs() < 1e-5);
            }
        }
        assert!(calculate_basis_cache(params(3, 4, false, KnotsMode::Normal), 3, &[]).is_none());
    }
}
