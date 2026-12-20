// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/boxpack_2d.cc (v5.3.1).

//! Laying boxes beside each other without overlap: into as small a corner as goes, or into a given
//! area.

use crate::math_base::max_ff;
use crate::sort::qsort_r;
use std::cmp::Ordering;

const EPSILON: f32 = 0.000_000_1;
const EPSILON_MERGE: f32 = 0.000_01;
const EPSILON_BIAS: f32 = 0.000_001;

// The corners, and a flag for each quarter around one: what is there, seen from the corner.
const BL: usize = 0;
const TR: usize = 1;
const TL: usize = 2;
const BR: usize = 3;
const BLF: u8 = 1;
const TRF: u8 = 2;
const TLF: u8 = 4;
const BRF: u8 = 8;
const CORNERFLAGS: u8 = BLF | TRF | TLF | BRF;

/// A box to lay out: `w` and `h` are given, `x` and `y` come back. `index` is the caller's, as the
/// boxes get sorted.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxPack {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub index: usize,
}

/// A corner of a box, or of several that touch there.
#[derive(Clone, Copy, Default)]
struct BoxVert {
    x: f32,
    y: f32,
    /// The quarters where a box can still go.
    free: u8,
    used: bool,
    /// Makes corners nearer to the origin win when the rest is equal.
    bias: f32,
    /// The box in each quarter.
    boxes: [Option<usize>; 4],
    /// The box that was in the way in each quarter last time.
    isect_cache: [Option<usize>; 4],
}

#[derive(Default)]
struct Packer {
    size: Vec<[f32; 2]>,
    /// Each box's corners, as numbers of `verts`.
    corners: Vec<[usize; 4]>,
    verts: Vec<BoxVert>,
}

fn item<T: Copy + Default>(v: &[T], i: usize) -> T {
    v.get(i).copied().unwrap_or_default()
}

impl Packer {
    fn new(boxes: &[BoxPack]) -> Self {
        let mut p = Packer {
            size: boxes.iter().map(|b| [b.w, b.h]).collect(),
            corners: (0..boxes.len()).map(|i| std::array::from_fn(|c| 4 * i + c)).collect(),
            verts: vec![BoxVert::default(); 4 * boxes.len()],
        };
        // Each corner has its own box in the quarter opposite to it.
        for (i, v) in p.verts.iter_mut().enumerate() {
            let quarter = [TR, BL, BR, TL].into_iter().nth(i % 4).unwrap_or(0);
            v.free = CORNERFLAGS & !(1 << quarter);
            if let Some(b) = v.boxes.get_mut(quarter) {
                *b = Some(i / 4);
            }
        }
        p
    }

    /// The number of the vertex at a box's corner.
    fn at(&self, of: usize, corner: usize) -> usize {
        item(&item(&self.corners, of), corner)
    }

    fn set(&mut self, of: usize, corner: usize, vert: usize) {
        if let Some(v) = self.corners.get_mut(of).and_then(|c| c.get_mut(corner)) {
            *v = vert;
        }
    }

    fn vert(&self, of: usize, corner: usize) -> BoxVert {
        item(&self.verts, self.at(of, corner))
    }

    /// Takes quarters at a box's corner away.
    fn close(&mut self, of: usize, corner: usize, quarters: u8) {
        let i = self.at(of, corner);
        if let Some(v) = self.verts.get_mut(i) {
            v.free &= !quarters;
        }
    }

    fn min(&self, of: usize) -> [f32; 2] {
        let v = self.vert(of, BL);
        [v.x, v.y]
    }

    fn max(&self, of: usize) -> [f32; 2] {
        let v = self.vert(of, TR);
        [v.x, v.y]
    }

