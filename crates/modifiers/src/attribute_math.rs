// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/BKE_attribute_math.hh and blenkernel/intern/attribute_math.cc (v5.3.1).

//! Copying and averaging the values of attributes of any type.

use crate::runs::Runs;
use crate::subdiv::mesh::Place;
use blenkernel::attribute_storage::AttrValues;
use blenlib::math_matrix::Float4x4;
use blenlib::math_rotation::{expmap_to_quat, quat_to_expmap};
use rayon::prelude::*;
use std::borrow::Cow;

type Float3 = [f32; 3];
type Quat = [f32; 4];

/// Types that are averaged as a few floats.
macro_rules! numbers {
    ($to:expr, $from:expr) => {
        Mixing {
            some: |values, weights| {
                let total: f32 = weights.iter().sum();
                $from(
                    weighted(values.iter().map(|&v| $to(v)).zip(weights.iter().copied())).map(|x| x * safe_rcp(total)),
                )
            },
            pair: |a, b, t| $from(weighted([($to(a), 1.0 - t), ($to(b), t)].into_iter())),
            four: |v, w| $from(weighted(v.into_iter().map($to).zip(w))),
        }
    };
}

fn weighted<const N: usize>(values: impl Iterator<Item = ([f32; N], f32)>) -> [f32; N] {
    let mut sum = [0.0; N];
    for (v, w) in values {
        for (s, x) in sum.iter_mut().zip(v) {
            *s += x * w;
        }
    }
    sum
}

const BOOL: Mixing<u8> = Mixing {
    some: |values, weights| u8::from(values.iter().zip(weights).any(|(&v, &w)| v != 0 && w > 0.0)),
    pair: |a, b, t| u8::from((a != 0 && 1.0 - t > 0.0) || (b != 0 && t > 0.0)),
    four: |v, w| u8::from(v.iter().zip(w).any(|(&v, w)| v != 0 && w > 0.0)),
};

/// Only the average of two is rounded.
const COLOR_BYTE: Mixing<[u8; 4]> = {
    const NUMBERS: Mixing<[u8; 4]> = numbers!(|x: [u8; 4]| x.map(f32::from), |x: [f32; 4]| x.map(|x| x as u8));
    Mixing {
        pair: |a, b, t| {
            weighted([(a.map(f32::from), 1.0 - t), (b.map(f32::from), t)].into_iter()).map(|x| x.round() as u8)
        },
        ..NUMBERS
    }
};

type Matrix = [[f32; 4]; 4];

/// Places, turns and sizes by themselves.
fn mix_matrices(values: &[Matrix], weights: &[f32]) -> Matrix {
    let parts = |part: fn(&(Float3, Quat, Float3)) -> Float3| {
        let all = values.iter().map(|m| part(&Float4x4(*m).decomposed()));
        weighted(all.zip(weights.iter().copied()))
    };
    let rotation = expmap_to_quat(parts(|p| quat_to_expmap(p.1)));
    Float4x4::from_loc_quat_size(parts(|p| p.0), rotation, parts(|p| p.2)).0
}

const MATRIX: Mixing<Matrix> = Mixing {
    some: mix_matrices,
    pair: |a, b, t| mix_matrices(&[a, b], &[1.0 - t, t]),
    four: |v, w| mix_matrices(&v, &w),
};

/// Runs `$run!(source, target, mixing)` for the type both have.
macro_rules! with_mixing {
    ($src:expr, $dst:expr, $run:ident) => {{
        use AttrValues as V;
        match ($src, $dst) {
            (V::Bool(s), V::Bool(d)) => $run!(s, d, BOOL),
            (V::Int8(s), V::Int8(d)) => $run!(s, d, numbers!(|x: i8| [f32::from(x)], |[x]: [f32; 1]| x.round() as i8)),
            (V::Int16_2D(s), V::Int16_2D(d)) => {
                $run!(s, d, numbers!(|x: [i16; 2]| x.map(f32::from), |x: [f32; 2]| x.map(|x| x as i16)))
            }
            (V::Int32(s), V::Int32(d)) => $run!(s, d, numbers!(|x: i32| [x as f32], |[x]: [f32; 1]| x.round() as i32)),
            (V::Int32_2D(s), V::Int32_2D(d)) => {
                $run!(s, d, numbers!(|x: [i32; 2]| x.map(|x| x as f32), |x: [f32; 2]| x.map(|x| x as i32)))
            }
            (V::Float(s), V::Float(d)) => $run!(s, d, numbers!(|x: f32| [x], |[x]: [f32; 1]| x)),
            (V::Float2(s), V::Float2(d)) => $run!(s, d, numbers!(|x: [f32; 2]| x, |x| x)),
            (V::Float3(s), V::Float3(d)) => $run!(s, d, numbers!(|x: [f32; 3]| x, |x| x)),
            (V::Float4(s), V::Float4(d)) | (V::ColorFloat(s), V::ColorFloat(d)) => {
                $run!(s, d, numbers!(|x: [f32; 4]| x, |x| x))
            }
            (V::ColorByte(s), V::ColorByte(d)) => $run!(s, d, COLOR_BYTE),
            (V::Quaternion(s), V::Quaternion(d)) => $run!(s, d, numbers!(quat_to_expmap, expmap_to_quat)),
            (V::Float4x4(s), V::Float4x4(d)) => $run!(s, d, MATRIX),
            _ => {}
        }
    }};
}

