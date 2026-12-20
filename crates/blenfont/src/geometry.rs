// SPDX-FileCopyrightText: 2006 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! The tools' icons: coloured triangles, drawn large and made smaller.
//!
//! Ported from `BKE_icon_geom_from_memory` of blenkernel/intern/icons.cc,
//! blenkernel/intern/icons_rasterize.cc, `BLI_bitmap_draw_2d_tri_v2i` of
//! blenlib/intern/bitmap_draw_2d.cc and the box filter of imbuf/intern/scaling.cc (v5.3.1).

use crate::geometry_table::GEOMETRY;
use crate::icons::Icon;

/// The numbers of these icons come after all others.
const FIRST: u16 = 0x4000;

impl Icon {
    /// A tool's icon by its file's name, as the scripts ask for it (`new_triangles_from_file`).
    #[must_use]
    pub fn geometry(name: &str) -> Option<Icon> {
        GEOMETRY.iter().position(|g| g.0 == name).map(|i| Icon(FIRST + i as u16))
    }

    #[must_use]
    pub fn is_geometry(self) -> bool {
        self.0 >= FIRST
    }

    fn triangles(self) -> Option<&'static (&'static str, &'static [u8])> {
        GEOMETRY.get(usize::from(self.0.checked_sub(FIRST)?))
    }
}

type Pixel = [u8; 4];

struct Canvas {
    size: i32,
    pixels: Vec<Pixel>,
}

/// `inv_slope`.
fn slope(a: [i32; 2], b: [i32; 2]) -> f32 {
    (a[0] - b[0]) as f32 / (a[1] - b[1]) as f32
}

impl Canvas {
    fn row(&mut self, x: i32, end: i32, y: i32, color: &impl Fn(i32, i32) -> Pixel) {
        for x in x.max(0)..end.min(self.size) {
            if let Some(p) = usize::try_from(y * self.size + x).ok().and_then(|i| self.pixels.get_mut(i)) {
                *p = color(x, y);
            }
        }
    }

    /// `BLI_bitmap_draw_2d_tri_v2i`.
    fn triangle(&mut self, points: [[i32; 2]; 3], color: &impl Fn(i32, i32) -> Pixel) {
        let [mut a, mut b, mut c] = points;
        if b[1] > c[1] {
            std::mem::swap(&mut b, &mut c);
        }
        if a[1] > c[1] {
            std::mem::swap(&mut a, &mut c);
        }
        if a[1] > b[1] {
            std::mem::swap(&mut a, &mut b);
        }
        // From the lowest corner up to a row, and from the highest down to the one above it.
        let mut up = |to: i32, s: [f32; 2]| {
            let mut x = [a[0] as f32; 2];
            for y in a[1]..=to {
                self.row(x[0] as i32, 1 + x[1] as i32, y, color);
                x = [x[0] + s[0], x[1] + s[1]];
            }
        };
        let down = |canvas: &mut Canvas, to: i32, s: [f32; 2]| {
            let mut x = [c[0] as f32; 2];
            for y in (to..=c[1]).rev() {
                canvas.row(x[0] as i32, 1 + x[1] as i32, y, color);
                x = [x[0] - s[0], x[1] - s[1]];
            }
        };
        let order = |s: f32, t: f32| if s > t { [t, s] } else { [s, t] };
        if b[1] == c[1] {
            up(b[1], order(slope(b, a), slope(c, a)));
        } else if a[1] == b[1] {
            let [s, t] = order(slope(c, a), slope(c, b));
            down(self, b[1] + 1, [t, s]);
        } else {
            let (ab, ac, bc) = (slope(b, a), slope(c, a), slope(c, b));
            let first = ab < ac;
            up(b[1], if first { [ab, ac] } else { [ac, ab] });
            down(self, b[1] + 1, if first { [bc, ac] } else { [ac, bc] });
        }
    }

    /// `scale_down_x_func` and `scale_down_y_func`: along rows if `across`.
    fn shrink(&self, width: usize, to: usize, across: bool) -> Vec<Pixel> {
        let height = self.pixels.len() / width.max(1);
        let (from, lines) = if across { (width, height) } else { (height, width) };
        let out_width = if across { to } else { width };
        let mut out = vec![[0u8; 4]; out_width * if across { height } else { to }];
        let add = (from as f32 - 0.01) / to as f32;
        let inverse = 1.0 / add;
        for line in 0..lines {
            let load = |i: usize| {
                let at = if across { line * width + i } else { i * width + line };
                self.pixels.get(at).copied().unwrap_or_default().map(f32::from)
            };
            let (mut at, mut sample, mut last) = (0, 0f32, [0f32; 4]);
            for i in 0..to {
                let mut sum = last.map(|v| -v * sample);
                sample += add;
                while sample >= 1.0 {
                    sample -= 1.0;
                    let p = load(at);
                    sum.iter_mut().zip(p).for_each(|(s, v)| *s += v);
                    at += 1;
                }
                last = load(at);
                at += 1;
                let mut pixel = [0u8; 4];
                for ((o, s), v) in pixel.iter_mut().zip(sum).zip(last) {
                    *o = ((s + sample * v) * inverse).round() as u8;
                }
                let place = if across { line * out_width + i } else { i * out_width + line };
                if let Some(p) = out.get_mut(place) {
                    *p = pixel;
                }
                sample -= 1.0;
            }
        }
        out
    }
}

