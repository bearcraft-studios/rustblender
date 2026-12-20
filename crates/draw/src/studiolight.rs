// SPDX-FileCopyrightText: 2006-2007 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/studiolight.cc (v5.3.1): the studio lights (four
// lights fixed in view space and an ambient colour) and matcaps (pictures of a lit ball) of the
// solid mode, found by name. The files are the original's, built into the program. Lights a user
// adds to their own folder come with the preferences; world lights with EEVEE.

use crate::until_imbuf::openexr;
use std::sync::OnceLock;

/// One solid light (`SolidLight`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SolidLight {
    pub flag: bool,
    pub smooth: f32,
    pub col: [f32; 3],
    pub spec: [f32; 3],
    pub vec: [f32; 3],
}

/// A studio light: four lights and an ambient colour.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StudioLight {
    pub lights: [SolidLight; 4],
    pub ambient: [f32; 3],
    /// `STUDIOLIGHT_SPECULAR_HIGHLIGHT_PASS`.
    pub specular_pass: bool,
}

/// A matcap's pixels, bottom row first: the light on a white ball, and its highlights if the file
/// has them apart.
#[derive(Debug, Clone, PartialEq)]
pub struct Matcap {
    pub width: usize,
    pub height: usize,
    pub diffuse: Vec<[f32; 4]>,
    pub specular: Option<Vec<[f32; 4]>>,
}

const STUDIO_FILES: &[(&str, &str)] = &[
    ("basic.sl", include_str!("../../../assets/datafiles/studiolights/studio/basic.sl")),
    ("outdoor.sl", include_str!("../../../assets/datafiles/studiolights/studio/outdoor.sl")),
    ("paint.sl", include_str!("../../../assets/datafiles/studiolights/studio/paint.sl")),
    ("rim.sl", include_str!("../../../assets/datafiles/studiolights/studio/rim.sl")),
    ("studio.sl", include_str!("../../../assets/datafiles/studiolights/studio/studio.sl")),
];

const MATCAP_FILES: &[(&str, &[u8])] = &[
    ("basic_bright.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/basic_bright.exr")),
    ("basic_dark.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/basic_dark.exr")),
    ("basic_grey.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/basic_grey.exr")),
    ("basic_side.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/basic_side.exr")),
    (
        "brush_thumbnail_preview.exr",
        include_bytes!("../../../assets/datafiles/studiolights/matcap/brush_thumbnail_preview.exr"),
    ),
    ("ceramic_dark.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/ceramic_dark.exr")),
    ("ceramic_lightbulb.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/ceramic_lightbulb.exr")),
    ("check_gradient.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/check_gradient.exr")),
    ("check_normal+y.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/check_normal+y.exr")),
    (
        "check_reflection_horizontal.exr",
        include_bytes!("../../../assets/datafiles/studiolights/matcap/check_reflection_horizontal.exr"),
    ),
    (
        "check_reflection_vertical.exr",
        include_bytes!("../../../assets/datafiles/studiolights/matcap/check_reflection_vertical.exr"),
    ),
    ("check_rim_dark.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/check_rim_dark.exr")),
    ("check_rim_light.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/check_rim_light.exr")),
    ("clay_brown.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/clay_brown.exr")),
    ("clay_green.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/clay_green.exr")),
    ("clay_studio.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/clay_studio.exr")),
    ("clay_warm.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/clay_warm.exr")),
    ("fullmetal.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/fullmetal.exr")),
    ("hard_surface_grey.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/hard_surface_grey.exr")),
    ("hard_surface_red.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/hard_surface_red.exr")),
    ("metal_bronze.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/metal_bronze.exr")),
    ("metal_carpaint.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/metal_carpaint.exr")),
    ("pearl.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/pearl.exr")),
    ("red_wax.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/red_wax.exr")),
    ("resin.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/resin.exr")),
    ("toon_dark.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/toon_dark.exr")),
    ("toon_light.exr", include_bytes!("../../../assets/datafiles/studiolights/matcap/toon_light.exr")),
];

/// `BKE_studiolight_default`: the light named "Default".
pub const DEFAULT: StudioLight = StudioLight {
    lights: [
        SolidLight {
            flag: true,
            smooth: 0.526_620,
            col: [0.033_103, 0.033_103, 0.033_103],
            spec: [0.266_761, 0.266_761, 0.266_761],
            vec: [-0.352_546, 0.170_931, -0.920_051],
        },
        SolidLight {
            flag: true,
            smooth: 0.0,
            col: [0.521_083, 0.538_226, 0.538_226],
            spec: [0.599_030, 0.599_030, 0.599_030],
            vec: [-0.408_163, 0.346_939, 0.844_415],
        },
        SolidLight {
            flag: true,
            smooth: 0.478_261,
            col: [0.038_403, 0.034_357, 0.049_530],
            spec: [0.106_102, 0.125_981, 0.158_523],
            vec: [0.521_739, 0.826_087, 0.212_999],
        },
        SolidLight {
            flag: true,
            smooth: 0.200_000,
            col: [0.090_838, 0.082_080, 0.072_255],
            spec: [0.106_535, 0.084_771, 0.066_080],
            vec: [0.624_519, -0.562_067, -0.542_269],
        },
    ],
    ambient: [0.0, 0.0, 0.0],
    specular_pass: true,
};

