// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curves_geometry.cc and BKE_curves.hh (v5.3.1).

//! `CurvesGeometry`: curves of every type with their attributes, what hair, Grease Pencil and geometry
//! nodes work with, and what the older curve objects are turned into. [`EvaluatedCurves`] is how they
//! look: points close enough to draw straight lines between.

use crate::attribute_math::{self, Kind, map_attr_values};
use crate::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute, AttributeStorage};
use crate::curve_bezier::{self as bezier, HandleType};
use crate::curve_nurbs::{self as nurbs, BasisCache, KnotsMode, Params};
use crate::curve_poly::{self as poly, rotate_direction_around_axis};
use crate::{curve_catmull_rom as catmull_rom, mesh::MeshError};
use blenlib::length_parameterize::accumulate_lengths;
use blenlib::math_vector::{add_v3, sub_v3};
use blenlib::math_vector_types::normalize;
use blenlib::offset_indices::OffsetIndices;
use blenlib::threading::{parallel_blocks, parallel_map};
use blenlib::{Float3, Float4x4, bounds};
use blenloader::{BlockRef, cast_slice};
use std::borrow::Cow;
use std::ops::Range;

/// `CurveType`, with the numbers files have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i8)]
pub enum CurveType {
    CatmullRom = 0,
    Poly = 1,
    Bezier = 2,
    Nurbs = 3,
}

impl CurveType {
    /// From the number in an attribute; ones that don't exist count as [`Self::Poly`]
    /// (`sanitize_curve_types`).
    #[must_use]
    pub fn from_dna(v: i8) -> Self {
        match v {
            0 => Self::CatmullRom,
            2 => Self::Bezier,
            3 => Self::Nurbs,
            _ => Self::Poly,
        }
    }
}

/// `NormalMode`: how the directions across a curve come about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum NormalMode {
    MinimumTwist = 0,
    ZUp = 1,
    /// From the attribute `custom_normal`.
    Free = 2,
}

/// The values of an attribute as the original's `VArray`: one for all, or one each.
#[derive(Clone, Copy, Debug)]
pub enum Values<'a, T> {
    Single(T),
    Span(&'a [T]),
}

impl<'a, T: Copy + Default> Values<'a, T> {
    #[must_use]
    pub fn get(&self, i: usize) -> T {
        match self {
            Self::Single(v) => *v,
            Self::Span(v) => v.get(i).copied().unwrap_or_default(),
        }
    }

    /// Those of some elements.
    #[must_use]
    pub fn slice(&self, range: Range<usize>) -> Cow<'a, [T]> {
        match *self {
            Self::Single(v) => Cow::Owned(vec![v; range.len()]),
            Self::Span(v) => Cow::Borrowed(v.get(range).unwrap_or(&[])),
        }
    }
}

/// Rust types attributes of which can be read and written here.
pub trait AttrElement: Copy + Default + 'static {
    fn values<'v>(values: &'v AttrValues<'_>) -> Option<&'v [Self]>;
    fn wrap(values: Vec<Self>) -> AttrValues<'static>;
}

macro_rules! elements {
    ($($t:ty, $name:ident;)+) => {$(
        impl AttrElement for $t {
            fn values<'v>(values: &'v AttrValues<'_>) -> Option<&'v [Self]> {
                match values {
                    AttrValues::$name(v) => Some(v),
                    _ => None,
                }
            }
            fn wrap(values: Vec<Self>) -> AttrValues<'static> {
                AttrValues::$name(Cow::Owned(values))
            }
        }
    )+};
}

elements! {
    u8, Bool;
    i8, Int8;
    i32, Int32;
    f32, Float;
    [f32; 2], Float2;
    Float3, Float3;
}

/// `CurvesGeometry`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry<'a> {
    /// Where the points of each curve start, and their number at the end.
    pub curve_offsets: Cow<'a, [i32]>,
    pub attributes: AttributeStorage<'a>,
    /// The knots of NURBS curves with [`KnotsMode::Custom`], one curve after another.
    pub custom_knots: Cow<'a, [f32]>,
}

