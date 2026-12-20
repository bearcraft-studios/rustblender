// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Outlines of glyphs, in 64ths of a pixel, and the exact share of each pixel they cover.
//!
//! Blender leaves this to the FreeType library. So that glyphs come out with the same bytes, this
//! follows FreeType's way of doing it (ftgrays.c and ftoutln.c: how curves are cut into lines, how
//! a line is followed from pixel to pixel, how outlines are made bolder), written anew in Rust.
//! Portions of this software are copyright (c) The FreeType Project (https://freetype.org), used
//! under the FreeType License (LICENSES/FTL.txt).

/// What a point of an outline is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Tag {
    On,
    /// Control point of a quadratic curve; between two of them lies an unwritten point.
    Conic,
    /// One of the two control points of a cubic curve.
    Cubic,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Outline {
    /// One list of points for each contour.
    pub contours: Vec<Vec<([i32; 2], Tag)>>,
}

/// Coverage of pixels, rows from the top.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Coverage {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u8>,
}

pub(crate) fn mul_fix(a: i32, b: i32) -> i32 {
    let p = i64::from(a) * i64::from(b);
    // Half rounds away from zero.
    (if p >= 0 { (p + 0x8000) >> 16 } else { -((-p + 0x8000) >> 16) }) as i32
}

pub(crate) fn mul_div(a: i64, b: i64, c: i64) -> i64 {
    if c == 0 {
        return 0x7FFF_FFFF;
    }
    let sign = if (a < 0) ^ (b < 0) ^ (c < 0) { -1 } else { 1 };
    let (a, b, c) = (a.abs(), b.abs(), c.abs());
    sign * ((a * b + (c >> 1)) / c)
}

pub(crate) fn div_fix(a: i64, b: i64) -> i64 {
    mul_div(a, 0x10000, b)
}

impl Outline {
    fn points_mut(&mut self) -> impl Iterator<Item = &mut [i32; 2]> {
        self.contours.iter_mut().flatten().map(|p| &mut p.0)
    }

    pub fn is_empty(&self) -> bool {
        self.contours.iter().all(Vec::is_empty)
    }

    pub fn translate(&mut self, x: i32, y: i32) {
        self.points_mut().for_each(|p| *p = [p[0] + x, p[1] + y]);
    }

    /// Multiplies by a matrix of 16.16 numbers: xx, xy, yx, yy.
    pub fn transform(&mut self, m: [i32; 4]) {
        self.points_mut().for_each(|p| {
            let [x, y] = *p;
            *p = [mul_fix(x, m[0]) + mul_fix(y, m[1]), mul_fix(x, m[2]) + mul_fix(y, m[3])];
        });
    }

    /// The box around all points, control points too: x from, y from, x to, y to.
    pub fn control_box(&self) -> [i32; 4] {
        let mut points = self.contours.iter().flatten().map(|p| p.0);
        let Some([x, y]) = points.next() else { return [0; 4] };
        points.fold([x, y, x, y], |b, [x, y]| [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)])
    }

    /// Whether filled contours run as TrueType's do, clockwise; none for an empty outline.
    fn clockwise(&self) -> Option<bool> {
        let mut area = 0i64;
        for c in &self.contours {
            let Some(mut last) = c.last().map(|p| p.0) else { continue };
            for (p, _) in c {
                area += i64::from(p[1] - last[1]) * i64::from(p[0] + last[0]);
                last = *p;
            }
        }
        (area != 0).then_some(area < 0)
    }

    /// Makes strokes wider by `strength`, sideways only (`FT_Outline_EmboldenXY`).
    pub fn embolden_x(&mut self, strength: i32) {
        let strength = strength / 2;
        let Some(clockwise) = self.clockwise().filter(|_| strength != 0) else { return };
        for contour in &mut self.contours {
            embolden_contour(contour, strength, clockwise);
        }
    }

    /// The share of each pixel that is covered, 0 to 255.
    pub fn coverage(&self) -> Coverage {
        let b = self.control_box();
        let (left, bottom) = (b[0] >> 6, b[1] >> 6);
        let (width, height) = (((b[2] + 63) >> 6) - left, ((b[3] + 63) >> 6) - bottom);
        let mut out = Coverage { left, top: bottom + height, width, height, pixels: Vec::new() };
        if self.is_empty() || width <= 0 || height <= 0 || width > 0x4000 || height > 0x4000 {
            return Coverage { left, top: bottom + height.max(0), ..Coverage::default() };
        }
        let mut cells = Cells::new(width, height);
        for contour in &self.contours {
            decompose(contour, -left * 64, -bottom * 64, &mut cells);
        }
        out.pixels = cells.sweep();
        out
    }
}

