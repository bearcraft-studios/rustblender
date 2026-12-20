// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/mesh_evaluate.cc and, for `face_normal_calc`,
// mesh_normals.cc (v5.3.1). Not ported yet: flipping multires displacements.

//! Measures of a mesh: areas, centres, volume, the angles of faces; and passing what is hidden or
//! selected on from one kind of element to the others.

use crate::Mesh;
use crate::attribute_storage::{AttrData, AttrDomain, AttrType, AttrValues, Attribute, AttributeStorage};
use crate::mesh_attributes::{adapt_domain, domain_size};
use blenlib::Float3;
use blenlib::math_geom::{
    area_poly_v3, area_tri_signed_v3, area_tri_v3, normal_poly_newell, normal_quad_v3, transform_point_by_tri_v3,
    volume_tetrahedron_signed_v3,
};
use blenlib::math_vector::{
    add_v3, angle_normalized_v3v3, cross_v3, dot_v3, is_finite, madd_v3_fl, mid_v3_v3v3v3v3, mul_v3_fl, normalize_v3,
    sub_v3,
};
use blenlib::math_vector_types::normal_tri;
use blenlib::threading::parallel_map;

/// The corners of face `f`.
fn face_verts<'a>(mesh: &'a Mesh<'_>, f: usize) -> &'a [i32] {
    mesh.corner_verts.get(mesh.face(f)).unwrap_or(&[])
}

/// The places of a face's corners.
fn face_coords(mesh: &Mesh<'_>, f: usize) -> Vec<Float3> {
    face_verts(mesh, f).iter().map(|&v| mesh.position(v)).collect()
}

fn mid_tri([x1, y1, z1]: Float3, [x2, y2, z2]: Float3, [x3, y3, z3]: Float3) -> Float3 {
    [(x1 + x2 + x3) / 3.0, (y1 + y2 + y3) / 3.0, (z1 + z2 + z3) / 3.0]
}

/// `face_center_calc`: the mean of the corners.
#[must_use]
pub fn face_center_calc(coords: &[Float3]) -> Float3 {
    match *coords {
        [a, b, c] => mid_tri(a, b, c),
        [a, b, c, d] => mid_v3_v3v3v3v3(a, b, c, d),
        _ => {
            let w = 1.0 / coords.len() as f32;
            coords.iter().fold([0.0; 3], |sum, &co| add_v3(sum, mul_v3_fl(co, w)))
        }
    }
}

/// `face_area_calc`.
#[must_use]
pub fn face_area_calc(coords: &[Float3]) -> f32 {
    match *coords {
        [a, b, c] => area_tri_v3(a, b, c),
        _ => area_poly_v3(coords),
    }
}

/// `face_normal_calc`.
#[must_use]
pub fn face_normal_calc(coords: &[Float3]) -> Float3 {
    let normal = match *coords {
        [a, b, c, d] => normal_quad_v3(a, b, c, d),
        [a, b, c] => normal_tri(a, b, c),
        _ => normal_poly_newell(coords.iter().copied(), coords.last().copied().unwrap_or_default()),
    };
    if normal == [0.0; 3] { [0.0, 0.0, 1.0] } else { normal }
}

/// `face_angles_calc`: the angle at each corner.
#[must_use]
pub fn face_angles_calc(coords: &[Float3]) -> Vec<f32> {
    let [.., before_last, last] = *coords else { return vec![0.0; coords.len()] };
    let direction = |from: Float3, to: Float3| normalize_v3(sub_v3(from, to)).0;
    let mut prev = direction(before_last, last);
    let mut this = last;
    // The last corner's comes first.
    let mut angles: Vec<f32> = coords
        .iter()
        .map(|&co| {
            let next = direction(this, co);
            let angle = angle_normalized_v3v3(prev, next);
            (prev, this) = (next, co);
            angle
        })
        .collect();
    angles.rotate_left(1);
    angles
}

