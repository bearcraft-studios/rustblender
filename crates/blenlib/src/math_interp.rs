// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/BLI_math_interp.hh and intern/math_interp.cc (v5.3.1). Not
// ported yet: the elliptical filter (`BLI_ewa_filter`).

//! Colours between the pixels of an image.

/// `InterpWrapMode`: what lies outside the image.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InterpWrapMode {
    /// The edge goes on.
    Extend,
    /// The image starts again.
    Repeat,
    /// Nothing: zero in every channel.
    Border,
}

/// How the pixels are mixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    Nearest,
    Bilinear,
    /// Cubic, smooth: blurs a little.
    BSpline,
    /// Cubic, sharper.
    Mitchell,
}

/// One channel of a pixel.
pub trait Channel: Copy + Default {
    fn to_f32(self) -> f32;
    /// `uchar(v + 0.5)` for bytes.
    fn from_f32(v: f32) -> Self;
    /// The largest value an overshooting filter may give.
    const MAX: f32;
}

impl Channel for u8 {
    const MAX: f32 = 255.0;
    #[inline]
    fn to_f32(self) -> f32 {
        f32::from(self)
    }
    #[inline]
    fn from_f32(v: f32) -> Self {
        (v + 0.5) as u8
    }
}

impl Channel for f32 {
    const MAX: f32 = f32::INFINITY;
    #[inline]
    fn to_f32(self) -> f32 {
        self
    }
    #[inline]
    fn from_f32(v: f32) -> Self {
        v
    }
}

/// `wrap_coord`: the pixel a coordinate falls on; `None` outside with [`InterpWrapMode::Border`].
#[must_use]
pub fn wrap_coord(u: f32, size: usize, wrap: InterpWrapMode) -> Option<usize> {
    let last = size.checked_sub(1)?;
    if u >= 0.0 {
        if u < size as f32 {
            return Some(u as usize);
        }
        match wrap {
            InterpWrapMode::Extend => Some(last),
            InterpWrapMode::Repeat => Some(u as usize % size),
            InterpWrapMode::Border => None,
        }
    } else {
        match wrap {
            InterpWrapMode::Extend => Some(0),
            InterpWrapMode::Repeat => Some((size - (-u.floor()) as usize % size) % size),
            InterpWrapMode::Border => None,
        }
    }
}

/// An image to look colours up in: rows of pixels with `N` channels.
#[derive(Clone, Copy, Debug)]
pub struct Image<'a, T, const N: usize> {
    pub pixels: &'a [[T; N]],
    pub width: usize,
    pub height: usize,
    pub wrap_u: InterpWrapMode,
    pub wrap_v: InterpWrapMode,
}

