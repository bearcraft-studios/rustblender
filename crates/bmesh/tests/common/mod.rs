// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Reading the meshes of the reference files and comparing ours with them.

#![allow(dead_code)]

use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute};
use bmesh::MeshData;
use bmesh::customdata::{CdType, DeformWeight, LayerData};
use flate2::read::GzDecoder;
use serde_json::Value;
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io::Read;

/// Floats this far apart count as the same on another machine; the bits are counted too.
pub const EPS: f32 = 2e-6;

/// A reference file: the one an environment variable names, or one of the repository's.
pub fn fixture(variable: &str, name: &str) -> Value {
    let path =
        std::env::var(variable).unwrap_or_else(|_| format!("{}/../../tests/data/{name}", env!("CARGO_MANIFEST_DIR")));
    let mut text = String::new();
    GzDecoder::new(std::fs::File::open(path).unwrap()).read_to_string(&mut text).unwrap();
    serde_json::from_str(&text).unwrap()
}

pub fn floats(v: &Value) -> Vec<f32> {
    let hex = v.as_str().unwrap().as_bytes();
    let digit = |c: u8| (c as char).to_digit(16).unwrap() as u8;
    hex.chunks(8)
        .map(|c| f32::from_le_bytes([0, 1, 2, 3].map(|i| digit(c[2 * i]) << 4 | digit(c[2 * i + 1]))))
        .collect()
}

pub fn ints(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(|x| x.as_i64().unwrap() as i32).collect()
}

pub fn groups<T: Copy, const N: usize>(v: &[T]) -> Vec<[T; N]> {
    v.chunks(N).map(|c| c.try_into().unwrap_or_else(|_| panic!("{} values left", c.len()))).collect()
}

/// The values of an attribute of the fixture.
pub fn attr_values(kind: &str, v: &Value) -> AttrValues<'static> {
    match kind {
        "FLOAT" => AttrValues::Float(Cow::Owned(floats(v))),
        "INT" => AttrValues::Int32(Cow::Owned(ints(v))),
        "FLOAT_VECTOR" => AttrValues::Float3(Cow::Owned(groups(&floats(v)))),
        "FLOAT_COLOR" => AttrValues::ColorFloat(Cow::Owned(groups(&floats(v)))),
        "BYTE_COLOR" => {
            let bytes: Vec<u8> = ints(v).iter().map(|&x| x as u8).collect();
            AttrValues::ColorByte(Cow::Owned(groups(&bytes)))
        }
        "BOOLEAN" => AttrValues::Bool(Cow::Owned(ints(v).iter().map(|&x| x as u8).collect())),
        "FLOAT2" => AttrValues::Float2(Cow::Owned(groups(&floats(v)))),
        "INT8" => AttrValues::Int8(Cow::Owned(ints(v).iter().map(|&x| x as i8).collect())),
        "INT32_2D" => AttrValues::Int32_2D(Cow::Owned(groups(&ints(v)))),
        _ => panic!("no {kind} in the fixture's meshes"),
    }
}

pub fn domain_of(name: &str) -> AttrDomain {
    match name {
        "POINT" => AttrDomain::Point,
        "EDGE" => AttrDomain::Edge,
        "FACE" => AttrDomain::Face,
        "CORNER" => AttrDomain::Corner,
        _ => panic!("domain {name}"),
    }
}

/// The length of one element's hexadecimal or of its numbers.
pub fn one_value(kind: &str) -> usize {
    match kind {
        "FLOAT" => 8,
        "FLOAT2" => 16,
        "FLOAT_VECTOR" => 24,
        "FLOAT_COLOR" => 32,
        "BYTE_COLOR" => 4,
        "INT32_2D" => 2,
        _ => 1,
    }
}

pub fn weights(v: &Value) -> Vec<Vec<DeformWeight>> {
    let of = |g: &Value| {
        let pair = |p: &[Value]| DeformWeight { def_nr: p[0].as_u64().unwrap() as u32, weight: floats(&p[1])[0] };
        g.as_array().unwrap().chunks(2).map(pair).collect()
    };
    v.as_array().unwrap().iter().map(of).collect()
}

