// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Text objects of all settings as Blender 5.3.1 makes them into splines, bit for bit. The font is a made-up
//! one (`tests/data/test_font.*`, by `tools/make_test_font.py`), the answers are `v503_text.json` (`tools/
//! blenlib_reference.py ... text`).

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenkernel::curve::nurb_handle_calc_ex;
use blenkernel::vfont::{Font, Metrics, Outline, OutlinePoint, Tag};
use blenkernel::vfont_curve::{Text, TextShape, text_to_curves};
use dna::{BezTriple, CharInfo, TextBox};
use serde_json::Value;
use std::collections::BTreeMap;

fn data(name: &str) -> Value {
    let path = format!("{}/../../tests/data/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

type Letter = (i32, [i32; 4], Vec<Vec<(i32, i32, bool)>>);

struct TestFont {
    face: [i32; 4],
    letters: BTreeMap<String, Letter>,
}

impl Font for TestFont {
    fn metrics(&self) -> Metrics {
        let [ascender, descender, lowest, highest] = self.face;
        Metrics::from_face(ascender, descender, lowest, highest)
    }

    fn outline(&self, charcode: u32) -> Option<Outline> {
        let (advance, bounds, rings) = self.letters.get(&charcode.to_string())?;
        let point = |&(x, y, on): &(i32, i32, bool)| OutlinePoint { x, y, tag: if on { Tag::On } else { Tag::Conic } };
        let contours = rings.iter().map(|ring| ring.iter().map(point).collect()).collect();
        Some(Outline { contours, advance: *advance, bounds: *bounds })
    }
}

fn fnv(numbers: impl Iterator<Item = u32>) -> String {
    let mix = |h: u64, n: u32| (h ^ u64::from(n)).wrapping_mul(0x100_0000_01b3);
    format!("{:016x}", numbers.fold(0xcbf2_9ce4_8422_2325, mix))
}

/// The curve data of a case: everything else is zero.
fn curve(case: &Value) -> dna::Curve {
    let get = |name: &str| case["settings"][name].as_f64().unwrap() as f32;
    let choice = |name: &str| case[name].as_i64().unwrap() as i8;
    dna::Curve {
        fsize: get("size"),
        shear: get("shear"),
        xof: get("offset_x"),
        yof: get("offset_y"),
        spacing: get("space_character"),
        wordspace: get("space_word"),
        linedist: get("space_line"),
        smallcaps_scale: get("small_caps_scale"),
        ulpos: get("underline_position"),
        ulheight: get("underline_height"),
        spacemode: choice("align_x"),
        align_y: choice("align_y"),
        overflow: choice("overflow"),
        ..bytemuck::Zeroable::zeroed()
    }
}

/// What `Object.to_curve` does to a text's splines before Python sees them (`BKE_curve_dimension_update`): aligned
/// handles are put in line once more, which moves some by the last bit.
fn with_handles_in_line(points: &[BezTriple]) -> Vec<BezTriple> {
    let mut out = points.to_vec();
    let n = points.len();
    if n > 1 {
        for (i, p) in out.iter_mut().enumerate() {
            let (prev, next) = (points[(i + n - 1) % n].vec[1], points[(i + 1) % n].vec[1]);
            nurb_handle_calc_ex(p, Some(prev), Some(next), 1, false, false, 0);
        }
    }
    out
}

#[test]
fn texts_are_laid_out_like_the_originals() {
    let font = data("test_font.json");
    let font = TestFont {
        face: serde_json::from_value(font["face"].clone()).unwrap(),
        letters: serde_json::from_value(font["letters"].clone()).unwrap(),
    };
    let file = data("v503_text.json");
    let (mut total, mut differing, mut wrong_counts) = (0, 0, 0);
    for (n, case) in file["cases"].as_array().unwrap().iter().enumerate() {
        let curve = curve(case);
        let mut text: Vec<u32> = serde_json::from_value(case["body"].clone()).unwrap();
        text.push(0);
        let format: Vec<(i8, f32, i16)> = serde_json::from_value(case["format"].clone()).unwrap();
        let info = |&(flag, kern, mat_nr): &(i8, f32, i16)| CharInfo { kern, mat_nr, flag, _pad: [0] };
        let mut info: Vec<CharInfo> = format.iter().map(info).collect();
        info.push(CharInfo { kern: 0.0, mat_nr: 0, flag: 0, _pad: [0] });
        let boxes: Vec<[f32; 4]> = serde_json::from_value(case["boxes"].clone()).unwrap();
        let text = Text {
            curve: &curve,
            text,
            info,
            boxes: boxes.iter().map(|&[x, y, w, h]| TextBox { x, y, w, h }).collect(),
            fonts: [Some(&font); 4],
            path: None,
            is_edited: false,
            is_mark: &|c| (0x300..0x370).contains(&c),
        };
        let got: Vec<Value> = text_to_curves(&text)
            .splines
            .iter()
            .map(|s| {
                let (kind, smooth, count, places, types) = match &s.shape {
                    TextShape::Letter(points) => {
                        let points = with_handles_in_line(points);
                        let sides = (0..3).flat_map(|side| points.iter().flat_map(move |p| p.vec[side]));
                        let types = points.iter().flat_map(|p| [p.h1, p.h2]).map(u32::from);
                        ("BEZIER", 1, points.len(), fnv(sides.map(f32::to_bits)), fnv(types))
                    }
                    TextShape::Underline(points) => {
                        let places = points.iter().flat_map(|p| p.vec).map(f32::to_bits);
                        ("POLY", 0, points.len(), fnv(places), fnv([].into_iter()))
                    }
                };
                serde_json::json!([kind, s.charidx, s.material, 1, smooth, count, places, types])
            })
            .collect();
        let want = case["splines"].as_array().unwrap();
        total += want.len();
        if got.len() != want.len() {
            wrong_counts += 1;
            println!("text {n}: {} splines, want {}", got.len(), want.len());
        }
        let off: Vec<usize> = (0..got.len().min(want.len())).filter(|&i| got[i] != want[i]).collect();
        differing += off.len();
        if let Some(&i) = off.first() {
            println!(
                "text {n}: {} of {} splines differ, first {i}: {}, want {}",
                off.len(),
                want.len(),
                got[i],
                want[i]
            );
        }
    }
    println!("texts: {differing} of {total} splines differ");
    assert!(total > 5000, "{total}");
    assert_eq!((wrong_counts, differing), (0, 0));
}
