// SPDX-FileCopyrightText: 2018 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/subdiv_mesh.cc (v5.3.1). Waiting for multires: displacements. Waiting for
// the dependency graph's layers: original indices and coordinates, and which edges to show.

//! A mesh of points on a subdivision surface.

use super::catmark::{Level, Point, Topology, surface};
use super::foreach::Layout;
use super::{Settings, UvSmooth, topology_of_mesh, topology_of_uv_map};
use crate::attribute_math::{self, gather, interpolate_faces};
use crate::deform::{deform_verts, mix_deform_verts_weighted};
use crate::mesh_build::{at, bool_attribute, new_for_eval, set_attribute, uv_map_names};
use blenkernel::attribute_storage::{AttrData, AttrDomain, AttrValues, Attribute};
use blenkernel::key::curve_position_weights;
use blenkernel::rig_enums::KEY_BSPLINE;
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use bmesh::customdata::{CdType, CustomDataLayer, LayerData};
use rayon::prelude::*;
use std::ops::Range;

/// A place in a coarse face: the square it is in (the corner, for faces that aren't quads) and the factors
/// along both its sides.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    pub face: u32,
    pub corner: u32,
    pub u: f32,
    pub v: f32,
}

/// The point of a surface at a place on a face's squares, see [`Layout`].
fn surface_point<P: Point>(
    t: &Topology,
    level: &Level<P>,
    stride: usize,
    f: usize,
    (k, x, y): (usize, usize, usize),
) -> P {
    let face = t.face(f);
    let (s, x, y) = (level.s, x * stride, y * stride);
    if face.len() != 4 {
        return level.grid(t, face.start + k, x, y);
    }
    // The quarter it is in; each one starts at its own corner.
    let (k, x, y) = match (x > s, y > s) {
        (false, false) => (0, x, y),
        (true, false) => (1, y, 2 * s - x),
        (true, true) => (2, 2 * s - x, 2 * s - y),
        (false, true) => (3, 2 * s - y, x),
    };
    level.grid(t, face.start + k, x, y)
}

/// `subdiv_to_mesh`: the mesh with `resolution` points along each of its edges.
#[must_use]
pub fn subdiv_to_mesh(mesh: &MeshData, settings: &Settings, resolution: usize) -> MeshData {
    let t = topology_of_mesh(mesh, settings);
    let layout = Layout::new(&t, resolution);
    let mut result = new_for_eval(mesh);

    let mut edges_used = Array::filled(mesh.edges.len(), false);
    mesh.corner_edges.iter().for_each(|&e| edges_used[at(e)] = true);

    result.positions = positions(mesh, settings, &t, &layout);
    loose_edge_positions(mesh, settings, &layout, &edges_used, &mut result.positions);
    let to_i32 = |v: usize| i32::try_from(v).unwrap_or(0);
    let pieces = (0..mesh.edges.len()).into_par_iter().with_min_len(256).flat_map_iter(|e| {
        let first = t.edges[e][0];
        let layout = &layout;
        (1..resolution).map(move |i| [layout.edge_vert(e, first, i - 1), layout.edge_vert(e, first, i)])
    });
    let faces = (0..t.faces_num()).into_par_iter().with_min_len(64);
    result.edges = pieces.map(|e| e.map(to_i32)).collect();
    let inside = faces.clone().flat_map_iter(|f| layout.edges_of_face(f).into_iter().map(|e| e.map(to_i32)));
    result.edges.par_extend(inside);
    let corners = faces.clone().flat_map_iter(|f| {
        let layout = &layout;
        layout.cells(f).into_iter().flat_map(move |cell| layout.cell(f, cell))
    });
    (result.corner_verts, result.corner_edges) = corners.map(|(v, e)| (to_i32(v), to_i32(e))).unzip();
    let faces_num = result.corner_verts.len() / 4;
    if faces_num > 0 {
        result.face_offsets = (0..=faces_num).map(|f| to_i32(f * 4)).collect();
    }

    vert_attributes(mesh, &t, &layout, &edges_used, &mut result);
    edge_attributes(mesh, &layout, &mut result);
    face_attributes(mesh, &layout, &mut result);
    corner_attributes(mesh, settings, &t, &layout, &mut result);
    result
}

