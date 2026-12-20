// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/curve_to_mesh_convert.cc (v5.3.1).

//! Curves made into a mesh: every profile curve swept along every main curve.

use crate::attribute_math::{Float, map_attr_values};
use crate::attribute_storage::{AttrData, AttrDomain, AttrType, AttrValues, Attribute, AttributeStorage};
use crate::curve_poly::segments_num;
use crate::curves_geometry::{CurveType, CurvesGeometry, EvaluatedCurves, Values};
use crate::mesh_data::MeshData;
use blenlib::math_vector::{add_v3, cross_v3, sub_v3};
use blenlib::math_vector_types::{dot, normalize, normalize_and_get_length};
use blenlib::threading::parallel_blocks;
use blenlib::{Float3, Float4x4};
use std::borrow::Cow;
use std::ops::Range;

/// `segments_num_no_duplicate_edge`: two points have one piece between them, closed or not.
fn segments_num_no_duplicate_edge(points_num: usize, cyclic: bool) -> usize {
    segments_num(points_num, cyclic && points_num > 2)
}

/// One profile along one curve (`CombinationInfo`), and where it is in the mesh.
#[derive(Clone, Debug)]
struct Combination {
    main: usize,
    profile: usize,
    main_points: Range<usize>,
    profile_points: Range<usize>,
    main_cyclic: bool,
    profile_cyclic: bool,
    verts: Range<usize>,
    edges: Range<usize>,
    faces: Range<usize>,
    corners: Range<usize>,
}

impl Combination {
    fn main_segments(&self) -> usize {
        segments_num(self.main_points.len(), self.main_cyclic)
    }

    fn profile_segments(&self) -> usize {
        segments_num(self.profile_points.len(), self.profile_cyclic)
    }

    /// `has_caps`: whether the ends can be filled.
    fn has_caps(&self) -> bool {
        !self.main_cyclic && self.profile_cyclic && self.profile_segments() > 2
    }
}

/// `calculate_result_offsets`.
fn combinations(main: &EvaluatedCurves<'_>, profile: &EvaluatedCurves<'_>, fill_caps: bool) -> Vec<Combination> {
    let (main_points, profile_points) = (main.points_by_curve(), profile.points_by_curve());
    let (main_cyclic, profile_cyclic) = (main.curves().cyclic(), profile.curves().cyclic());
    let mut out = Vec::with_capacity(main_points.len() * profile_points.len());
    let mut ends = [0; 4];
    for (i, points) in main_points.iter().enumerate() {
        for (k, profile) in profile_points.iter().enumerate() {
            let mut c = Combination {
                main: i,
                profile: k,
                main_points: points.clone(),
                profile_points: profile,
                main_cyclic: main_cyclic.get(i) != 0,
                profile_cyclic: profile_cyclic.get(k) != 0,
                verts: 0..0,
                edges: 0..0,
                faces: 0..0,
                corners: 0..0,
            };
            let (main_num, profile_num) = (c.main_points.len(), c.profile_points.len());
            let main_segments = segments_num_no_duplicate_edge(main_num, c.main_cyclic);
            let profile_segments = c.profile_segments();
            let tube = main_segments * profile_segments;
            let caps = fill_caps && c.has_caps();
            let sizes = [
                main_num * profile_num,
                main_num * profile_segments + main_segments * profile_num,
                tube + if caps { 2 } else { 0 },
                tube * 4 + if caps { profile_segments * 2 } else { 0 },
            ];
            for ((range, end), size) in
                [&mut c.verts, &mut c.edges, &mut c.faces, &mut c.corners].into_iter().zip(&mut ends).zip(sizes)
            {
                *range = *end..*end + size;
                *end += size;
            }
            out.push(c);
        }
    }
    out
}

/// Cuts an array into what belongs to each combination.
fn split<T>(mut data: &mut [T], ranges: impl Iterator<Item = Range<usize>>) -> Vec<&mut [T]> {
    let cut = |range: Range<usize>| {
        let (own, rest) = std::mem::take(&mut data).split_at_mut_checked(range.len()).unwrap_or_default();
        data = rest;
        own
    };
    ranges.map(cut).collect()
}

