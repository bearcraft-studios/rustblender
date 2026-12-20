// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Curves of every type as Blender 5.3.1 evaluates them, bit for bit (`tests/data/v503_curves.blend`
//! and `.json`, made by `tools/blenlib_reference.py ... curvefile` and `... curves`).

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

mod common;

use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues};
use blenkernel::curve_to_mesh_convert::{curve_to_mesh_sweep, curve_to_wire_mesh};
use blenkernel::curves_geometry::{CurvesGeometry, EvaluatedCurves, Values};
use blenlib::length_parameterize::{interpolate, sample_uniform};
use blenlib::math_vector_types::normalize;
use blenloader::BlendFile;
use common::{bits, compare, float_bits};
use serde_json::Value;
use std::collections::BTreeMap;

fn data(name: &str) -> String {
    format!("{}/../../tests/data/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// Floats as hexadecimal bytes, whole numbers as a list: the bits of each.
fn words(v: &Value) -> Vec<u32> {
    if let Some(list) = v.as_array() {
        return list.iter().map(|x| (x.as_i64().unwrap() as i32).cast_unsigned()).collect();
    }
    let digit = |c: u8| (c as char).to_digit(16).unwrap();
    let word = |w: &[u8]| (0..4).fold(0, |x, i| x | (digit(w[2 * i]) << 4 | digit(w[2 * i + 1])) << (8 * i));
    v.as_str().unwrap().as_bytes().chunks(8).map(word).collect()
}

/// What is compared, how much of it differs and how far at most.
#[derive(Default)]
struct Count {
    total: usize,
    differing: usize,
    worst: f32,
}

impl Count {
    fn compare(&mut self, what: &str, got: &[u32], want: &[u32]) {
        assert_eq!(got.len(), want.len(), "{what}");
        let off: Vec<usize> = (0..got.len()).filter(|&i| got[i] != want[i]).collect();
        let float = |v: u32| f32::from_bits(v);
        let worst = off.iter().map(|&i| (float(got[i]) - float(want[i])).abs()).fold(0.0, f32::max);
        self.total += got.len();
        self.differing += off.len();
        self.worst = self.worst.max(worst);
        if let Some(&i) = off.first() {
            let (g, w) = (float(got[i]), float(want[i]));
            println!("{what}: {} of {} differ, by {worst} at most; first {i}: {g} want {w}", off.len(), got.len());
        }
    }
}

#[test]
fn curves_are_evaluated_like_the_originals() {
    let file = BlendFile::open(data("v503_curves.blend")).unwrap();
    let expect: Value = serde_json::from_str(&std::fs::read_to_string(data("v503_curves.json")).unwrap()).unwrap();
    let mut counts: [Count; 2] = Default::default();
    let mut blocks = 0;
    for block in file.ids(*b"CV") {
        blocks += 1;
        let name = block.id_name();
        let want = &expect["curves"][&name];
        let curves = CurvesGeometry::read(block).unwrap();
        let evaluated = EvaluatedCurves::new(&curves);
        let positions = evaluated.positions();
        let tangents = evaluated.tangents(&positions);
        let normals = evaluated.normals(&tangents);
        // The node makes the directions one long again.
        let unit = |v: &[[f32; 3]]| v.iter().map(|&v| normalize(v)).collect::<Vec<_>>();
        let directions = [("tangent", unit(&tangents)), ("normal", unit(&normals))];
        for (what, got) in [("position", positions.clone())].into_iter().chain(directions) {
            counts[0].compare(&format!("{name} {what}"), &float_bits(&got), &words(&want["evaluated"][what]));
        }
        for a in curves.attributes.iter().filter(|a| a.name == "radius" || a.name.starts_with("a_")) {
            let got = evaluated.interpolate(a.data.values());
            // Between two matrices the original goes by singular values, which we compute another way.
            let count = usize::from(a.name == "a_float4x4");
            counts[count].compare(&format!("{name} {}", a.name), &bits(&got), &words(&want["evaluated"][&a.name]));
        }

        // Seven points at even distances along each, as the node for it does.
        let (mut even, mut lengths, mut radius) = (Vec::new(), Vec::new(), Vec::new());
        let AttrValues::Float(radii) = evaluated.interpolate(curves.attributes.lookup("radius").unwrap().data.values())
        else {
            panic!("no radii")
        };
        for (i, points) in evaluated.points_by_curve().iter().enumerate() {
            let along = evaluated.lengths(i, &positions);
            lengths.push(along.last().copied().unwrap_or(0.0).to_bits());
            let cyclic = curves.cyclic().get(i) != 0;
            if along.is_empty() {
                even.extend([positions[points.start]; 7]);
                radius.extend([[radii[points.start]]; 7]);
                continue;
            }
            let samples = sample_uniform(&along, !cyclic, 7);
            even.extend(interpolate(&positions[points.clone()], &samples));
            let radii: Vec<[f32; 1]> = radii[points].iter().map(|&r| [r]).collect();
            radius.extend(interpolate(&radii, &samples));
        }
        counts[0].compare(&format!("{name} lengths"), &lengths, &words(&want["even"]["length"]));
        counts[0].compare(&format!("{name} even places"), &float_bits(&even), &words(&want["even"]["position"]));
        counts[0].compare(&format!("{name} even radii"), &float_bits(&radius), &words(&want["even"]["radius"]));

        for (kind, number) in [("auto", 1_i8), ("vector", 2), ("align", 3)] {
            let Some(want) = want.get(format!("handles_{kind}")) else { continue };
            let mut curves = curves.clone();
            for side in ["handle_type_left", "handle_type_right"] {
                curves.set(side, AttrDomain::Point, vec![number; curves.points_num()]);
            }
            curves.calculate_bezier_auto_handles();
            for side in ["handle_left", "handle_right"] {
                let got = curves.point_values::<[f32; 3]>(side).unwrap();
                counts[0].compare(&format!("{name} {side} {kind}"), &float_bits(&got), &words(&want[side]));
            }
        }

        let mut turned = curves.clone();
        turned.reverse_curves(&(0..curves.curves_num()).collect::<Vec<_>>());
        for (attribute, want) in want["turned"].as_object().unwrap() {
            let Some(AttrData::Array(got)) = turned.attributes.lookup(attribute).map(|a| &a.data) else {
                panic!("{name} has no {attribute}")
            };
            counts[0].compare(&format!("{name} {attribute} turned"), &bits(got), &words(want));
        }
    }
    let [all, matrices] = counts;
    println!("curves: {} of {} numbers differ", all.differing, all.total);
    println!("matrices: {} of {} differ, by {} at most", matrices.differing, matrices.total, matrices.worst);
    assert_eq!(blocks, 5);
    assert!(all.total > 20_000, "{}", all.total);
    assert_eq!(all.differing, 0);
    assert!(matrices.worst < 1e-4, "{}", matrices.worst);
}

/// Every curve by itself and with four profiles: filled ends, the radius as the scale, wider corners.
#[test]
fn swept_meshes_are_the_originals() {
    type Settings = (Option<String>, bool, bool, Option<f32>);
    let file = BlendFile::open(data("v503_curves.blend")).unwrap();
    let expect: Value = serde_json::from_str(&std::fs::read_to_string(data("v503_curves.json")).unwrap()).unwrap();
    let curves: BTreeMap<String, CurvesGeometry<'_>> =
        file.ids(*b"CV").map(|b| (b.id_name(), CurvesGeometry::read(b).unwrap())).collect();
    let (mut total, mut differing) = (0, 0);
    for (name, main) in &curves {
        for case in expect["curves"][name]["meshes"].as_array().unwrap() {
            let settings = Value::Array(case.as_array().unwrap()[..4].to_vec());
            let (profile, caps, scaled, miter): Settings = serde_json::from_value(settings.clone()).unwrap();
            let scales = if scaled { main.radius() } else { Values::Single(1.0) };
            let mesh = match &profile {
                Some(profile) => curve_to_mesh_sweep(main, &curves[profile], scales, caps, miter),
                None => curve_to_wire_mesh(main),
            };
            let [parts, off] = compare(&format!("{name} {settings}"), &mesh.unwrap(), &case[4]);
            total += parts;
            differing += off;
        }
    }
    println!("swept meshes: {differing} of {total} parts differ");
    assert!(total >= 400, "{total}");
    assert_eq!(differing, 0);
}