pub fn load_mesh(v: &Value) -> MeshData {
    let mut mesh = MeshData {
        positions: groups(&floats(&v["v"])),
        edges: groups(&ints(&v["e"])),
        corner_verts: ints(&v["cv"]),
        corner_edges: ints(&v["ce"]),
        ..MeshData::default()
    };
    mesh.face_offsets = vec![0];
    for size in ints(&v["fs"]) {
        mesh.face_offsets.push(mesh.face_offsets.last().unwrap() + size);
    }
    let mut uv = None;
    for a in v["a"].as_array().unwrap() {
        let (name, domain, kind) = (a[0].as_str().unwrap(), domain_of(a[1].as_str().unwrap()), a[2].as_str().unwrap());
        if kind == "FLOAT2" && uv.is_none() {
            uv = Some(name.to_owned());
        }
        let values = attr_values(kind, &a[3]);
        let size = [mesh.positions.len(), mesh.edges.len(), mesh.faces_num(), mesh.corner_verts.len()][domain as usize];
        // One value stands for all; whether it is one in the original's memory too is said.
        let data = if values.len() == 1 && size > 1 { AttrData::Single(values) } else { AttrData::Array(values) };
        let data = if matches!(data, AttrData::Single(_)) && a.get(4).is_none() {
            AttrData::Array(spread(data.values(), size))
        } else {
            data
        };
        mesh.attributes.add(Attribute { name: name.to_owned(), domain, data });
    }
    (mesh.active_uv_map, mesh.default_uv_map) = (uv.clone(), uv);
    if let Some(g) = v.get("dg") {
        let i = mesh.vert_data.add_layer(CdType::DeformVert, "", 0);
        mesh.vert_data.layers[i].data = LayerData::DeformVert(weights(g));
    }
    mesh
}