/// `fill_mesh_topology`: the vertices go around the profile and then along the curve; the edges first along
/// the curve, then around it.
fn fill_topology(
    c: &Combination,
    fill_caps: bool,
    edges: &mut [[i32; 2]],
    corner_verts: &mut [i32],
    corner_edges: &mut [i32],
    face_starts: &mut [i32],
) {
    let (main_num, profile_num) = (c.main_points.len(), c.profile_points.len());
    let main_segments = segments_num_no_duplicate_edge(main_num, c.main_cyclic);
    let profile_segments = c.profile_segments();
    let vert = |ring: usize, i: usize| (c.verts.start + ring * profile_num + i) as i32;
    let next_ring = |ring: usize| if ring + 1 == main_num { 0 } else { ring + 1 };
    let next_in_ring = |i: usize| if i + 1 == profile_num { 0 } else { i + 1 };
    let along = |ring: usize, i: usize| i * main_segments + ring;
    let around = |ring: usize, i: usize| profile_num * main_segments + ring * profile_segments + i;
    let edge_number = |local: usize| (c.edges.start + local) as i32;

    if profile_num == 1 {
        for (ring, edge) in edges.iter_mut().enumerate() {
            *edge = [vert(ring, 0), vert(next_ring(ring), 0)];
        }
        return;
    }
    let mut set_edge = |at: usize, ends: [i32; 2]| {
        if let Some(edge) = edges.get_mut(at) {
            *edge = ends;
        }
    };
    for i in 0..profile_num {
        for ring in 0..main_segments {
            set_edge(along(ring, i), [vert(ring, i), vert(next_ring(ring), i)]);
        }
    }
    for ring in 0..main_num {
        for i in 0..profile_segments {
            set_edge(around(ring, i), [vert(ring, i), vert(ring, next_in_ring(i))]);
        }
    }

    for (face, start) in face_starts.iter_mut().enumerate() {
        let tube = main_segments * profile_segments;
        // The caps are the last two.
        let local = if face < tube { face * 4 } else { tube * 4 + (face - tube) * profile_segments };
        *start = (c.corners.start + local) as i32;
    }
    let mut corners = corner_verts.iter_mut().zip(corner_edges);
    let mut add = |v: i32, e: usize| {
        if let Some((vert, edge)) = corners.next() {
            (*vert, *edge) = (v, edge_number(e));
        }
    };
    for ring in 0..main_segments {
        let next = next_ring(ring);
        for i in 0..profile_segments {
            let next_i = next_in_ring(i);
            add(vert(ring, i), around(ring, i));
            add(vert(ring, next_i), along(ring, next_i));
            add(vert(next, next_i), around(next, i));
            add(vert(next, i), along(ring, i));
        }
    }
    if fill_caps && c.has_caps() {
        for i in (0..profile_segments).rev() {
            add(vert(0, i), around(0, if i == 0 { profile_segments - 1 } else { i - 1 }));
        }
        for i in 0..profile_segments {
            add(vert(main_num - 1, i), around(main_num - 1, i));
        }
    }
}

/// `build_point_matrix`: the space of the profile at a point of the curve.
fn point_matrix(location: Float3, tangent: Float3, normal: Float3) -> [Float3; 4] {
    [normal, normalize(cross_v3(tangent, normal)), tangent, location]
}

/// `build_point_matrix_miter_scale`: wider across a corner, so that the pieces beside it keep their thickness.
fn point_matrix_miter([prev, location, next]: [Float3; 3], tangent: Float3, normal: Float3, limit: f32) -> [Float3; 4] {
    let matrix = point_matrix(location, tangent, normal);
    let (dir_in, length_in) = normalize_and_get_length(sub_v3(location, prev));
    let (dir_out, length_out) = normalize_and_get_length(sub_v3(next, location));
    if length_in < 1e-10 || length_out < 1e-10 {
        return matrix;
    }
    let cos_turn = dot(dir_in, dir_out);
    if cos_turn >= 1.0 || cos_turn == -1.0 {
        return matrix;
    }
    // A turn straight back can come out a hair beyond -1, and then this is no number: it stays one, as `std::min`
    // (unlike `f32::min`) hands it on.
    let scale = (2.0 / (1.0 + cos_turn)).sqrt();
    let scale = if limit < scale { limit } else { scale };
    let bisector = normalize(sub_v3(dir_out, dir_in));
    let widen = |axis: Float3| {
        let by = (scale - 1.0) * dot(axis, bisector);
        add_v3(axis, bisector.map(|x| by * x))
    };
    let [x, y, z, location] = matrix;
    [widen(x), widen(y), z, location]
}