    /// Moves a box so that the corner opposite to `quarter` is at `at`.
    fn place(&mut self, of: usize, quarter: usize, at: [f32; 2]) {
        let [w, h] = item(&self.size, of);
        let (x0, x1) = if quarter == BL || quarter == TL { (at[0] - w, at[0]) } else { (at[0], at[0] + w) };
        let (y0, y1) = if quarter == BL || quarter == BR { (at[1] - h, at[1]) } else { (at[1], at[1] + h) };
        for (corner, x, y) in [(BL, x0, y0), (TR, x1, y1), (TL, x0, y1), (BR, x1, y0)] {
            let i = self.at(of, corner);
            if let Some(v) = self.verts.get_mut(i) {
                (v.x, v.y) = (x, y);
            }
        }
    }

    /// `box_isect`.
    fn isect(&self, a: usize, b: usize) -> bool {
        let ([ax0, ay0], [ax1, ay1]) = (self.min(a), self.max(a));
        let ([bx0, by0], [bx1, by1]) = (self.min(b), self.max(b));
        !(ax0 + EPSILON >= bx1 || ay0 + EPSILON >= by1 || ax1 - EPSILON <= bx0 || ay1 - EPSILON <= by0)
    }

    /// Marks a box's new corners as used; their numbers are added to `out`.
    fn use_corners(&mut self, of: usize, out: &mut Vec<usize>) {
        for corner in 0..4 {
            let i = self.at(of, corner);
            if let Some(v) = self.verts.get_mut(i)
                && !v.used
            {
                v.used = true;
                v.bias = (v.x * v.y) * EPSILON_BIAS;
                out.push(i);
            }
        }
    }

    /// Two boxes `a` and `b` touch along a side that starts at the same corner; `sizes` are their
    /// sides' lengths. Where both sides end, the two corners become one; else the quarters that
    /// the longer side covers at the shorter one's end are closed. `keep` is the corner that stays
    /// if it is used, `mask` what the two cover of each other.
    fn join(&mut self, a: (usize, usize), b: (usize, usize), sizes: [f32; 2], keep_a: bool, mask: u8, close: [u8; 2]) {
        let [size_a, size_b] = sizes;
        if (size_a - size_b).abs() < EPSILON_MERGE {
            let (first, second) = if keep_a { (a, b) } else { (b, a) };
            let (to, from) = if self.vert(first.0, first.1).used { (first, second) } else { (second, first) };
            let quarters = self.vert(from.0, from.1).free & !mask;
            self.close(to.0, to.1, !quarters);
            let vert = self.at(to.0, to.1);
            self.set(from.0, from.1, vert);
        } else if size_a > size_b {
            self.close(b.0, b.1, close[0]);
        } else {
            self.close(a.0, a.1, close[1]);
        }
    }

    /// What follows from box `of` standing in a quarter of vertex `vert`.
    fn placed(&mut self, of: usize, vert: usize) {
        if self.min(of)[0] <= 0.0 {
            self.close(of, TL, TLF | BLF);
            self.close(of, BL, TLF | BLF);
        } else if self.min(of)[1] <= 0.0 {
            self.close(of, BL, BRF | BLF);
            self.close(of, BR, BRF | BLF);
        }
        let boxes = item(&self.verts, vert).boxes;
        let [blb, trb, tlb, brb] = boxes;
        // Both are there, and one of them is the new one.
        let pair = |a: Option<usize>, b: Option<usize>| a.zip(b).filter(|&(a, b)| a == of || b == of);
        let w = |p: &Self, i: usize| item(&p.size, i)[0];
        let h = |p: &Self, i: usize| item(&p.size, i)[1];
        if let Some((a, b)) = pair(tlb, trb) {
            let sizes = [h(self, a), h(self, b)];
            self.join((a, TR), (b, TL), sizes, false, BLF | BRF, [TLF | BLF, TRF | BRF]);
        } else if let Some((a, b)) = pair(blb, brb) {
            let sizes = [h(self, a), h(self, b)];
            self.join((a, BR), (b, BL), sizes, true, TRF | TLF, [TLF | BLF, TRF | BRF]);
        }
        if let Some((a, b)) = pair(tlb, blb) {
            let sizes = [w(self, a), w(self, b)];
            self.join((a, BL), (b, TL), sizes, false, TRF | BRF, [TLF | TRF, BLF | BRF]);
        } else if let Some((a, b)) = pair(trb, brb) {
            let sizes = [w(self, a), w(self, b)];
            self.join((a, BR), (b, TR), sizes, false, TLF | BLF, [TLF | TRF, BLF | BRF]);
        }
    }