fn positions(mesh: &MeshData, settings: &Settings, t: &Topology, layout: &Layout<'_>) -> Vec<[f32; 3]> {
    let n = layout.resolution - 1;
    let steps = n.ilog2() as usize;
    let level = surface(t, &mesh.positions, steps, settings.quality());
    let stride = 2 * level.s / n;
    let mut out = vec![[0.0; 3]; layout.verts_num];
    let (coarse, rest) = out.split_at_mut(t.verts_num);
    let (on_edges, inside) = rest.split_at_mut(t.edges.len() * (n - 1));
    coarse.par_iter_mut().with_min_len(1024).enumerate().for_each(|(v, out)| *out = level.vert(v));
    if n > 1 {
        let on_edges = on_edges.par_chunks_exact_mut(n - 1).with_min_len(64).enumerate();
        on_edges.for_each(|(e, out)| {
            for (i, out) in out.iter_mut().enumerate() {
                let i = (i + 1) * stride;
                let second = i > level.s;
                *out = level.half_edge(t, e, second, if second { 2 * level.s - i } else { i });
            }
        });
    }
    // The points inside each face come one face after another.
    let mut parts: Vec<(usize, &mut [[f32; 3]])> = Vec::with_capacity(t.faces_num());
    let mut rest = inside;
    for f in 0..t.faces_num() {
        let end = if f + 1 == t.faces_num() { layout.verts_num } else { layout.inner_verts(f + 1) };
        let (part, after) = std::mem::take(&mut rest).split_at_mut(end - layout.inner_verts(f));
        parts.push((f, part));
        rest = after;
    }
    parts.into_par_iter().with_min_len(64).for_each(|(f, out)| {
        for (out, place) in out.iter_mut().zip(inner_places(t, layout, f)) {
            *out = surface_point(t, &level, stride, f, place);
        }
    });
    out
}

/// The places of the vertices inside a face, in their order.
fn inner_places(t: &Topology, layout: &Layout<'_>, f: usize) -> impl Iterator<Item = (usize, usize, usize)> {
    let corners = t.face(f).len();
    let m = layout.patch_resolution() - 1;
    let r = layout.resolution - 1;
    let is_quad = corners == 4;
    let (squares, rows, columns): (usize, Range<usize>, Range<usize>) =
        if is_quad { (1, 1..r, 1..r) } else { (corners, 1..m, 1..m + 1) };
    let middle = (!is_quad).then_some((0, m, m));
    middle.into_iter().chain((0..squares).flat_map(move |k| {
        let columns = columns.clone();
        rows.clone().flat_map(move |y| columns.clone().map(move |x| (k, x, y)))
    }))
}

/// `mesh_interpolate_position_on_edge`, for edges without faces: a curve through them.
fn loose_edge_positions(
    mesh: &MeshData,
    settings: &Settings,
    layout: &Layout<'_>,
    edges_used: &Array<bool>,
    positions: &mut [[f32; 3]],
) {
    if edges_used.iter().all(|&used| used) {
        return;
    }
    let vert_to_edge = mesh.as_mesh().vert_to_edge_map();
    let co = |v: i32| mesh.positions.get(at(v)).copied().unwrap_or_default();
    let n = layout.resolution - 1;
    for (e, &[a, b]) in mesh.edges.iter().enumerate() {
        if edges_used[e] {
            continue;
        }
        // The point before the edge, or one in line with it if it doesn't go on with just one other.
        let beyond = |v: i32, other: i32| {
            let &[e0, e1] = vert_to_edge.group(at(v)) else { return co(v).mul(2.0).add(co(other).mul(-1.0)) };
            let next = if at(e0) == e { e1 } else { e0 };
            let [c, d] = mesh.edges.get(at(next)).copied().unwrap_or_default();
            co(if c == v { d } else { c })
        };
        let points = [beyond(a, b), co(a), co(b), beyond(b, a)];
        for i in 0..=n {
            let u = i as f32 * (1.0 / n as f32);
            let place = layout.edge_vert(e, u32::try_from(a).unwrap_or(0), i);
            let Some(out) = positions.get_mut(place) else { continue };
            *out = if settings.is_simple {
                co(a).mul(1.0 - u).add(co(b).mul(u))
            } else {
                let weights = curve_position_weights(u, KEY_BSPLINE);
                let parts = points.into_iter().zip(weights).map(|(p, w)| p.mul(w));
                parts.fold([0.0; 3], Point::add)
            };
        }
    }
}