/// Where a point is between three others, the parts adding up to one, none below zero
/// (`barycentric_weights_v2_clamped`).
fn weights([a, b, c]: [[f32; 2]; 3], p: [f32; 2]) -> [f32; 3] {
    let area = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (a[0] - b[0]) * (b[1] - c[1]) + (a[1] - b[1]) * (c[0] - b[0]);
    let w = [area(b, c, p), area(c, a, p), area(a, b, p)].map(|v| v.max(0.0));
    let sum = w[0] + w[1] + w[2];
    if sum == 0.0 { [1.0 / 3.0; 3] } else { w.map(|v| v / sum) }
}

/// An icon's picture at a size, rows from the top, with plain opacity (`BKE_icon_geom_rasterize`).
/// `inverted` swaps light and dark, for light themes.
pub(crate) fn rasterize(icon: Icon, size: i32, inverted: bool) -> Vec<u8> {
    let size = size.max(1);
    let empty = || vec![0; (size * size * 4) as usize];
    // `VCO`, the format's version, the size the points are in, then points and colours.
    let Some(data) = icon.triangles().and_then(|t| t.1.strip_prefix(b"VCO\0")).and_then(|d| d.get(4..)) else {
        return empty();
    };
    let count = data.len() / 18;
    let (Some(points), Some(colors)) = (data.get(..count * 6), data.get(count * 6..count * 18)) else {
        return empty();
    };
    let large = (size * 2).max(256);
    let mut canvas = Canvas { size: large, pixels: vec![[0; 4]; (large * large) as usize] };
    let scale = large as f32 / 256.0;
    for (p, c) in points.as_chunks::<6>().0.iter().zip(colors.as_chunks::<12>().0) {
        let at = |v: u8| (f32::from(v) * scale) as i32;
        let corners = [[at(p[0]), at(p[1])], [at(p[2]), at(p[3])], [at(p[4]), at(p[5])]];
        let mut c = [[c[0], c[1], c[2], c[3]], [c[4], c[5], c[6], c[7]], [c[8], c[9], c[10], c[11]]];
        if inverted {
            c = c.map(invert_lightness);
        }
        if c[0] == c[1] && c[0] == c[2] {
            canvas.triangle(corners, &|_, _| c[0]);
            continue;
        }
        let smooth = corners.map(|p| p.map(|v| v as f32));
        canvas.triangle(corners, &|x, y| {
            let w = weights(smooth, [x as f32, y as f32]).map(|w| (w * 255.0) as u32);
            let mut mixed = [0u32; 4];
            for (corner, w) in c.iter().zip(w) {
                mixed.iter_mut().zip(corner).for_each(|(m, v)| *m += u32::from(*v) * w);
            }
            mixed.map(|v| (v / 255) as u8)
        });
    }
    let (large, to) = (large as usize, size as usize);
    let narrow = Canvas { size, pixels: canvas.shrink(large, to, true) };
    let small = narrow.shrink(to, to, false);
    // Averages of clear and solid pixels have their colour multiplied already.
    let plain = |p: &Pixel| {
        let a = u32::from(p[3]).max(1);
        let c = |v: u8| ((u32::from(v) * 255 + a / 2) / a).min(255) as u8;
        [c(p[0]), c(p[1]), c(p[2]), p[3]]
    };
    small.chunks(to).rev().flatten().flat_map(plain).collect()
}

/// `BKE_icon_geom_invert_lightness` for one colour.
fn invert_lightness([r, g, b, a]: Pixel) -> Pixel {
    let c = [r, g, b].map(|v| f32::from(v) / 255.0);
    let (max, min) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    // With hue and saturation kept, every part moves by as much as the lightness does.
    let (light, spread) = ((max + min) / 2.0, max - min);
    let room = |l: f32| 1.0 - (2.0 * l - 1.0).abs();
    let wanted = 1.0 - light;
    let saturation = if spread == 0.0 { 0.0 } else { spread / room(light) };
    let scale = if spread == 0.0 { 0.0 } else { saturation * room(wanted) / spread };
    let [r, g, b] = c.map(|v| ((wanted + (v - light) * scale).clamp(0.0, 1.0) * 255.0).round() as u8);
    [r, g, b, a]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_icon_has_a_picture() {
        for (name, data) in GEOMETRY {
            assert_eq!((data.len() - 8) % 18, 0, "{name}");
            let p = rasterize(Icon::geometry(name).unwrap_or_default(), 32, false);
            assert_eq!(p.len(), 32 * 32 * 4);
            assert!(*name == "none" || p.iter().any(|v| *v != 0), "{name} is empty");
        }
    }

    #[test]
    fn light_and_dark_swap() {
        assert_eq!(invert_lightness([255, 255, 255, 7]), [0, 0, 0, 7]);
        assert_eq!(invert_lightness([255, 0, 0, 255]), [255, 0, 0, 255]);
        assert_eq!(invert_lightness([64, 0, 0, 255]), [255, 191, 191, 255]);
    }
}