/// The first `n` of some values from a file.
fn first<T: Copy>(mut values: Cow<'_, [T]>, n: usize) -> Cow<'_, [T]> {
    match &mut values {
        Cow::Borrowed(v) => *v = v.get(..n).unwrap_or(v),
        Cow::Owned(v) => v.truncate(n),
    }
    values
}

impl<'a> CurvesGeometry<'a> {
    /// From the ID block of a `Curves` (code `CV`).
    pub fn read(block: BlockRef<'a>) -> Result<Self, MeshError> {
        let id = block.first().filter(|id| id.st.name == "Curves");
        let id = id.ok_or_else(|| MeshError("not a block of curves".into()))?;
        let geometry = id.sub("geometry").ok_or_else(|| MeshError("curves without geometry".into()))?;
        let count = |name: &str| geometry.int(name).and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
        // (Files still have the older names.)
        let (points, curves) = (count("point_size"), count("curve_size"));
        let offsets: Cow<'a, [i32]> = match geometry.deref("curve_offsets") {
            Some(b) if curves > 0 => first(cast_slice(b.data()), curves + 1),
            _ => Cow::Borrowed(&[]),
        };
        let ends = (offsets.first().copied(), offsets.last().copied());
        let whole = offsets.is_empty() || ends == (Some(0), i32::try_from(points).ok());
        if !whole || !offsets.is_sorted() {
            return Err(MeshError(format!("{}: curves out of order", block.id_name())));
        }
        let knots: Cow<'a, [f32]> = geometry.deref("custom_knots").map_or(Cow::Borrowed(&[]), |b| cast_slice(b.data()));
        Ok(CurvesGeometry {
            curve_offsets: offsets,
            attributes: AttributeStorage::read_curves(&geometry, points, curves),
            custom_knots: first(knots, count("custom_knot_num")),
        })
    }

    #[must_use]
    pub fn points_by_curve(&self) -> OffsetIndices<'_> {
        OffsetIndices::new(&self.curve_offsets)
    }

    #[must_use]
    pub fn curves_num(&self) -> usize {
        self.points_by_curve().len()
    }

    #[must_use]
    pub fn points_num(&self) -> usize {
        self.points_by_curve().total_size()
    }

    /// `get_varray_attribute`: an attribute's values, or `default` for all where there is none of that type.
    #[must_use]
    pub fn values<T: AttrElement>(&self, name: &str, domain: AttrDomain, default: T) -> Values<'_, T> {
        let attribute = self.attributes.lookup(name).filter(|a| a.domain == domain);
        let found = attribute.and_then(|a| match &a.data {
            AttrData::Array(v) => T::values(v).map(Values::Span),
            AttrData::Single(v) => T::values(v).and_then(|v| v.first().copied()).map(Values::Single),
        });
        found.unwrap_or(Values::Single(default))
    }

    /// `get_span_attribute`: an attribute of the points, if there is one of that type.
    #[must_use]
    pub fn point_values<T: AttrElement>(&self, name: &str) -> Option<Cow<'_, [T]>> {
        let attribute = self.attributes.lookup(name).filter(|a| a.domain == AttrDomain::Point)?;
        match &attribute.data {
            AttrData::Array(v) => T::values(v).map(Cow::Borrowed),
            AttrData::Single(v) => Some(Cow::Owned(vec![*T::values(v)?.first()?; self.points_num()])),
        }
    }

    /// Puts new values for each element in the place of an attribute.
    pub fn set<T: AttrElement>(&mut self, name: &str, domain: AttrDomain, values: Vec<T>) {
        let data = AttrData::Array(T::wrap(values));
        match self.attributes.lookup_mut(name) {
            Some(a) => (a.domain, a.data) = (domain, data),
            None => {
                self.attributes.add(Attribute { name: name.into(), domain, data });
            }
        }
    }

    #[must_use]
    pub fn positions(&self) -> Cow<'_, [Float3]> {
        self.point_values("position").unwrap_or(Cow::Borrowed(&[]))
    }

    #[must_use]
    pub fn curve_type(&self, curve: usize) -> CurveType {
        CurveType::from_dna(self.values("curve_type", AttrDomain::Curve, 0_i8).get(curve))
    }

    #[must_use]
    pub fn cyclic(&self) -> Values<'_, u8> {
        self.values("cyclic", AttrDomain::Curve, 0)
    }

    #[must_use]
    pub fn resolution(&self) -> Values<'_, i32> {
        self.values("resolution", AttrDomain::Curve, 12)
    }

    #[must_use]
    pub fn radius(&self) -> Values<'_, f32> {
        self.values("radius", AttrDomain::Point, 0.01)
    }

    #[must_use]
    pub fn tilt(&self) -> Values<'_, f32> {
        self.values("tilt", AttrDomain::Point, 0.0)
    }

    /// The types of the left and the right handles of some points.
    fn handle_types(&self, points: &Range<usize>) -> [Cow<'_, [i8]>; 2] {
        ["handle_type_left", "handle_type_right"]
            .map(|name| self.values(name, AttrDomain::Point, 0_i8).slice(points.clone()))
    }

    /// `nurbs_custom_knots_by_curve`: where the knots of each curve are in [`Self::custom_knots`].
    #[must_use]
    pub fn custom_knots_offsets(&self) -> Vec<i32> {
        let orders = self.values("nurbs_order", AttrDomain::Curve, 4_i8);
        let modes = self.values("knots_mode", AttrDomain::Curve, 0_i8);
        let mut end = 0;
        let ends = self.points_by_curve().iter().enumerate().map(|(i, points)| {
            if self.curve_type(i) == CurveType::Nurbs && KnotsMode::from_dna(modes.get(i)) == KnotsMode::Custom {
                end += points.len() as i32 + i32::from(orders.get(i));
            }
            end
        });
        std::iter::once(0).chain(ends).collect()
    }

    /// `point_to_curve_map`.
    #[must_use]
    pub fn point_to_curve_map(&self) -> Vec<i32> {
        blenlib::offset_indices::build_reverse_map(self.points_by_curve())
    }

    /// The places of the handles, when there are both.
    fn handles(&self) -> Option<(Vec<Float3>, Vec<Float3>)> {
        Some((self.point_values("handle_left")?.into_owned(), self.point_values("handle_right")?.into_owned()))
    }

    /// New places for the handles of each Bezier curve: `place` gets the number of the curve, its points and
    /// the places of their handles.
    fn place_handles(&mut self, place: impl Fn(&Self, usize, Range<usize>, [&mut [Float3]; 2])) {
        let Some((mut left, mut right)) = self.handles() else { return };
        for (i, points) in self.points_by_curve().iter().enumerate() {
            if self.curve_type(i) == CurveType::Bezier
                && let (Some(left), Some(right)) = (left.get_mut(points.clone()), right.get_mut(points.clone()))
            {
                place(self, i, points, [left, right]);
            }
        }
        self.set("handle_left", AttrDomain::Point, left);
        self.set("handle_right", AttrDomain::Point, right);
    }

    /// `calculate_bezier_auto_handles`: puts handles that follow from the points where they belong.
    pub fn calculate_bezier_auto_handles(&mut self) {
        self.place_handles(|curves, i, points, [left, right]| {
            let [types_left, types_right] = curves.handle_types(&points);
            let positions = curves.positions();
            let positions = positions.get(points).unwrap_or(&[]);
            let types = [&types_left[..], &types_right];
            bezier::calculate_auto_handles(curves.cyclic().get(i) != 0, types, positions, left, right);
        });
    }

    /// `calculate_bezier_aligned_handles`: turns handles that are both aligned to be in line.
    pub fn calculate_bezier_aligned_handles(&mut self) {
        self.place_handles(|curves, _, points, [left, right]| {
            let [types_left, types_right] = curves.handle_types(&points);
            let align = |&t: &i8| HandleType::from_dna(t) == HandleType::Align;
            let both = types_left.iter().zip(&types_right[..]).map(|(l, r)| align(l) && align(r));
            let positions = curves.positions();
            let positions = positions.get(points).unwrap_or(&[]);
            for (((&position, l), r), both) in positions.iter().zip(left).zip(right).zip(both) {
                if both {
                    (*l, *r) = bezier::calculate_align_both_handles(position, *l, *r);
                }
            }
        });
    }

    /// `CurvesGeometry::translate`.
    pub fn translate(&mut self, translation: Float3) {
        if translation != [0.0; 3] {
            self.move_points(|p| add_v3(p, translation));
        }
    }

    /// `CurvesGeometry::transform`. (Custom normals always get their length of one again; the original leaves
    /// that out where the matrix doesn't change it.)
    pub fn transform(&mut self, matrix: &Float4x4) {
        self.move_points(|p| matrix.transform_point(p));
        // Normals stay at a right angle to what they are of.
        if let Some(inverted) = matrix.to_3x3().inverted() {
            let to = inverted.transposed();
            self.map_points("custom_normal", |n| normalize(to.mul_v3(n)));
        }
    }

    fn move_points(&mut self, to: impl Fn(Float3) -> Float3) {
        for name in ["position", "handle_left", "handle_right"] {
            self.map_points(name, &to);
        }
    }

    fn map_points(&mut self, name: &str, to: impl Fn(Float3) -> Float3) {
        let values: Option<Vec<Float3>> = self.point_values(name).map(|v| v.iter().map(|&p: &Float3| to(p)).collect());
        if let Some(values) = values {
            self.set(name, AttrDomain::Point, values);
        }
    }

    /// `CurvesGeometry::reverse_curves`: runs some curves the other way.
    pub fn reverse_curves(&mut self, curves: &[usize]) {
        let offsets = self.curve_offsets.clone();
        let points: Vec<Range<usize>> = curves.iter().map(|&i| OffsetIndices::new(&offsets).group(i)).collect();
        let knots = self.custom_knots_offsets();
        for attribute in self.attributes.iter_mut().filter(|a| a.domain == AttrDomain::Point) {
            if let AttrData::Array(values) = &mut attribute.data {
                points.iter().for_each(|range| values.reverse_range(range.clone()));
            }
        }
        // What was on the left is on the right now.
        self.swap_points::<Float3>(["handle_left", "handle_right"], &points);
        self.swap_points::<i8>(["handle_type_left", "handle_type_right"], &points);
        if !self.custom_knots.is_empty() {
            let all = self.custom_knots.to_mut();
            for &i in curves {
                let Some(own) = all.get_mut(OffsetIndices::new(&knots).group(i)) else { continue };
                let last = own.last().copied().unwrap_or(0.0);
                own.reverse();
                own.iter_mut().for_each(|k| *k = last - *k);
            }
        }
    }

    /// Swaps two attributes of the points in some ranges.
    fn swap_points<T: AttrElement>(&mut self, names: [&str; 2], ranges: &[Range<usize>]) {
        let [a, b] = names.map(|name| self.point_values::<T>(name).map(Cow::into_owned));
        let (Some(mut a), Some(mut b)) = (a, b) else { return };
        for range in ranges {
            if let (Some(a), Some(b)) = (a.get_mut(range.clone()), b.get_mut(range.clone())) {
                a.swap_with_slice(b);
            }
        }
        let [name_a, name_b] = names;
        self.set(name_a, AttrDomain::Point, a);
        self.set(name_b, AttrDomain::Point, b);
    }

    /// `CurvesGeometry::bounds_min_max`: of the evaluated curves, with their thickness if asked for.
    #[must_use]
    pub fn bounds_min_max(&self, use_radius: bool) -> Option<(Float3, Float3)> {
        let evaluated = EvaluatedCurves::new(self);
        let positions = evaluated.positions();
        if !use_radius {
            return bounds::min_max(&positions);
        }
        let pad = |min: Float3, max: Float3, r: f32| (min.map(|x| x - r), max.map(|x| x + r));
        match self.radius() {
            Values::Single(r) => bounds::min_max(&positions).map(|(min, max)| pad(min, max, r)),
            Values::Span(radii) => {
                let radii = evaluated.interpolate_kind::<attribute_math::Float>(radii);
                positions.iter().zip(radii).map(|(&p, r)| pad(p, p, r)).reduce(bounds::merge)
            }
        }
    }
}

