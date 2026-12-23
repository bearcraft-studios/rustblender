// SPDX-FileCopyrightText: 2012 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/imbuf/intern/colormanagement.cc (v5.3.1): "Rendering Tables", with
// the matrices of the default configuration, whose scene linear space is Linear Rec.709.

//! The colors of glowing bodies and of wavelengths, in tables for shaders.
#![allow(clippy::excessive_precision)] // The numbers as the original writes them.

const BLACKBODY_TABLE_R: [[f32; 3]; 7] = [
    [1619.19106, -0.00205010916, 5.02995757],
    [2488.45471, -0.00111330907, 3.22621544],
    [3341.43193, -0.000486551192, 1.76486769],
    [4094.61742, -0.000127446582, 0.725731635],
    [4670.28036, 2.91258199e-05, 0.126703442],
    [4595.09185, 2.87495649e-05, 0.15034502],
    [3787.1745, 9.35907826e-06, 0.399075871],
];
const BLACKBODY_TABLE_G: [[f32; 3]; 7] = [
    [-488.999748, 0.000604330754, -0.0755807526],
    [-755.994277, 0.000316730098, 0.478306139],
    [-1023.63977, 0.00012022347, 0.936662319],
    [-1265.71316, 4.87340896e-06, 1.27054498],
    [-1425.29332, -4.01150431e-05, 1.43972784],
    [-1175.54822, -2.16378048e-05, 1.30408023],
    [-500.799571, -4.59832026e-06, 1.09098763],
];
const BLACKBODY_TABLE_B: [[f32; 4]; 7] = [
    [5.96945309e-11, -4.85742887e-08, -9.70622247e-05, -0.00407936148],
    [2.40430366e-11, 5.55021075e-08, -0.000198503712, 0.0289312858],
    [-1.40949732e-11, 1.89878968e-07, -0.000356632824, 0.0910767778],
    [-3.61460868e-11, 2.84822009e-07, -0.000493211319, 0.15672344],
    [-1.97075738e-11, 1.75359352e-07, -0.000250542825, -0.0222783266],
    [-1.61997957e-13, -1.64216008e-08, 0.000386216271, -0.738077418],
    [6.72650283e-13, -2.73078809e-08, 0.000424098264, -0.752335691],
];
const CIE_COLOR_MATCH: [[f32; 3]; 81] = [
    [0.0014, 0.0, 0.0065],
    [0.0022, 0.0001, 0.0105],
    [0.0042, 0.0001, 0.0201],
    [0.0076, 0.0002, 0.0362],
    [0.0143, 0.0004, 0.0679],
    [0.0232, 0.0006, 0.1102],
    [0.0435, 0.0012, 0.2074],
    [0.0776, 0.0022, 0.3713],
    [0.1344, 0.004, 0.6456],
    [0.2148, 0.0073, 1.0391],
    [0.2839, 0.0116, 1.3856],
    [0.3285, 0.0168, 1.623],
    [0.3483, 0.023, 1.7471],
    [0.3481, 0.0298, 1.7826],
    [0.3362, 0.038, 1.7721],
    [0.3187, 0.048, 1.7441],
    [0.2908, 0.06, 1.6692],
    [0.2511, 0.0739, 1.5281],
    [0.1954, 0.091, 1.2876],
    [0.1421, 0.1126, 1.0419],
    [0.0956, 0.139, 0.813],
    [0.058, 0.1693, 0.6162],
    [0.032, 0.208, 0.4652],
    [0.0147, 0.2586, 0.3533],
    [0.0049, 0.323, 0.272],
    [0.0024, 0.4073, 0.2123],
    [0.0093, 0.503, 0.1582],
    [0.0291, 0.6082, 0.1117],
    [0.0633, 0.71, 0.0782],
    [0.1096, 0.7932, 0.0573],
    [0.1655, 0.862, 0.0422],
    [0.2257, 0.9149, 0.0298],
    [0.2904, 0.954, 0.0203],
    [0.3597, 0.9803, 0.0134],
    [0.4334, 0.995, 0.0087],
    [0.5121, 1.0, 0.0057],
    [0.5945, 0.995, 0.0039],
    [0.6784, 0.9786, 0.0027],
    [0.7621, 0.952, 0.0021],
    [0.8425, 0.9154, 0.0018],
    [0.9163, 0.87, 0.0017],
    [0.9786, 0.8163, 0.0014],
    [1.0263, 0.757, 0.0011],
    [1.0567, 0.6949, 0.001],
    [1.0622, 0.631, 0.0008],
    [1.0456, 0.5668, 0.0006],
    [1.0026, 0.503, 0.0003],
    [0.9384, 0.4412, 0.0002],
    [0.8544, 0.381, 0.0002],
    [0.7514, 0.321, 0.0001],
    [0.6424, 0.265, 0.0],
    [0.5419, 0.217, 0.0],
    [0.4479, 0.175, 0.0],
    [0.3608, 0.1382, 0.0],
    [0.2835, 0.107, 0.0],
    [0.2187, 0.0816, 0.0],
    [0.1649, 0.061, 0.0],
    [0.1212, 0.0446, 0.0],
    [0.0874, 0.032, 0.0],
    [0.0636, 0.0232, 0.0],
    [0.0468, 0.017, 0.0],
    [0.0329, 0.0119, 0.0],
    [0.0227, 0.0082, 0.0],
    [0.0158, 0.0057, 0.0],
    [0.0114, 0.0041, 0.0],
    [0.0081, 0.0029, 0.0],
    [0.0058, 0.0021, 0.0],
    [0.0041, 0.0015, 0.0],
    [0.0029, 0.001, 0.0],
    [0.002, 0.0007, 0.0],
    [0.0014, 0.0005, 0.0],
    [0.001, 0.0004, 0.0],
    [0.0007, 0.0002, 0.0],
    [0.0005, 0.0002, 0.0],
    [0.0003, 0.0001, 0.0],
    [0.0002, 0.0001, 0.0],
    [0.0002, 0.0001, 0.0],
    [0.0001, 0.0, 0.0],
    [0.0001, 0.0, 0.0],
    [0.0001, 0.0, 0.0],
    [0.0, 0.0, 0.0],
];