impl<T: Channel, const N: usize> Image<'_, T, N> {
    #[inline]
    fn pixel(&self, x: Option<usize>, y: Option<usize>) -> [f32; N] {
        let at = x.zip(y).and_then(|(x, y)| self.pixels.get(y * self.width + x));
        at.map_or([0.0; N], |p| p.map(T::to_f32))
    }

    /// The colour at `u`, `v`, in pixels; whole numbers are the pixels themselves.
    #[must_use]
    pub fn sample(&self, filter: Filter, u: f32, v: f32) -> [T; N] {
        match filter {
            Filter::Nearest => self.nearest(u, v),
            Filter::Bilinear => self.bilinear(u, v),
            Filter::BSpline => self.bicubic(u, v, cubic_bspline_coefficients, |c| c),
            // The sharper filter can overshoot.
            Filter::Mitchell => self.bicubic(u, v, cubic_mitchell_coefficients, |c| c.max(0.0).min(T::MAX)),
        }
    }

    /// `interpolate_nearest_*`.
    #[must_use]
    pub fn nearest(&self, u: f32, v: f32) -> [T; N] {
        let (x, y) = (wrap_coord(u, self.width, self.wrap_u), wrap_coord(v, self.height, self.wrap_v));
        let at = x.zip(y).and_then(|(x, y)| self.pixels.get(y * self.width + x));
        at.copied().unwrap_or([T::default(); N])
    }

    /// `interpolate_bilinear_*`.
    #[must_use]
    pub fn bilinear(&self, u: f32, v: f32) -> [T; N] {
        let (x1, x2) = (wrap_coord(u, self.width, self.wrap_u), wrap_coord(u + 1.0, self.width, self.wrap_u));
        let (y1, y2) = (wrap_coord(v, self.height, self.wrap_v), wrap_coord(v + 1.0, self.height, self.wrap_v));
        let (a, b) = (u - u.floor(), v - v.floor());
        let scaled = |p: [f32; N], f: f32| p.map(|c| f * c);
        let p1 = scaled(self.pixel(x1, y1), (1.0 - a) * (1.0 - b));
        let p2 = scaled(self.pixel(x1, y2), (1.0 - a) * b);
        let p3 = scaled(self.pixel(x2, y1), a * (1.0 - b));
        let p4 = scaled(self.pixel(x2, y2), a * b);
        // In pairs, as the original's SIMD form.
        let add = |a: [f32; N], b: [f32; N]| crate::math_vector::zip2(a, b, |x: f32, y: f32| x + y);
        add(add(p1, p3), add(p2, p4)).map(T::from_f32)
    }

    /// `bicubic_interpolation`.
    fn bicubic(&self, u: f32, v: f32, coefficients: fn(f32) -> [f32; 4], limit: fn(f32) -> f32) -> [T; N] {
        let (wx, wy) = (coefficients(u - u.floor()), coefficients(v - v.floor()));
        let mut out = [0.0; N];
        for (n, wy) in wy.into_iter().enumerate() {
            let y = wrap_coord(v - 1.0 + n as f32, self.height, self.wrap_v);
            for (m, wx) in wx.into_iter().enumerate() {
                let x = wrap_coord(u - 1.0 + m as f32, self.width, self.wrap_u);
                let w = wx * wy;
                out = crate::math_vector::zip2(out, self.pixel(x, y), |o: f32, c: f32| o + c * w);
            }
        }
        out.map(|c| T::from_f32(limit(c)))
    }
}

/// `cubic_filter_coefficients<BSpline>`.
fn cubic_bspline_coefficients(f: f32) -> [f32; 4] {
    let f2 = f * f;
    let f3 = f2 * f;
    let w3 = f3 * (1.0 / 6.0);
    let w0 = -w3 + f2 * 0.5 - f * 0.5 + 1.0 / 6.0;
    let w1 = f3 * 0.5 - f2 * 1.0 + 2.0 / 3.0;
    [w0, w1, 1.0 - w0 - w1 - w3, w3]
}

/// `cubic_filter_coefficients<Mitchell>`.
fn cubic_mitchell_coefficients(f: f32) -> [f32; 4] {
    let f2 = f * f;
    let f3 = f2 * f;
    [
        -7.0 / 18.0 * f3 + 5.0 / 6.0 * f2 - 0.5 * f + 1.0 / 18.0,
        7.0 / 6.0 * f3 - 2.0 * f2 + 8.0 / 9.0,
        -7.0 / 6.0 * f3 + 3.0 / 2.0 * f2 + 0.5 * f + 1.0 / 18.0,
        7.0 / 18.0 * f3 - 1.0 / 3.0 * f2,
    ]
}

#[cfg(test)]
mod tests {
    // The image and the expected colours are those of
    // source/blender/blenlib/tests/BLI_math_interp_test.cc (v5.3.1), SPDX-FileCopyrightText: 2023
    // Blender Authors, SPDX-License-Identifier: Apache-2.0.
    use super::Filter::{BSpline, Bilinear, Mitchell, Nearest};
    use super::InterpWrapMode::{Border, Extend, Repeat};
    use super::*;

    /// Filter, what is outside, bytes or floats, where, and the colour.
    type Case = (Filter, InterpWrapMode, bool, f32, f32, [f32; 4]);

