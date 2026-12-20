// SPDX-FileCopyrightText: 2018 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/BKE_subdiv.hh and blenkernel/intern/subdiv_converter_mesh.cc (v5.3.1). The surface itself is in [`catmark`].

//! Subdivision surfaces of meshes.

pub mod catmark;
pub mod foreach;
pub mod mesh;

use crate::mesh_build::{at, float_attribute};
use blenkernel::attribute_storage::AttrDomain;
use blenkernel::mesh_mapping::UvVertMap;
use bmesh::array::Array;
use bmesh::bmesh_mesh_convert::MeshData;
use catmark::{Coarse, SHARPNESS_INFINITE, Topology};

/// `STD_UV_CONNECT_LIMIT`: corners this near in a UV map are at the same place.
const STD_UV_CONNECT_LIMIT: f32 = 0.0001;

/// `FVarLinearInterpolation`: what of a UV map isn't smoothed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UvSmooth {
    /// Everything stays linear.
    None,
    /// Corners of islands stay where they are.
    PreserveCorners,
    /// And places where more than two islands meet.
    PreserveCornersAndJunctions,
    /// And ends of seams, and corners that point inwards.
    PreserveCornersJunctionsAndConcave,
    /// The borders of islands stay linear.
    #[default]
    PreserveBoundaries,
    All,
}

/// `subdiv::Settings`.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// Only adds points, without smoothing.
    pub is_simple: bool,
    /// The points are on the surface itself; otherwise where the steps leave them.
    pub is_adaptive: bool,
    /// The steps creases have an effect for, when adaptive.
    pub level: usize,
    pub use_creases: bool,
    /// `SUBDIV_VTX_BOUNDARY_EDGE_AND_CORNER`: vertices with a single face stay where they are.
    pub sharp_corners: bool,
    pub uv_smooth: UvSmooth,
}

impl Settings {
    /// The steps the original's patches follow creases for, if the points are on the surface.
    fn quality(&self) -> Option<usize> {
        self.is_adaptive.then_some(self.level)
    }
}

/// `crease_to_sharpness`.
fn crease_to_sharpness(crease: f32) -> f32 {
    crease * crease * 10.0
}

fn to_u32(values: &[i32]) -> Array<u32> {
    values.iter().map(|&x| u32::try_from(x).unwrap_or(0)).collect()
}

/// `converter_init_for_mesh`.
#[must_use]
pub fn topology_of_mesh(mesh: &MeshData, settings: &Settings) -> Topology {
    let crease = |name, domain, n| {
        if settings.is_simple {
            return Array::filled(n, SHARPNESS_INFINITE);
        }
        let creases = float_attribute(mesh, name, domain).filter(|_| settings.use_creases);
        let sharpness = |c: &f32| {
            let s = crease_to_sharpness(*c);
            if s < 1e-6 { 0.0 } else { s }
        };
        creases.map_or_else(|| Array::new(n), |c| c.iter().map(sharpness).collect())
    };
    let mut vert_sharpness = crease("crease_vert", AttrDomain::Point, mesh.positions.len());
    // Where edges without faces start the surface stays.
    let mut is_used = Array::filled(mesh.edges.len(), false);
    mesh.corner_edges.iter().for_each(|&e| is_used[at(e)] = true);
    for (edge, _) in mesh.edges.iter().zip(is_used.iter()).filter(|(_, used)| !**used) {
        edge.iter().for_each(|&v| vert_sharpness[at(v)] = SHARPNESS_INFINITE);
    }
    Topology::new(Coarse {
        verts_num: mesh.positions.len(),
        edges: mesh.edges.iter().map(|e| e.map(|v| u32::try_from(v).unwrap_or(0))).collect(),
        face_offsets: to_u32(&mesh.face_offsets),
        corner_verts: to_u32(&mesh.corner_verts),
        corner_edges: to_u32(&mesh.corner_edges),
        edge_sharpness: crease("crease_edge", AttrDomain::Edge, mesh.edges.len()),
        vert_sharpness,
        sharp_corners: settings.sharp_corners,
        is_prepared: false,
        cuts: Vec::new(),
    })
}