impl Mesh<'_> {
    /// The centre of a face (`MeshPolygon.center` in Python).
    #[must_use]
    pub fn face_center(&self, f: usize) -> Float3 {
        face_center_calc(&face_coords(self, f))
    }

    /// The area of a face (`MeshPolygon.area`).
    #[must_use]
    pub fn face_area(&self, f: usize) -> f32 {
        face_area_calc(&face_coords(self, f))
    }

    /// `BKE_mesh_calc_area`.
    #[must_use]
    pub fn calc_area(&self) -> f32 {
        (0..self.faces_num()).map(|f| self.face_area(f)).fold(0.0, |sum, a| sum + a)
    }

    /// `BKE_mesh_center_median`: the mean of the vertices; `None` without any.
    #[must_use]
    pub fn center_median(&self) -> Option<Float3> {
        // `array_utils::compute_sum`: in parts of 1024, whatever the number of threads.
        const CHUNK: usize = 1024;
        let sums = parallel_map(self.positions.len().div_ceil(CHUNK), 1, |i| {
            let chunk = self.positions.iter().skip(i * CHUNK).take(CHUNK);
            chunk.fold([0.0; 3], |sum, &co| add_v3(sum, co))
        });
        let sum = sums.into_iter().fold([0.0; 3], add_v3);
        (!self.positions.is_empty()).then(|| mul_v3_fl(sum, 1.0 / self.positions.len() as f32))
    }

    /// `BKE_mesh_center_median_from_faces`: the mean of the corners, so vertices in more faces count
    /// more; `None` without faces.
    #[must_use]
    pub fn center_median_from_faces(&self) -> Option<Float3> {
        let mut tot = 0;
        let mut sum = [0.0; 3];
        for f in 0..self.faces_num() {
            let verts = face_verts(self, f);
            sum = verts.iter().fold(sum, |sum, &v| add_v3(sum, self.position(v)));
            tot += verts.len();
        }
        (self.faces_num() != 0).then(|| mul_v3_fl(sum, 1.0 / tot as f32))
    }

    /// `BKE_mesh_center_of_surface`: where it would balance as a sheet; `None` without faces.
    #[must_use]
    pub fn center_of_surface(&self) -> Option<Float3> {
        let (mut sum, mut total_area) = ([0.0; 3], 0.0);
        for f in 0..self.faces_num() {
            let (center, area) = face_area_centroid_calc(&face_coords(self, f));
            sum = madd_v3_fl(sum, center, area);
            total_area += area;
        }
        let center = if self.faces_num() == 0 { sum } else { mul_v3_fl(sum, 1.0 / total_area) };
        if !is_finite(center) {
            return self.center_median();
        }
        (self.faces_num() != 0).then_some(center)
    }

    /// `BKE_mesh_center_of_volume`: where it would balance as a solid; `None` without faces.
    #[must_use]
    pub fn center_of_volume(&self) -> Option<Float3> {
        let reference = self.center_median_from_faces();
        let origin = reference.unwrap_or_default();
        let (mut center, mut total_volume) = ([0.0; 3], 0.0);
        for f in 0..self.faces_num() {
            // `mesh_calc_face_volume_centroid_with_reference_center`.
            let mut coords = face_verts(self, f).iter().map(|&v| sub_v3(self.position(v), origin));
            let (Some(pivot), Some(mut step1)) = (coords.next(), coords.next()) else { continue };
            let (mut face_center, mut face_volume) = ([0.0; 3], 0.0);
            for step2 in coords {
                // `volume_tri_tetrahedron_signed_v3_6x`.
                let volume = dot_v3(cross_v3(pivot, step1), step2);
                face_volume += volume;
                let sum = add_v3(add_v3(pivot, step1), step2);
                face_center = add_v3(face_center, mul_v3_fl(sum, volume));
                step1 = step2;
            }
            center = add_v3(center, face_center);
            total_volume += face_volume;
        }
        if total_volume != 0.0 {
            center = mul_v3_fl(center, 0.25 / total_volume);
        }
        if !is_finite(center) {
            return reference;
        }
        (self.faces_num() != 0).then(|| add_v3(center, origin))
    }

    /// `BKE_mesh_calc_volume`: how much it holds and the centre of that, from its triangles
    /// ([`crate::mesh_tessellate::corner_tris`]). It must be closed for the numbers to mean
    /// anything.
    #[must_use]
    pub fn calc_volume(&self, corner_tris: &[[u32; 3]]) -> (f32, Float3) {
        let co = |c: u32| self.corner_verts.get(c as usize).map_or([0.0; 3], |&v| self.position(v));
        let add = |sum: Float3, tri: [Float3; 3], by: f32| tri.iter().fold(sum, |sum, &co| madd_v3_fl(sum, co, by));
        // `mesh_calc_center_centroid_ex`.
        let (mut centroid, mut weight) = ([0.0; 3], 0.0);
        for tri in corner_tris {
            let tri = tri.map(co);
            let [a, b, c] = tri;
            let area = area_tri_v3(a, b, c);
            centroid = add(centroid, tri, area);
            weight += area;
        }
        if weight == 0.0 {
            return (0.0, [0.0; 3]);
        }
        let centroid = mul_v3_fl(centroid, 1.0 / (3.0 * weight));
        let (mut volume, mut center) = (0.0, [0.0; 3]);
        for tri in corner_tris {
            let tri = tri.map(co);
            let [a, b, c] = tri;
            let part = volume_tetrahedron_signed_v3(centroid, a, b, c);
            volume += part;
            center = add(center, tri, part);
        }
        if volume != 0.0 {
            center = mul_v3_fl(center, (1.0 / 3.0) / volume);
        }
        (volume.abs(), center)
    }
}