    const IMAGE: [[f32; 4]; 9] = [
        [255.0, 254.0, 217.0, 216.0],
        [230.0, 230.0, 230.0, 230.0],
        [240.0, 160.0, 90.0, 20.0],
        [0.0, 1.0, 2.0, 3.0],
        [62.0, 72.0, 82.0, 92.0],
        [126.0, 127.0, 128.0, 129.0],
        [1.0, 2.0, 3.0, 4.0],
        [73.0, 108.0, 153.0, 251.0],
        [128.0, 129.0, 130.0, 131.0],
    ];

    #[test]
    fn the_originals_expected_colours() {
        #[rustfmt::skip]
        #[allow(clippy::excessive_precision)]
        let cases: &[Case] = &[
            (Nearest, Border, true, 1.0, 2.0, [73.0, 108.0, 153.0, 251.0]),
            (Nearest, Border, true, 2.0, 0.0, [240.0, 160.0, 90.0, 20.0]),
            (Nearest, Border, true, 0.5, 1.5, [0.0, 1.0, 2.0, 3.0]),
            (Nearest, Border, true, 0.5, 0.5, [255.0, 254.0, 217.0, 216.0]),
            (Nearest, Border, false, 1.0, 2.0, [73.0, 108.0, 153.0, 251.0]),
            (Nearest, Border, false, 2.0, 0.0, [240.0, 160.0, 90.0, 20.0]),
            (Nearest, Border, false, 0.5, 1.5, [0.0, 1.0, 2.0, 3.0]),
            (Nearest, Border, false, 0.5, 0.5, [255.0, 254.0, 217.0, 216.0]),
            (Bilinear, Border, true, 1.0, 2.0, [73.0, 108.0, 153.0, 251.0]),
            (Bilinear, Border, true, 2.0, 0.0, [240.0, 160.0, 90.0, 20.0]),
            (Bilinear, Border, true, 0.5, 1.0, [31.0, 37.0, 42.0, 48.0]),
            (Bilinear, Border, true, 0.5, 0.0, [243.0, 242.0, 224.0, 223.0]),
            (Bilinear, Border, true, 0.0, 1.5, [1.0, 2.0, 3.0, 4.0]),
            (Bilinear, Border, true, 2.0, 1.5, [127.0, 128.0, 129.0, 130.0]),
            (Bilinear, Border, true, 1.25, 0.625, [136.0, 133.0, 132.0, 130.0]),
            (Bilinear, Border, true, 1.4, 0.1, [219.0, 191.0, 167.0, 142.0]),
            (Bilinear, Border, false, 1.25, 0.625, [135.9375, 133.281_25, 131.5625, 129.843_75]),
            (Bilinear, Border, false, 1.4, 0.1, [219.36, 191.2, 166.64, 142.08]),
            (Bilinear, Border, true, -0.5, 2.0, [1.0, 1.0, 2.0, 2.0]),
            (Bilinear, Border, true, 1.25, 2.9, [9.0, 11.0, 15.0, 22.0]),
            (Bilinear, Border, true, 2.2, -0.1, [173.0, 115.0, 65.0, 14.0]),
            (Bilinear, Extend, true, -0.5, 2.0, [1.0, 2.0, 3.0, 4.0]),
            (Bilinear, Extend, true, 1.25, 2.9, [87.0, 113.0, 147.0, 221.0]),
            (Bilinear, Extend, true, 2.2, -0.1, [240.0, 160.0, 90.0, 20.0]),
            (Bilinear, Repeat, true, -0.5, 2.0, [65.0, 66.0, 67.0, 68.0]),
            (Bilinear, Repeat, true, 1.25, 2.9, [218.0, 203.0, 190.0, 182.0]),
            (Bilinear, Repeat, true, 2.2, -0.1, [229.0, 171.0, 114.0, 64.0]),
            (Bilinear, Border, false, -0.5, 2.0, [0.5, 1.0, 1.5, 2.0]),
            (Bilinear, Border, false, 1.25, 2.9, [8.675, 11.325, 14.725, 22.1]),
            (Bilinear, Border, false, 2.2, -0.1, [172.8, 115.2, 64.8, 14.4]),
            (Bilinear, Extend, false, -0.5, 2.0, [1.0, 2.0, 3.0, 4.0]),
            (Bilinear, Extend, false, 1.25, 2.9, [86.75, 113.25, 147.25, 221.0]),
            (Bilinear, Extend, false, 2.2, -0.1, [240.0, 160.0, 90.0, 20.0]),
            (Bilinear, Extend, false, 1e10, -1e10, [240.0, 160.0, 90.0, 20.0]),
            (Bilinear, Repeat, false, -0.5, 2.0, [64.5, 65.5, 66.5, 67.5]),
            (Bilinear, Repeat, false, 1.25, 2.9, [217.925_02, 202.575_01, 190.225_01, 181.85]),
            (Bilinear, Repeat, false, 2.2, -0.1, [228.96, 171.279_98, 114.32, 63.84]),
            (Bilinear, Border, true, -1.5, 0.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, true, -1.1, 0.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, true, 3.0, 0.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, true, 5.0, 0.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, true, 0.0, -3.2, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, true, 0.0, -1.5, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, true, 0.0, 3.1, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, true, 0.0, 500.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, false, -1.5, 0.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, false, -1.1, 0.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, false, 3.0, 0.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, false, 5.0, 0.0, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, false, 0.0, -3.2, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, false, 0.0, -1.5, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, false, 0.0, 3.1, [0.0, 0.0, 0.0, 0.0]),
            (Bilinear, Border, false, 0.0, 500.0, [0.0, 0.0, 0.0, 0.0]),
            (BSpline, Extend, true, 1.0, 2.0, [69.0, 90.0, 116.0, 172.0]),
            (BSpline, Extend, true, 2.0, 0.0, [218.0, 163.0, 115.0, 66.0]),
            (BSpline, Extend, true, 1.25, 0.625, [142.0, 136.0, 131.0, 128.0]),
            (BSpline, Extend, true, 1.4, 0.1, [202.0, 177.0, 154.0, 132.0]),
            (BSpline, Extend, false, 1.25, 0.625, [142.144_18, 136.255_798, 130.879_24, 127.852_43]),
            (BSpline, Extend, false, 1.4, 0.1, [202.360_82, 177.133_97, 154.210_78, 132.301_53]),
            (BSpline, Extend, false, -0.5, 2.0, [2.298_61, 3.920_14, 5.715_28, 8.430_554]),
            (BSpline, Extend, false, 1.25, 2.9, [85.410_22, 107.214_97, 135.138_49, 195.491_46]),
            (BSpline, Extend, false, 2.2, -0.1, [224.735_79, 160.667_83, 104.635_21, 48.602_60]),
            (Mitchell, Extend, false, 1.25, 0.625, [134.5659, 131.913_09, 130.176_85, 126.669_89]),
            (Mitchell, Extend, false, 1.4, 0.1, [216.271_15, 189.306_73, 166.935_99, 143.319_64]),
            (Mitchell, Extend, false, -0.5, 2.0, [0.0, 0.0, 0.0, 0.0]),
            (Mitchell, Extend, false, 1.25, 2.9, [87.986_76, 115.636_34, 151.130_14, 228.198_23]),
            (Mitchell, Extend, false, 2.2, -0.1, [238.6136, 158.582_93, 88.557_61, 18.532_25]),
        ];
        let bytes = IMAGE.map(|p| p.map(|c| c as u8));
        for &(filter, wrap, byte, u, v, want) in cases {
            if byte {
                let image = Image { pixels: &bytes, width: 3, height: 3, wrap_u: wrap, wrap_v: wrap };
                assert_eq!(image.sample(filter, u, v).map(f32::from), want, "{filter:?} {wrap:?} {u} {v}");
            } else {
                let image = Image { pixels: &IMAGE, width: 3, height: 3, wrap_u: wrap, wrap_v: wrap };
                let got = image.sample(filter, u, v);
                let near = got.iter().zip(&want).all(|(a, b)| (a - b).abs() <= 1e-3);
                assert!(near, "{filter:?} {wrap:?} {u} {v}: {got:?} {want:?}");
            }
        }
    }
}