/// Runs `$values(source, default)` for the type of some values, with what new elements of it get.
macro_rules! with_default {
    ($src:expr, $values:ident) => {{
        use AttrValues as V;
        match $src {
            V::Bool(v) => V::Bool($values!(v, 0)),
            V::Int8(v) => V::Int8($values!(v, 0)),
            V::Int16_2D(v) => V::Int16_2D($values!(v, [0; 2])),
            V::Int32(v) => V::Int32($values!(v, 0)),
            V::Int32_2D(v) => V::Int32_2D($values!(v, [0; 2])),
            V::Float(v) => V::Float($values!(v, 0.0)),
            V::Float2(v) => V::Float2($values!(v, [0.0; 2])),
            V::Float3(v) => V::Float3($values!(v, [0.0; 3])),
            V::Float4x4(v) => V::Float4x4($values!(v, Float4x4::from_scale([1.0; 3]).0)),
            V::ColorByte(v) => V::ColorByte($values!(v, [255; 4])),
            V::ColorFloat(v) => V::ColorFloat($values!(v, [1.0; 4])),
            V::Quaternion(v) => V::Quaternion($values!(v, [1.0, 0.0, 0.0, 0.0])),
            V::Float4(v) => V::Float4($values!(v, [0.0; 4])),
        }
    }};
}

