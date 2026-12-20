// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/key.cc (v5.3.1). What copies whole files' shapes
// in and out (`BKE_keyblock_data_get` and the like) comes with the undo system.

//! Shape keys, and the curves that go through or near them.

use crate::curve_bevlist::Nurb;
use crate::id_read::IdReader;
use crate::object_eval::{DeformVerts, defvert_find};
use crate::rig_enums::{KEY_BSPLINE, KEY_CARDINAL, KEY_CATMULL_ROM, KEY_LINEAR, KEY_RELATIVE, KEYBLOCK_MUTE};
use blenlib::Float3;
use blenlib::math_base::{clamp_f, compare_ff};
use blenlib::math_vector::interp;
use blenlib::string_utils::uniquename;
use dna::str_of;
use rayon::prelude::*;

/// `key_curve_position_weights`: how much of each of four points a place between the middle two is
/// made of (`KeyInterpolationType`).
#[must_use]
pub fn curve_position_weights(t: f32, kind: i16) -> [f32; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    let cardinal = |fc: f32| {
        [
            -fc * t3 + 2.0 * fc * t2 - fc * t,
            (2.0 - fc) * t3 + (fc - 3.0) * t2 + 1.0,
            (fc - 2.0) * t3 + (3.0 - 2.0 * fc) * t2 + fc * t,
            fc * t3 - fc * t2,
        ]
    };
    match kind {
        KEY_LINEAR => [0.0, -t + 1.0, t, 0.0],
        KEY_CARDINAL => cardinal(0.71),
        KEY_BSPLINE => [
            -0.166_666_66 * t3 + 0.5 * t2 - 0.5 * t + 0.166_666_66,
            0.5 * t3 - t2 + 0.666_666_7,
            -0.5 * t3 + 0.5 * t2 + 0.5 * t + 0.166_666_66,
            0.166_666_66 * t3,
        ],
        KEY_CATMULL_ROM => cardinal(0.5),
        _ => [0.0; 4],
    }
}

/// `key_curve_tangent_weights`: the same for the direction.
#[must_use]
pub fn curve_tangent_weights(t: f32, kind: i16) -> [f32; 4] {
    let t2 = t * t;
    let cardinal = |fc: f32| {
        [
            -3.0 * fc * t2 + 4.0 * fc * t - fc,
            3.0 * (2.0 - fc) * t2 + 2.0 * (fc - 3.0) * t,
            3.0 * (fc - 2.0) * t2 + 2.0 * (3.0 - 2.0 * fc) * t + fc,
            3.0 * fc * t2 - 2.0 * fc * t,
        ]
    };
    match kind {
        KEY_LINEAR => [0.0, -1.0, 1.0, 0.0],
        KEY_CARDINAL => cardinal(0.71),
        KEY_BSPLINE => [-0.5 * t2 + t - 0.5, 1.5 * t2 - t * 2.0, -1.5 * t2 + t + 0.5, 0.5 * t2],
        KEY_CATMULL_ROM => cardinal(0.5),
        _ => [0.0; 4],
    }
}

/// `KeyBlock`: one shape. The settings are those of the file's struct.
#[derive(Clone, Debug)]
pub struct KeyBlock {
    pub name: String,
    /// The vertex group that its influence is multiplied by.
    pub vgroup: String,
    /// Its place in time, for absolute keys; in hundreds of frames.
    pub pos: f32,
    /// How much of it is mixed in.
    pub curval: f32,
    /// `KeyInterpolationType`.
    pub kind: i16,
    /// The shape it is the difference to.
    pub relative: i16,
    /// `KeyBlockFlag`.
    pub flag: i16,
    pub uid: i32,
    pub slidermin: f32,
    pub slidermax: f32,
    /// The points. Curves have four for each Bézier point (the three points of it, then tilt and
    /// radius) and two for each other point.
    pub data: Vec<Float3>,
}