/// A vector of length one in 16.16 and the length it had, to the bit as FreeType has them
/// (`FT_Vector_NormLen`).
fn normalized([x, y]: [i32; 2]) -> ([i64; 2], i64) {
    let unit = |v: i32| i64::from(v.signum()) * 0x10000;
    let (mut a, mut b) = (x.unsigned_abs(), y.unsigned_abs());
    if a == 0 || b == 0 {
        return ([unit(x), unit(y)], i64::from(a.max(b)));
    }
    let estimate = |a: u32, b: u32| if a > b { a + (b >> 1) } else { b + (a >> 1) };
    let mut l = estimate(a, b);
    // So that the length is near one.
    let mut shift = l.leading_zeros() as i32;
    shift -= 15 + i32::from(l >= 0xAAAA_AAAAu32 >> shift);
    if shift > 0 {
        (a, b) = (a << shift, b << shift);
        l = estimate(a, b);
    } else {
        (a, b, l) = (a >> -shift, b >> -shift, l >> -shift);
    }
    // One over the length, less one, by Newton's iterations.
    let mut r = 0x10000 - l as i32;
    let by = |v: u32, r: i32| (v as i32).wrapping_add((v as i32).wrapping_mul(r) >> 16) as u32;
    let (mut u, mut v);
    loop {
        (u, v) = (by(a, r), by(b, r));
        let square = u.wrapping_mul(u).wrapping_add(v.wrapping_mul(v)) as i32;
        let z = square.wrapping_neg() / 0x200;
        let z = z.wrapping_mul((0x10000 + r) >> 8) / 0x10000;
        r += z;
        if z <= 0 {
            break;
        }
    }
    let l = 0x10000 + (u.wrapping_mul(a).wrapping_add(v.wrapping_mul(b)) as i32) / 0x10000;
    let l = if shift > 0 { (l + (1 << (shift - 1))) >> shift } else { l << -shift };
    ([i64::from(x.signum()) * i64::from(u), i64::from(y.signum()) * i64::from(v)], i64::from(l))
}

fn embolden_contour(points: &mut [([i32; 2], Tag)], strength: i32, clockwise: bool) {
    let n = points.len();
    if n == 0 {
        return;
    }
    let at = |points: &[([i32; 2], Tag)], i: usize| points.get(i).map(|p| p.0).unwrap_or_default();
    // The direction in 16.16 and the length.
    let direction = |from: [i32; 2], to: [i32; 2]| normalized([to[0] - from[0], to[1] - from[1]]);
    let fix = |a: i64, b: i64| i64::from(mul_fix(a as i32, b as i32));
    let strength = i64::from(strength);
    let next = |i: usize| if i + 1 < n { i + 1 } else { 0 };
    let (mut i, mut j) = (n - 1, 0);
    let mut moved: Option<(usize, [i64; 2], i64)> = None;
    let (mut incoming, mut l_in) = ([0i64; 2], 0i64);
    while j != i && moved.is_none_or(|m| m.0 != i) {
        let (out, l_out) = match moved {
            Some((k, anchor, l)) if j == k => (anchor, l),
            _ => direction(at(points, i), at(points, j)),
        };
        if l_out == 0 {
            j = next(j);
            continue;
        }
        if l_in != 0 {
            moved.get_or_insert((i, incoming, l_in));
            let mut d = fix(incoming[0], out[0]) + fix(incoming[1], out[1]);
            let mut shift = 0;
            // Not where the contour turns back on itself.
            if d > -0xF000 {
                d += 0x10000;
                shift = incoming[1] + out[1];
                let mut q = fix(out[0], incoming[1]) - fix(out[1], incoming[0]);
                if clockwise {
                    shift = -shift;
                    q = -q;
                }
                let l = l_in.min(l_out);
                shift = if fix(strength, q) <= fix(l, d) { mul_div(shift, strength, d) } else { mul_div(shift, l, q) };
            }
            while i != j {
                if let Some(p) = points.get_mut(i) {
                    p.0[0] += (strength + shift) as i32;
                }
                i = next(i);
            }
        } else {
            i = j;
        }
        (incoming, l_in) = (out, l_out);
        j = next(j);
    }
}

