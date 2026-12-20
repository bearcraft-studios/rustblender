// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenlib/intern/noise_c.cc (v5.3.1): `BLI_noise_generic_turbulence` with
// the improved Perlin noise, the only one the mesh tools use. To join `noise_c` of `blenlib`.

//! The original's improved Perlin noise, for fractal subdivision.

/// `hash`: a permutation of 0 to 255, twice.
#[rustfmt::skip]
static HASH: [u8; 512] = [
    162, 160, 25, 59, 248, 235, 170, 238, 243, 28, 103, 40, 29, 237, 0, 222, 149, 46, 220, 63, 58, 130, 53,
    77, 108, 186, 54, 208, 246, 12, 121, 50, 209, 89, 244, 8, 139, 99, 137, 47, 184, 180, 151, 131, 242, 143,
    24, 199, 81, 20, 101, 135, 72, 32, 66, 168, 128, 181, 64, 19, 178, 34, 126, 87, 188, 127, 107, 157, 134,
    76, 200, 219, 124, 213, 37, 78, 90, 85, 116, 80, 205, 179, 122, 187, 195, 203, 182, 226, 228, 236, 253,
    152, 11, 150, 211, 158, 92, 161, 100, 241, 129, 97, 225, 196, 36, 114, 73, 140, 144, 75, 132, 52, 56, 171,
    120, 202, 31, 1, 215, 147, 17, 193, 88, 169, 49, 249, 68, 109, 191, 51, 156, 95, 9, 148, 163, 133, 6, 198,
    154, 30, 123, 70, 21, 48, 39, 43, 27, 113, 60, 91, 214, 111, 98, 172, 79, 194, 192, 14, 177, 35, 167, 223,
    71, 176, 119, 105, 5, 233, 230, 231, 118, 115, 15, 254, 110, 155, 86, 239, 18, 165, 55, 252, 174, 217, 3,
    142, 221, 16, 185, 206, 201, 141, 218, 42, 189, 104, 23, 159, 190, 212, 10, 204, 210, 232, 67, 61, 112,
    183, 2, 125, 153, 216, 13, 96, 138, 4, 44, 62, 146, 229, 175, 83, 7, 224, 41, 166, 197, 227, 245, 247, 74,
    65, 38, 106, 22, 94, 82, 45, 33, 173, 240, 145, 255, 234, 84, 250, 102, 26, 69, 57, 207, 117, 164, 136,
    251, 93, 162, 160, 25, 59, 248, 235, 170, 238, 243, 28, 103, 40, 29, 237, 0, 222, 149, 46, 220, 63, 58,
    130, 53, 77, 108, 186, 54, 208, 246, 12, 121, 50, 209, 89, 244, 8, 139, 99, 137, 47, 184, 180, 151, 131,
    242, 143, 24, 199, 81, 20, 101, 135, 72, 32, 66, 168, 128, 181, 64, 19, 178, 34, 126, 87, 188, 127, 107,
    157, 134, 76, 200, 219, 124, 213, 37, 78, 90, 85, 116, 80, 205, 179, 122, 187, 195, 203, 182, 226, 228,
    236, 253, 152, 11, 150, 211, 158, 92, 161, 100, 241, 129, 97, 225, 196, 36, 114, 73, 140, 144, 75, 132,
    52, 56, 171, 120, 202, 31, 1, 215, 147, 17, 193, 88, 169, 49, 249, 68, 109, 191, 51, 156, 95, 9, 148, 163,
    133, 6, 198, 154, 30, 123, 70, 21, 48, 39, 43, 27, 113, 60, 91, 214, 111, 98, 172, 79, 194, 192, 14, 177,
    35, 167, 223, 71, 176, 119, 105, 5, 233, 230, 231, 118, 115, 15, 254, 110, 155, 86, 239, 18, 165, 55, 252,
    174, 217, 3, 142, 221, 16, 185, 206, 201, 141, 218, 42, 189, 104, 23, 159, 190, 212, 10, 204, 210, 232,
    67, 61, 112, 183, 2, 125, 153, 216, 13, 96, 138, 4, 44, 62, 146, 229, 175, 83, 7, 224, 41, 166, 197, 227,
    245, 247, 74, 65, 38, 106, 22, 94, 82, 45, 33, 173, 240, 145, 255, 234, 84, 250, 102, 26, 69, 57, 207,
    117, 164, 136, 251, 93,
];

fn hash(i: usize) -> usize {
    HASH.get(i).copied().map_or(0, usize::from)
}

fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

fn lerp(t: f32, a: f32, b: f32) -> f32 {
    a + t * (b - a)
}

/// One of 12 directions, chosen by the low bits of the hash.
fn grad(hash: usize, x: f32, y: f32, z: f32) -> f32 {
    let h = hash & 15;
    let u = if h < 8 { x } else { y };
    let v = if h < 4 {
        y
    } else if h == 12 || h == 14 {
        x
    } else {
        z
    };
    (if h & 1 == 0 { u } else { -u }) + if h & 2 == 0 { v } else { -v }
}

/// `newPerlin`: -1 to 1.
#[must_use]
pub fn new_perlin(x: f32, y: f32, z: f32) -> f32 {
    let (u, v, w) = (x.floor(), y.floor(), z.floor());
    // The unit cube that contains the point.
    let cell = |f: f32| usize::try_from(f as i32 & 255).unwrap_or(0);
    let (cx, cy, cz) = (cell(u), cell(v), cell(w));
    let (x, y, z) = (x - u, y - v, z - w);
    let (u, v, w) = (fade(x), fade(y), fade(z));
    let a = hash(cx) + cy;
    let (aa, ab) = (hash(a) + cz, hash(a + 1) + cz);
    let b = hash(cx + 1) + cy;
    let (ba, bb) = (hash(b) + cz, hash(b + 1) + cz);
    lerp(
        w,
        lerp(
            v,
            lerp(u, grad(hash(aa), x, y, z), grad(hash(ba), x - 1.0, y, z)),
            lerp(u, grad(hash(ab), x, y - 1.0, z), grad(hash(bb), x - 1.0, y - 1.0, z)),
        ),
        lerp(
            v,
            lerp(u, grad(hash(aa + 1), x, y, z - 1.0), grad(hash(ba + 1), x - 1.0, y, z - 1.0)),
            lerp(u, grad(hash(ab + 1), x, y - 1.0, z - 1.0), grad(hash(bb + 1), x - 1.0, y - 1.0, z - 1.0)),
        ),
    )
}

/// `BLI_noise_generic_turbulence` with noise basis 2 and size 1: `oct` octaves more than one, 0 to 1.
#[must_use]
pub fn new_perlin_turbulence(x: f32, y: f32, z: f32, oct: u32) -> f32 {
    let (mut sum, mut amp, mut scale) = (0.0, 1.0, 1.0);
    for _ in 0..=oct {
        sum += (0.5 + 0.5 * new_perlin(scale * x, scale * y, scale * z)) * amp;
        amp *= 0.5;
        scale *= 2.0;
    }
    sum * ((1_u32 << oct) as f32 / ((1_u32 << (oct + 1)) - 1) as f32)
}