/// Where each vertex that isn't a coarse one lies in the coarse faces; those on edges in the first face that
/// has the edge. For edges without faces how far along they are.
fn vert_places(t: &Topology, layout: &Layout<'_>) -> Vec<Place> {
    let (r, m) = (layout.resolution - 1, layout.patch_resolution() - 1);
    let mut out = vec![Place { face: u32::MAX, ..Place::default() }; layout.verts_num - t.verts_num];
    let mut is_done = Array::filled(t.edges.len(), false);
    let place = |f: usize, (k, x, y): (usize, usize, usize)| {
        let scale = 1.0 / if t.face(f).len() == 4 { r } else { m } as f32;
        Place { face: f as u32, corner: k as u32, u: x as f32 * scale, v: y as f32 * scale }
    };
    let mut set = |vert: usize, p: Place| {
        if let Some(o) = vert.checked_sub(t.verts_num).and_then(|i| out.get_mut(i)) {
            *o = p;
        }
    };
    for f in 0..t.faces_num() {
        let face = t.face(f);
        for (k, corner) in face.clone().enumerate() {
            let e = t.corner_edges[corner] as usize;
            if is_done[e] {
                continue;
            }
            is_done[e] = true;
            let v = t.corner_verts[corner];
            for i in 1..r {
                let at = if face.len() == 4 {
                    match k {
                        0 => (0, i, 0),
                        1 => (0, r, i),
                        2 => (0, r - i, r),
                        _ => (0, 0, r - i),
                    }
                } else if i <= m {
                    (k, i, 0)
                } else {
                    (if k + 1 == face.len() { 0 } else { k + 1 }, 0, r - i)
                };
                set(layout.edge_vert(e, v, i), place(f, at));
            }
        }
        for (i, at) in inner_places(t, layout, f).enumerate() {
            set(layout.inner_verts(f) + i, place(f, at));
        }
    }
    out
}

