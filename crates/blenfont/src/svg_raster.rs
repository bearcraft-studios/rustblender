// SPDX-FileCopyrightText: 2013-2014 Mikko Mononen
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: Zlib

//! SVG pictures as pixels.
//!
//! An altered version of NanoSVG's rasterizer (extern/nanosvg/nanosvgrast.h in Blender v5.3.1), in
//! Rust, made so that every pixel comes out the same. The original's polygon rasterization is
//! heavily based on stb_truetype by Sean Barrett - http://nothings.org/

use crate::svg::{Cap, Gradient, Join, Paint, Shape, Stroke, Svg};
use std::f32::consts::PI;

const SUBSAMPLES: i32 = 5;
const FIX_SHIFT: i32 = 10;
const FIX: i32 = 1 << FIX_SHIFT;
const FIX_MASK: i32 = FIX - 1;
const TESSELLATION: f32 = 0.25;
const DISTANCE: f32 = 0.01;

const CORNER: u8 = 1;
const BEVEL: u8 = 2;
const LEFT: u8 = 4;

#[derive(Clone, Copy, Default)]
struct Point {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    dmx: f32,
    dmy: f32,
    flags: u8,
}

#[derive(Clone, Copy)]
struct Edge {
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    dir: i32,
}

#[derive(Clone, Copy)]
struct Active {
    x: i32,
    dx: i32,
    ey: f32,
    dir: i32,
}

#[derive(Default)]
struct Outline {
    edges: Vec<Edge>,
    points: Vec<Point>,
}

type P2 = [f32; 2];

fn near(a: P2, b: P2) -> bool {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    dx * dx + dy * dy < DISTANCE * DISTANCE
}

fn normalized(x: f32, y: f32) -> (f32, f32, f32) {
    let d = (x * x + y * y).sqrt();
    if d > 1e-6 { (x * (1.0 / d), y * (1.0 / d), d) } else { (x, y, d) }
}

impl Outline {
    fn add_point(&mut self, x: f32, y: f32, flags: u8) {
        if let Some(last) = self.points.last_mut()
            && near([last.x, last.y], [x, y])
        {
            last.flags |= flags;
            return;
        }
        self.points.push(Point { x, y, flags, ..Point::default() });
    }

    fn add_edge(&mut self, a: P2, b: P2) {
        let ([x0, y0], [x1, y1]) = (a, b);
        if y0 < y1 {
            self.edges.push(Edge { x0, y0, x1, y1, dir: 1 });
        } else if y0 > y1 {
            self.edges.push(Edge { x0: x1, y0: y1, x1: x0, y1: y0, dir: -1 });
        }
    }