/// `Key`: the shapes of a mesh, curve or lattice. The first one is what the others are relative to
/// (`refkey`).
#[derive(Clone, Debug, Default)]
pub struct Key {
    pub blocks: Vec<KeyBlock>,
    /// The shapes are mixed (`KEY_RELATIVE`); else they follow each other in time.
    pub is_relative: bool,
    /// The time of absolute keys, in frames.
    pub ctime: f32,
    pub uidgen: i32,
}

/// What has shape keys (`BKE_key_evaluate_object_ex` reads it from the object).
#[derive(Clone, Copy, Default)]
pub struct KeyOwner<'a> {
    /// The number of points it has now (`BKE_keyblock_curve_element_count` for curves).
    pub elements: usize,
    pub vertex_groups: &'a [String],
    pub deform_verts: Option<&'a DeformVerts>,
    /// Only one shape is shown, by its index (`OB_SHAPE_LOCK`).
    pub only: Option<usize>,
}

impl KeyOwner<'_> {
    /// `get_weights_array`.
    fn weights(&self, vgroup: &str) -> Option<Vec<f32>> {
        let verts = self.deform_verts.filter(|d| !vgroup.is_empty() && !d.is_empty())?;
        let group = self.vertex_groups.iter().position(|g| g == vgroup).and_then(|i| i32::try_from(i).ok())?;
        Some((0..self.elements).map(|i| defvert_find(verts.vert(i), group).unwrap_or(0.0)).collect())
    }
}

/// `get_keys_for_absolute_eval`: the four shapes around a time, with how much of each; or one that is
/// taken as it is.
enum Absolute {
    One(usize),
    Mix([usize; 4], [f32; 4]),
}

/// The elements of a shape with another number of points, spread over the points there are.
fn stretched(data: &[Float3], elements: usize, i: usize) -> Float3 {
    let step = data.len() as f32 / elements as f32;
    data.get((step * i as f32) as usize).copied().unwrap_or_default()
}

impl Key {
    /// Reads the shape keys in an ID block with code `KE`.
    #[must_use]
    pub fn read(r: &IdReader<'_>, key: &dna::Key) -> Key {
        let block = |(_, kb): (_, dna::KeyBlock)| KeyBlock {
            name: str_of(&kb.name).into_owned(),
            vgroup: str_of(&kb.vgroup).into_owned(),
            pos: kb.pos,
            curval: kb.curval,
            kind: kb.r#type,
            relative: kb.relative,
            flag: kb.flag,
            uid: kb.uid,
            slidermin: kb.slidermin,
            slidermax: kb.slidermax,
            data: r.array(kb.data, kb.totelem),
        };
        Key {
            blocks: r.list::<dna::KeyBlock>(key.block).into_iter().map(block).collect(),
            is_relative: key.r#type == KEY_RELATIVE,
            ctime: key.ctime,
            uidgen: key.uidgen,
        }
    }

    /// `BKE_key_evaluate_object_ex`: the points with the shapes mixed. `keys_to_process` leaves some
    /// shapes out. Nothing without shapes or points.
    #[must_use]
    pub fn evaluate(&self, owner: &KeyOwner<'_>, keys_to_process: Option<&[bool]>) -> Option<Vec<Float3>> {
        let reference = self.blocks.first().filter(|_| owner.elements > 0)?;
        if let Some(i) = owner.only {
            // A muted shape shows the reference.
            let kb = self.blocks.get(i).filter(|kb| kb.flag & KEYBLOCK_MUTE == 0).unwrap_or(reference);
            return Some(match owner.weights(&kb.vgroup) {
                None => Self::copy(&kb.data, owner.elements),
                Some(weights) => {
                    let pairs = reference.data.iter().zip(&kb.data).zip(weights);
                    pairs.map(|((a, b), w)| if w == 0.0 { *a } else { add_weighted(*a, w, *a, *b) }).collect()
                }
            });
        }
        if self.is_relative {
            return Some(self.evaluate_relative(owner, reference, keys_to_process));
        }
        Some(match self.keys_for_absolute_eval(self.ctime / 100.0)? {
            Absolute::One(i) => Self::copy(&self.blocks.get(i)?.data, owner.elements),
            Absolute::Mix(shapes, w) => {
                // `key_evaluate_absolute`.
                let data = shapes.map(|i| self.blocks.get(i).map_or(&[][..], |kb| kb.data.as_slice()));
                let point = |i: usize| {
                    let [a, b, c, d] = data.map(|data| stretched(data, owner.elements, i));
                    let mix = |a: f32, b: f32, c: f32, d: f32| w[0] * a + w[1] * b + w[2] * c + w[3] * d;
                    [mix(a[0], b[0], c[0], d[0]), mix(a[1], b[1], c[1], d[1]), mix(a[2], b[2], c[2], d[2])]
                };
                (0..owner.elements).into_par_iter().with_min_len(GRAIN).map(point).collect()
            }
        })
    }