fn vert_attributes(
    mesh: &MeshData,
    t: &Topology,
    layout: &Layout<'_>,
    edges_used: &Array<bool>,
    result: &mut MeshData,
) {
    let is_kept = |a: &&Attribute<'_>| a.domain == AttrDomain::Point && !mesh.vertex_group_names.contains(&a.name);
    let dverts = deform_verts(mesh);
    let has_arrays = mesh.attributes.iter().filter(is_kept).any(|a| matches!(a.data, AttrData::Array(_)));
    let places = if has_arrays || dverts.is_some() { vert_places(t, layout) } else { Vec::new() };
    // Points on edges without faces: between its ends.
    let r = layout.resolution - 1;
    let loose: Vec<(usize, [usize; 2], f32)> = (0..if places.is_empty() { 0 } else { mesh.edges.len() })
        .filter(|&e| !edges_used[e])
        .flat_map(|e| {
            let ends = t.edges[e].map(|v| v as usize);
            (1..r).map(move |i| (layout.edge_vert(e, t.edges[e][0], i), ends, i as f32 * (1.0 / r as f32)))
        })
        .collect();
    let face_verts = |f: usize| t.face(f).map(|c| t.corner_verts[c] as usize);
    for attr in mesh.attributes.iter().filter(is_kept) {
        let data = match &attr.data {
            AttrData::Single(v) => AttrData::Single(v.clone()),
            AttrData::Array(v) => {
                let all: Vec<usize> = (0..layout.verts_num).collect();
                let mut values = gather(v, &all);
                interpolate_faces(v, t.faces_num(), &face_verts, &places, &mut values, t.verts_num);
                attribute_math::mix_pairs(v, &loose, &mut values);
                AttrData::Array(values)
            }
        };
        result.attributes.add(Attribute { name: attr.name.clone(), domain: AttrDomain::Point, data });
    }
    for name in ["skin_modifier_root", "skin_modifier_loose"] {
        if mesh.attributes.lookup(name).is_some_and(|a| a.domain == AttrDomain::Point) {
            let marks = bool_attribute(mesh, name, AttrDomain::Point);
            let values = (0..layout.verts_num).map(|v| u8::from(marks.at(v).copied().unwrap_or(false))).collect();
            set_attribute(result, name, AttrDomain::Point, AttrValues::Bool(values));
        }
    }

    let Some(src) = dverts else { return };
    let mix = |from: &[usize], weights: &[f32]| mix_deform_verts_weighted(src, from, weights);
    let of_place = |p: &Place| {
        let f = p.face as usize;
        if p.face == u32::MAX {
            return Vec::new();
        }
        let verts: Vec<usize> = face_verts(f).collect();
        let weights = attribute_math::quad_weights_from_uv(p.u, p.v);
        if let &[_, _, _, _] = verts.as_slice() {
            return mix(&verts, &weights);
        }
        // Of a corner, the middles of both its edges and that of the face.
        let k = p.corner as usize;
        let vert = |k: usize| verts.get(k % verts.len()).copied().unwrap_or(0);
        let (this, next, prev) = (vert(k), vert(k + 1), vert(k + verts.len() - 1));
        let middle = mix(&verts, &vec![1.0 / verts.len() as f32; verts.len()]);
        let parts = [
            src.get(this).cloned().unwrap_or_default(),
            mix(&[this, next], &[0.5; 2]),
            middle,
            mix(&[this, prev], &[0.5; 2]),
        ];
        mix_deform_verts_weighted(&parts, &[0, 1, 2, 3], &weights)
    };
    let mut groups: Vec<_> = src.to_vec();
    groups.resize(t.verts_num, Vec::new());
    groups.par_extend(places.par_iter().with_min_len(64).map(of_place));
    for (vert, ends, u) in loose {
        if let Some(g) = groups.get_mut(vert) {
            *g = mix(&ends, &[1.0 - u, u]);
        }
    }
    if let Some(layer) = mesh.vert_data.layers.iter().find(|l| l.kind() == CdType::DeformVert) {
        result.vert_data.layers.push(CustomDataLayer { data: LayerData::DeformVert(groups), ..layer.clone() });
    }
}

/// The pieces of a coarse edge are as it was; edges inside faces get the defaults.
fn edge_attributes(mesh: &MeshData, layout: &Layout<'_>, result: &mut MeshData) {
    if !mesh.attributes.iter().any(|a| a.domain == AttrDomain::Edge) {
        return;
    }
    let pieces = layout.resolution - 1;
    let from: Vec<usize> =
        (0..layout.edges_num).map(|i| if i < mesh.edges.len() * pieces { i / pieces } else { usize::MAX }).collect();
    crate::mesh_build::gather_attributes(mesh, result, AttrDomain::Edge, &from, &[]);
}

fn face_attributes(mesh: &MeshData, layout: &Layout<'_>, result: &mut MeshData) {
    if !mesh.attributes.iter().any(|a| a.domain == AttrDomain::Face) {
        return;
    }
    let from: Vec<usize> = (0..mesh.faces_num()).flat_map(|f| layout.faces(f).map(move |_| f)).collect();
    crate::mesh_build::gather_attributes(mesh, result, AttrDomain::Face, &from, &[]);
}