/// Follows a contour, moved by `dx` and `dy`, as lines and curves (`FT_Outline_Decompose`).
fn decompose(contour: &[([i32; 2], Tag)], dx: i32, dy: i32, cells: &mut Cells) {
    let mut points: Vec<([i32; 2], Tag)> = contour.iter().map(|(p, t)| ([p[0] + dx, p[1] + dy], *t)).collect();
    let middle = |a: [i32; 2], b: [i32; 2]| [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else { return };
    let start = match (first.1, last.1) {
        (Tag::On, _) => {
            points.remove(0);
            first.0
        }
        (_, Tag::On) => {
            points.pop();
            last.0
        }
        _ => middle(first.0, last.0),
    };
    cells.move_to(start);
    let mut rest = points.into_iter();
    let mut control: Option<[i32; 2]> = None;
    while let Some((p, tag)) = rest.next() {
        match (tag, control) {
            (Tag::On, None) => cells.line_to(p),
            (Tag::On, Some(c)) => {
                cells.conic_to(c, p);
                control = None;
            }
            (Tag::Conic, None) => control = Some(p),
            (Tag::Conic, Some(c)) => {
                cells.conic_to(c, middle(c, p));
                control = Some(p);
            }
            (Tag::Cubic, _) => {
                let second = rest.next().map_or(p, |p| p.0);
                let to = rest.next().map_or(start, |p| p.0);
                cells.cubic_to(p, second, to);
            }
        }
    }
    match control {
        Some(c) => cells.conic_to(c, start),
        None => cells.line_to(start),
    }
}

const PIXEL: i64 = 256;

/// For each pixel how far lines run up through it, and the area to their left.
struct Cells {
    width: i32,
    height: i32,
    /// `cover` and `area`, with a column and a row more than there are pixels.
    cells: Vec<(i32, i32)>,
    x: i64,
    y: i64,
    at: usize,
}

impl Cells {
    fn new(width: i32, height: i32) -> Self {
        let n = (width as usize + 1) * (height as usize + 1);
        Cells { width, height, cells: vec![(0, 0); n], x: 0, y: 0, at: 0 }
    }

    fn set_cell(&mut self, ex: i64, ey: i64) {
        let x = ex.clamp(0, i64::from(self.width)) as usize;
        let y = ey.clamp(0, i64::from(self.height)) as usize;
        self.at = y * (self.width as usize + 1) + x;
    }

    fn integrate(&mut self, a: i64, b: i64) {
        if let Some(c) = self.cells.get_mut(self.at) {
            c.0 += a as i32;
            c.1 += (a * b) as i32;
        }
    }

    fn move_to(&mut self, p: [i32; 2]) {
        (self.x, self.y) = (i64::from(p[0]) * 4, i64::from(p[1]) * 4);
        self.set_cell(self.x >> 8, self.y >> 8);
    }

    fn line_to(&mut self, p: [i32; 2]) {
        self.line(i64::from(p[0]) * 4, i64::from(p[1]) * 4);
    }

    /// `gray_render_line`.
    fn line(&mut self, to_x: i64, to_y: i64) {
        let (mut ex1, mut ey1) = (self.x >> 8, self.y >> 8);
        let (ex2, ey2) = (to_x >> 8, to_y >> 8);
        let (mut fx1, mut fy1) = (self.x & 255, self.y & 255);
        let (dx, dy) = (to_x - self.x, to_y - self.y);
        if dy == 0 {
            if dx != 0 {
                self.set_cell(ex2, ey2);
            }
        } else if dx == 0 {
            let (from, to, step) = if dy > 0 { (0, PIXEL, 1) } else { (PIXEL, 0, -1) };
            while ey1 != ey2 {
                self.integrate(to - fy1, fx1 * 2);
                fy1 = from;
                ey1 += step;
                self.set_cell(ex1, ey1);
            }
        } else if ex1 != ex2 || ey1 != ey2 {
            // Division by multiplying with the inverse, which may come out one lower.
            let inverse = |b: i64| 0xFFFF_FFFFi64 / b;
            let (dx_r, dy_r) = (if ex1 != ex2 { inverse(dx) } else { 0 }, if ey1 != ey2 { inverse(dy) } else { 0 });
            let divide = |a: i64, r: i64| ((a as u64).wrapping_mul(r as u64) >> 32) as i64;
            // Which side of the pixel the line leaves by shows in the sign of this.
            let mut prod = dx * fy1 - dy * fx1;
            while ex1 != ex2 || ey1 != ey2 {
                let (fx2, fy2);
                if prod - dx * PIXEL > 0 && prod <= 0 {
                    (fx2, fy2) = (0, divide(-prod, -dx_r));
                    prod -= dy * PIXEL;
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    (fx1, fy1) = (PIXEL, fy2);
                    ex1 -= 1;
                } else if prod - dx * PIXEL + dy * PIXEL > 0 && prod - dx * PIXEL <= 0 {
                    prod -= dx * PIXEL;
                    (fx2, fy2) = (divide(-prod, dy_r), PIXEL);
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    (fx1, fy1) = (fx2, 0);
                    ey1 += 1;
                } else if prod + dy * PIXEL >= 0 && prod - dx * PIXEL + dy * PIXEL <= 0 {
                    prod += dy * PIXEL;
                    (fx2, fy2) = (PIXEL, divide(prod, dx_r));
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    (fx1, fy1) = (0, fy2);
                    ex1 += 1;
                } else {
                    (fx2, fy2) = (divide(prod, -dy_r), 0);
                    prod += dx * PIXEL;
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    (fx1, fy1) = (fx2, PIXEL);
                    ey1 -= 1;
                }
                self.set_cell(ex1, ey1);
            }
        }
        self.integrate((to_y & 255) - fy1, fx1 + (to_x & 255));
        (self.x, self.y) = (to_x, to_y);
    }

    /// `gray_render_conic`: as many equal steps as bring it within a quarter of the 256ths.
    fn conic_to(&mut self, control: [i32; 2], to: [i32; 2]) {
        let up = |v: i32| i64::from(v) * 4;
        let (p1, p2) = ([up(control[0]), up(control[1])], [up(to[0]), up(to[1])]);
        let (bx, by) = (p1[0] - self.x, p1[1] - self.y);
        let (ax, ay) = (p2[0] - p1[0] - bx, p2[1] - p1[1] - by);
        let mut d = ax.abs().max(ay.abs());
        if d <= PIXEL / 4 {
            return self.line(p2[0], p2[1]);
        }
        let mut shift = 0;
        while d > PIXEL / 4 {
            d >>= 2;
            shift += 1;
        }
        // Differences of differences, scaled by 2^32.
        let (rx, ry) = (shl(ax, 33 - 2 * shift), shl(ay, 33 - 2 * shift));
        let mut qx = shl(bx, 33 - shift) + shl(ax, 32 - 2 * shift);
        let mut qy = shl(by, 33 - shift) + shl(ay, 32 - 2 * shift);
        let (mut px, mut py) = (self.x << 32, self.y << 32);
        for _ in 0..1u32 << shift {
            px += qx;
            py += qy;
            qx += rx;
            qy += ry;
            self.line(px >> 32, py >> 32);
        }
    }

    /// `gray_render_cubic`: halved until the control points are within half a pixel of the thirds.
    fn cubic_to(&mut self, c1: [i32; 2], c2: [i32; 2], to: [i32; 2]) {
        let up = |p: [i32; 2]| [i64::from(p[0]) * 4, i64::from(p[1]) * 4];
        // Arcs from the end to the start, the next one to draw last.
        let mut stack = vec![[up(to), up(c2), up(c1), [self.x, self.y]]];
        while let Some(arc) = stack.pop() {
            let [a0, a1, a2, a3] = arc;
            let far = |i: usize| {
                let get = |p: [i64; 2]| p.get(i).copied().unwrap_or_default();
                let (p0, p1, p2, p3) = (get(a0), get(a1), get(a2), get(a3));
                (2 * p0 - 3 * p1 + p3).abs() > PIXEL / 2 || (p0 - 3 * p2 + 2 * p3).abs() > PIXEL / 2
            };
            if (far(0) || far(1)) && stack.len() < 32 {
                let (mut first, mut second) = ([[0i64; 2]; 4], [[0i64; 2]; 4]);
                for axis in 0..2 {
                    let get = |p: [i64; 2]| p.get(axis).copied().unwrap_or_default();
                    // `gray_split_cubic`.
                    let (b0, b3) = (get(a0), get(a3));
                    let a = get(a0) + get(a1);
                    let mut b = get(a1) + get(a2);
                    let c = get(a2) + get(a3);
                    let b5 = c >> 1;
                    let c2 = c + b;
                    let b4 = c2 >> 2;
                    let b1 = a >> 1;
                    b += a;
                    let b2 = b >> 2;
                    let m = (b + c2) >> 3;
                    for (p, v) in first.iter_mut().zip([m, b4, b5, b3]).chain(second.iter_mut().zip([b0, b1, b2, m])) {
                        if let Some(p) = p.get_mut(axis) {
                            *p = v;
                        }
                    }
                }
                stack.push(second);
                stack.push(first);
            } else {
                self.line(a0[0], a0[1]);
            }
        }
    }

    fn sweep(&self) -> Vec<u8> {
        let width = self.width as usize;
        let mut out = vec![0u8; width * self.height as usize];
        let rows = self.cells.chunks_exact(width + 1).take(self.height as usize);
        // The bitmap's first row is the top one.
        for (row, line) in rows.zip(out.chunks_exact_mut(width).rev()) {
            let mut cover = 0i32;
            for (&(c, a), pixel) in row.iter().zip(line) {
                cover += c * (PIXEL as i32 * 2);
                let mut v = (cover - a) >> 9;
                if v < 0 {
                    v = !v;
                }
                *pixel = v.min(255) as u8;
            }
        }
        out
    }
}

const fn shl(v: i64, by: i32) -> i64 {
    if by >= 0 { v << by } else { v >> -by }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(x: i32, y: i32, size: i32) -> Outline {
        let p = |x: i32, y: i32| ([x, y], Tag::On);
        Outline { contours: vec![vec![p(x, y), p(x, y + size), p(x + size, y + size), p(x + size, y)]] }
    }

    #[test]
    fn whole_and_part_pixels() {
        let c = square(0, 0, 128).coverage();
        assert_eq!((c.left, c.top, c.width, c.height), (0, 2, 2, 2));
        assert!(c.pixels.iter().all(|p| *p == 255));
        // A quarter of each of four pixels.
        let c = square(32, -32, 64).coverage();
        assert_eq!((c.left, c.top, c.width, c.height), (0, 1, 2, 2));
        assert!(c.pixels.iter().all(|p| *p == 64), "{:?}", c.pixels);
    }

    #[test]
    fn bolder_is_wider_not_higher() {
        let mut o = square(0, 0, 640);
        o.embolden_x(64);
        assert_eq!(o.control_box(), [0, 0, 704, 640]);
    }

    #[test]
    fn directions_have_length_one() {
        // Worked out apart from this code by the steps of `FT_Vector_NormLen`, whose lengths of
        // more than 65536 are themselves only right to a few units.
        for (v, unit, length) in [
            ([3, 4], [39321, 52429], 5),
            ([-300, 400], [-39322, 52429], 500),
            ([1, 1], [46341, 46341], 1),
            ([100_000, -7], [65536, -3], 100_002),
            ([0, -5], [0, -65536], 5),
            ([64, 0], [65536, 0], 64),
        ] {
            assert_eq!(normalized(v), (unit, length), "{v:?}");
        }
    }

    #[test]
    fn a_circle_of_curves_has_its_area() {
        // Eight control points, all the points between them unwritten.
        let (r, t) = (640.0f64, (std::f64::consts::PI / 8.0).tan());
        let corner = |x: f64, y: f64| ([(x * r) as i32, (y * r) as i32], Tag::Conic);
        let points = vec![
            corner(t, 1.0),
            corner(1.0, t),
            corner(1.0, -t),
            corner(t, -1.0),
            corner(-t, -1.0),
            corner(-1.0, -t),
            corner(-1.0, t),
            corner(-t, 1.0),
        ];
        let c = Outline { contours: vec![points] }.coverage();
        let area = c.pixels.iter().map(|p| f64::from(*p)).sum::<f64>() / 255.0;
        assert!((area - std::f64::consts::PI * 100.0).abs() < 1.5, "{area}");
    }
}