/// `face_area_centroid_calc`: the centre of a face as a sheet, and its area.
fn face_area_centroid_calc(coords: &[Float3]) -> (Float3, f32) {
    let &[v1, mut v2, ref rest @ ..] = coords else { return ([0.0; 3], 0.0) };
    let normal = face_normal_calc(coords);
    let (mut center, mut total_area) = ([0.0; 3], 0.0);
    for &v3 in rest {
        let area = area_tri_signed_v3(v1, v2, v3, normal);
        total_area += area;
        center = madd_v3_fl(center, mid_tri(v1, v2, v3), area);
        v2 = v3;
    }
    (mul_v3_fl(center, 1.0 / total_area), total_area)
}

/// `BKE_mesh_calc_relative_deform`: moves `org` by what took `src` to `dst`, in the space of each
/// vertex's neighbours, so that a deformation can go on top of another shape.
#[must_use]
pub fn calc_relative_deform(mesh: &Mesh<'_>, src: &[Float3], dst: &[Float3], org: &[Float3]) -> Vec<Float3> {
    let at = |cos: &[Float3], v: i32| usize::try_from(v).ok().and_then(|v| cos.get(v)).copied().unwrap_or_default();
    let mut sums = vec![([0.0; 3], 0); mesh.verts_num()];
    for f in 0..mesh.faces_num() {
        let verts = face_verts(mesh, f);
        let before = verts.last().into_iter().chain(verts);
        let after = verts.iter().skip(1).chain(verts.first());
        for ((&prev, &curr), &next) in before.zip(verts).zip(after) {
            let tri = |cos: &[Float3]| [prev, curr, next].map(|v| at(cos, v));
            let co = transform_point_by_tri_v3(at(dst, curr), tri(org), tri(src));
            if let Some((sum, count)) = usize::try_from(curr).ok().and_then(|v| sums.get_mut(v)) {
                *sum = add_v3(*sum, co);
                *count += 1;
            }
        }
    }
    let of = |(v, (sum, count)): (i32, (Float3, i32))| {
        if count == 0 { at(org, v) } else { mul_v3_fl(sum, 1.0 / count as f32) }
    };
    (0..).zip(sums).map(of).collect()
}