/// `studiolight_load_solid_light`: lines of "name value"; a name the file lacks stays 0, the last
/// of several wins.
fn parse(text: &str) -> StudioLight {
    let value = |name: &str| -> f32 {
        let found = text.lines().filter_map(|l| l.strip_prefix(name)?.strip_prefix(' ')).next_back();
        found.and_then(|v| v.trim().parse().ok()).unwrap_or(0.0)
    };
    let vec3 = |name: &str| ["x", "y", "z"].map(|c| value(&format!("{name}.{c}")));
    StudioLight {
        lights: std::array::from_fn(|i| SolidLight {
            flag: value(&format!("light[{i}].flag")) != 0.0,
            smooth: value(&format!("light[{i}].smooth")),
            col: vec3(&format!("light[{i}].col")),
            spec: vec3(&format!("light[{i}].spec")),
            vec: vec3(&format!("light[{i}].vec")),
        }),
        ambient: vec3("light_ambient"),
        specular_pass: true,
    }
}

/// `BKE_studiolight_find` among the studio lights: the one called `name`, else the default.
#[must_use]
pub fn find_studio(name: &str) -> StudioLight {
    static LIGHTS: OnceLock<Vec<(&'static str, StudioLight)>> = OnceLock::new();
    let lights = LIGHTS.get_or_init(|| STUDIO_FILES.iter().map(|(n, t)| (*n, parse(t))).collect());
    lights.iter().find(|(n, _)| *n == name).map_or(DEFAULT, |(_, l)| *l)
}

/// Names of the studio lights, the default first.
pub fn studio_names() -> impl Iterator<Item = &'static str> {
    std::iter::once("Default").chain(STUDIO_FILES.iter().map(|(n, _)| *n))
}

pub fn matcap_names() -> impl Iterator<Item = &'static str> {
    MATCAP_FILES.iter().map(|(n, _)| *n)
}

/// `BKE_studiolight_find` among the matcaps: the name of the one called `name`, else of the first
/// (the original's default, `basic_1.exr`, is no longer among its files).
#[must_use]
pub fn find_matcap(name: &str) -> Option<&'static str> {
    let names = || MATCAP_FILES.iter().map(|(n, _)| *n);
    names().find(|n| *n == name).or_else(|| names().next())
}

/// `studiolight_load_equirect_image`: a matcap's pictures.
#[must_use]
pub fn load_matcap(name: &str) -> Option<Matcap> {
    let (_, bytes) = MATCAP_FILES.iter().find(|(n, _)| *n == name)?;
    let exr = match openexr::read(bytes) {
        Ok(e) => e,
        Err(e) => {
            log::error!("matcap {name}: {e}");
            return None;
        }
    };
    let layered = exr.channels.iter().any(|c| c.name.contains('.'));
    let (diffuse, specular) =
        if layered { (exr.layer_rgba("diffuse"), exr.layer_rgba("specular")) } else { (exr.layer_rgba(""), None) };
    Some(Matcap { width: exr.width, height: exr.height, diffuse: diffuse?, specular })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_files_are_read() {
        for (name, _) in STUDIO_FILES {
            let l = find_studio(name);
            assert_ne!(l, DEFAULT, "{name}");
            assert!(l.lights.iter().any(|l| l.flag && l.col != [0.0; 3]), "{name}");
        }
        let l = find_studio("studio.sl");
        assert_eq!(l.lights[0].vec, [-0.854_701, 0.111_111, 0.507_091]);
        assert_eq!(l.lights[0].smooth, 0.2);
        assert_eq!(find_studio("no such light"), DEFAULT);
    }

    #[test]
    fn every_matcap_decodes() {
        for (name, _) in MATCAP_FILES {
            let m = load_matcap(name).unwrap_or_else(|| panic!("{name}"));
            assert_eq!((m.width, m.height, m.diffuse.len()), (512, 512, 512 * 512), "{name}");
            // Some show only highlights.
            let lit = |v: &[[f32; 4]]| v.iter().filter(|p| p[0].max(p[1]).max(p[2]) > 0.01).count();
            let lit = lit(&m.diffuse).max(m.specular.as_deref().map_or(0, lit));
            assert!(lit > 10_000, "{name}: {lit} lit pixels");
            assert!(m.diffuse.iter().flatten().all(|v| v.is_finite()), "{name}");
        }
    }
}