/// `build_mesh_positions`.
fn fill_positions(
    c: &Combination,
    main: &MainCurves<'_>,
    profile_positions: &[Float3],
    miter_limit: Option<f32>,
    positions: &mut [Float3],
) {
    let of = |from: &[Float3], i: usize| from.get(c.main_points.start + i).copied().unwrap_or_default();
    let n = c.main_points.len();
    let profile = profile_positions.get(c.profile_points.clone()).unwrap_or(&[]);
    for (ring, dst) in positions.chunks_mut(profile.len().max(1)).enumerate() {
        let (tangent, normal) = (of(&main.tangents, ring), of(&main.normals, ring));
        let is_end = !c.main_cyclic && (ring == 0 || ring + 1 == n);
        let place = |i: usize| of(&main.positions, i);
        let [x, y, z, location] = match miter_limit {
            Some(limit) if !is_end => {
                let around = [if ring == 0 { n - 1 } else { ring - 1 }, ring, if ring + 1 == n { 0 } else { ring + 1 }];
                point_matrix_miter(around.map(place), tangent, normal, limit)
            }
            _ => point_matrix(place(ring), tangent, normal),
        };
        let scale = main.scales.as_ref().and_then(|s| s.get(c.main_points.start + ring)).copied();
        let scaled = |[x, y, z]: Float3| match scale {
            Some(s) => [x * s, y * s, z * s, 0.0],
            None => [x, y, z, 0.0],
        };
        let [lx, ly, lz] = location;
        let matrix = Float4x4([scaled(x), scaled(y), scaled(z), [lx, ly, lz, 1.0]]);
        for (dst, &p) in dst.iter_mut().zip(profile) {
            *dst = matrix.transform_point(p);
        }
    }
}

/// What the main curves give at their evaluated points.
struct MainCurves<'a> {
    positions: Cow<'a, [Float3]>,
    tangents: Vec<Float3>,
    normals: Vec<Float3>,
    scales: Option<Vec<f32>>,
}

/// The attributes every mesh may have, and what they have to be (`builtin_attributes` of meshes).
fn mesh_builtin(name: &str) -> Option<(AttrDomain, AttrType)> {
    Some(match name {
        "position" => (AttrDomain::Point, AttrType::Float3),
        "material_index" => (AttrDomain::Face, AttrType::Int32),
        ".edge_verts" => (AttrDomain::Edge, AttrType::Int32_2D),
        ".corner_vert" | ".corner_edge" => (AttrDomain::Corner, AttrType::Int32),
        "sharp_face" => (AttrDomain::Face, AttrType::Bool),
        "sharp_edge" => (AttrDomain::Edge, AttrType::Bool),
        _ => return None,
    })
}

/// The same of curves.
fn is_curves_builtin(name: &str) -> bool {
    const NAMES: [&str; 16] = [
        "position",
        "radius",
        "tilt",
        "handle_left",
        "handle_right",
        "handle_type_left",
        "handle_type_right",
        "nurbs_weight",
        "nurbs_order",
        "normal_mode",
        "custom_normal",
        "knots_mode",
        "curve_type",
        "resolution",
        "cyclic",
        "material_index",
    ];
    NAMES.contains(&name)
}

/// `should_add_attribute_to_mesh`.
fn should_add_attribute(name: &str) -> bool {
    let topology = ["position", ".edge_verts", ".corner_vert", ".corner_edge", "custom_normal"];
    !topology.contains(&name) && (!is_curves_builtin(name) || mesh_builtin(name).is_some())
}

/// Where the values of a curve's attribute are: for each combination the part of its curve in them.
struct Source<'a> {
    values: Cow<'a, AttrValues<'a>>,
    /// Per point, or per curve.
    per_point: bool,
    /// Of the curves that are swept, not of their profiles.
    is_main: bool,
}