    /// `nsvg__flattenCubicBez`.
    fn flatten(&mut self, p1: P2, p2: P2, p3: P2, p4: P2, level: u32, kind: u8) {
        if level > 10 {
            return;
        }
        let mid = |a: P2, b: P2| [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        let (p12, p23, p34) = (mid(p1, p2), mid(p2, p3), mid(p3, p4));
        let p123 = mid(p12, p23);
        let (dx, dy) = (p4[0] - p1[0], p4[1] - p1[1]);
        let d2 = ((p2[0] - p4[0]) * dy - (p2[1] - p4[1]) * dx).abs();
        let d3 = ((p3[0] - p4[0]) * dy - (p3[1] - p4[1]) * dx).abs();
        if (d2 + d3) * (d2 + d3) < TESSELLATION * (dx * dx + dy * dy) {
            self.add_point(p4[0], p4[1], kind);
            return;
        }
        let p234 = mid(p23, p34);
        let p1234 = mid(p123, p234);
        self.flatten(p1, p12, p123, p1234, level + 1, 0);
        self.flatten(p1234, p234, p34, p4, level + 1, kind);
    }

    fn flatten_path(&mut self, points: &[P2], scale: f32, kind: u8) {
        self.points.clear();
        let Some(&first) = points.first() else { return };
        self.add_point(first[0] * scale, first[1] * scale, kind);
        for q in points.windows(4).step_by(3) {
            if let &[a, b, c, d] = q {
                let s = |p: P2| [p[0] * scale, p[1] * scale];
                self.flatten(s(a), s(b), s(c), s(d), 0, kind);
            }
        }
    }

    fn fill(&mut self, shape: &Shape, scale: f32) {
        for path in &shape.paths {
            self.flatten_path(&path.points, scale, 0);
            if let Some(&[x, y]) = path.points.first() {
                self.add_point(x * scale, y * scale, 0);
            }
            let points = std::mem::take(&mut self.points);
            if let Some(mut last) = points.last().copied() {
                for p in &points {
                    self.add_edge([last.x, last.y], [p.x, p.y]);
                    last = *p;
                }
            }
            self.points = points;
        }
    }

    fn stroke(&mut self, shape: &Shape, scale: f32) {
        let style = &shape.style;
        let width = style.width * scale;
        for path in &shape.paths {
            self.flatten_path(&path.points, scale, CORNER);
            let (Some(first), Some(last)) = (self.points.first().copied(), self.points.last().copied()) else {
                continue;
            };
            if self.points.len() < 2 {
                continue;
            }
            let mut closed = path.closed;
            // An end on the start closes the path.
            if near([last.x, last.y], [first.x, first.y]) {
                self.points.pop();
                closed = true;
            }
            if style.dashes.is_empty() {
                prepare_stroke(&mut self.points, style);
                let points = std::mem::take(&mut self.points);
                self.expand_stroke(&points, closed, style, width);
            } else {
                self.dash(closed, style, scale, width);
            }
        }
    }

    fn dash(&mut self, closed: bool, style: &Stroke, scale: f32, width: f32) {
        let mut source = std::mem::take(&mut self.points);
        let Some(&first) = source.first() else { return };
        if closed {
            source.push(first);
        }
        let dash = |i: usize| style.dashes.get(i).copied().unwrap_or_default();
        let mut all: f32 = style.dashes.iter().sum();
        if style.dashes.len() % 2 == 1 {
            all *= 2.0;
        }
        let mut offset = style.dash_offset % all;
        if offset < 0.0 {
            offset += all;
        }
        let (mut i, mut on, mut total) = (0, true, 0f32);
        while offset > dash(i) {
            offset -= dash(i);
            i = (i + 1) % style.dashes.len();
        }
        let mut length = (dash(i) - offset) * scale;
        let mut current = first;
        self.points.push(current);
        let mut at = 1;
        while let Some(next) = source.get(at).copied() {
            let (dx, dy) = (next.x - current.x, next.y - current.y);
            let distance = (dx * dx + dy * dy).sqrt();
            if total + distance > length {
                let d = (length - total) / distance;
                let (x, y) = (current.x + dx * d, current.y + dy * d);
                self.add_point(x, y, CORNER);
                if self.points.len() > 1 && on {
                    prepare_stroke(&mut self.points, style);
                    let points = std::mem::take(&mut self.points);
                    self.expand_stroke(&points, false, style, width);
                }
                on = !on;
                i = (i + 1) % style.dashes.len();
                length = dash(i) * scale;
                current = Point { x, y, flags: CORNER, ..current };
                total = 0.0;
                self.points.clear();
                self.points.push(current);
            } else {
                total += distance;
                current = next;
                self.points.push(current);
                at += 1;
            }
        }
        if self.points.len() > 1 && on {
            let points = std::mem::take(&mut self.points);
            self.expand_stroke(&points, false, style, width);
        }
    }

    /// The start or the end of a line; `pair` is its left and right side so far.
    fn cap(&mut self, pair: &mut (P2, P2), p: Point, d: P2, style: &Stroke, width: f32, divisions: i32, connect: bool) {
        let w = width * 0.5;
        let [dx, dy] = d;
        let (dlx, dly) = (dy, -dx);
        let (mut left, mut right);
        if style.cap == Cap::Round {
            (left, right) = ([0.0; 2], [0.0; 2]);
            let mut last = [0f32; 2];
            for i in 0..divisions {
                let a = i as f32 / (divisions - 1) as f32 * PI;
                let (ax, ay) = (a.cos() * w, a.sin() * w);
                let at = [p.x - dlx * ax - dx * ay, p.y - dly * ax - dy * ay];
                if i > 0 {
                    self.add_edge(last, at);
                }
                last = at;
                if i == 0 {
                    left = at;
                } else if i == divisions - 1 {
                    right = at;
                }
            }
        } else {
            let (px, py) = if style.cap == Cap::Square { (p.x - dx * w, p.y - dy * w) } else { (p.x, p.y) };
            left = [px - dlx * w, py - dly * w];
            right = [px + dlx * w, py + dly * w];
            self.add_edge(left, right);
        }
        if connect {
            self.add_edge(pair.0, left);
            self.add_edge(right, pair.1);
        }
        *pair = (left, right);
    }

    fn join(&mut self, pair: &mut (P2, P2), p0: Point, p1: Point, style: &Stroke, width: f32, divisions: i32) {
        let w = width * 0.5;
        let side = |dx: f32, dy: f32| ([p1.x - dx * w, p1.y - dy * w], [p1.x + dx * w, p1.y + dy * w]);
        let (dlx0, dly0, dlx1, dly1) = (p0.dy, -p0.dx, p1.dy, -p1.dx);
        if p1.flags & CORNER == 0 {
            // Straight on.
            let (left, right) = side(p1.dmx, p1.dmy);
            self.add_edge(left, pair.0);
            self.add_edge(pair.1, right);
            *pair = (left, right);
        } else if style.join == Join::Round {
            let (a0, a1) = (dly0.atan2(dlx0), dly1.atan2(dlx1));
            let mut da = a1 - a0;
            if da < PI {
                da += PI * 2.0;
            }
            if da > PI {
                da -= PI * 2.0;
            }
            let n = (((da.abs() / PI) * divisions as f32).ceil() as i32).max(2).min(divisions);
            for i in 0..n {
                let a = a0 + i as f32 / (n - 1) as f32 * da;
                let (ax, ay) = (a.cos() * w, a.sin() * w);
                let (left, right) = ([p1.x - ax, p1.y - ay], [p1.x + ax, p1.y + ay]);
                self.add_edge(left, pair.0);
                self.add_edge(pair.1, right);
                *pair = (left, right);
            }
        } else {
            let (left0, right0) = side(dlx0, dly0);
            let (left1, right1) = side(dlx1, dly1);
            let (middle_left, middle_right) = side(p1.dmx, p1.dmy);
            if style.join == Join::Bevel || p1.flags & BEVEL != 0 {
                self.add_edge(left0, pair.0);
                self.add_edge(left1, left0);
                self.add_edge(pair.1, right0);
                self.add_edge(right0, right1);
                *pair = (left1, right1);
            } else if p1.flags & LEFT != 0 {
                self.add_edge(middle_left, pair.0);
                self.add_edge(pair.1, right0);
                self.add_edge(right0, right1);
                *pair = (middle_left, right1);
            } else {
                self.add_edge(left0, pair.0);
                self.add_edge(left1, left0);
                self.add_edge(pair.1, middle_right);
                *pair = (left1, middle_right);
            }
        }
    }

    /// `nsvg__expandStroke`.
    fn expand_stroke(&mut self, points: &[Point], closed: bool, style: &Stroke, width: f32) {
        let (Some(&first), Some(&last)) = (points.first(), points.last()) else { return };
        // Divisions of half a circle.
        let r = width * 0.5;
        let da = (r / (r + TESSELLATION)).acos() * 2.0;
        let divisions = ((PI / da).ceil() as i32).max(2);
        let mut pair = ([0f32; 2], [0f32; 2]);
        if closed {
            let (dx, dy, length) = normalized(first.x - last.x, first.y - last.y);
            let (px, py) = (last.x + dx * length * 0.5, last.y + dy * length * 0.5);
            let w = width * 0.5;
            pair = ([px - dy * w, py + dx * w], [px + dy * w, py - dx * w]);
            let start = pair;
            let mut p0 = last;
            for &p1 in points {
                self.join(&mut pair, p0, p1, style, width, divisions);
                p0 = p1;
            }
            self.add_edge(start.0, pair.0);
            self.add_edge(pair.1, start.1);
            return;
        }
        let Some(&second) = points.get(1) else { return };
        let (dx, dy, _) = normalized(second.x - first.x, second.y - first.y);
        self.cap(&mut pair, first, [dx, dy], style, width, divisions, false);
        let mut p0 = first;
        for &p1 in points.get(1..points.len() - 1).unwrap_or_default() {
            self.join(&mut pair, p0, p1, style, width, divisions);
            p0 = p1;
        }
        let (dx, dy, _) = normalized(last.x - p0.x, last.y - p0.y);
        let mut turned = (pair.1, pair.0);
        self.cap(&mut turned, last, [-dx, -dy], style, width, divisions, true);
    }
}

/// `nsvg__prepareStroke`.
fn prepare_stroke(points: &mut [Point], style: &Stroke) {
    let n = points.len();
    let Some(mut next) = points.first().copied() else { return };
    for p in points.iter_mut().rev() {
        let at = *p;
        (p.dx, p.dy, _) = normalized(next.x - at.x, next.y - at.y);
        next = at;
    }
    let Some(mut p0) = points.get(n - 1).copied() else { return };
    for p1 in points {
        let (dlx0, dly0, dlx1, dly1) = (p0.dy, -p0.dx, p1.dy, -p1.dx);
        p1.dmx = (dlx0 + dlx1) * 0.5;
        p1.dmy = (dly0 + dly1) * 0.5;
        let dmr2 = p1.dmx * p1.dmx + p1.dmy * p1.dmy;
        if dmr2 > 0.000001 {
            let s2 = (1.0 / dmr2).min(600.0);
            p1.dmx *= s2;
            p1.dmy *= s2;
        }
        p1.flags &= CORNER;
        if p1.dx * p0.dy - p0.dx * p1.dy > 0.0 {
            p1.flags |= LEFT;
        }
        let sharp = dmr2 * style.miter_limit * style.miter_limit < 1.0;
        if p1.flags & CORNER != 0 && (sharp || style.join != Join::Miter) {
            p1.flags |= BEVEL;
        }
        p0 = *p1;
    }
}

fn fill_scanline(line: &mut [u8], x0: i32, x1: i32, weight: i32, range: &mut (i32, i32)) {
    let len = line.len() as i32;
    let (i, j) = (x0 >> FIX_SHIFT, x1 >> FIX_SHIFT);
    *range = (range.0.min(i), range.1.max(j));
    if i >= len || j < 0 {
        return;
    }
    let mut add = |at: i32, v: i32| {
        if let Some(c) = usize::try_from(at).ok().and_then(|at| line.get_mut(at)) {
            *c = c.wrapping_add(v as u8);
        }
    };
    if i == j {
        add(i, ((x1 - x0) * weight) >> FIX_SHIFT);
        return;
    }
    add(i, ((FIX - (x0 & FIX_MASK)) * weight) >> FIX_SHIFT);
    add(j, ((x1 & FIX_MASK) * weight) >> FIX_SHIFT);
    for k in (i + 1).max(0)..j.min(len) {
        add(k, weight);
    }
}

fn apply_opacity(c: u32, u: f32) -> u32 {
    let iu = (u.clamp(0.0, 1.0) * 256.0) as u32;
    (c & 0xFF_FFFF) | (((c >> 24) * iu) >> 8) << 24
}

fn lerp(a: u32, b: u32, u: f32) -> u32 {
    let iu = (u.clamp(0.0, 1.0) * 256.0) as u32;
    let part = |shift: u32| ((((a >> shift) & 0xFF) * (256 - iu) + ((b >> shift) & 0xFF) * iu) >> 8) << shift;
    part(0) | part(8) | part(16) | part(24)
}

const fn div255(x: i32) -> i32 {
    ((x + 1) * 257) >> 16
}

/// The colour of a pixel for a shape.
enum Shade<'a> {
    Solid(u32),
    Gradient(&'a Gradient, Vec<u32>),
}

impl<'a> Shade<'a> {
    /// `nsvg__initPaint`.
    fn new(paint: &'a Paint, opacity: f32) -> Option<Self> {
        let g = match paint {
            Paint::None => return None,
            Paint::Color(c) => return Some(Shade::Solid(apply_opacity(*c, opacity))),
            Paint::Gradient(g) => g,
        };
        let (Some(first), Some(last)) = (g.stops.first(), g.stops.last()) else { return None };
        let mut colors = vec![apply_opacity(last.0, opacity); 256];
        let place = |offset: f32| (offset.clamp(0.0, 1.0) * 255.0) as usize;
        if g.stops.len() > 1 {
            colors.iter_mut().take(place(first.1)).for_each(|c| *c = apply_opacity(first.0, opacity));
            for pair in g.stops.windows(2) {
                let &[a, b] = pair else { continue };
                let (ca, cb) = (apply_opacity(a.0, opacity), apply_opacity(b.0, opacity));
                let (from, to) = (place(a.1), place(b.1));
                let (mut u, du) = (0.0, 1.0 / to.saturating_sub(from).max(1) as f32);
                for c in colors.iter_mut().take(to).skip(from) {
                    *c = lerp(ca, cb, u);
                    u += du;
                }
            }
        }
        Some(Shade::Gradient(g, colors))
    }

