// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The vertex buffers of meshes against what Blender's Python gives for the same files
//! (`tools/dump_extraction.py`), and the shadow edges against the original's one-thread algorithm.

#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenloader::BlendFile;
use draw::intern::draw_cache_extract::{MeshBatchData, MeshBatchRequest, extract_meshes, read_meshes};
use draw::intern::mesh_extractors::extract_mesh::VertexLayout;
use gpu::vertex_format::normal_convert_i10;
use std::collections::HashMap;
use std::io::Read;
use std::path::PathBuf;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

/// Position, normal, colour and UV of a corner.
type Record = [f32; 12];

struct Expected {
    records: Vec<Record>,
    slots: usize,
    has_color: bool,
    has_uv: bool,
}

fn expected(name: &str) -> HashMap<String, Expected> {
    let json: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(data(&format!("{name}.json"))).unwrap()).unwrap();
    let mut bytes = Vec::new();
    let packed = std::fs::read(data(&format!("{name}.bin"))).unwrap();
    flate2::read::ZlibDecoder::new(&packed[..]).read_to_end(&mut bytes).unwrap();
    let records: Vec<Record> = bytes.as_chunks::<48>().0.iter().map(|b| bytemuck::pod_read_unaligned(b)).collect();
    let number = |v: &serde_json::Value| v.as_u64().unwrap() as usize;
    json["meshes"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(mesh, m)| {
            let first = number(&m["first"]);
            let e = Expected {
                records: records[first..first + number(&m["corners"])].to_vec(),
                slots: number(&m["slots"]),
                has_color: m["color"].is_string(),
                has_uv: m["uv"].is_string(),
            };
            (mesh.clone(), e)
        })
        .collect()
}

/// A vertex of an attribute buffer as floats.
fn fetch(a: &draw::intern::mesh_extractors::extract_mesh_vbo_attributes::AttributeData, i: usize) -> Vec<f32> {
    let size = a.format.size() as usize;
    let b = &a.bytes[i * size..(i + 1) * size];
    match a.format {
        wgpu::VertexFormat::Unorm16x4 => {
            b.as_chunks::<2>().0.iter().map(|v| f32::from(u16::from_le_bytes(*v)) / 65535.0).collect()
        }
        wgpu::VertexFormat::Float32x2 | wgpu::VertexFormat::Float32x4 => {
            b.as_chunks::<4>().0.iter().map(|v| f32::from_le_bytes(*v)).collect()
        }
        f => panic!("{f:?}"),
    }
}

#[derive(Default, Debug)]
struct Count {
    corners: usize,
    positions: usize,
    normals: usize,
    normals_by_more_than_1: usize,
    colors: usize,
    uvs: usize,
}

fn check(file: &str, numbers: &str) {
    let f = BlendFile::open(data(file)).unwrap();
    let expected = expected(numbers);
    let wanted: Vec<(u32, MeshBatchRequest)> = f
        .ids(*b"ME")
        .filter_map(|b| {
            let e = expected.get(&b.id_name())?;
            let request = MeshBatchRequest {
                materials: e.slots,
                color: true,
                uv: true,
                edge_detection: false,
                ..MeshBatchRequest::default()
            };
            Some((b.index, request))
        })
        .collect();
    assert_eq!(wanted.len(), expected.len());
    let meshes = read_meshes(&f, &wanted);
    let mut total = Count::default();
    for (block, _, m) in extract_meshes(&f, &meshes) {
        let name = f.block(block).unwrap().id_name().to_owned();
        let e = &expected[&name];
        assert_eq!(m.tris.indices.len(), e.records.len(), "{name}");
        assert_eq!((m.color.is_some(), m.uv.is_some()), (e.has_color, e.has_uv), "{name}");
        let mut n = Count { corners: e.records.len(), ..Count::default() };
        for (&v, r) in m.tris.indices.iter().zip(&e.records) {
            let v = v as usize;
            n.positions += usize::from(m.pos[v] != r[0..3]);
            let (ours, theirs) = (m.nor[v], normal_convert_i10([r[3], r[4], r[5]]));
            if ours != theirs {
                n.normals += 1;
                let part = |v: u32, at: u32| (v << (22 - at)) as i32 >> 22;
                let off = [0, 10, 20].map(|at| (part(ours, at) - part(theirs, at)).abs());
                n.normals_by_more_than_1 += usize::from(off.iter().any(|o| *o > 1));
            }
            let far = |a: Vec<f32>, b: &[f32], limit: f32| a.iter().zip(b).any(|(x, y)| (x - y).abs() > limit);
            n.colors += usize::from(m.color.as_ref().is_some_and(|c| far(fetch(c, v), &r[6..10], 1.0 / 65535.0)));
            n.uvs += usize::from(m.uv.as_ref().is_some_and(|c| far(fetch(c, v), &r[10..12], 0.0)));
        }
        println!("{name}: {n:?}");
        total.corners += n.corners;
        total.positions += n.positions;
        total.normals += n.normals;
        total.normals_by_more_than_1 += n.normals_by_more_than_1;
        total.colors += n.colors;
        total.uvs += n.uvs;
    }
    println!("{file}: {total:?}");
    assert!(total.corners > 0);
    assert_eq!((total.positions, total.normals_by_more_than_1, total.colors, total.uvs), (0, 0, 0, 0), "{total:?}");
    // The last bit of a normal may fall the other way where sums are added up in another order.
    assert!(total.normals * 1000 <= total.corners, "{total:?}");
}