/// Whether each element is set, or `None` when the attribute isn't there, isn't boolean or is the same
/// `false` everywhere.
fn set_anywhere(mesh: &Mesh<'_>, attributes: &AttributeStorage<'_>, name: &str, domain: AttrDomain) -> Option<Vec<u8>> {
    let attribute = attributes.lookup(name)?;
    let values = attribute.data.values();
    if matches!(attribute.data, AttrData::Single(_)) && matches!(values, AttrValues::Bool(v) if v.first() != Some(&1)) {
        return None;
    }
    match adapt_domain(mesh, &all_values(mesh, attribute)?, attribute.domain, domain)? {
        AttrValues::Bool(v) => Some(v.into_owned()),
        _ => None,
    }
}

/// An attribute's value for every element, also when one stands for all.
fn all_values(mesh: &Mesh<'_>, attribute: &Attribute<'_>) -> Option<AttrValues<'static>> {
    match &attribute.data {
        AttrData::Array(v) => Some(v.clone().into_owned()),
        AttrData::Single(AttrValues::Bool(v)) => {
            Some(AttrValues::Bool(vec![*v.first()?; domain_size(mesh, attribute.domain)].into()))
        }
        AttrData::Single(_) => None,
    }
}

/// The attribute as booleans, `false` where there is none.
fn booleans(mesh: &Mesh<'_>, attributes: &AttributeStorage<'_>, name: &str, domain: AttrDomain) -> Vec<u8> {
    set_anywhere(mesh, attributes, name, domain).unwrap_or_else(|| vec![0; domain_size(mesh, domain)])
}

/// Gives an attribute these booleans; one of another kind goes.
fn store(attributes: &mut AttributeStorage<'_>, name: &str, domain: AttrDomain, values: Vec<u8>) {
    let data = AttrData::Array(AttrValues::Bool(values.into()));
    match attributes.lookup_mut(name) {
        Some(a) if a.domain == domain && a.kind() == AttrType::Bool => a.data = data,
        _ => {
            attributes.remove(name);
            attributes.add(Attribute { name: name.into(), domain, data });
        }
    }
}

/// `mesh_hide_vert_flush`: hides the edges and faces of hidden vertices, and shows the others.
pub fn hide_vert_flush(mesh: &Mesh<'_>, attributes: &mut AttributeStorage<'_>) {
    let Some(hide_vert) = set_anywhere(mesh, attributes, ".hide_vert", AttrDomain::Point) else {
        attributes.remove(".hide_edge");
        attributes.remove(".hide_poly");
        return;
    };
    let hidden = |v: &i32| usize::try_from(*v).ok().and_then(|v| hide_vert.get(v)).is_some_and(|&h| h != 0);
    let edges = parallel_map(mesh.edges.len(), 4096, |e| {
        u8::from(mesh.edges.get(e).is_some_and(|verts| verts.iter().any(hidden)))
    });
    let faces = parallel_map(mesh.faces_num(), 4096, |f| u8::from(face_verts(mesh, f).iter().any(hidden)));
    store(attributes, ".hide_edge", AttrDomain::Edge, edges);
    store(attributes, ".hide_poly", AttrDomain::Face, faces);
}

/// `mesh_hide_face_flush`: hides what is only in hidden faces, and shows what is in others.
pub fn hide_face_flush(mesh: &Mesh<'_>, attributes: &mut AttributeStorage<'_>) {
    let Some(hide_poly) = set_anywhere(mesh, attributes, ".hide_poly", AttrDomain::Face) else {
        attributes.remove(".hide_vert");
        attributes.remove(".hide_edge");
        return;
    };
    // Loose vertices and edges stay as they are.
    let mut verts = booleans(mesh, attributes, ".hide_vert", AttrDomain::Point);
    let mut edges = booleans(mesh, attributes, ".hide_edge", AttrDomain::Edge);
    for pass in [1, 0] {
        for f in (0..mesh.faces_num()).filter(|&f| hide_poly.get(f) == Some(&pass)) {
            for (corners, out) in [(&mesh.corner_verts, &mut verts), (&mesh.corner_edges, &mut edges)] {
                for &i in corners.get(mesh.face(f)).unwrap_or(&[]) {
                    if let Some(hide) = usize::try_from(i).ok().and_then(|i| out.get_mut(i)) {
                        *hide = pass;
                    }
                }
            }
        }
    }
    store(attributes, ".hide_vert", AttrDomain::Point, verts);
    store(attributes, ".hide_edge", AttrDomain::Edge, edges);
}