    fn at(&self, x: f32, y: f32) -> u32 {
        match self {
            Shade::Solid(c) => *c,
            Shade::Gradient(g, colors) => {
                let t = &g.xform;
                let gy = x * t[1] + y * t[3] + t[5];
                let v = if g.radial {
                    let gx = x * t[0] + y * t[2] + t[4];
                    (gx * gx + gy * gy).sqrt()
                } else {
                    gy
                };
                colors.get((v * 255.0).clamp(0.0, 255.0) as usize).copied().unwrap_or_default()
            }
        }
    }
}

struct Bitmap<'a> {
    width: i32,
    height: i32,
    scale: f32,
    rgba: &'a mut [u8],
}

impl Bitmap<'_> {
    /// `nsvg__rasterizeSortedEdges`, with the edges in pixels.
    fn paint(&mut self, edges: &mut [Edge], shade: &Shade, even_odd: bool) {
        for e in edges.iter_mut() {
            e.y0 *= SUBSAMPLES as f32;
            e.y1 *= SUBSAMPLES as f32;
        }
        edges.sort_by(|a, b| a.y0.total_cmp(&b.y0));
        let weight = 255 / SUBSAMPLES;
        let mut line = vec![0u8; self.width.max(0) as usize];
        let mut active: Vec<Active> = Vec::new();
        let mut rest = edges.iter().peekable();
        for y in 0..self.height {
            line.fill(0);
            let mut range = (self.width, 0);
            for s in 0..SUBSAMPLES {
                let scan = (y * SUBSAMPLES + s) as f32 + 0.5;
                active.retain(|a| a.ey > scan);
                active.iter_mut().for_each(|a| a.x += a.dx);
                active.sort_by_key(|a| a.x);
                while let Some(e) = rest.next_if(|e| e.y0 <= scan) {
                    if e.y1 <= scan {
                        continue;
                    }
                    let slope = (e.x1 - e.x0) / (e.y1 - e.y0);
                    let fix = FIX as f32;
                    // Rounded down, so as not to go too far.
                    let dx = if slope < 0.0 { -((fix * -slope).floor() as i32) } else { (fix * slope).floor() as i32 };
                    let x = (fix * (e.x0 + slope * (scan - e.y0))).floor() as i32;
                    let new = Active { x, dx, ey: e.y1, dir: e.dir };
                    // Before the first that isn't left of it; only the very first may stay ahead.
                    let i = match active.first() {
                        Some(first) if x >= first.x => 1 + active.iter().skip(1).take_while(|a| a.x < x).count(),
                        _ => 0,
                    };
                    active.insert(i, new);
                }
                let (mut x0, mut w) = (0, 0);
                for a in &active {
                    if w == 0 {
                        x0 = a.x;
                        w = if even_odd { 1 } else { a.dir };
                    } else {
                        w = if even_odd { 0 } else { w + a.dir };
                        if w == 0 {
                            fill_scanline(&mut line, x0, a.x, weight, &mut range);
                        }
                    }
                }
            }
            let (from, to) = (range.0.max(0), range.1.min(self.width - 1));
            for x in from..=to {
                let Some(&cover) = line.get(x as usize) else { break };
                self.blend(x, y, cover, shade);
            }
        }
    }

    fn blend(&mut self, x: i32, y: i32, cover: u8, shade: &Shade) {
        let c = match shade {
            Shade::Solid(c) => *c,
            Shade::Gradient(..) => shade.at(x as f32 / self.scale, y as f32 / self.scale),
        };
        let part = |shift: u32| ((c >> shift) & 0xFF) as i32;
        let a = div255(i32::from(cover) * part(24));
        let start = (y * self.width + x) as usize * 4;
        let Some(d) = self.rgba.get_mut(start..start + 4) else { return };
        for (d, over) in d.iter_mut().zip([div255(part(0) * a), div255(part(8) * a), div255(part(16) * a), a]) {
            *d = (over + div255((255 - a) * i32::from(*d))) as u8;
        }
    }

    /// `nsvg__unpremultiplyAlpha`.
    fn unpremultiply(&mut self) {
        for [r, g, b, a] in self.rgba.as_chunks_mut().0 {
            if *a != 0 {
                for c in [r, g, b] {
                    *c = (u32::from(*c) * 255 / u32::from(*a)) as u8;
                }
            }
        }
        // Colour next to the edges, so that filters don't mix in black. What was coloured just now
        // has no alpha, so it isn't taken for a neighbour.
        for y in 0..self.height {
            for x in 0..self.width {
                let at = |x: i32, y: i32| {
                    let start = (y * self.width + x) as usize * 4;
                    self.rgba.get(start..start + 4).and_then(|p| <[u8; 4]>::try_from(p).ok()).unwrap_or_default()
                };
                if at(x, y)[3] != 0 {
                    continue;
                }
                let (mut sum, mut n) = ([0u32; 3], 0);
                let beside = [
                    (x - 1 > 0, x - 1, y),
                    (x + 1 < self.width, x + 1, y),
                    (y - 1 > 0, x, y - 1),
                    (y + 1 < self.height, x, y + 1),
                ];
                for (_, x, y) in beside.into_iter().filter(|b| b.0) {
                    let [r, g, b, a] = at(x, y);
                    if a != 0 {
                        sum = [sum[0] + u32::from(r), sum[1] + u32::from(g), sum[2] + u32::from(b)];
                        n += 1;
                    }
                }
                let start = (y * self.width + x) as usize * 4;
                if let (1.., Some([r, g, b])) = (n, self.rgba.get_mut(start..start + 3)) {
                    [*r, *g, *b] = sum.map(|s| (s / n) as u8);
                }
            }
        }
    }
}

impl Svg {
    /// The picture as RGBA (not premultiplied), `scale` pixels for one of its units (`nsvgRasterize`).
    pub fn rasterize(&self, scale: f32, width: i32, height: i32) -> Vec<u8> {
        let mut rgba = vec![0u8; width.max(0) as usize * height.max(0) as usize * 4];
        let mut bitmap = Bitmap { width, height, scale, rgba: &mut rgba };
        for shape in self.shapes.iter().filter(|s| s.visible) {
            if let Some(shade) = Shade::new(&shape.fill, shape.opacity) {
                let mut outline = Outline::default();
                outline.fill(shape, scale);
                bitmap.paint(&mut outline.edges, &shade, shape.even_odd);
            }
            if shape.style.width * scale > 0.01
                && let Some(shade) = Shade::new(&shape.stroke, shape.opacity)
            {
                let mut outline = Outline::default();
                outline.stroke(shape, scale);
                bitmap.paint(&mut outline.edges, &shade, false);
            }
        }
        bitmap.unpremultiply();
        rgba
    }
}