#[test]
fn buffers_hold_what_the_original_gives() {
    check("workbench/scene.blend", "workbench/extraction");
    check("v503_normals.blend", "v503_normals_extraction");
}

/// `lines_adjacency_triangle` as the original has it: all triangles in order, one map of edges.
/// Lines are vertices of the mesh: opposite, the edge, opposite.
fn adjacency_one_thread(m: &MeshBatchData<'_>, ids: &dyn Fn(u32) -> u32) -> (Vec<[u32; 4]>, bool) {
    const HANDLED: i64 = i64::MAX;
    let mut edges: HashMap<(u32, u32), i64> = HashMap::new();
    let (mut out, mut manifold) = (Vec::new(), true);
    for tri in m.tris.indices.as_chunks::<3>().0 {
        let mut v = tri.map(ids);
        for _ in 0..3 {
            v = [v[2], v[0], v[1]];
            let inverted = v[1] > v[2];
            let key = (v[1].min(v[2]), v[1].max(v[2]));
            let value = i64::from(v[0]) + 1;
            match edges.get(&key).copied() {
                None => {
                    edges.insert(key, if inverted { -value } else { value });
                }
                Some(HANDLED) => manifold = false,
                Some(other) => {
                    edges.insert(key, HANDLED);
                    let across = (other.abs() - 1) as u32;
                    if (other < 0) == inverted {
                        out.push([v[0], v[1], v[2], v[0]]);
                        out.push([across, v[1], v[2], across]);
                        manifold = false;
                    } else {
                        out.push([v[0], v[1], v[2], across]);
                    }
                }
            }
        }
    }
    for ((low, high), v) in edges {
        if v != HANDLED {
            let one = (v.abs() - 1) as u32;
            let (a, b) = if v < 0 { (high, low) } else { (low, high) };
            out.push([one, a, b, one]);
            manifold = false;
        }
    }
    (out, manifold)
}

#[test]
fn shadow_edges_are_the_originals() {
    for file in ["workbench/scene.blend", "v503_normals.blend", "v503_scene.blend"] {
        let f = BlendFile::open(data(file)).unwrap();
        let request = MeshBatchRequest {
            materials: 1,
            color: false,
            uv: false,
            edge_detection: true,
            ..MeshBatchRequest::default()
        };
        let wanted: Vec<_> = f.ids(*b"ME").map(|b| (b.index, request)).collect();
        let meshes = read_meshes(&f, &wanted);
        for ((_, _, mesh), (block, _, m)) in meshes.iter().zip(extract_meshes(&f, &meshes)) {
            let name = f.block(block).unwrap().id_name().to_owned();
            let ids = |v: u32| match m.layout {
                VertexLayout::Corner => mesh.corner_verts[v as usize] as u32,
                VertexLayout::Vert => v,
            };
            let (ours, manifold) = m.edge_detection.as_ref().unwrap();
            let (theirs, their_manifold) = adjacency_one_thread(&m, &ids);
            // Which of two triangles comes first differs with the order of the vertices, so a line
            // is told by its edge and the two corners across it, each on its side.
            let key = |l: &[u32; 4]| {
                let [o, a, b, c] = *l;
                if a < b { [o, a, b, c] } else { [c, b, a, o] }
            };
            let mut a: Vec<[u32; 4]> = ours.iter().map(|l| key(&l.map(ids))).collect();
            let mut b: Vec<[u32; 4]> = theirs.iter().map(key).collect();
            a.sort_unstable();
            b.sort_unstable();
            println!("{file} {name}: {} edges, manifold {manifold}", a.len());
            assert_eq!(*manifold, their_manifold, "{name}");
            assert!(a == b, "{name}: {} and {} edges", a.len(), b.len());
        }
    }
}