/// `math::almost_equal_relative`.
fn almost_equal_relative(a: Float3, b: Float3, epsilon_factor: f32) -> bool {
    !a.iter().zip(b).any(|(a, b)| (a - b).abs() > epsilon_factor * a.abs())
}

/// Curves as points with straight lines between them.
pub struct EvaluatedCurves<'c> {
    curves: &'c CurvesGeometry<'c>,
    offsets: Vec<i32>,
    /// For Bezier curves where each piece starts.
    bezier_offsets: Vec<Vec<i32>>,
    /// For NURBS curves; `None` for those that can't be evaluated.
    nurbs_basis: Vec<Option<BasisCache>>,
}

impl<'c> EvaluatedCurves<'c> {
    #[must_use]
    pub fn new(curves: &'c CurvesGeometry<'c>) -> Self {
        let n = curves.curves_num();
        let (cyclic, resolution) = (curves.cyclic(), curves.resolution());
        let orders = curves.values("nurbs_order", AttrDomain::Curve, 4_i8);
        let modes = curves.values("knots_mode", AttrDomain::Curve, 0_i8);
        let knots_offsets = curves.custom_knots_offsets();
        // `calculate_evaluated_offsets` and `ensure_nurbs_basis_cache`.
        let of_curve = |i: usize| {
            let points = curves.points_by_curve().group(i);
            let (cyclic, resolution) = (cyclic.get(i) != 0, resolution.get(i));
            match curves.curve_type(i) {
                CurveType::CatmullRom => {
                    let num = catmull_rom::calculate_evaluated_num(points.len(), cyclic, resolution);
                    (num as i32, Vec::new(), None)
                }
                CurveType::Poly => (points.len() as i32, Vec::new(), None),
                CurveType::Bezier => {
                    let [left, right] = curves.handle_types(&points);
                    let offsets = bezier::calculate_evaluated_offsets(&left, &right, cyclic, resolution);
                    (offsets.last().copied().unwrap_or(0), offsets, None)
                }
                CurveType::Nurbs => {
                    let params = Params {
                        points_num: points.len() as i32,
                        order: orders.get(i),
                        cyclic,
                        resolution,
                        knots_mode: KnotsMode::from_dna(modes.get(i)),
                    };
                    let custom = OffsetIndices::new(&knots_offsets).group(i);
                    let custom = curves.custom_knots.get(custom).unwrap_or(&[]);
                    let num = params.calculate_evaluated_num(custom);
                    let basis = || nurbs::calculate_basis_cache(params, num, &params.load_knots(custom));
                    (num, Vec::new(), params.is_valid().then(basis).flatten())
                }
            }
        };
        let mut end = 0;
        let mut offsets = Vec::with_capacity(n + 1);
        offsets.push(0);
        let (mut bezier_offsets, mut nurbs_basis) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for (num, bezier, basis) in parallel_map(n, 64, of_curve) {
            end += num;
            offsets.push(end);
            bezier_offsets.push(bezier);
            nurbs_basis.push(basis);
        }
        EvaluatedCurves { curves, offsets, bezier_offsets, nurbs_basis }
    }