/// `IMB_colormanagement_get_xyz_to_scene_linear`, by rows: what a row times XYZ gives is a channel.
pub const XYZ_TO_RGB: [[f32; 3]; 3] =
    [[3.2409699, -1.5373832, -0.4986108], [-0.9692436, 1.8759675, 0.0415551], [0.0556301, -0.2039770, 1.0569715]];

/// `IMB_colormanagement_get_luminance_coefficients`.
pub const LUMINANCE_COEFFICIENTS: [f32; 3] = [0.2126, 0.7152, 0.0722];

fn row<const N: usize>(table: &[[f32; N]], index: usize) -> [f32; N] {
    table.get(index).copied().unwrap_or([0.0; N])
}

/// `blackbody_temperature_to_rec709`.
fn blackbody_temperature_to_rec709(t: f32) -> [f32; 3] {
    if t >= 12000.0 {
        return [0.826_295_5, 0.994_508_05, 1.566_307_7];
    }
    if t < 800.0 {
        return [5.413_294_3, -0.203_193_9, -0.082_253_53];
    }
    let i = [965.0, 1167.0, 1449.0, 1902.0, 3315.0, 6365.0].iter().filter(|limit| t >= **limit).count();
    let ([r0, r1, r2], [g0, g1, g2]) = (row(&BLACKBODY_TABLE_R, i), row(&BLACKBODY_TABLE_G, i));
    let [b0, b1, b2, b3] = row(&BLACKBODY_TABLE_B, i);
    let t_inv = 1.0 / t;
    [r0 * t_inv + r1 * t + r2, g0 * t_inv + g1 * t + g2, ((b0 * t + b1) * t + b2) * t + b3]
}

/// `IMB_colormanagement_blackbody_temperature_to_rgb`.
#[must_use]
pub fn blackbody_temperature_to_rgb(t: f32) -> [f32; 4] {
    let [r, g, b] = blackbody_temperature_to_rec709(t).map(|v| v.max(0.0));
    [r, g, b, 1.0]
}

/// `IMB_colormanagement_blackbody_temperature_to_rgb_table`.
#[must_use]
pub fn blackbody_temperature_to_rgb_table(width: usize, min: f32, max: f32) -> Vec<[f32; 4]> {
    (0..width).map(|i| blackbody_temperature_to_rgb(min + (max - min) / width as f32 * i as f32)).collect()
}

/// `IMB_colormanagement_wavelength_to_rgb`.
#[must_use]
pub fn wavelength_to_rgb(lambda_nm: f32) -> [f32; 4] {
    // 0 to 80.
    let ii = (lambda_nm - 380.0) * (1.0 / 5.0);
    let i = ii as i32;
    let mut xyz = [0.0; 3];
    if let Some(i) = usize::try_from(i).ok().filter(|i| *i < 80) {
        let part = ii - i as f32;
        let (c, next) = (row(&CIE_COLOR_MATCH, i), row(&CIE_COLOR_MATCH, i + 1));
        xyz.iter_mut().zip(c.iter().zip(next)).for_each(|(o, (c, n))| *o = c + part * (n - c));
    }
    let [x, y, z] = xyz;
    let [r, g, b] = XYZ_TO_RGB.map(|[a, b, c]| (x * a + y * b + z * c).max(0.0));
    [r, g, b, 1.0]
}

/// `IMB_colormanagement_wavelength_to_rgb_table`.
#[must_use]
pub fn wavelength_to_rgb_table(width: usize) -> Vec<[f32; 4]> {
    (0..width).map(|i| wavelength_to_rgb(380.0 + 400.0 / width as f32 * i as f32)).collect()
}