/// New values, each from the place `from` gives for it (`gather`); the type's default where there is none.
#[must_use]
pub fn gather(src: &AttrValues<'_>, from: &[usize]) -> AttrValues<'static> {
    macro_rules! values {
        ($v:expr, $default:expr) => {
            Cow::Owned(from.par_iter().with_min_len(4096).map(|&i| $v.get(i).copied().unwrap_or($default)).collect())
        };
    }
    with_default!(src, values)
}

/// The same for elements most of which stay next to each other.
#[must_use]
pub fn gather_runs(src: &AttrValues<'_>, from: &Runs) -> AttrValues<'static> {
    macro_rules! values {
        ($v:expr, $default:expr) => {
            Cow::Owned(from.collect($v, $default, |x| x))
        };
    }
    with_default!(src, values)
}

/// One value for elements that come from old ones, the type's default for the others.
#[must_use]
pub fn gather_single(src: &AttrValues<'_>, from: &Runs, old_num: usize) -> AttrValues<'static> {
    macro_rules! values {
        ($v:expr, $default:expr) => {
            Cow::Owned(from.collect(&vec![$v.first().copied().unwrap_or($default); old_num], $default, |x| x))
        };
    }
    with_default!(src, values)
}

/// Elements and their weights; without, all have the same.
pub type Sources<'a> = (&'a [usize], Option<&'a [f32]>);

/// Elements that get the average of several others.
#[derive(Clone, Debug, Default)]
pub struct Groups {
    /// The elements.
    pub dst: Vec<usize>,
    /// Where the sources of each start in `indices`; one more than elements.
    pub offsets: Vec<usize>,
    pub indices: Vec<usize>,
    /// The weight of each source; if empty, all have the same.
    pub weights: Vec<f32>,
}

impl Groups {
    #[must_use]
    pub fn new() -> Self {
        Self { offsets: vec![0], ..Self::default() }
    }

    /// Adds an element whose sources were pushed to `indices`.
    pub fn close(&mut self, dst: usize) {
        self.dst.push(dst);
        self.offsets.push(self.indices.len());
    }

    /// Adds an element between two others.
    pub fn push_pair(&mut self, dst: usize, from: [usize; 2], weights: [f32; 2]) {
        self.indices.extend(from);
        self.weights.extend(weights);
        self.close(dst);
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.dst.is_empty()
    }

    /// The sources of the `n`-th element.
    fn sources(&self, n: usize) -> Sources<'_> {
        match self.offsets.get(n..) {
            Some(&[a, b, ..]) => (self.indices.get(a..b).unwrap_or(&[]), self.weights.get(a..b)),
            _ => (&[][..], None),
        }
    }

    /// Each element with its sources and their weights, if they have any.
    pub fn iter(&self) -> impl Iterator<Item = (usize, Sources<'_>)> {
        self.dst.iter().enumerate().map(|(n, &dst)| (dst, self.sources(n)))
    }
}

/// `mix_indices` for what is a vector of floats: the average, added up in order.
fn average<T: Copy + Default, const N: usize>(
    src: &[T],
    (from, weights): Sources<'_>,
    get: impl Fn(T) -> [f32; N],
) -> [f32; N] {
    let same = 1.0 / from.len() as f32;
    let (mut sum, mut total) = ([0.0; N], 0.0);
    for (n, &i) in from.iter().enumerate() {
        let weight = weights.map_or(same, |w| w.get(n).copied().unwrap_or(0.0));
        for (s, x) in sum.iter_mut().zip(get(src.get(i).copied().unwrap_or_default())) {
            *s += x * weight;
        }
        total += weight;
    }
    if weights.is_some() { sum.map(|x| x * safe_rcp(total)) } else { sum }
}

fn safe_rcp(x: f32) -> f32 {
    if x == 0.0 { 0.0 } else { 1.0 / x }
}

/// The same in double precision, for whole numbers.
fn average_int<T: Copy + Default, const N: usize>(
    src: &[T],
    (from, weights): Sources<'_>,
    get: impl Fn(T) -> [i32; N],
) -> [i32; N] {
    let same = 1.0 / from.len() as f32;
    let (mut sum, mut total) = ([0.0f64; N], 0.0);
    for (n, &i) in from.iter().enumerate() {
        let weight = weights.map_or(same, |w| w.get(n).copied().unwrap_or(0.0));
        for (s, x) in sum.iter_mut().zip(get(src.get(i).copied().unwrap_or_default())) {
            *s += f64::from(x) * f64::from(weight);
        }
        total += weight;
    }
    let scale = if weights.is_some() { f64::from(safe_rcp(total)) } else { 1.0 };
    sum.map(|x| (x * scale).round() as i32)
}

/// `mix_groups`: sets the elements of `groups` in `dst` to the averages of their sources in `src`.
pub fn mix_groups(src: &AttrValues<'_>, groups: &Groups, dst: &mut AttrValues<'static>) {
    /// So many groups are worth the threads.
    const MANY: usize = 4096;
    fn set<T: Copy + Send>(dst: &mut Cow<'static, [T]>, groups: &Groups, mix: impl Fn(Sources<'_>) -> T + Sync) {
        let dst = dst.to_mut();
        if groups.dst.len() >= MANY && rayon::current_num_threads() > 1 {
            let values = (0..groups.dst.len()).into_par_iter().with_min_len(1024).map(|n| mix(groups.sources(n)));
            let values: Vec<T> = values.collect();
            for (&i, x) in groups.dst.iter().zip(values) {
                if let Some(d) = dst.get_mut(i) {
                    *d = x;
                }
            }
            return;
        }
        for (i, from) in groups.iter() {
            if let Some(d) = dst.get_mut(i) {
                *d = mix(from);
            }
        }
    }
    use AttrValues as V;
    match (src, dst) {
        (V::Bool(s), V::Bool(d)) => {
            let is_set = |(from, weights): Sources<'_>| {
                let counts = |n: usize| weights.is_none_or(|w| w.get(n).is_some_and(|&w| w > 0.0));
                from.iter().enumerate().any(|(n, &i)| s.get(i).is_some_and(|&x| x != 0) && counts(n))
            };
            set(d, groups, |from| u8::from(is_set(from)));
        }
        (V::Int8(s), V::Int8(d)) => set(d, groups, |from| {
            let [x] = average(s, from, |x| [f32::from(x)]);
            x.round() as i8
        }),
        (V::Int16_2D(s), V::Int16_2D(d)) => {
            set(d, groups, |from| average(s, from, |x| x.map(f32::from)).map(|x| x.round() as i16));
        }
        (V::Int32(s), V::Int32(d)) => set(d, groups, |from| {
            let [x] = average_int(s, from, |x| [x]);
            x
        }),
        (V::Int32_2D(s), V::Int32_2D(d)) => set(d, groups, |from| average_int(s, from, |x| x)),
        (V::Float(s), V::Float(d)) => set(d, groups, |from| {
            let [x] = average(s, from, |x| [x]);
            x
        }),
        (V::Float2(s), V::Float2(d)) => set(d, groups, |from| average(s, from, |x| x)),
        (V::Float3(s), V::Float3(d)) => set(d, groups, |from| average(s, from, |x| x)),
        (V::Float4(s), V::Float4(d)) | (V::ColorFloat(s), V::ColorFloat(d)) => {
            set(d, groups, |from| average(s, from, |x| x));
        }
        (V::ColorByte(s), V::ColorByte(d)) => {
            set(d, groups, |from| average(s, from, |x| x.map(f32::from)).map(|x| x as u8));
        }
        (V::Quaternion(s), V::Quaternion(d)) => {
            set(d, groups, |from| expmap_to_quat(average(s, from, quat_to_expmap)));
        }
        (V::Float4x4(s), V::Float4x4(d)) => set(d, groups, |from| {
            let part = |m: [[f32; 4]; 4]| Float4x4(m).decomposed();
            let location = average(s, from, |m| part(m).0);
            let rotation = average(s, from, |m| quat_to_expmap(part(m).1));
            let scale = average(s, from, |m| part(m).2);
            Float4x4::from_loc_quat_size(location, expmap_to_quat(rotation), scale).0
        }),
        _ => {}
    }
}