    /// `vertex_sort`: where box `of` makes the whole the least bigger.
    fn vertex_order(&self, of: usize, a: usize, b: usize) -> Ordering {
        let [w, h] = item(&self.size, of);
        let (a, b) = (item(&self.verts, a), item(&self.verts, b));
        match (a.free, b.free) {
            (0, 0) => return Ordering::Equal,
            (0, _) => return Ordering::Greater,
            (_, 0) => return Ordering::Less,
            _ => {}
        }
        let reach = |v: &BoxVert| max_ff(v.x + w, v.y + h) + v.bias;
        reach(&a).partial_cmp(&reach(&b)).unwrap_or(Ordering::Equal)
    }

    /// Puts box `of` in the first quarter around vertex `vert` where nothing is in the way.
    fn try_vert(&mut self, of: usize, vert: usize) -> bool {
        for quarter in 0..4 {
            let v = item(&self.verts, vert);
            if v.free & (1 << quarter) == 0 {
                continue;
            }
            self.place(of, quarter, [v.x, v.y]);
            let [x, y] = self.min(of);
            if x < 0.0 || y < 0.0 || item(&v.isect_cache, quarter).is_some_and(|b| self.isect(of, b)) {
                continue;
            }
            let in_the_way = (0..of).find(|&b| self.isect(of, b));
            let Some(v) = self.verts.get_mut(vert) else { continue };
            if in_the_way.is_some() {
                if let Some(cache) = v.isect_cache.get_mut(quarter) {
                    *cache = in_the_way;
                }
                continue;
            }
            v.free &= !(1 << quarter);
            if let Some(b) = v.boxes.get_mut(quarter) {
                *b = Some(of);
            }
            let corner = [TR, BL, BR, TL].into_iter().nth(quarter).unwrap_or(0);
            self.set(of, corner, vert);
            return true;
        }
        false
    }
}

/// `BLI_box_pack_2d`: sets the boxes' `x` and `y`, from 0, 0 outwards, and gives the size of the
/// whole.
///
/// With `sort_boxes` the boxes come back sorted, the largest first, which packs better. (The
/// original leaves boxes of the same area in an order that depends on the C library; here they
/// keep theirs.)
pub fn box_pack_2d(boxes: &mut [BoxPack], sort_boxes: bool) -> [f32; 2] {
    if sort_boxes {
        let area = |b: &BoxPack| b.w * b.h;
        boxes.sort_by(|a, b| area(b).partial_cmp(&area(a)).unwrap_or(Ordering::Equal));
    }
    let Some(first) = boxes.first() else { return [0.0; 2] };
    let mut total = [first.w, first.h];
    let mut p = Packer::new(boxes);
    p.close(0, BL, CORNERFLAGS);
    p.close(0, BR, BLF | BRF);
    p.close(0, TL, BLF | TLF);
    p.place(0, TR, [0.0; 2]);
    // The corners in use that can have more boxes, the best first.
    let mut verts = Vec::with_capacity(3 * boxes.len());
    p.use_corners(0, &mut verts);
    verts.remove(0);
    for (i, b) in boxes.iter_mut().enumerate() {
        if i > 0 {
            qsort_r(&mut verts, &mut |&x, &y| p.vertex_order(i, x, y));
            let last = verts.iter().rposition(|&v| item(&p.verts, v).free != 0).unwrap_or(0);
            verts.truncate(last + 1);
            if let Some(v) = verts.iter().copied().find(|&v| p.try_vert(i, v)) {
                let max = p.max(i);
                total = [max_ff(max[0], total[0]), max_ff(max[1], total[1])];
                p.placed(i, v);
                p.use_corners(i, &mut verts);
            }
        }
        [b.x, b.y] = p.min(i);
    }
    total
}