    /// `evaluated_points_by_curve`.
    #[must_use]
    pub fn points_by_curve(&self) -> OffsetIndices<'_> {
        OffsetIndices::new(&self.offsets)
    }

    /// The curves themselves.
    #[must_use]
    pub fn curves(&self) -> &'c CurvesGeometry<'c> {
        self.curves
    }

    /// `bezier_evaluated_offsets_for_curve`: the evaluated point that each control point of a Bezier curve is.
    #[must_use]
    pub fn bezier_offsets(&self, curve: usize) -> &[i32] {
        self.bezier_offsets.get(curve).map_or(&[], Vec::as_slice)
    }

    /// Gives each curve its part of new values for the evaluated points, on many threads.
    fn build<T: Copy + Default + Send>(&self, fill: impl Fn(usize, &mut [T]) + Sync + Send) -> Vec<T> {
        let mut values = vec![T::default(); self.points_by_curve().total_size()];
        let mut rest = &mut values[..];
        let mut parts = Vec::with_capacity(self.curves.curves_num());
        for (i, points) in self.points_by_curve().iter().enumerate() {
            let (part, after) = std::mem::take(&mut rest).split_at_mut_checked(points.len()).unwrap_or_default();
            parts.push((i, part));
            rest = after;
        }
        parallel_blocks(parts, |(i, part)| fill(i, part));
        values
    }

    /// `evaluated_positions`.
    #[must_use]
    pub fn positions(&self) -> Vec<Float3> {
        let curves = self.curves;
        let positions = curves.positions();
        let handles = ["handle_left", "handle_right"].map(|name| curves.point_values::<Float3>(name));
        self.build(|i, dst| {
            let points = curves.points_by_curve().group(i);
            let src = positions.get(points.clone()).unwrap_or(&[]);
            if curves.curve_type(i) != CurveType::Bezier {
                self.interpolate_curve::<attribute_math::Float3>(i, src, dst);
            } else if let [Some(left), Some(right)] = &handles
                && let (Some(left), Some(right)) = (left.get(points.clone()), right.get(points))
            {
                // (Without handles they all are at the origin.)
                bezier::calculate_evaluated_positions(src, left, right, self.bezier_offsets(i), dst);
            }
        })
    }

    /// `evaluate_generic_data_for_curve`.
    fn interpolate_curve<K: Kind>(&self, curve: usize, src: &[K::Value], dst: &mut [K::Value]) {
        let curves = self.curves;
        match curves.curve_type(curve) {
            CurveType::CatmullRom => {
                let (cyclic, resolution) = (curves.cyclic().get(curve) != 0, curves.resolution().get(curve));
                catmull_rom::interpolate_to_evaluated::<K>(src, cyclic, resolution, dst);
            }
            CurveType::Poly => dst.iter_mut().zip(src).for_each(|(d, &s)| *d = s),
            CurveType::Bezier => bezier::interpolate_to_evaluated::<K>(src, self.bezier_offsets(curve), dst),
            CurveType::Nurbs => {
                let points = curves.points_by_curve().group(curve);
                let weights = match curves.values("nurbs_weight", AttrDomain::Point, 1.0_f32) {
                    Values::Single(_) if curves.attributes.lookup("nurbs_weight").is_none() => None,
                    weights => Some(weights.slice(points)),
                };
                let order = curves.values("nurbs_order", AttrDomain::Curve, 4_i8).get(curve);
                let basis = self.nurbs_basis.get(curve).and_then(Option::as_ref);
                nurbs::interpolate_to_evaluated::<K>(basis, order, weights.as_deref(), src, dst);
            }
        }
    }

    /// `interpolate_to_evaluated`: an attribute of the points at the evaluated ones.
    #[must_use]
    pub fn interpolate(&self, src: &AttrValues<'_>) -> AttrValues<'static> {
        map_attr_values!(src, K, v => self.interpolate_kind::<K>(v))
    }

    /// The same of values whose type is known.
    #[must_use]
    pub fn interpolate_kind<K: Kind>(&self, values: &[K::Value]) -> Vec<K::Value> {
        self.build(|i, dst| {
            let points = self.curves.points_by_curve().group(i);
            self.interpolate_curve::<K>(i, values.get(points).unwrap_or(&[]), dst);
        })
    }

    /// `evaluated_tangents`: the directions along the curves, `positions` being [`Self::positions`].
    #[must_use]
    pub fn tangents(&self, positions: &[Float3]) -> Vec<Float3> {
        let curves = self.curves;
        let cyclic = curves.cyclic();
        let points = curves.positions();
        let handles = ["handle_left", "handle_right"].map(|name| curves.point_values::<Float3>(name));
        self.build(|i, dst| {
            let cyclic = cyclic.get(i) != 0;
            poly::calculate_tangents(positions.get(self.points_by_curve().group(i)).unwrap_or(&[]), cyclic, dst);
            if curves.curve_type(i) != CurveType::Bezier || cyclic {
                return;
            }
            // The ends of a Bezier curve go where their handles do.
            let range = curves.points_by_curve().group(i);
            let ([Some(left), Some(right)], Some(last)) = (&handles, range.clone().last()) else { return };
            let at = |from: &[Float3], i: usize| from.get(i).copied().unwrap_or_default();
            let (handle, point) = (at(right, range.start), at(&points, range.start));
            if let Some(t) = dst.first_mut().filter(|_| !almost_equal_relative(handle, point, 1e-6)) {
                *t = normalize(sub_v3(handle, point));
            }
            let (handle, point) = (at(left, last), at(&points, last));
            if let Some(t) = dst.last_mut().filter(|_| !almost_equal_relative(handle, point, 1e-6)) {
                *t = normalize(sub_v3(point, handle));
            }
        })
    }

    /// `evaluated_normals`: the directions across the curves, `tangents` being [`Self::tangents`].
    #[must_use]
    pub fn normals(&self, tangents: &[Float3]) -> Vec<Float3> {
        let curves = self.curves;
        let cyclic = curves.cyclic();
        let modes = curves.values("normal_mode", AttrDomain::Curve, NormalMode::MinimumTwist as i8);
        let custom = curves.point_values::<Float3>("custom_normal");
        let tilt = curves.tilt();
        let use_tilt = !matches!(tilt, Values::Single(t) if t == 0.0);
        self.build(|i, dst| {
            let points = curves.points_by_curve().group(i);
            let tangents = tangents.get(self.points_by_curve().group(i)).unwrap_or(&[]);
            let mode = modes.get(i);
            if mode == NormalMode::MinimumTwist as i8 {
                poly::calculate_normals_minimum(tangents, cyclic.get(i) != 0, dst);
            } else if let Some(custom) = custom.as_ref().filter(|_| mode == NormalMode::Free as i8) {
                let src = custom.get(points.clone()).unwrap_or(&[]);
                self.interpolate_curve::<attribute_math::Float3>(i, src, dst);
                dst.iter_mut().for_each(|n| *n = normalize(*n));
            } else {
                poly::calculate_normals_z_up(tangents, dst);
            }
            if use_tilt {
                let mut tilts = vec![0.0; dst.len()];
                self.interpolate_curve::<attribute_math::Float>(i, &tilt.slice(points), &mut tilts);
                for ((n, &axis), angle) in dst.iter_mut().zip(tangents).zip(tilts) {
                    if axis != [0.0; 3] {
                        *n = rotate_direction_around_axis(*n, axis, angle);
                    }
                }
            }
        })
    }

    /// `evaluated_lengths_for_curve`: how far along the curve each point after the first is, `positions`
    /// being [`Self::positions`].
    #[must_use]
    pub fn lengths(&self, curve: usize, positions: &[Float3]) -> Vec<f32> {
        let points = positions.get(self.points_by_curve().group(curve)).unwrap_or(&[]);
        accumulate_lengths(points, self.curves.cyclic().get(curve) != 0)
    }
}