/// Selects the elements of two domains after those of a third; hidden ones keep their state.
fn select_flush(
    mesh: &Mesh<'_>,
    attributes: &mut AttributeStorage<'_>,
    (from, from_domain): (&str, AttrDomain),
    to: [(&str, AttrDomain, Option<&str>); 2],
) {
    if set_anywhere(mesh, attributes, from, from_domain).is_none() {
        for (name, ..) in to {
            attributes.remove(name);
        }
        return;
    }
    for (name, domain, hide) in to {
        let mut selected = booleans(mesh, attributes, from, domain);
        if let Some(hidden) = hide.and_then(|hide| set_anywhere(mesh, attributes, hide, domain)) {
            // (The original leaves hidden ones of an attribute it just made as they come; here that is unselected.)
            let before = booleans(mesh, attributes, name, domain);
            for ((s, b), h) in selected.iter_mut().zip(before).zip(hidden) {
                *s = if h != 0 { b } else { *s };
            }
        }
        store(attributes, name, domain, selected);
    }
}

/// `mesh_select_face_flush`: selects the vertices and edges of selected faces, and no others.
pub fn select_face_flush(mesh: &Mesh<'_>, attributes: &mut AttributeStorage<'_>) {
    use AttrDomain::{Edge, Face, Point};
    let to = [(".select_vert", Point, None), (".select_edge", Edge, None)];
    select_flush(mesh, attributes, (".select_poly", Face), to);
}

/// `mesh_select_vert_flush`: selects the edges and faces that have all their vertices selected.
pub fn select_vert_flush(mesh: &Mesh<'_>, attributes: &mut AttributeStorage<'_>) {
    use AttrDomain::{Edge, Face, Point};
    let to = [(".select_edge", Edge, Some(".hide_edge")), (".select_poly", Face, Some(".hide_poly"))];
    select_flush(mesh, attributes, (".select_vert", Point), to);
}