fn spread(values: &AttrValues<'_>, size: usize) -> AttrValues<'static> {
    LayerData::from_attr(values).gather(&vec![0; size]).into_attr().unwrap()
}

/// What differs between one thing and Blender's.
#[derive(Default)]
pub struct Diff {
    pub checks: usize,
    /// What isn't the same even with a tolerance for floats.
    pub wrong: Vec<String>,
    /// Checks with floats that are close but not the same.
    pub inexact: usize,
}

impl Diff {
    pub fn floats(&mut self, what: &str, ours: &[f32], theirs: &[f32]) {
        self.floats_within(what, ours, theirs, |_| EPS);
    }

    /// Normals: the smaller a face is, the more the last digits of its positions turn it. `eps`: how far
    /// the three numbers of each may be off.
    pub fn normals(&mut self, what: &str, ours: &[f32], theirs: &[f32], eps: &[f32]) {
        self.floats_within(what, ours, theirs, |i| eps.get(i / 3).copied().unwrap_or(EPS));
    }

    fn floats_within(&mut self, what: &str, ours: &[f32], theirs: &[f32], eps: impl Fn(usize) -> f32) {
        self.checks += 1;
        if ours.len() != theirs.len() {
            return self.wrong.push(format!("{what}: {} numbers, Blender {}", ours.len(), theirs.len()));
        }
        if ours.iter().zip(theirs).all(|(a, b)| a.to_bits() == b.to_bits()) {
            return;
        }
        let same = |i: usize| {
            let (a, b) = (ours[i], theirs[i]);
            a == b || (a - b).abs() <= eps(i) * a.abs().max(b.abs()).max(1.0) || a.is_nan() && b.is_nan()
        };
        match (0..ours.len()).position(|i| !same(i)) {
            Some(i) => {
                let n = (0..ours.len()).filter(|&i| !same(i)).count();
                self.wrong.push(format!(
                    "{what}: {n} of {} differ, number {i} is {} and not {}",
                    ours.len(),
                    ours[i],
                    theirs[i]
                ));
            }
            None => self.inexact += 1,
        }
    }

    pub fn equal<T: PartialEq + std::fmt::Debug>(&mut self, what: &str, ours: &[T], theirs: &[T]) {
        self.checks += 1;
        if ours.len() != theirs.len() {
            self.wrong.push(format!("{what}: {} values, Blender {}", ours.len(), theirs.len()));
        } else if let Some(i) = (0..ours.len()).find(|&i| ours[i] != theirs[i]) {
            let n = (0..ours.len()).filter(|&i| ours[i] != theirs[i]).count();
            self.wrong.push(format!(
                "{what}: {n} of {} differ, number {i} is {:?} and not {:?}",
                ours.len(),
                ours[i],
                theirs[i]
            ));
        }
    }

    pub fn text(&mut self, what: &str, ours: &str, theirs: &str) {
        let split = |s: &str| s.split(' ').map(str::to_owned).collect::<Vec<_>>();
        self.equal(what, &split(ours), &split(theirs));
    }
}

/// All values of an attribute of ours, as plain numbers.
pub fn numbers(values: &AttrValues<'_>) -> (Vec<f32>, Vec<i32>) {
    let mut f = Vec::new();
    let mut i = Vec::new();
    match values {
        AttrValues::Float(v) => f.extend(v.iter()),
        AttrValues::Float2(v) => f.extend(v.iter().flatten()),
        AttrValues::Float3(v) => f.extend(v.iter().flatten()),
        AttrValues::ColorFloat(v) => f.extend(v.iter().flatten()),
        AttrValues::Int32(v) => i.extend(v.iter()),
        AttrValues::Int32_2D(v) => i.extend(v.iter().flatten()),
        AttrValues::Bool(v) => i.extend(v.iter().map(|&x| i32::from(x))),
        AttrValues::Int8(v) => i.extend(v.iter().map(|&x| i32::from(x))),
        AttrValues::ColorByte(v) => i.extend(v.iter().flatten().map(|&x| i32::from(x))),
        _ => panic!("{:?} is not compared", values.kind()),
    }
    (f, i)
}

pub fn repeated<T: Clone>(v: Vec<T>, single: bool, size: usize) -> Vec<T> {
    if single { (0..size).flat_map(|_| v.clone()).collect() } else { v }
}

/// How far the normals of a mesh's faces and vertices may be off: by the shortest edge of each face against
/// the size of the numbers it is made from.
pub fn normal_eps(mesh: &MeshData) -> (Vec<f32>, Vec<f32>) {
    let size = mesh.positions.iter().flatten().fold(1.0f32, |m, x| m.max(x.abs()));
    let mut verts = vec![EPS; mesh.positions.len()];
    let faces = (0..mesh.faces_num()).map(|f| {
        let corners = &mesh.corner_verts[mesh.face(f)];
        let ends = corners.iter().zip(corners.iter().cycle().skip(1));
        let length = |(&a, &b): (&i32, &i32)| {
            let (a, b) = (mesh.positions[a as usize], mesh.positions[b as usize]);
            (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
        };
        let shortest = ends.map(length).fold(f32::MAX, f32::min);
        let eps = EPS * (size / shortest).clamp(1.0, 1000.0);
        for &v in corners {
            verts[v as usize] = verts[v as usize].max(eps);
        }
        eps
    });
    let faces = faces.collect();
    (faces, verts)
}

pub fn compare_mesh(d: &mut Diff, ours: &MeshData, theirs: &Value) {
    d.floats("positions", &ours.positions.concat(), &floats(&theirs["v"]));
    d.equal("edges", &ours.edges, &groups(&ints(&theirs["e"])));
    let sizes: Vec<i32> = ours.face_offsets.windows(2).map(|w| w[1] - w[0]).collect();
    d.equal("face sizes", &sizes, &ints(&theirs["fs"]));
    d.equal("corner vertices", &ours.corner_verts, &ints(&theirs["cv"]));
    d.equal("corner edges", &ours.corner_edges, &ints(&theirs["ce"]));
    let their_attrs = theirs["a"].as_array().unwrap();
    for a in their_attrs {
        let (name, domain, kind) = (a[0].as_str().unwrap(), domain_of(a[1].as_str().unwrap()), a[2].as_str().unwrap());
        let Some(attr) = ours.attributes.lookup(name).filter(|o| o.domain == domain) else {
            d.checks += 1;
            d.wrong.push(format!("attribute {name} is missing"));
            continue;
        };
        let size = [ours.positions.len(), ours.edges.len(), ours.faces_num(), ours.corner_verts.len()][domain as usize];
        let single = matches!(attr.data, AttrData::Single(_));
        let (f, i) = numbers(attr.data.values());
        let what = format!("attribute {name}");
        let len = a[3].as_str().map_or_else(|| a[3].as_array().unwrap().len(), str::len);
        let their_single = size > 1 && len == one_value(kind);
        if a[3].is_string() {
            d.floats(&what, &repeated(f, single, size), &repeated(floats(&a[3]), their_single, size));
        } else {
            d.equal(&what, &repeated(i, single, size), &repeated(ints(&a[3]), their_single, size));
        }
    }
    let extra: Vec<&str> = ours
        .attributes
        .iter()
        .map(|a| a.name.as_str())
        .filter(|n| !their_attrs.iter().any(|a| a[0].as_str() == Some(n)))
        .collect();
    d.equal("more attributes", &extra, &[]);
    if let Some(g) = theirs.get("dg") {
        let flat = |v: &[Vec<DeformWeight>]| {
            let nr: Vec<u32> = v.iter().flat_map(|w| w.iter().map(|w| w.def_nr).chain([u32::MAX])).collect();
            (nr, v.iter().flatten().map(|w| w.weight).collect::<Vec<f32>>())
        };
        let none = Vec::new();
        let ours = ours
            .vert_data
            .layers
            .iter()
            .find_map(|l| if let LayerData::DeformVert(v) = &l.data { Some(v) } else { None });
        let (ours, theirs) = (flat(ours.unwrap_or(&none)), flat(&weights(g)));
        d.equal("vertex groups", &ours.0, &theirs.0);
        d.floats("weights", &ours.1, &theirs.1);
    }
}

// A mesh without the order of its elements, for operators whose order differs from run to run.

pub fn mix(a: u64, b: u64) -> u64 {
    let x = (a ^ b.rotate_left(23)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^ x >> 29
}

/// A number that only depends on what surrounds each vertex, and the same for edges and faces, sorted.
pub fn signature(positions: &[f32], edges: &[[i32; 2]], sizes: &[i32], corner_verts: &[i32]) -> [Vec<u64>; 3] {
    let place = |x: f32| (f64::from(x) * 4096.0 + 0.37).round() as i64 as u64;
    let mut v: Vec<u64> = positions.chunks(3).map(|c| c.iter().fold(7, |h, &x| mix(h, place(x)))).collect();
    let mut faces = Vec::new();
    for _ in 0..6 {
        let mut next: Vec<u64> = v.iter().map(|&h| mix(h, 1)).collect();
        for &[a, b] in edges {
            let (a, b) = (a as usize, b as usize);
            next[a] = next[a].wrapping_add(mix(v[b], 2));
            next[b] = next[b].wrapping_add(mix(v[a], 2));
        }
        faces.clear();
        let mut at = 0;
        for &n in sizes {
            let c = &corner_verts[at..at + n as usize];
            at += n as usize;
            // The same wherever the face starts, but not backwards.
            let h = (0..c.len()).fold(0_u64, |h, i| {
                let next = c[(i + 1) % c.len()];
                h.wrapping_add(mix(v[c[i] as usize], mix(3, v[next as usize])))
            });
            faces.push(h);
            for &i in c {
                next[i as usize] = next[i as usize].wrapping_add(mix(h, 4));
            }
        }
        v = next;
    }
    let mut e: Vec<u64> =
        edges.iter().map(|&[a, b]| mix(5, v[a as usize]).wrapping_add(mix(5, v[b as usize]))).collect();
    v.sort_unstable();
    e.sort_unstable();
    faces.sort_unstable();
    [v, e, faces]
}

pub fn compare_unordered(d: &mut Diff, ours: &MeshData, theirs: &Value) {
    let sizes: Vec<i32> = ours.face_offsets.windows(2).map(|w| w[1] - w[0]).collect();
    let a = signature(&ours.positions.concat(), &ours.edges, &sizes, &ours.corner_verts);
    let b = signature(&floats(&theirs["v"]), &groups(&ints(&theirs["e"])), &ints(&theirs["fs"]), &ints(&theirs["cv"]));
    for ((what, a), b) in ["vertices", "edges", "faces"].iter().zip(&a).zip(&b) {
        d.equal(&format!("{what} in any order"), a, b);
    }
}

/// The differences counted by operator or modifier.
#[derive(Default)]
pub struct Report<'a> {
    rows: BTreeMap<&'a str, Row>,
    missing: BTreeMap<&'a str, usize>,
    show: usize,
}

#[derive(Default)]
struct Row {
    cases: usize,
    checks: usize,
    wrong_cases: usize,
    wrong: usize,
    inexact: usize,
    crashed: usize,
    shown: Vec<String>,
}

impl<'a> Report<'a> {
    /// `show`: the environment variable with how many differences of each are printed.
    pub fn new(show: &str) -> Self {
        let show = std::env::var(show).ok().and_then(|s| s.parse().ok()).unwrap_or(1);
        Self { show, ..Self::default() }
    }

    /// Adds a case: `None` if what it tests isn't ported.
    pub fn add(&mut self, what: &'a str, case: &str, args: &Value, got: std::thread::Result<Option<Diff>>) {
        let label = || format!("{case} {}", args.to_string().chars().take(300).collect::<String>());
        let row = self.rows.entry(what).or_default();
        let text = match got {
            Ok(None) => {
                *self.missing.entry(what).or_default() += 1;
                return;
            }
            Ok(Some(d)) => {
                row.checks += d.checks;
                row.wrong += d.wrong.len();
                row.inexact += d.inexact;
                (!d.wrong.is_empty()).then(|| format!("{}\n        {}", label(), d.wrong.join("\n        ")))
            }
            Err(_) => {
                row.crashed += 1;
                row.wrong += 1;
                Some(format!("{} stopped", label()))
            }
        };
        row.cases += 1;
        if let Some(text) = text {
            row.wrong_cases += 1;
            if row.shown.len() < self.show {
                row.shown.push(text);
            }
        }
    }

    /// Prints the counts. How many checks differ.
    pub fn finish(mut self) -> usize {
        self.rows.retain(|_, r| r.cases > 0);
        println!("name: cases, different cases; checks, different, floats not the same to the bit");
        for (what, r) in &self.rows {
            println!("{what}: {}, {}; {}, {}, {}", r.cases, r.wrong_cases, r.checks, r.wrong, r.inexact);
            if r.crashed > 0 {
                println!("    {} stopped", r.crashed);
            }
            for s in &r.shown {
                println!("    {s}");
            }
        }
        let sum = |f: fn(&Row) -> usize| self.rows.values().map(f).sum::<usize>();
        println!(
            "{} names, {} cases, {} checks, {} different, {} with floats not the same to the bit",
            self.rows.len(),
            sum(|r| r.cases),
            sum(|r| r.checks),
            sum(|r| r.wrong),
            sum(|r| r.inexact)
        );
        if !self.missing.is_empty() {
            println!("not ported: {:?}", self.missing);
        }
        sum(|r| r.wrong)
    }
}