/// `set_handle_position`: moves one handle of a point, and the other one if it is to stay in line.
pub fn set_handle_position(
    position: Float3,
    [kind, kind_other]: [HandleType; 2],
    new_handle: Float3,
    handle: &mut Float3,
    handle_other: &mut Float3,
) {
    // Those follow from the points beside them.
    if matches!(kind, HandleType::Auto | HandleType::Vector) {
        return;
    }
    *handle = new_handle;
    if kind_other == HandleType::Align {
        *handle_other = bezier::calculate_aligned_handle(position, *handle, *handle_other);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curves(sizes: &[i32], kind: CurveType) -> CurvesGeometry<'static> {
        let mut offsets = vec![0];
        sizes.iter().for_each(|s| offsets.push(offsets[offsets.len() - 1] + s));
        let n = offsets[offsets.len() - 1];
        let mut c = CurvesGeometry { curve_offsets: offsets.into(), ..Default::default() };
        let positions: Vec<Float3> = (0..n).map(|i| [i as f32, (i % 3) as f32, 0.0]).collect();
        if kind == CurveType::Bezier {
            c.set("handle_left", AttrDomain::Point, positions.clone());
            c.set("handle_right", AttrDomain::Point, positions.clone());
        }
        c.set("position", AttrDomain::Point, positions);
        c.set("curve_type", AttrDomain::Curve, vec![kind as i8; sizes.len()]);
        c
    }

    #[test]
    fn curves_of_each_type_have_their_points() {
        for (kind, want) in [
            (CurveType::CatmullRom, [0, 37, 50]),
            (CurveType::Poly, [0, 4, 6]),
            (CurveType::Bezier, [0, 37, 50]),
            // Two points are too few for an order of four.
            (CurveType::Nurbs, [0, 13, 15]),
        ] {
            let c = curves(&[4, 2], kind);
            let evaluated = EvaluatedCurves::new(&c);
            assert_eq!(evaluated.offsets, want, "{kind:?}");
            let positions = evaluated.positions();
            assert_eq!(positions.len(), want[2] as usize);
            assert_eq!(positions[want[1] as usize], [4.0, 1.0, 0.0], "{kind:?}");
            let normals = evaluated.normals(&evaluated.tangents(&positions));
            assert!(normals.iter().all(|&n| (normalize(n)[0] - n[0]).abs() < 1e-6), "{kind:?} {normals:?}");
            let lengths = evaluated.lengths(1, &positions);
            assert!((lengths[lengths.len() - 1] - 2.0_f32.sqrt()).abs() < 1e-5, "{kind:?} {lengths:?}");
        }
    }

    #[test]
    fn turned_curves_swap_their_handles() {
        let mut c = curves(&[3, 2], CurveType::Bezier);
        let handles = |x: f32| (0..5).map(|i| [i as f32 + x, 0.0, 0.0]).collect::<Vec<Float3>>();
        c.set("handle_left", AttrDomain::Point, handles(-0.25));
        c.set("handle_right", AttrDomain::Point, handles(0.25));
        let before = c.clone();
        c.reverse_curves(&[0]);
        let x = |name: &str| c.point_values::<Float3>(name).unwrap().iter().map(|p| p[0]).collect::<Vec<_>>();
        assert_eq!(x("position"), [2.0, 1.0, 0.0, 3.0, 4.0]);
        assert_eq!(x("handle_left"), [2.25, 1.25, 0.25, 2.75, 3.75]);
        assert_eq!(x("handle_right"), [1.75, 0.75, -0.25, 3.25, 4.25]);
        c.reverse_curves(&[0]);
        assert_eq!(c, before);
    }

    #[test]
    fn bounds_have_the_thickness() {
        let mut c = curves(&[3], CurveType::Poly);
        assert_eq!(c.bounds_min_max(false), Some(([0.0; 3], [2.0, 2.0, 0.0])));
        c.set("radius", AttrDomain::Point, vec![0.5_f32, 0.25, 1.0]);
        assert_eq!(c.bounds_min_max(true), Some(([-0.5, -0.5, -1.0], [3.0, 3.0, 1.0])));
        assert_eq!(CurvesGeometry::default().bounds_min_max(true), None);
    }
}