/// The attributes of one side, put on the mesh.
fn copy_attributes(
    combinations: &[Combination],
    curves: &EvaluatedCurves<'_>,
    is_main: bool,
    skip: impl Fn(&str) -> bool,
    sizes: [usize; 3],
    mesh: &mut AttributeStorage<'static>,
) {
    for a in curves.curves().attributes.iter() {
        if skip(&a.name) || !should_add_attribute(&a.name) {
            continue;
        }
        let (existing, builtin) = (mesh.lookup(&a.name).map(|m| (m.domain, m.kind())), mesh_builtin(&a.name));
        // `get_attribute_domain_for_mesh`: on the points, but for those a mesh has elsewhere already.
        let domain = existing.filter(|_| builtin.is_some()).map_or(AttrDomain::Point, |(domain, _)| domain);
        if existing.or(builtin).is_some_and(|known| known != (domain, a.kind())) {
            continue;
        }
        let data = match &a.data {
            AttrData::Single(v) if existing.is_none() => AttrData::Single(v.clone().into_owned()),
            data => {
                let values = data.values();
                let per_point = a.domain == AttrDomain::Point;
                let is_single = matches!(data, AttrData::Single(_));
                let source = Source {
                    values: if per_point && !is_single {
                        Cow::Owned(curves.interpolate(values))
                    } else {
                        Cow::Borrowed(values)
                    },
                    per_point: per_point && !is_single,
                    is_main,
                };
                let of_first = is_single || !(per_point || a.domain == AttrDomain::Curve);
                AttrData::Array(spread(combinations, &source, of_first, domain, sizes))
            }
        };
        mesh.remove(&a.name);
        mesh.add(Attribute { name: a.name.clone(), domain, data });
    }
}

/// `copy_main_point_domain_attribute_to_mesh` and its fellows.
fn spread(
    combinations: &[Combination],
    source: &Source<'_>,
    of_first: bool,
    domain: AttrDomain,
    [verts_num, edges_num, faces_num]: [usize; 3],
) -> AttrValues<'static> {
    let size = match domain {
        AttrDomain::Edge => edges_num,
        AttrDomain::Face => faces_num,
        _ => verts_num,
    };
    let range = |c: &Combination| match domain {
        AttrDomain::Edge => c.edges.clone(),
        AttrDomain::Face => c.faces.clone(),
        _ => c.verts.clone(),
    };
    map_attr_values!(&*source.values, K, values => {
        let mut out = vec![<K as crate::attribute_math::Kind>::Value::default(); size];
        let parts = split(&mut out, combinations.iter().map(range));
        parallel_blocks(combinations.iter().zip(parts).collect(), |(c, dst)| {
            let of = |i: usize| values.get(i).copied().unwrap_or_default();
            if !source.per_point {
                dst.fill(of(if of_first { 0 } else if source.is_main { c.main } else { c.profile }));
                return;
            }
            let points = if source.is_main { c.main_points.start } else { c.profile_points.start };
            let (profile_num, main_segments, profile_segments) =
                (c.profile_points.len(), c.main_segments(), c.profile_segments());
            for (i, dst) in dst.iter_mut().enumerate() {
                let along_edges = profile_num * main_segments;
                // The point along the curve or around the profile that it is at, if any.
                let at = match (domain, source.is_main) {
                    (AttrDomain::Edge, true) => {
                        i.checked_sub(along_edges).and_then(|i| i.checked_div(profile_segments))
                    }
                    (AttrDomain::Edge, false) => i.checked_div(main_segments).filter(|_| i < along_edges),
                    (AttrDomain::Face, true) => i.checked_div(profile_segments).filter(|&r| r < main_segments),
                    (AttrDomain::Face, false) => {
                        i.checked_rem(profile_segments).filter(|_| i < main_segments * profile_segments)
                    }
                    (_, true) => i.checked_div(profile_num),
                    (_, false) => i.checked_rem(profile_num),
                };
                if let Some(at) = at {
                    *dst = of(points + at);
                }
            }
        });
        out
    })
}

/// `write_sharp_bezier_edges`: along the curve from points of the profile that aren't smooth. Gives nothing when no
/// profile has a handle that points at the next point.
fn sharp_bezier_edges(
    combinations: &[Combination],
    profile: &EvaluatedCurves<'_>,
    edges_num: usize,
) -> Option<Vec<u8>> {
    let curves = profile.curves();
    let is_bezier = |i: usize| curves.curve_type(i) == CurveType::Bezier;
    if !(0..curves.curves_num()).any(is_bezier) {
        return None;
    }
    let types = ["handle_type_left", "handle_type_right"].map(|name| curves.values(name, AttrDomain::Point, 0_i8));
    const VECTOR: i8 = 2;
    if !types.iter().any(|t| (0..curves.points_num()).any(|i| t.get(i) == VECTOR)) {
        return None;
    }
    let mut sharp = vec![0; edges_num];
    for c in combinations.iter().filter(|c| is_bezier(c.profile) && !c.main_points.is_empty()) {
        let segments = c.main_segments();
        for (point, &at) in curves.points_by_curve().group(c.profile).zip(profile.bezier_offsets(c.profile)) {
            // `point_is_sharp`: free ones count as well.
            let is_sharp = types.iter().any(|t| matches!(t.get(point), 0 | VECTOR));
            let start = c.edges.start + segments * usize::try_from(at).unwrap_or(0);
            if let Some(edges) = sharp.get_mut(start..start + segments).filter(|_| is_sharp) {
                edges.fill(1);
            }
        }
    }
    Some(sharp)
}