/// `quad_weights_from_uv`: how much each corner of a quad has of a place in it.
#[must_use]
pub fn quad_weights_from_uv(u: f32, v: f32) -> [f32; 4] {
    [(1.0 - u) * (1.0 - v), u * (1.0 - v), u * v, (1.0 - u) * v]
}

/// The ways one type is averaged: `mix_indices` with weights, `mix2` and `mix4`.
struct Mixing<T> {
    some: fn(&[T], &[f32]) -> T,
    pair: fn(T, T, f32) -> T,
    four: fn([T; 4], [f32; 4]) -> T,
}

/// Sets the values from `first` on to those at places in coarse faces. `of_face` gives the elements at a
/// face's corners. Places in no face are left as they are.
pub fn interpolate_faces<I: Iterator<Item = usize> + Clone>(
    src: &AttrValues<'_>,
    faces_num: usize,
    of_face: &(impl Fn(usize) -> I + Sync),
    places: &[Place],
    dst: &mut AttrValues<'static>,
    first: usize,
) {
    fn set<T: Copy + Default + Send + Sync, I: Iterator<Item = usize> + Clone>(
        src: &[T],
        faces_num: usize,
        of_face: &(impl Fn(usize) -> I + Sync),
        places: &[Place],
        dst: &mut [T],
        mixing: &Mixing<T>,
    ) {
        let value = |i: usize| src.get(i).copied().unwrap_or_default();
        // Faces that aren't quads: the middle, then for each corner the middle of the edge after it.
        let middles = (0..faces_num).into_par_iter().with_min_len(256).map(|f| {
            let corners = of_face(f);
            let n = corners.clone().count();
            if n == 4 {
                return Vec::new();
            }
            let values: Vec<T> = corners.map(value).collect();
            let mut out = vec![(mixing.some)(&values, &vec![1.0 / n as f32; n])];
            let after = values.iter().cycle().skip(1);
            out.extend(values.iter().zip(after).map(|(&a, &b)| (mixing.pair)(a, b, 0.5)));
            out
        });
        let middles: Vec<Vec<T>> = middles.collect();
        dst.par_iter_mut().with_min_len(256).zip(places).for_each(|(out, p)| {
            let (f, k) = (p.face as usize, p.corner as usize);
            let Some(middles) = middles.get(f) else { return };
            let mut corners = of_face(f);
            let four = if let Some((&middle, edges)) = middles.split_first() {
                let before = if k == 0 { edges.len() - 1 } else { k - 1 };
                let edge = |k: usize| edges.get(k).copied().unwrap_or_default();
                [corners.nth(k).map_or_else(T::default, value), edge(k), middle, edge(before)]
            } else {
                [(); 4].map(|()| corners.next().map_or_else(T::default, value))
            };
            *out = (mixing.four)(four, quad_weights_from_uv(p.u, p.v));
        });
    }
    macro_rules! of_type {
        ($v:ident, $d:ident, $mixing:expr) => {
            set($v, faces_num, of_face, places, $d.to_mut().get_mut(first..).unwrap_or(&mut []), &$mixing)
        };
    }
    with_mixing!(src, dst, of_type);
}

/// Sets values between two others each: the place, both elements and how far it is to the second.
pub fn mix_pairs(src: &AttrValues<'_>, pairs: &[(usize, [usize; 2], f32)], dst: &mut AttrValues<'static>) {
    fn set<T: Copy + Default>(src: &[T], pairs: &[(usize, [usize; 2], f32)], dst: &mut [T], mixing: &Mixing<T>) {
        let value = |i: usize| src.get(i).copied().unwrap_or_default();
        for &(i, [a, b], factor) in pairs {
            if let Some(out) = dst.get_mut(i) {
                *out = (mixing.pair)(value(a), value(b), factor);
            }
        }
    }
    macro_rules! of_type {
        ($v:ident, $d:ident, $mixing:expr) => {
            set($v, pairs, $d.to_mut(), &$mixing)
        };
    }
    with_mixing!(src, dst, of_type);
}