/// A UV map as a mesh of its own, and the places of its vertices (`precalc_uv_layer`): its islands are cut
/// apart.
#[must_use]
pub fn topology_of_uv_map(
    mesh: &MeshData,
    vertex: &Topology,
    uv_map: &[[f32; 2]],
    settings: &Settings,
) -> (Topology, Vec<[f32; 2]>) {
    let mut corner_uvs: Array<u32> = Array::new(uv_map.len());
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    let mut vert_of_uv: Vec<usize> = Vec::new();
    let limit = [STD_UV_CONNECT_LIMIT; 2];
    if let Some(map) = UvVertMap::new(&mesh.as_mesh(), uv_map, limit, true) {
        for v in 0..mesh.positions.len() {
            for uv in map.vert(v) {
                if uv.separate {
                    uvs.push([0.0; 2]);
                    vert_of_uv.push(v);
                }
                let corner = mesh.face(uv.face_index as usize).start + usize::from(uv.loop_of_face_index);
                corner_uvs[corner] = uvs.len().saturating_sub(1) as u32;
            }
        }
    }
    for (corner, &uv) in uv_map.iter().enumerate() {
        if let Some(place) = uvs.get_mut(corner_uvs[corner] as usize) {
            *place = uv;
        }
    }

    // An edge of the mesh is one edge here if both faces have both its ends at the same places.
    let mut edges: Array<[u32; 2]> = Array::default();
    let mut edge_sharpness: Array<f32> = Array::default();
    let mut corner_edges: Array<u32> = Array::new(uv_map.len());
    // The first edge made from each edge of the mesh, and the next one from the same.
    let mut of_edge = Array::filled(mesh.edges.len(), u32::MAX);
    let mut next_of_same: Array<u32> = Array::default();
    for f in 0..vertex.faces_num() {
        for corner in vertex.face(f) {
            let ends = [corner_uvs[corner], corner_uvs[vertex.next(corner)]];
            let e = at(mesh.corner_edges.get(corner).copied().unwrap_or(0));
            let mut found = of_edge[e];
            while found != u32::MAX && edges[found as usize] != ends && edges[found as usize] != [ends[1], ends[0]] {
                found = next_of_same[found as usize];
            }
            if found == u32::MAX {
                found = edges.len() as u32;
                edges.push(ends);
                next_of_same.push(of_edge[e]);
                of_edge[e] = found;
                edge_sharpness.push(vertex.edge_sharpness[e]);
            }
            corner_edges[corner] = found;
        }
    }
    // What is at the border here but not in the mesh has its own rules. An edge that is two here is at no border
    // where both have the same end: the faces go on there, and only further along they part.
    let mut borders: Array<u32> = Array::new(uvs.len());
    let mut has_cut = Array::filled(uvs.len(), false);
    let mut cuts = Vec::new();
    let mut faces_of: Array<u32> = Array::new(edges.len());
    corner_edges.iter().for_each(|&e| faces_of[e as usize] += 1);
    for &last in of_edge.iter().filter(|&&e| e != u32::MAX) {
        let first = next_of_same[last as usize];
        let is_pair = first != u32::MAX && next_of_same[first as usize] == u32::MAX;
        let common = |uv: &u32| is_pair && edges[first as usize].contains(uv) && edges[last as usize].contains(uv);
        let mut e = last;
        while e != u32::MAX {
            if faces_of[e as usize] == 1 {
                for uv in edges[e as usize] {
                    if common(&uv) {
                        has_cut[uv as usize] = true;
                    } else {
                        borders[uv as usize] += 1;
                    }
                }
            }
            e = next_of_same[e as usize];
        }
    }
    for corner in 0..corner_uvs.len() {
        let (uv, next, e) = (corner_uvs[corner], corner_uvs[vertex.next(corner)], corner_edges[corner]);
        let first = of_edge[at(mesh.corner_edges.get(corner).copied().unwrap_or(0))];
        let other = if first == e { next_of_same[e as usize] } else { first };
        if other == u32::MAX || faces_of[e as usize] != 1 {
            continue;
        }
        // The vertex is moved by the edge that its face leaves it along.
        for (uv, is_leaving) in [(uv, true), (next, false)] {
            if has_cut[uv as usize] && edges[other as usize].contains(&uv) {
                cuts.push((uv, e, is_leaving));
            }
        }
    }
    let mut faces_at: Array<u32> = Array::new(uvs.len());
    corner_uvs.iter().for_each(|&uv| faces_at[uv as usize] += 1);
    // Creases inside each island: whether one stays sharp, and how sharp those are that don't: the average of
    // the ones that end in the last step that any does.
    let mut has_sharp = Array::filled(uvs.len(), false);
    let mut fading: Array<f32> = Array::new(uvs.len());
    let mut fading_num: Array<u32> = Array::new(uvs.len());
    for (e, edge) in edges.iter().enumerate().filter(|&(e, _)| faces_of[e] == 2) {
        let s = edge_sharpness[e];
        for uv in edge.map(|uv| uv as usize) {
            if s >= SHARPNESS_INFINITE {
                has_sharp[uv] = true;
            } else {
                let last = if fading_num[uv] == 0 { 0.0 } else { (fading[uv] / fading_num[uv] as f32).ceil() };
                if s > 0.0 && s.ceil() >= last {
                    let (sum, n) = if s.ceil() > last { (0.0, 0) } else { (fading[uv], fading_num[uv]) };
                    (fading[uv], fading_num[uv]) = (sum + s, n + 1);
                }
            }
        }
    }
    for (s, &n) in fading.iter_mut().zip(fading_num.iter()).filter(|(_, n)| **n > 0) {
        *s /= n as f32;
    }
    // The places of a vertex follow each other.
    let mut first_at = Array::filled(mesh.positions.len(), 0usize);
    let mut places_at: Array<u32> = Array::new(mesh.positions.len());
    for (uv, &v) in vert_of_uv.iter().enumerate().rev() {
        first_at[v] = uv;
        places_at[v] += 1;
    }
    let sharpness = |(uv, &v): (usize, &usize)| {
        use UvSmooth as S;
        let own = vertex.vert_sharpness[v];
        let is_corner = |uv: usize| faces_at[uv] == 1;
        if borders[uv] == 0 {
            let is_kept = has_cut[uv]
                && matches!(
                    settings.uv_smooth,
                    S::None | S::PreserveBoundaries | S::PreserveCornersJunctionsAndConcave
                );
            return if is_kept { SHARPNESS_INFINITE } else { own };
        }
        let is_split = |uv: usize| borders[uv] > 2;
        let mut is_sharp = is_split(uv)
            || match settings.uv_smooth {
                S::None | S::PreserveBoundaries => true,
                S::All => false,
                S::PreserveCorners | S::PreserveCornersAndJunctions | S::PreserveCornersJunctionsAndConcave => {
                    is_corner(uv)
                }
            };
        let mut sharpness = own;
        if matches!(settings.uv_smooth, S::PreserveCornersAndJunctions | S::PreserveCornersJunctionsAndConcave) {
            is_sharp |= places_at[v] > 2;
            if places_at[v] == 2 {
                // Where two islands meet one is as sharp as the other.
                let other = if first_at[v] == uv { uv + 1 } else { first_at[v] };
                let concave = settings.uv_smooth == S::PreserveCornersJunctionsAndConcave;
                is_sharp |= [uv, other].into_iter().any(|x| is_split(x) || has_sharp[x] || (concave && is_corner(x)));
                if fading[uv] <= 0.0 {
                    sharpness = sharpness.max(fading[other]);
                }
            }
        }
        if is_sharp { SHARPNESS_INFINITE } else { sharpness }
    };
    let topology = Topology::new(Coarse {
        verts_num: uvs.len(),
        vert_sharpness: vert_of_uv.iter().enumerate().map(sharpness).collect(),
        edges,
        face_offsets: vertex.face_offsets.clone(),
        corner_verts: corner_uvs,
        corner_edges,
        edge_sharpness,
        sharp_corners: false,
        is_prepared: true,
        cuts,
    });
    (topology, uvs)
}