    /// `copy_key_float3`.
    fn copy(data: &[Float3], elements: usize) -> Vec<Float3> {
        if data.len() == elements {
            return data.to_vec();
        }
        (0..elements).map(|i| stretched(data, elements, i)).collect()
    }

    /// `key_evaluate_relative_float3`.
    fn evaluate_relative(&self, owner: &KeyOwner<'_>, reference: &KeyBlock, process: Option<&[bool]>) -> Vec<Float3> {
        let mut out = Self::copy(&reference.data, owner.elements);
        for (k, kb) in self.blocks.iter().enumerate().skip(1) {
            let skipped = process.is_some_and(|p| p.get(k) != Some(&true));
            if skipped || kb.flag & KEYBLOCK_MUTE != 0 || kb.data.len() != owner.elements || kb.curval == 0.0 {
                continue;
            }
            // The shape this one is the difference to.
            let Some(from) = usize::try_from(kb.relative).ok().and_then(|i| self.blocks.get(i)) else { continue };
            let weights = owner.weights(&kb.vgroup);
            let pairs = out.par_iter_mut().with_min_len(GRAIN).zip(from.data.par_iter().zip(&kb.data));
            match &weights {
                None => pairs.for_each(|(out, (a, b))| *out = add_weighted(*out, kb.curval, *a, *b)),
                Some(w) => pairs.zip(w).for_each(|((out, (a, b)), w)| *out = add_weighted(*out, w * kb.curval, *a, *b)),
            }
        }
        out
    }

    /// `get_keys_for_absolute_eval`.
    fn keys_for_absolute_eval(&self, eval_time: f32) -> Option<Absolute> {
        let pos = |i: usize| self.blocks.get(i).map_or(0.0, |kb| kb.pos);
        let kind = |i: usize| self.blocks.get(i).map_or(KEY_LINEAR, |kb| kb.kind);
        let last = self.blocks.len().checked_sub(1)?;
        let mut eval_time = clamp_f(eval_time, pos(0), pos(last));
        if last == 0 {
            return Some(Absolute::One(0));
        }
        let mut k = [0, 0, 1, if last > 1 { 2 } else { 1 }];
        let mut t = k.map(pos);
        // Find the shapes around the time.
        let mut next = k[3];
        while t[2] < eval_time {
            if next == last {
                if t[2] == t[3] {
                    break;
                }
            } else {
                next += 1;
            }
            (k, t) = ([k[1], k[2], k[3], next], [t[1], t[2], t[3], pos(next)]);
        }
        let bspline = kind(k[1]) == KEY_BSPLINE || kind(k[2]) == KEY_BSPLINE;
        if !bspline {
            if eval_time <= t[1] {
                return Some(Absolute::One(k[1]));
            }
            if eval_time >= t[2] {
                return Some(Absolute::One(k[2]));
            }
        } else if eval_time > t[2] {
            eval_time = t[2];
            k[3] = k[2];
        }
        let mut delta = t[2] - t[1];
        if delta == 0.0 {
            if !bspline {
                return Some(Absolute::One(k[2]));
            }
        } else {
            delta = (eval_time - t[1]) / delta;
        }
        let mut w = curve_position_weights(delta, kind(k[1]));
        if kind(k[1]) != kind(k[2]) {
            w = interp(w, curve_position_weights(delta, kind(k[2])), delta);
        }
        Some(Absolute::Mix(k, w))
    }