/// `curve_to_mesh_sweep`. `scales` are for the points of the main curves. `miter_limit_angle` is the sharpest corner
/// that is made wider to keep the thickness beside it. `None` when there is nothing.
#[must_use]
pub fn curve_to_mesh_sweep(
    main: &CurvesGeometry<'_>,
    profile: &CurvesGeometry<'_>,
    scales: Values<'_, f32>,
    fill_caps: bool,
    miter_limit_angle: Option<f32>,
) -> Option<MeshData> {
    let miter_limit =
        miter_limit_angle.map(|angle| if angle >= std::f32::consts::PI { f32::MAX } else { 1.0 / (angle / 2.0).cos() });
    let (main, profile) = (EvaluatedCurves::new(main), EvaluatedCurves::new(profile));
    let combinations = combinations(&main, &profile, fill_caps);
    let last = combinations.last()?;
    let [verts_num, edges_num, faces_num, corners_num] =
        [last.verts.end, last.edges.end, last.faces.end, last.corners.end];
    if verts_num == 0 {
        return None;
    }

    let mut mesh = MeshData {
        positions: vec![[0.0; 3]; verts_num],
        edges: vec![[0; 2]; edges_num],
        face_offsets: vec![0; faces_num],
        corner_verts: vec![0; corners_num],
        corner_edges: vec![0; corners_num],
        attributes: AttributeStorage::default(),
    };
    let edges = split(&mut mesh.edges, combinations.iter().map(|c| c.edges.clone()));
    let verts = split(&mut mesh.corner_verts, combinations.iter().map(|c| c.corners.clone()));
    let corner_edges = split(&mut mesh.corner_edges, combinations.iter().map(|c| c.corners.clone()));
    let faces = split(&mut mesh.face_offsets, combinations.iter().map(|c| c.faces.clone()));
    let parts = combinations.iter().zip(edges).zip(verts).zip(corner_edges).zip(faces);
    parallel_blocks(parts.collect(), |((((c, edges), verts), corner_edges), faces)| {
        if !c.main_points.is_empty() && !c.profile_points.is_empty() {
            fill_topology(c, fill_caps, edges, verts, corner_edges, faces);
        }
    });
    mesh.face_offsets.push(corners_num as i32);

    let positions = main.positions();
    let profile_positions = profile.positions();
    if *profile_positions == [[0.0; 3]] {
        mesh.positions = positions;
    } else {
        let tangents = main.tangents(&positions);
        let normals = main.normals(&tangents);
        let scales = match scales {
            Values::Single(1.0) => None,
            Values::Single(s) => Some(vec![s; positions.len()]),
            Values::Span(v) => Some(main.interpolate_kind::<Float>(v)),
        };
        let main_curves = MainCurves { positions: Cow::Owned(positions), tangents, normals, scales };
        let parts = split(&mut mesh.positions, combinations.iter().map(|c| c.verts.clone()));
        parallel_blocks(combinations.iter().zip(parts).collect(), |(c, dst)| {
            fill_positions(c, &main_curves, &profile_positions, miter_limit, dst);
        });
    }

    let mut sharp_edges = sharp_bezier_edges(&combinations, &profile, edges_num);
    if fill_caps {
        let mut sharp_faces = vec![0; faces_num];
        let sharp_edges = sharp_edges.get_or_insert_with(|| vec![0; edges_num]);
        let mut fill = |edges: Range<usize>| {
            if let Some(edges) = sharp_edges.get_mut(edges) {
                edges.fill(1);
            }
        };
        for c in &combinations {
            if c.has_caps()
                && let Some([.., a, b]) = sharp_faces.get_mut(c.faces.clone())
            {
                (*a, *b) = (1, 1);
            }
            if !c.main_cyclic && c.profile_cyclic && !c.main_points.is_empty() {
                // The rings at both ends.
                let first = c.edges.start + c.profile_points.len() * c.main_segments();
                let segments = c.profile_segments();
                let last = first + segments * (c.main_points.len() - 1);
                fill(first..first + segments);
                fill(last..last + segments);
            }
        }
        add_flags(&mut mesh.attributes, "sharp_face", AttrDomain::Face, sharp_faces);
    }
    if let Some(sharp_edges) = sharp_edges {
        add_flags(&mut mesh.attributes, "sharp_edge", AttrDomain::Edge, sharp_edges);
    }

    let sizes = [verts_num, edges_num, faces_num];
    copy_attributes(&combinations, &main, true, |_| false, sizes, &mut mesh.attributes);
    let of_main = |name: &str| main.curves().attributes.lookup(name).is_some();
    copy_attributes(&combinations, &profile, false, of_main, sizes, &mut mesh.attributes);
    Some(mesh)
}

