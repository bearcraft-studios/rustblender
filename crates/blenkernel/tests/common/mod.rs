// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Meshes as the files of `tools/blenlib_reference.py` (`mesh_digest`) describe them.

// `clippy.toml` lets tests unwrap and index; these are their helpers, and not each test needs all.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, dead_code)]

use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrType, AttrValues};
use blenkernel::mesh_data::MeshData;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub fn float_bits<const N: usize>(v: &[[f32; N]]) -> Vec<u32> {
    v.as_flattened().iter().map(|x| x.to_bits()).collect()
}

/// The values of an attribute as Python gives them.
pub fn bits(values: &AttrValues<'_>) -> Vec<u32> {
    let int = |x: i32| x.cast_unsigned();
    match values {
        AttrValues::Bool(v) => v.iter().map(|&x| x.into()).collect(),
        AttrValues::Int8(v) => v.iter().map(|&x| int(x.into())).collect(),
        AttrValues::Int16_2D(v) => v.as_flattened().iter().map(|&x| int(x.into())).collect(),
        AttrValues::Int32(v) => v.iter().map(|&x| int(x)).collect(),
        AttrValues::Int32_2D(v) => v.as_flattened().iter().map(|&x| int(x)).collect(),
        AttrValues::Float(v) => v.iter().map(|x| x.to_bits()).collect(),
        AttrValues::Float2(v) => float_bits(v),
        AttrValues::Float3(v) => float_bits(v),
        AttrValues::Float4x4(v) => float_bits(v.as_flattened()),
        AttrValues::ColorByte(v) => v.as_flattened().iter().map(|&x| (f32::from(x) / 255.0).to_bits()).collect(),
        AttrValues::ColorFloat(v) | AttrValues::Quaternion(v) | AttrValues::Float4(v) => float_bits(v),
    }
}

/// How many numbers there are, and a hash of them.
pub fn digest(numbers: &[u32]) -> [Value; 2] {
    let mix = |h: u64, &n: &u32| (h ^ u64::from(n)).wrapping_mul(0x100_0000_01b3);
    [json!(numbers.len()), json!(format!("{:016x}", numbers.iter().fold(0xcbf2_9ce4_8422_2325, mix)))]
}

/// What the file says of a mesh: each part, and each attribute that isn't of matrices.
pub fn describe(mesh: &MeshData) -> BTreeMap<String, Value> {
    let ints = |v: &[i32]| json!(digest(&v.iter().map(|x| x.cast_unsigned()).collect::<Vec<_>>()));
    let starts = mesh.face_offsets.len().saturating_sub(1);
    let mut out = BTreeMap::from([
        ("edges".into(), ints(mesh.edges.as_flattened())),
        ("faces".into(), ints(&mesh.face_offsets[..starts])),
        ("corner_verts".into(), ints(&mesh.corner_verts)),
        ("corner_edges".into(), ints(&mesh.corner_edges)),
    ]);
    let attribute = |domain: &str, bits: &[u32]| {
        let [len, hash] = digest(bits);
        json!([domain, len, hash])
    };
    out.insert("position".into(), attribute("POINT", &float_bits(&mesh.positions)));
    for a in mesh.attributes.iter().filter(|a| a.kind() != AttrType::Float4x4) {
        let (domain, size) = match a.domain {
            AttrDomain::Edge => ("EDGE", mesh.edges.len()),
            AttrDomain::Face => ("FACE", starts),
            AttrDomain::Corner => ("CORNER", mesh.corner_verts.len()),
            _ => ("POINT", mesh.positions.len()),
        };
        let values = match &a.data {
            AttrData::Array(v) => bits(v),
            AttrData::Single(v) => bits(v).repeat(size),
        };
        out.insert(a.name.clone(), attribute(domain, &values));
    }
    out
}

/// How many parts of a mesh there are, and how many differ from what the file says; those are told.
pub fn compare(name: &str, mesh: &MeshData, want: &Value) -> [usize; 2] {
    let got = describe(mesh);
    let mut want: BTreeMap<String, Value> = serde_json::from_value(want.clone()).unwrap();
    let attributes = want.remove("attributes").unwrap();
    want.extend(serde_json::from_value::<BTreeMap<String, Value>>(attributes).unwrap());
    let parts: std::collections::BTreeSet<&String> = got.keys().chain(want.keys()).collect();
    let off: Vec<_> = parts.iter().filter(|&&part| got.get(part) != want.get(part)).collect();
    for part in &off {
        let show = |v: Option<&Value>| v.map_or("nothing".into(), Value::to_string);
        println!("{name} {part}: {}, want {}", show(got.get(**part)), show(want.get(**part)));
    }
    [parts.len(), off.len()]
}