    /// `BKE_keyblock_find_name`.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<usize> {
        self.blocks.iter().position(|kb| kb.name == name)
    }

    /// `BKE_keyblock_find_uid`.
    #[must_use]
    pub fn find_uid(&self, uid: i32) -> Option<usize> {
        self.blocks.iter().position(|kb| kb.uid == uid)
    }

    /// `BLI_uniquename` among the shapes.
    fn unique_name(&self, name: &str, but: Option<usize>) -> String {
        let taken = |n: &str| self.blocks.iter().enumerate().any(|(i, kb)| Some(i) != but && kb.name == n);
        uniquename(if name.is_empty() { "Key" } else { name }, '.', taken)
    }

    /// `BKE_keyblock_add`: a new shape without points at the end.
    pub fn add(&mut self, name: Option<&str>) -> usize {
        let curpos = self.blocks.last().map_or(-0.1, |kb| kb.pos);
        let i = self.blocks.len();
        let name = match name {
            Some(name) => name.to_owned(),
            None if i == 0 => "Basis".to_owned(),
            None => format!("Key {i}"),
        };
        self.blocks.push(KeyBlock {
            name: self.unique_name(&name, None),
            vgroup: String::new(),
            pos: curpos + 0.1,
            curval: 0.0,
            kind: KEY_LINEAR,
            relative: 0,
            flag: 0,
            uid: self.uidgen,
            slidermin: 0.0,
            slidermax: 1.0,
            data: Vec::new(),
        });
        self.uidgen += 1;
        i
    }

    /// `BKE_keyblock_add_ctime`: the same; absolute ones get the present time, and their place.
    pub fn add_ctime(&mut self, name: Option<&str>, do_force: bool) -> usize {
        let i = self.add(name);
        let cpos = self.ctime / 100.0;
        if !do_force && (self.is_relative || self.blocks.iter().any(|kb| compare_ff(kb.pos, cpos, 1e-3))) {
            return i;
        }
        let uid = self.blocks.get_mut(i).map(|kb| {
            kb.pos = cpos;
            kb.uid
        });
        self.sort();
        uid.and_then(|uid| self.find_uid(uid)).unwrap_or(i)
    }

    /// `BKE_key_sort`: puts the one shape that is out of order into its place.
    pub fn sort(&mut self) {
        let Some(i) = self.blocks.windows(2).position(|p| matches!(p, [a, b] if a.pos > b.pos)) else { return };
        let kb = self.blocks.remove(i + 1);
        let to = self.blocks.iter().position(|other| other.pos > kb.pos).unwrap_or(self.blocks.len());
        self.blocks.insert(to, kb);
    }

    /// `BKE_keyblock_duplicate`: a copy right after a shape.
    pub fn duplicate(&mut self, index: usize) -> Option<usize> {
        let from = self.blocks.get(index)?.clone();
        let i = self.add(Some(&from.name));
        let new = self.blocks.pop()?;
        debug_assert_eq!(i, self.blocks.len());
        self.blocks.insert(index + 1, KeyBlock { name: new.name, uid: new.uid, ..from });
        Some(index + 1)
    }

    /// `BKE_keyblock_rename`, without the paths of its animation. Returns the name it got.
    pub fn rename(&mut self, index: usize, name: &str) -> Option<String> {
        let name = self.unique_name(name, Some(index));
        self.blocks.get_mut(index)?.name.clone_from(&name);
        Some(name)
    }

    /// `BKE_keyblock_move`: the times stay with the places, and what was relative to a shape still is.
    /// `active`: the index that is active before; returns the one after, or nothing when nothing moved.
    pub fn move_block(&mut self, from: usize, to: usize, active: usize) -> Option<usize> {
        let last = self.blocks.len().checked_sub(1)?;
        let (from, to) = (from.min(last), to.min(last));
        if from == to {
            return None;
        }
        let moved = |i: usize| {
            if i == from {
                to
            } else if i < from && i >= to {
                i + 1
            } else if i > from && i <= to {
                i - 1
            } else {
                i
            }
        };
        let times: Vec<f32> = self.blocks.iter().map(|kb| kb.pos).collect();
        let kb = self.blocks.remove(from);
        self.blocks.insert(to, kb);
        for (kb, pos) in self.blocks.iter_mut().zip(times) {
            kb.pos = pos;
            if let Ok(i) = usize::try_from(kb.relative) {
                kb.relative = i16::try_from(moved(i)).unwrap_or(kb.relative);
            }
        }
        Some(moved(active))
    }

    /// `BKE_keyblock_is_basis`: others are relative to it.
    #[must_use]
    pub fn is_basis(&self, index: usize) -> bool {
        let is = |kb: &KeyBlock| usize::try_from(kb.relative) == Ok(index);
        self.is_relative && self.blocks.iter().enumerate().any(|(i, kb)| i != index && is(kb))
    }

    /// `BKE_keyblock_get_dependent_keys`: the shapes that are relative to one, also by others.
    #[must_use]
    pub fn dependent_keys(&self, index: usize) -> Option<Vec<bool>> {
        if !self.is_relative || index >= self.blocks.len() {
            return None;
        }
        let mut marked: Vec<bool> = (0..self.blocks.len()).map(|i| i == index).collect();
        let (mut updated, mut found) = (true, false);
        while updated {
            updated = false;
            for (i, kb) in self.blocks.iter().enumerate() {
                let on = usize::try_from(kb.relative).ok().and_then(|r| marked.get(r)) == Some(&true);
                if let Some(m) = marked.get_mut(i).filter(|m| !**m && on) {
                    *m = true;
                    (updated, found) = (true, true);
                }
            }
        }
        if let Some(m) = marked.get_mut(index) {
            *m = false;
        }
        found.then_some(marked)
    }
}