/// `BLI_box_pack_2d_fixedarea`: where each box of a width and height goes in an area of `size`, or
/// none when it doesn't fit any more. Larger boxes should come first.
pub fn box_pack_2d_fixedarea(boxes: &[[i32; 2]], size: [i32; 2]) -> Vec<Option<[i32; 2]>> {
    /// What is still free: x, y, width, height.
    type Space = [i32; 4];
    let mut spaces: Vec<Space> = vec![[0, 0, size[0], size[1]]];
    let place = |&[bw, bh]: &[i32; 2]| {
        let at = spaces.iter().position(|&[_, _, w, h]| bw <= w && bh <= h)?;
        let space = spaces.get_mut(at)?;
        let [x, y, w, h] = *space;
        if bw == w && bh == h {
            spaces.remove(at);
        } else if bw == w {
            *space = [x, y + bh, w, h - bh];
        } else if bh == h {
            *space = [x + bw, y, w - bw, h];
        } else {
            // Cut the rest in two, so that the larger part is as large as it can be.
            let rest = if w * (h - bh) > (w - bw) * h {
                *space = [x, y + bh, w, h - bh];
                [x + bw, y, w - bw, bh]
            } else {
                *space = [x + bw, y, w - bw, h];
                [x, y + bh, bw, h - bh]
            };
            spaces.insert(0, rest);
        }
        Some([x, y])
    };
    boxes.iter().map(place).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(n: usize) -> impl Iterator<Item = f32> {
        let mut seed = n as u32;
        std::iter::repeat_with(move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            ((seed >> 8) % 1000 + 1) as f32 / 1000.0
        })
    }

    #[test]
    fn packed_boxes_do_not_overlap() {
        for n in [0, 1, 2, 5, 30, 200] {
            for same in [false, true] {
                let mut r = numbers(n);
                let mut boxes: Vec<BoxPack> = (0..n)
                    .map(|index| {
                        let (w, h) = if same { (0.5, 0.25) } else { (r.next().unwrap(), r.next().unwrap()) };
                        BoxPack { w, h, index, ..Default::default() }
                    })
                    .collect();
                let [w, h] = box_pack_2d(&mut boxes, true);
                let area: f32 = boxes.iter().map(|b| b.w * b.h).sum();
                assert!(w * h >= area - 1e-3 && (n < 30 || w * h < area * 1.5), "{n}: {w} {h} {area}");
                for (i, a) in boxes.iter().enumerate() {
                    assert!(a.x >= 0.0 && a.y >= 0.0 && a.x + a.w <= w + 1e-5 && a.y + a.h <= h + 1e-5);
                    for b in &boxes[..i] {
                        let apart = |x: f32, w: f32, y: f32, h: f32| x + w <= y + 1e-5 || y + h <= x + 1e-5;
                        assert!(apart(a.x, a.w, b.x, b.w) || apart(a.y, a.h, b.y, b.h), "{n}: {a:?} {b:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_fixed_area_fills_up() {
        assert_eq!(box_pack_2d_fixedarea(&[[4, 4]; 5], [8, 8]).iter().flatten().count(), 4);
        assert_eq!(box_pack_2d_fixedarea(&[[9, 1], [8, 8], [1, 1]], [8, 8]), [None, Some([0, 0]), None]);
        let boxes = [[5, 3], [3, 5], [4, 2], [2, 2], [1, 1]];
        let at = box_pack_2d_fixedarea(&boxes, [8, 8]);
        let spot = |i: usize| at[i].map(|[x, y]| [x, y, x + boxes[i][0], y + boxes[i][1]]);
        for i in 0..5 {
            let Some([x0, y0, x1, y1]) = spot(i) else { continue };
            assert!(x1 <= 8 && y1 <= 8);
            for [a0, b0, a1, b1] in (0..i).filter_map(spot) {
                assert!(a1 <= x0 || x1 <= a0 || b1 <= y0 || y1 <= b0);
            }
        }
    }
}