fn corner_attributes(mesh: &MeshData, settings: &Settings, t: &Topology, layout: &Layout<'_>, result: &mut MeshData) {
    let uv_names = uv_map_names(mesh);
    let is_kept =
        |a: &&Attribute<'_>| a.domain == AttrDomain::Corner && a.name != "custom_normal" && !uv_names.contains(&a.name);
    let corners_num = result.corner_verts.len();
    let mut places: Vec<Place> = Vec::new();
    for attr in mesh.attributes.iter().filter(is_kept) {
        let data = match &attr.data {
            AttrData::Single(v) => AttrData::Single(v.clone()),
            AttrData::Array(v) => {
                if places.is_empty() {
                    places = corner_places(t, layout);
                }
                let mut values = gather(v, &vec![usize::MAX; corners_num]);
                interpolate_faces(v, t.faces_num(), &|f| t.face(f), &places, &mut values, 0);
                AttrData::Array(values)
            }
        };
        result.attributes.add(Attribute { name: attr.name.clone(), domain: AttrDomain::Corner, data });
    }
    for name in uv_names {
        let old = mesh.attributes.lookup(&name).map(|a| &a.data);
        let uv_map: Vec<[f32; 2]> = match old {
            Some(AttrData::Array(AttrValues::Float2(v))) => v.to_vec(),
            Some(AttrData::Single(AttrValues::Float2(v))) => {
                vec![v.first().copied().unwrap_or_default(); mesh.corner_verts.len()]
            }
            _ => continue,
        };
        let uvs = subdivide_uv_map(mesh, settings, t, layout, &uv_map);
        set_attribute(result, &name, AttrDomain::Corner, AttrValues::Float2(uvs.into()));
    }
}

/// The place of each new corner in its coarse face.
fn corner_places(t: &Topology, layout: &Layout<'_>) -> Vec<Place> {
    let of_face = |f: usize| {
        let sides = if t.face(f).len() == 4 { layout.resolution } else { layout.patch_resolution() };
        let d = 1.0 / (sides - 1) as f32;
        layout.cells(f).into_iter().flat_map(move |(k, x, y)| {
            let (u, v) = (x as f32 * d, y as f32 * d);
            [(u, v), (u + d, v), (u + d, v + d), (u, v + d)].map(|(u, v)| Place {
                face: f as u32,
                corner: k as u32,
                u,
                v,
            })
        })
    };
    (0..t.faces_num()).into_par_iter().with_min_len(64).flat_map_iter(of_face).collect()
}

/// `subdiv_eval_uv_layer`: a UV map is a surface too, with its own borders.
fn subdivide_uv_map(
    mesh: &MeshData,
    settings: &Settings,
    t: &Topology,
    layout: &Layout<'_>,
    uv_map: &[[f32; 2]],
) -> Vec<[f32; 2]> {
    if settings.uv_smooth == UvSmooth::None {
        let values = AttrValues::Float2(uv_map.into());
        let places = corner_places(t, layout);
        let mut out = gather(&values, &vec![usize::MAX; places.len()]);
        interpolate_faces(&values, t.faces_num(), &|f| t.face(f), &places, &mut out, 0);
        return if let AttrValues::Float2(v) = out { v.into_owned() } else { Vec::new() };
    }
    let (uv_topology, uvs) = topology_of_uv_map(mesh, t, uv_map, settings);
    let n = layout.resolution - 1;
    let level = surface(&uv_topology, &uvs, n.ilog2() as usize, settings.quality());
    let stride = 2 * level.s / n;
    let of_face = |f: usize| {
        let (level, t) = (&level, &uv_topology);
        layout.cells(f).into_iter().flat_map(move |(k, x, y)| {
            let at = move |(x, y)| surface_point(t, level, stride, f, (k, x, y));
            [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)].map(at)
        })
    };
    (0..t.faces_num()).into_par_iter().with_min_len(64).flat_map_iter(of_face).collect()
}