/// `mesh_select_edge_flush`: selects the vertices of selected edges, and the faces that have all their
/// edges selected.
pub fn select_edge_flush(mesh: &Mesh<'_>, attributes: &mut AttributeStorage<'_>) {
    use AttrDomain::{Edge, Face, Point};
    let to = [(".select_vert", Point, Some(".hide_vert")), (".select_poly", Face, Some(".hide_poly"))];
    select_flush(mesh, attributes, (".select_edge", Edge), to);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::mesh_of;
    use crate::mesh_calc_edges::calc_edges;
    use crate::mesh_tessellate::corner_tris;
    use blenlib::offset_indices::OffsetIndices;

    fn with_edges(mut m: Mesh<'static>) -> Mesh<'static> {
        let e = calc_edges(OffsetIndices::new(&m.face_offsets), &m.corner_verts, &[], true);
        (m.edges, m.corner_edges) = (e.edges.into(), e.corner_edges.into());
        m
    }

    /// A box of 2 x 3 x 4 with a corner at `at`.
    fn cuboid([x, y, z]: Float3) -> Mesh<'static> {
        let p = (0..8).map(|i| [x + (i & 1) as f32 * 2.0, y + (i >> 1 & 1) as f32 * 3.0, z + (i >> 2) as f32 * 4.0]);
        let faces =
            [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].map(|f| f.to_vec());
        with_edges(mesh_of(p.collect(), &faces))
    }

    #[test]
    fn a_box_is_measured() {
        let m = cuboid([1.0, 1.0, 1.0]);
        let near = |a: Float3| a.iter().zip([2.0, 2.5, 3.0]).all(|(a, b)| (a - b).abs() < 1e-5);
        assert!((m.calc_area() - 52.0).abs() < 1e-5);
        assert_eq!((m.face_area(0), m.face_center(0)), (6.0, [2.0, 2.5, 1.0]));
        for center in [m.center_median(), m.center_median_from_faces(), m.center_of_surface(), m.center_of_volume()] {
            assert!(near(center.unwrap()), "{center:?}");
        }
        let (volume, center) = m.calc_volume(&corner_tris(&m, &crate::mesh_normals::face_normals(&m)));
        assert!((volume - 24.0).abs() < 1e-4 && near(center), "{volume} {center:?}");
        let angles = face_angles_calc(&face_coords(&m, 0));
        assert!(angles.iter().all(|a| (a - std::f32::consts::FRAC_PI_2).abs() < 1e-6));
        let none = mesh_of(Vec::new(), &[]);
        assert_eq!((none.center_median(), none.center_of_surface(), none.center_of_volume()), (None, None, None));
        assert_eq!((none.calc_area(), none.calc_volume(&[])), (0.0, (0.0, [0.0; 3])));
    }

    /// On a shape twice as big the deformation is too.
    #[test]
    fn a_deformation_goes_on_top() {
        let m = cuboid([0.0; 3]);
        let moved: Vec<Float3> = m.positions.iter().map(|&p| add_v3(p, [0.0, 0.5, 1.0])).collect();
        let big: Vec<Float3> = m.positions.iter().map(|&p| add_v3(mul_v3_fl(p, 2.0), [5.0, 0.0, 0.0])).collect();
        let new = calc_relative_deform(&m, &m.positions, &moved, &big);
        for (a, b) in new.iter().zip(&big) {
            let off = sub_v3(*a, add_v3(*b, [0.0, 1.0, 2.0]));
            assert!(off.iter().all(|d| d.abs() < 1e-4), "{a:?} {b:?}");
        }
    }

    #[test]
    fn hidden_and_selected_parts_follow() {
        // Two quads side by side.
        let p = (0..6).map(|i| [(i % 3) as f32, (i / 3) as f32, 0.0]).collect();
        let m = with_edges(mesh_of(p, &[vec![0, 1, 4, 3], vec![1, 2, 5, 4]]));
        let mut a = AttributeStorage::default();
        let set = |a: &AttributeStorage<'_>, name: &str| match a.lookup(name).map(|a| a.data.values()) {
            Some(AttrValues::Bool(v)) => v.iter().filter(|&&v| v != 0).count(),
            _ => usize::MAX,
        };
        store(&mut a, ".select_poly", AttrDomain::Face, vec![1, 0]);
        select_face_flush(&m, &mut a);
        assert_eq!((set(&a, ".select_vert"), set(&a, ".select_edge")), (4, 4));
        store(&mut a, ".select_vert", AttrDomain::Point, vec![1; 6]);
        select_vert_flush(&m, &mut a);
        assert_eq!((set(&a, ".select_edge"), set(&a, ".select_poly")), (7, 2));
        store(&mut a, ".hide_poly", AttrDomain::Face, vec![0, 1]);
        hide_face_flush(&m, &mut a);
        assert_eq!((set(&a, ".hide_vert"), set(&a, ".hide_edge")), (2, 3));
        select_vert_flush(&m, &mut a);
        assert_eq!(set(&a, ".select_poly"), 2, "hidden ones keep their state");
        hide_vert_flush(&m, &mut a);
        assert_eq!((set(&a, ".hide_edge"), set(&a, ".hide_poly")), (3, 1));
        store(&mut a, ".select_edge", AttrDomain::Edge, vec![1, 0, 0, 0, 0, 0, 0]);
        select_edge_flush(&m, &mut a);
        assert_eq!((set(&a, ".select_vert") >= 2, set(&a, ".select_poly")), (true, 1));
        // None there: what follows from it goes.
        let mut none = AttributeStorage::default();
        store(&mut none, ".hide_edge", AttrDomain::Edge, vec![1; 7]);
        hide_vert_flush(&m, &mut none);
        assert!(none.is_empty());
    }
}