fn add_flags(attributes: &mut AttributeStorage<'static>, name: &str, domain: AttrDomain, values: Vec<u8>) {
    let data = AttrData::Array(AttrValues::Bool(Cow::Owned(values)));
    attributes.add(Attribute { name: name.into(), domain, data });
}

/// `curve_to_wire_mesh`: the curves as edges.
#[must_use]
pub fn curve_to_wire_mesh(curves: &CurvesGeometry<'_>) -> Option<MeshData> {
    let mut vert = CurvesGeometry { curve_offsets: vec![0, 1].into(), ..CurvesGeometry::default() };
    vert.set("position", AttrDomain::Point, vec![[0.0_f32; 3]]);
    vert.set("curve_type", AttrDomain::Curve, vec![CurveType::Poly as i8]);
    curve_to_mesh_sweep(curves, &vert, Values::Single(1.0), false, None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Mesh;

    fn poly(points: &[Float3], cyclic: bool) -> CurvesGeometry<'static> {
        let mut c = CurvesGeometry { curve_offsets: vec![0, points.len() as i32].into(), ..Default::default() };
        c.set("position", AttrDomain::Point, points.to_vec());
        c.set("curve_type", AttrDomain::Curve, vec![CurveType::Poly as i8]);
        c.set("cyclic", AttrDomain::Curve, vec![u8::from(cyclic)]);
        c
    }

    #[test]
    fn a_square_along_a_line_is_a_box() {
        let line = poly(&[[0.0; 3], [0.0, 0.0, 1.0], [0.0, 0.0, 2.0]], false);
        let square = poly(&[[1.0, 1.0, 0.0], [-1.0, 1.0, 0.0], [-1.0, -1.0, 0.0], [1.0, -1.0, 0.0]], true);
        let mesh = curve_to_mesh_sweep(&line, &square, Values::Single(1.0), true, None).unwrap();
        assert_eq!((mesh.positions.len(), mesh.edges.len(), mesh.face_offsets.len() - 1), (12, 20, 10));
        // Every corner's edge joins its vertex and the next one's.
        for f in mesh.face_offsets.windows(2) {
            let corners = f[0] as usize..f[1] as usize;
            let verts = &mesh.corner_verts[corners.clone()];
            for (i, c) in corners.enumerate() {
                let (mut edge, mut ends) =
                    (mesh.edges[mesh.corner_edges[c] as usize], [verts[i], verts[(i + 1) % verts.len()]]);
                edge.sort_unstable();
                ends.sort_unstable();
                assert_eq!(edge, ends);
            }
        }
        let (mesh, attributes) = mesh.into_mesh("box".into());
        assert_eq!(mesh.sharp_faces.map(|f| f.iter().filter(|&&s| s).count()), Some(2));
        assert_eq!(attributes.lookup("sharp_edge").map(|a| a.domain), Some(AttrDomain::Edge));
        assert!(crate::mesh_validate::is_valid(&Mesh { sharp_faces: None, ..mesh }));
    }

    #[test]
    fn lines_become_edges() {
        let mesh = curve_to_wire_mesh(&poly(&[[0.0; 3], [1.0; 3], [2.0; 3]], true)).unwrap();
        assert_eq!(mesh.edges, [[0, 1], [1, 2], [2, 0]]);
        // Two points have one edge, even when the curve is closed.
        let mesh = curve_to_wire_mesh(&poly(&[[0.0; 3], [1.0; 3]], true)).unwrap();
        assert_eq!(mesh.edges, [[0, 1]]);
        assert!(curve_to_wire_mesh(&CurvesGeometry::default()).is_none());
    }
}