/// The points that are done on one thread at once.
const GRAIN: usize = 1024;

/// `add_weighted_vector`.
fn add_weighted(target: Float3, weight: f32, a: Float3, b: Float3) -> Float3 {
    [target[0] + weight * (b[0] - a[0]), target[1] + weight * (b[1] - a[1]), target[2] + weight * (b[2] - a[2])]
}

/// `BKE_keyblock_curve_element_count`.
#[must_use]
pub fn curve_element_count(nurbs: &[Nurb]) -> usize {
    nurbs.iter().map(|nu| if nu.bezt.is_empty() { 2 * nu.bp.len() } else { 4 * nu.bezt.len() }).sum()
}

/// `BKE_keyblock_update_from_curve`: the points of a curve as a shape has them.
#[must_use]
pub fn points_from_curve(nurbs: &[Nurb]) -> Vec<Float3> {
    let mut out = Vec::with_capacity(curve_element_count(nurbs));
    for nu in nurbs {
        for b in &nu.bezt {
            out.extend(b.vec);
            out.push([b.tilt, b.radius, 0.0]);
        }
        if nu.bezt.is_empty() {
            for p in &nu.bp {
                out.extend([[p.vec[0], p.vec[1], p.vec[2]], [p.tilt, p.radius, 0.0]]);
            }
        }
    }
    out
}

