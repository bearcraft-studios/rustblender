// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/BKE_attribute_math.hh and blenkernel/intern/attribute_math.cc (v5.3.1).

//! Copying and averaging the values of attributes of any type.

use blenkernel::attribute_storage::AttrValues;
use blenlib::math_matrix::Float4x4;
use blenlib::math_rotation::{expmap_to_quat, quat_to_expmap};
use rayon::prelude::*;
use std::borrow::Cow;

/// New values, each from the place `from` gives for it (`gather`); the type's default where there is none.
#[must_use]
pub fn gather(src: &AttrValues<'_>, from: &[usize]) -> AttrValues<'static> {
    fn values<T: Copy + Send + Sync>(src: &[T], from: &[usize], default: T) -> Cow<'static, [T]> {
        Cow::Owned(from.par_iter().with_min_len(4096).map(|&i| src.get(i).copied().unwrap_or(default)).collect())
    }
    use AttrValues as V;
    match src {
        V::Bool(v) => V::Bool(values(v, from, 0)),
        V::Int8(v) => V::Int8(values(v, from, 0)),
        V::Int16_2D(v) => V::Int16_2D(values(v, from, [0; 2])),
        V::Int32(v) => V::Int32(values(v, from, 0)),
        V::Int32_2D(v) => V::Int32_2D(values(v, from, [0; 2])),
        V::Float(v) => V::Float(values(v, from, 0.0)),
        V::Float2(v) => V::Float2(values(v, from, [0.0; 2])),
        V::Float3(v) => V::Float3(values(v, from, [0.0; 3])),
        V::Float4x4(v) => V::Float4x4(values(v, from, Float4x4::from_scale([1.0; 3]).0)),
        V::ColorByte(v) => V::ColorByte(values(v, from, [255; 4])),
        V::ColorFloat(v) => V::ColorFloat(values(v, from, [1.0; 4])),
        V::Quaternion(v) => V::Quaternion(values(v, from, [1.0, 0.0, 0.0, 0.0])),
        V::Float4(v) => V::Float4(values(v, from, [0.0; 4])),
    }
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

    /// Each element with its sources and their weights, if they have any.
    pub fn iter(&self) -> impl Iterator<Item = (usize, Sources<'_>)> {
        self.dst.iter().zip(self.offsets.windows(2)).map(|(&dst, w)| match w {
            &[a, b] => (dst, (self.indices.get(a..b).unwrap_or(&[]), self.weights.get(a..b))),
            _ => (dst, (&[][..], None)),
        })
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
    fn set<T: Copy>(dst: &mut Cow<'static, [T]>, groups: &Groups, mix: impl Fn(Sources<'_>) -> T) {
        let dst = dst.to_mut();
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