/// `BKE_keyblock_convert_to_curve`: puts the points of a shape into a curve.
pub fn points_to_curve(points: &[Float3], nurbs: &mut [Nurb]) {
    let mut rest = points;
    for nu in nurbs {
        let is_bezier = !nu.bezt.is_empty();
        for b in &mut nu.bezt {
            let Some((&[left, co, right, [tilt, radius, _]], after)) = rest.split_first_chunk::<4>() else { return };
            (b.vec, b.tilt, b.radius) = ([left, co, right], tilt, radius);
            rest = after;
        }
        if is_bezier {
            continue;
        }
        for p in &mut nu.bp {
            let Some((&[[x, y, z], [tilt, radius, _]], after)) = rest.split_first_chunk::<2>() else { return };
            (p.vec, p.tilt, p.radius) = ([x, y, z, p.vec[3]], tilt, radius);
            rest = after;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(relative: bool, values: &[(f32, f32)]) -> Key {
        let mut key = Key { is_relative: relative, ..Default::default() };
        for (x, curval) in values {
            let i = key.add(None);
            (key.blocks[i].curval, key.blocks[i].data) = (*curval, vec![[*x, 0.0, 1.0]; 2]);
        }
        key
    }

    #[test]
    fn relative_shapes_are_added() {
        let mut k = key(true, &[(1.0, 0.0), (3.0, 0.5), (11.0, 0.1)]);
        let owner = KeyOwner { elements: 2, ..Default::default() };
        assert_eq!(k.evaluate(&owner, None).unwrap(), [[3.0, 0.0, 1.0]; 2]);
        assert_eq!(k.evaluate(&owner, Some(&[true, true, false])).unwrap(), [[2.0, 0.0, 1.0]; 2]);
        // Relative to another one.
        k.blocks[2].relative = 1;
        assert_eq!(k.evaluate(&owner, None).unwrap()[0][0], 2.8);
        k.blocks[1].flag = KEYBLOCK_MUTE;
        assert_eq!(k.evaluate(&owner, None).unwrap()[0][0], 1.8);
        assert_eq!(k.evaluate(&KeyOwner { only: Some(2), ..owner }, None).unwrap()[0][0], 11.0);
        assert_eq!(k.evaluate(&KeyOwner { only: Some(1), ..owner }, None).unwrap()[0][0], 1.0);
    }

    #[test]
    fn absolute_shapes_follow_each_other() {
        let mut k = key(false, &[(0.0, 0.0), (1.0, 0.0), (3.0, 0.0)]);
        let owner = KeyOwner { elements: 2, ..Default::default() };
        for (ctime, x) in [(-5.0, 0.0), (0.0, 0.0), (5.0, 0.5), (10.0, 1.0), (15.0, 2.0), (99.0, 3.0)] {
            k.ctime = ctime;
            let got = k.evaluate(&owner, None).unwrap()[0][0];
            assert!((got - x).abs() < 1e-5, "{ctime}: {got}");
        }
    }

    #[test]
    fn moving_a_shape_keeps_what_is_relative_to_it() {
        let mut k = key(true, &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)]);
        (k.blocks[2].relative, k.blocks[3].relative) = (1, 2);
        let names = |k: &Key| k.blocks.iter().map(|b| b.data[0][0] as i32).collect::<Vec<_>>();
        let times: Vec<f32> = k.blocks.iter().map(|b| b.pos).collect();
        assert_eq!(k.move_block(1, 3, 2), Some(1));
        assert_eq!(names(&k), [0, 2, 3, 1]);
        assert_eq!(k.blocks.iter().map(|b| b.relative).collect::<Vec<_>>(), [0, 3, 1, 0]);
        assert_eq!(k.blocks.iter().map(|b| b.pos).collect::<Vec<_>>(), times);
        assert!(k.is_basis(3) && !k.is_basis(2));
        assert_eq!(k.dependent_keys(3).unwrap(), [false, true, true, false]);
        assert_eq!(k.duplicate(1), Some(2));
        assert_eq!(k.blocks[2].name, "Key 2.001");
        assert_eq!(k.rename(0, "Key 1").unwrap(), "Key 1.001");
    }
}
