// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The base library against Blender 5.3.1's answers (`tests/data/v503_math.json` and
//! `v503_trees.json`, made by `tools/blenlib_reference.py`). Every function has the number of
//! answers that may differ in their bits; that number only goes down. With `--nocapture` the table
//! of all functions is printed.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenlib::boxpack_2d::{BoxPack, box_pack_2d};
use blenlib::kdopbvh::{BVHTree, BVHTreeNearest, BVHTreeRayHit};
use blenlib::kdtree::KDTree;
use blenlib::math_base::ulp_diff_ff;
use blenlib::math_geom as geom;
use blenlib::math_matrix::determinant_m3;
use blenlib::math_rotation as rot;
use blenlib::math_vector as vec;
use blenlib::offset_indices::OffsetIndices;
use blenlib::scanfill::{SCANFILL_CALC_HOLES, SCANFILL_CALC_POLYS, SCANFILL_CALC_REMOVE_DOUBLES, ScanFillContext};
use blenlib::{Float3, Float3x3, Float4x4, convexhull_2d, hash, math_color, noise, rand};
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};

fn data(name: &str) -> Value {
    let path = format!("{}/../../tests/data/{name}", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn floats(v: &Value) -> Vec<f32> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().map_or(f32::NAN, |x| x as f32)).collect()
}

/// Reads numbers one after another.
struct In<'a>(&'a [f32]);

impl In<'_> {
    fn f(&mut self) -> f32 {
        let (&x, rest) = self.0.split_first().unwrap();
        self.0 = rest;
        x
    }
    fn i(&mut self) -> i32 {
        self.f() as i32
    }
    fn n<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| self.f())
    }
    fn rest(&mut self) -> Vec<[f32; 2]> {
        std::mem::take(&mut self.0).as_chunks().0.to_vec()
    }
    fn v(&mut self) -> Float3 {
        self.n()
    }
    fn tri(&mut self) -> [Float3; 3] {
        std::array::from_fn(|_| self.n())
    }
    fn tri2(&mut self) -> [[f32; 2]; 3] {
        std::array::from_fn(|_| self.n())
    }
    fn m3(&mut self) -> Float3x3 {
        Float3x3(std::array::from_fn(|_| self.n()))
    }
    fn m4(&mut self) -> Float4x4 {
        Float4x4(std::array::from_fn(|_| self.n()))
    }
}

/// Our answer to one question; `None` for a function the test doesn't know.
fn answer(name: &str, i: &mut In<'_>) -> Option<Vec<f32>> {
    let m4 = |m: Float4x4| m.0.concat();
    let m3 = |m: Float3x3| m.0.concat();
    let point = |(p, f): (Float3, f32)| [&p[..], &[f]].concat();
    Some(match name {
        "normalize_vn" => {
            let mut v = i.v();
            vec::normalize_vn(&mut v);
            v.to_vec()
        }
        "dot_vn_vn" => vec![vec::dot_vn_vn(&i.v(), &i.v()) as f32],
        "cross_v3_v3v3" => vec::cross_v3(i.v(), i.v()).to_vec(),
        "convexhull_2d" => convexhull_2d::convexhull_2d(&i.rest()).iter().map(|&i| i as f32).collect(),
        "convexhull_aabb_fit_points_2d" => vec![convexhull_2d::convexhull_aabb_fit_points_2d(&i.rest())],
        "scanfill" => {
            let (tilted, outlines) = (i.f() != 0.0, i.i());
            let sizes: Vec<i32> = (0..outlines).map(|_| i.i()).collect();
            let mut c = ScanFillContext::new();
            for size in sizes {
                c.poly_nr = c.poly_nr.wrapping_add(1);
                let verts: Vec<usize> = (0..size)
                    .map(|_| {
                        let [x, y] = i.n();
                        c.vert_add([x, y, if tilted { i.f() } else { 0.0 }])
                    })
                    .collect();
                for (k, &v) in verts.iter().enumerate() {
                    c.edge_add(v, verts[(k + 1) % verts.len()]);
                }
            }
            let flag = SCANFILL_CALC_REMOVE_DOUBLES | SCANFILL_CALC_POLYS | SCANFILL_CALC_HOLES;
            c.calc_ex(flag, (!tilted).then_some([0.0, 0.0, -1.0]));
            // The caller numbers the vertices in the order they have after the filling.
            let number = |v: usize| c.vert_order().iter().position(|&o| o == v).unwrap() as f32;
            c.faces.iter().flatten().map(|&v| number(v)).collect()
        }
        "box_pack_2d" => {
            let size = |(index, [w, h]): (usize, [f32; 2])| BoxPack { w, h, index, ..Default::default() };
            let mut boxes: Vec<BoxPack> = i.rest().into_iter().enumerate().map(size).collect();
            let total = box_pack_2d(&mut boxes, true);
            boxes.sort_by_key(|b| b.index);
            total.into_iter().chain(boxes.iter().flat_map(|b| [b.x, b.y])).collect()
        }
        "noise_texture" => {
            let kinds = [
                noise::PerlinType::Multifractal,
                noise::PerlinType::Fbm,
                noise::PerlinType::HybridMultifractal,
                noise::PerlinType::RidgedMultifractal,
                noise::PerlinType::HeteroTerrain,
            ];
            let (dimensions, kind, normalize) = (i.i(), kinds[i.i() as usize], i.f() != 0.0);
            let [scale, detail, roughness, lacunarity, offset, gain, distortion] = i.n();
            let p = noise::PerlinParams { detail, roughness, lacunarity, offset, gain, distortion, kind, normalize };
            let color = match dimensions {
                1 => noise::perlin_float3_fractal_distorted(i.n::<1>().map(|x| x * scale), &p),
                2 => noise::perlin_float3_fractal_distorted(i.n::<2>().map(|x| x * scale), &p),
                3 => noise::perlin_float3_fractal_distorted(i.n::<3>().map(|x| x * scale), &p),
                _ => noise::perlin_float3_fractal_distorted(i.n::<4>().map(|x| x * scale), &p),
            };
            color.to_vec()
        }
        "white_noise" => match i.i() {
            1 => noise::hash_float_to_float3(i.n::<1>()).to_vec(),
            2 => noise::hash_float_to_float3(i.n::<2>()).to_vec(),
            3 => noise::hash_float_to_float3(i.n::<3>()).to_vec(),
            _ => noise::hash_float_to_float3(i.n::<4>()).to_vec(),
        },
        name if name.starts_with("voronoi_") => match i.i() {
            1 => voronoi::<1>(i),
            2 => voronoi::<2>(i),
            3 => voronoi::<3>(i),
            _ => voronoi::<4>(i),
        },
        "gabor_2d" => {
            let [scale, frequency, anisotropy, orientation] = i.n();
            let g = noise::gabor_2d(i.n(), scale, frequency, anisotropy, orientation);
            vec![g.value, g.phase, g.intensity]
        }
        "gabor_3d" => {
            let [scale, frequency, anisotropy] = i.n();
            let orientation = i.n();
            let g = noise::gabor_3d(i.n(), scale, frequency, anisotropy, orientation);
            vec![g.value, g.phase, g.intensity]
        }
        // `Vector.lerp` goes from the other end.
        "interp_vn" => {
            let (a, b, t) = (i.v(), i.v(), i.f());
            vec::interp_v3(b, a, 1.0 - t).to_vec()
        }
        "ortho_v3_v3" => vec::ortho_v3(i.v()).to_vec(),
        "ortho_v2_v2" => vec::ortho_v2(i.n()).to_vec(),
        "angle_signed_v2v2" => vec![vec::angle_signed_v2v2(i.n(), i.n())],
        "rotation_between_vecs_to_quat" => {
            rot::rotation_between_vecs_to_quat(vec::normalize_v3(i.v()).0, vec::normalize_v3(i.v()).0).to_vec()
        }
        "reflect_v3_v3v3" => vec::reflect_v3(i.v(), vec::normalize_v3(i.v()).0).to_vec(),
        "vec_to_quat" => {
            let v = vec::negate_v3(i.v());
            rot::vec_to_quat(v, i.i() as i16, i.i() as i16).to_vec()
        }
        "quat_to_mat3" => m3(rot::quat_to_mat3(i.n())),
        "mul_qt_qtqt" => rot::mul_qt(i.n(), i.n()).to_vec(),
        "mul_qt_v3" => rot::mul_qt_v3(i.n(), i.v()).to_vec(),
        "interp_qt_qtqt" => rot::interp_qt(i.n(), i.n(), i.f()).to_vec(),
        "rotation_between_quats_to_quat" => rot::rotation_between_quats(i.n(), i.n()).to_vec(),
        "normalize_qt" => rot::normalize_qt(i.n()).to_vec(),
        "invert_qt" => rot::invert_qt(i.n()).to_vec(),
        "quat_to_expmap" => rot::quat_to_expmap(i.n()).to_vec(),
        "quat_split_swing_and_twist" => {
            let (twist, swing, _) = rot::quat_split_swing_and_twist(i.n(), i.i() as usize);
            [&[twist][..], &swing].concat()
        }
        "quat_to_compatible_quat" => {
            let (q, len) = rot::normalize_qt_len(i.n());
            rot::quat_to_compatible_quat(q, i.n()).map(|x| x * len).to_vec()
        }
        "eulO_to_mat3" => m3(rot::eulo_to_mat3(i.v(), i.i())),
        "eulO_to_quat" => rot::eulo_to_quat(i.v(), i.i()).to_vec(),
        "quat_to_eulO" => {
            let q = rot::normalize_qt(i.n());
            rot::quat_to_eulo(i.i(), q).to_vec()
        }
        "quat_to_compatible_eulO" => {
            let q = rot::normalize_qt(i.n());
            rot::quat_to_compatible_eulo(i.v(), i.i(), q).to_vec()
        }
        "compatible_eul" => rot::compatible_eul(i.v(), i.v()).to_vec(),
        "rotate_eulO" => {
            let (e, order, axis) = (i.v(), i.i(), ['X', 'Y', 'Z'][i.i() as usize]);
            rot::rotate_eulo(e, order, axis, i.f()).to_vec()
        }
        "mul_m4_m4m4" => m4(i.m4().mul(&i.m4())),
        "mul_m4_v3" => i.m4().transform_point(i.v()).to_vec(),
        "mul_mat3_m4_v3" => i.m4().transform_direction(i.v()).to_vec(),
        "determinant_m4" => vec![i.m4().determinant()],
        // By rows, as mathutils hands them over.
        "determinant_m3" => {
            let [[a1, b1, c1], [a2, b2, c2], [a3, b3, c3]] = i.m3().0;
            vec![determinant_m3(a1, a2, a3, b1, b2, b3, c1, c2, c3)]
        }
        "invert_m4_adjoint" => i.m4().inverted_adjoint().map_or(vec![], m4),
        "invert_m4_m4" => i.m4().inverted().map_or(vec![], m4),
        "adjoint_m4_m4" => m4(i.m4().adjoint()),
        "mat4_to_quat" => rot::mat4_to_quat(&i.m4()).to_vec(),
        "math::to_scale" => i.m4().to_size().to_vec(),
        "mat4_to_size" => i.m4().to_loc_rot_size().2.to_vec(),
        "mat4_decompose" => {
            let (loc, quat, size) = i.m4().decomposed();
            [&loc[..], &quat, &size].concat()
        }
        "mat4_to_eulO" => {
            let m = i.m4();
            rot::mat4_to_eulo(i.i(), &m).to_vec()
        }
        "interp_m4_m4m4" => m4(Float4x4::interp(&i.m4(), &i.m4(), i.f())),
        "area_tri_v3" => vec![geom::area_tri_v3(i.v(), i.v(), i.v())],
        "volume_tetrahedron_v3" => vec![geom::volume_tetrahedron_v3(i.v(), i.v(), i.v(), i.v())],
        "normal_poly_v3" => {
            let verts: Vec<Float3> = i.0.chunks(3).map(|c| c.try_into().unwrap()).collect();
            geom::normal_poly_v3(&verts).to_vec()
        }
        "closest_on_tri_to_point_v3" => geom::closest_on_tri_to_point_v3(i.v(), i.v(), i.v(), i.v()).0.to_vec(),
        "isect_point_tri_v3" => geom::isect_point_tri_v3(i.v(), i.v(), i.v(), i.v()).map_or(vec![], Vec::from),
        "isect_point_tri_v2" => vec![geom::isect_point_tri_v2(i.n(), i.n(), i.n(), i.n()) as f32],
        "isect_point_quad_v2" => vec![geom::isect_point_quad_v2(i.n(), i.n(), i.n(), i.n(), i.n()) as f32],
        "closest_to_line_v3" => point(geom::closest_to_line_v3(i.v(), i.v(), i.v())),
        "closest_to_line_segment_v3" => {
            // Python gives the distance, not the place along the segment.
            let (p, a, b) = (i.v(), i.v(), i.v());
            let (c, _) = geom::closest_to_line_segment_v3(p, a, b);
            point((c, vec::len_v3v3(p, c)))
        }
        "isect_line_line_v3" => {
            let (a, b, c, d) = (i.v(), i.v(), i.v(), i.v());
            geom::isect_line_line_v3(a, b, c, d).map_or(vec![], |(p, q)| {
                let q = if p == q { geom::closest_to_line_v3(p, c, d).0 } else { q };
                [p, q].concat()
            })
        }
        "isect_seg_seg_v2_point" => geom::isect_seg_seg_v2_point(i.n(), i.n(), i.n(), i.n()).map_or(vec![], Vec::from),
        "isect_line_plane_v3" => geom::isect_line_plane_v3(i.v(), i.v(), i.v(), i.v()).map_or(vec![], Vec::from),
        "isect_plane_plane_v3" => {
            let (a, b) =
                (geom::plane_from_point_normal_v3(i.v(), i.v()), geom::plane_from_point_normal_v3(i.v(), i.v()));
            geom::isect_plane_plane_v3(a, b).map_or(vec![], |(co, no)| [co, vec::normalize_v3(no).0].concat())
        }
        "isect_line_sphere_v3" => {
            let (a, b) = geom::isect_line_sphere_v3(i.v(), i.v(), i.v(), i.f());
            a.into_iter().chain(b).flatten().collect()
        }
        "isect_line_sphere_v2" => {
            let (a, b) = geom::isect_line_sphere_v2(i.n(), i.n(), i.n(), i.f());
            a.into_iter().chain(b).flatten().collect()
        }
        "dist_signed_to_plane_v3" => {
            let (p, co, no) = (i.v(), i.v(), i.v());
            vec![geom::dist_signed_to_plane_v3(p, geom::plane_from_point_normal_v3(co, no))]
        }
        "isect_tri_tri_v2" => vec![f32::from(u8::from(geom::isect_tri_tri_v2(i.tri2(), i.tri2())))],
        "transform_point_by_tri_v3" => {
            let (p, src, dst) = (i.v(), i.tri(), i.tri());
            geom::transform_point_by_tri_v3(p, dst, src).to_vec()
        }
        "isect_ray_tri" => {
            let ([a, b, c], dir, orig) = (i.tri(), vec::normalize_v3(i.v()).0, i.v());
            geom::isect_ray_tri_v3(orig, dir, a, b, c)
                .map_or(vec![], |(t, _)| vec::add_v3(orig, vec::mul_v3_fl(dir, t)).to_vec())
        }
        "rgb_to_hsv" => math_color::rgb_to_hsv(i.v()).to_vec(),
        "hsv_to_rgb" => math_color::hsv_to_rgb(i.v()).to_vec(),
        "mat3_from_axis_conversion" => {
            // Python's table has the matrix by rows.
            m3(rot::mat3_from_axis_conversion(i.i(), i.i(), i.i(), i.i()).unwrap_or_default().transposed())
        }
        // `FunctionNodeRandomValue`: the seed comes before the item's number.
        "hash_to_float" => {
            let (seed, id) = (i.i().cast_unsigned(), i.i().cast_unsigned());
            vec![noise::hash_to_float([seed, id])]
        }
        "hash_to_float3" => {
            let (seed, id) = (i.i().cast_unsigned(), i.i().cast_unsigned());
            (0..3).map(|k| noise::hash_to_float([seed, id, k])).collect()
        }
        // `edbm_select_random_exec`: the first half of the shuffled vertices is selected.
        "array_randomize" => {
            let (seed, ratio, count) = (i.f() as u32, i.f(), i.i());
            let mut verts: Vec<usize> = (0..count as usize).collect();
            rand::array_randomize(&mut verts, seed);
            let mut selected = vec![0.0; verts.len()];
            verts.iter().take((count as f32 * ratio) as usize).for_each(|&v| selected[v] = 1.0);
            selected
        }
        // `weightvg_do_map`: a random weight for each vertex, the seed from the object's name.
        "rng_srandom" => {
            let name: Vec<u8> = i.0.iter().map(|&c| c as u8).collect();
            let mut rng = rand::RandomNumberGenerator::new_srandom(hash::strhash(&name));
            (0..32).map(|_| rng.get_f32()).collect()
        }
        _ => return None,
    })
}

/// What the Voronoi texture node does with its settings (`node_shader_tex_voronoi.cc`).
fn voronoi<const N: usize>(i: &mut In<'_>) -> Vec<f32> {
    use noise::{VoronoiFeature as Feature, VoronoiMetric as Metric};
    let features = [Feature::F1, Feature::F2, Feature::SmoothF1, Feature::DistanceToEdge, Feature::NSphereRadius];
    let metrics = [Metric::Euclidean, Metric::Manhattan, Metric::Chebychev, Metric::Minkowski];
    let (feature, metric, normalize) = (features[i.i() as usize], metrics[i.i() as usize], i.f() != 0.0);
    let [scale, detail, roughness, lacunarity, smoothness, exponent, randomness] = i.n();
    let smoothness = (smoothness / 2.0).clamp(0.0, 0.5);
    let mut p = noise::VoronoiParams {
        scale,
        detail,
        roughness,
        lacunarity,
        smoothness: if feature == Feature::SmoothF1 { smoothness } else { 0.0 },
        exponent,
        randomness,
        max_distance: 0.0,
        normalize,
        feature,
        metric,
    };
    let half = 0.5 + 0.5 * randomness;
    let place = i.n::<N>().map(|x| x * scale);
    match feature {
        Feature::DistanceToEdge => {
            p.max_distance = half;
            vec![noise::fractal_voronoi_distance_to_edge(&p, place)]
        }
        Feature::NSphereRadius => vec![noise::voronoi_n_sphere_radius(&p, place)],
        _ => {
            p.max_distance =
                noise::voronoi_distance([0.0; N], [half; N], &p) * if feature == Feature::F2 { 2.0 } else { 1.0 };
            let o = noise::fractal_voronoi_x_fx(&p, place, true);
            let position = if N == 1 { &o.position[3..] } else { &o.position[..N.max(3)] };
            [&[o.distance], &o.color[..], position].concat()
        }
    }
}

/// How many answers of a function may have other bits than the original's, and by how much any number
/// may be off, relative to the biggest number of the answer. Functions not listed: none.
fn allowance(name: &str) -> (usize, f32) {
    match name {
        // The singular values come from our own iteration.
        "interp_m4_m4m4" => (usize::MAX, 4e-6),
        _ => (0, 0.0),
    }
}

#[test]
fn math_gives_the_originals_numbers() {
    numbers_are_the_originals("v503_math.json");
}

#[test]
fn noise_textures_give_the_originals_numbers() {
    numbers_are_the_originals("v503_textures.json");
}

fn numbers_are_the_originals(name: &str) {
    let file = data(name);
    let (mut total, mut differing) = (0, 0);
    let mut failures = Vec::new();
    for (name, list) in file["checks"].as_object().unwrap() {
        let list = list.as_array().unwrap();
        let (mut off, mut worst_ulps, mut worst, mut first) = (0, 0, 0.0f32, None);
        for pair in list.chunks(2) {
            let (input, want) = (floats(&pair[0]), floats(&pair[1]));
            let got = answer(name, &mut In(&input)).unwrap_or_else(|| panic!("no test for {name}"));
            // Minus zero counts as zero: the file can't tell them apart everywhere.
            let same = got.len() == want.len() && got.iter().zip(&want).all(|(a, b)| a == b);
            if same {
                continue;
            }
            off += 1;
            let scale = want.iter().fold(1e-30f32, |m, x| m.max(x.abs()));
            let error = if got.len() == want.len() {
                got.iter().zip(&want).fold(0.0f32, |m, (a, b)| m.max((a - b).abs() / scale))
            } else {
                f32::INFINITY
            };
            worst = worst.max(error);
            worst_ulps = got.iter().zip(&want).map(|(a, b)| ulp_diff_ff(*a, *b)).fold(worst_ulps, u32::max);
            first.get_or_insert_with(|| format!("{input:?}\n    ours {got:?}\n    want {want:?}"));
        }
        let count = list.len() / 2;
        (total, differing) = (total + count, differing + off);
        if off > 0 {
            println!("{name}: {off} of {count} differ, by up to {worst:e} ({worst_ulps} floats apart)");
        }
        let (allowed, tolerance) = allowance(name);
        if off > allowed || worst > tolerance {
            failures.push(format!(
                "{name}: {off} of {count} differ by up to {worst:e}; first: {}",
                first.unwrap_or_default()
            ));
        }
    }
    println!("{name}: {differing} of {total} answers differ from the original's bits");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn names_change_sides() {
    let file = data("v503_math.json");
    for (name, want) in file["flip_side_name"].as_object().unwrap() {
        let got = [false, true].map(|strip| blenlib::string_utils::flip_side_name(name, strip));
        assert_eq!(got.to_vec(), serde_json::from_value::<Vec<String>>(want.clone()).unwrap(), "{name}");
    }
}

/// The generator `tools/blenlib_reference.py` makes its points with.
struct Lcg(u32);

impl Lcg {
    fn next(&mut self, steps: u32) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (f64::from((self.0 >> 8) % steps) / f64::from(steps)) as f32
    }
    fn point(&mut self, steps: u32) -> Float3 {
        std::array::from_fn(|_| self.next(steps))
    }
}

#[test]
fn kdtree_finds_what_the_original_finds() {
    let file = data("v503_trees.json");
    let (mut total, mut differing) = (0, 0);
    for set in file["kdtree"].as_array().unwrap() {
        let (count, steps) = (set["count"].as_u64().unwrap() as u32, set["steps"].as_u64().unwrap() as u32);
        let mut lcg = Lcg(count);
        let points: Vec<Float3> = (0..count).map(|_| lcg.point(steps)).collect();
        let tree = KDTree::from_points(&points);
        for (q, want) in set["queries"].as_array().unwrap().iter().enumerate() {
            let co = lcg.point(97);
            let found = |v: &Value| (v[0].as_i64().unwrap() as i32, v[1].as_f64().unwrap() as f32);
            let list = |v: &Value| v.as_array().unwrap().iter().map(found).collect::<Vec<_>>();
            let nearest = tree.find_nearest(co).map(|n| (n.index, n.dist)).unwrap();
            let n: Vec<_> = tree.find_nearest_n(co, 7).iter().map(|n| (n.index, n.dist)).collect();
            let mut range: Vec<_> = tree.range_search(co, 0.11).iter().map(|n| (n.index, n.dist)).collect();
            range.sort_by_key(|r| r.0);
            for (what, same) in [
                ("nearest", nearest == found(&want["nearest"])),
                ("7 nearest", n == list(&want["n"])),
                ("range", range == list(&want["range"])),
            ] {
                total += 1;
                if !same {
                    differing += 1;
                    println!("kd-tree of {count}, query {q}, {what}: {nearest:?} {n:?} want {want}");
                }
            }
        }
    }
    println!("kd-tree: {differing} of {total} answers differ");
    assert_eq!(differing, 0);
}

struct Triangles {
    co: Vec<[Float3; 3]>,
    tree: BVHTree,
}

fn triangles(lcg: &mut Lcg, count: u32, size: f64) -> Triangles {
    let co: Vec<[Float3; 3]> = (0..count)
        .map(|_| {
            let at = lcg.point(1 << 16);
            std::array::from_fn(|_| {
                // As Python computes it: scaled in double precision, then stored as a float.
                let d: Float3 = std::array::from_fn(|_| {
                    lcg.0 = lcg.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (f64::from((lcg.0 >> 8) % (1 << 16)) / f64::from(1 << 16) * size) as f32
                });
                vec::add_v3(at, d)
            })
        })
        .collect();
    let mut tree = BVHTree::new(co.len(), 0.0, 4);
    co.iter().enumerate().for_each(|(i, t)| tree.insert(i as i32, t));
    tree.balance();
    Triangles { co, tree }
}

#[test]
fn bvh_tree_finds_what_the_original_finds() {
    let file = data("v503_trees.json");
    let (mut total, mut differing) = (0, 0);
    let check = |what: String, got: (i32, Vec<f32>), want: &Value| {
        let want = if want.as_array().unwrap().is_empty() {
            (-1, Vec::new())
        } else {
            (want[0].as_i64().unwrap() as i32, floats(&want[1]))
        };
        if got != want {
            println!("{what}: {got:?} want {want:?}");
        }
        usize::from(got != want)
    };
    let overlaps = file["overlap"].as_array().unwrap();
    for set in file["bvhtree"].as_array().unwrap() {
        let (count, size) = (set["count"].as_u64().unwrap() as u32, set["size"].as_f64().unwrap());
        let mut lcg = Lcg(count);
        let t = triangles(&mut lcg, count, size);
        let normal = |i: i32| {
            let [a, b, c] = t.co[i as usize];
            geom::normal_tri_v3(a, b, c)
        };
        let (rays, nearest) = (set["rays"].as_array().unwrap(), set["nearest"].as_array().unwrap());
        for (q, (want_ray, want_near)) in rays.iter().zip(nearest).enumerate() {
            let (at, to) = (lcg.point(1009), lcg.point(1009));
            let along = vec::sub_v3(to, at);
            let orig = vec::sub_v3(at, vec::mul_v3_fl(along, 2.0));
            let dir = vec::normalize_v3(along).0;
            let mut hit = BVHTreeRayHit { dist: f32::MAX, ..BVHTreeRayHit::default() };
            t.tree.ray_cast(orig, dir, 0.0, &mut hit, |i, ray, hit| {
                let [a, b, c] = t.co[i as usize];
                let found = geom::isect_ray_tri_watertight_v3(ray.origin, &ray.isect_precalc, a, b, c);
                if let Some((dist, _)) = found.filter(|f| f.0 < hit.dist) {
                    let co = vec::madd_v3_fl(ray.origin, ray.direction, dist);
                    *hit = BVHTreeRayHit { index: i, co, no: normal(i), dist };
                }
            });
            let got = [&hit.co[..], &hit.no, &[hit.dist]].concat();
            total += 2;
            differing +=
                check(format!("{count} ray {q}"), (hit.index, if hit.index == -1 { vec![] } else { got }), want_ray);

            let mut near = BVHTreeNearest::default();
            t.tree.find_nearest(at, &mut near, |i, co, near| {
                let [a, b, c] = t.co[i as usize];
                let on = geom::closest_on_tri_to_point_v3(co, a, b, c).0;
                let dist_sq = vec::len_squared_v3v3(co, on);
                if dist_sq < near.dist_sq {
                    *near = BVHTreeNearest { index: i, co: on, no: normal(i), dist_sq };
                }
            });
            let got = [&near.co[..], &near.no, &[near.dist_sq.sqrt()]].concat();
            differing += check(format!("{count} nearest {q}"), (near.index, got), want_near);
        }
        // The pairs of triangles that cut each other, in the original's order.
        let Some(want) = overlaps.iter().find(|o| o["count"] == set["count"]) else { continue };
        let pairs = |v: &Value| -> Vec<(i32, i32)> {
            let pair = |p: &Value| (p[0].as_i64().unwrap() as i32, p[1].as_i64().unwrap() as i32);
            v.as_array().unwrap().iter().map(pair).collect()
        };
        let other = triangles(&mut lcg, count / 2, size);
        let cut = |a: [Float3; 3], b: [Float3; 3]| geom::isect_tri_tri_v3_ex(a, b);
        let got = t.tree.overlap(&other.tree, |a, b| cut(t.co[a as usize], other.co[b as usize]).is_some());
        let own = t.tree.overlap(&t.tree, |a, b| cut(t.co[a as usize], t.co[b as usize]).is_some());
        for (what, got, want) in [("pairs", got, pairs(&want["pairs"])), ("self", own, pairs(&want["self"]))] {
            let (a, b): (HashSet<_>, HashSet<_>) = (got.iter().collect(), want.iter().collect());
            total += 2;
            if a != b {
                differing += 1;
                println!("{count} {what}: {} pairs, want {}", got.len(), want.len());
            }
            if got != want {
                differing += 1;
                println!("{count} {what}: another order");
            }
        }
    }
    println!("BVH tree: {differing} of {total} answers differ");
    assert_eq!(differing, 0);
}

/// Every function of the file has its question answered by name (so a new one can't be forgotten).
#[test]
fn the_file_covers_the_library() {
    let file = data("v503_math.json");
    let counts: BTreeMap<&String, usize> =
        file["checks"].as_object().unwrap().iter().map(|(k, v)| (k, v.as_array().unwrap().len() / 2)).collect();
    assert!(counts.len() >= 55 && counts.values().all(|&n| n >= 3), "{counts:?}");
    assert_eq!(file["blender_version"], serde_json::json!([5, 3, 1]));
}

/// The bytes a string of hexadecimal digits stands for.
fn unhex(v: &Value) -> Vec<u8> {
    let digits = v.as_str().unwrap().as_bytes();
    digits.as_chunks::<2>().0.iter().map(|d| u8::from_str_radix(std::str::from_utf8(d).unwrap(), 16).unwrap()).collect()
}

/// Every blend mode the video sequencer has, pixel by pixel.
#[test]
fn blend_modes_give_the_originals_pixels() {
    use blenlib::math_color_blend::*;
    type Mode<T> = (&'static str, fn([T; 4], [T; 4]) -> [T; 4]);
    macro_rules! modes {
        ($($name:literal $byte:ident $float:ident;)*) => {
            (vec![$(($name, $byte as fn([u8; 4], [u8; 4]) -> [u8; 4])),*],
             vec![$(($name, $float as fn([f32; 4], [f32; 4]) -> [f32; 4])),*])
        };
    }
    let (bytes, floats): (Vec<Mode<u8>>, Vec<Mode<f32>>) = modes! {
        "add" blend_color_add_byte blend_color_add_float;
        "sub" blend_color_sub_byte blend_color_sub_float;
        "mul" blend_color_mul_byte blend_color_mul_float;
        "darken" blend_color_darken_byte blend_color_darken_float;
        "lighten" blend_color_lighten_byte blend_color_lighten_float;
        "burn" blend_color_burn_byte blend_color_burn_float;
        "linearburn" blend_color_linearburn_byte blend_color_linearburn_float;
        "screen" blend_color_screen_byte blend_color_screen_float;
        "dodge" blend_color_dodge_byte blend_color_dodge_float;
        "overlay" blend_color_overlay_byte blend_color_overlay_float;
        "softlight" blend_color_softlight_byte blend_color_softlight_float;
        "hardlight" blend_color_hardlight_byte blend_color_hardlight_float;
        "pinlight" blend_color_pinlight_byte blend_color_pinlight_float;
        "linearlight" blend_color_linearlight_byte blend_color_linearlight_float;
        "vividlight" blend_color_vividlight_byte blend_color_vividlight_float;
        "color" blend_color_color_byte blend_color_color_float;
        "hue" blend_color_hue_byte blend_color_hue_float;
        "saturation" blend_color_saturation_byte blend_color_saturation_float;
        "luminosity" blend_color_luminosity_byte blend_color_luminosity_float;
        "difference" blend_color_difference_byte blend_color_difference_float;
        "exclusion" blend_color_exclusion_byte blend_color_exclusion_float;
    };
    let file = data("v503_blend_modes.json");
    let (byte, float) = (&file["pictures"]["byte"], &file["pictures"]["float"]);
    let bytes_of = |v: &Value| -> Vec<[u8; 4]> { unhex(v).as_chunks::<4>().0.to_vec() };
    let floats_of = |v: &Value| -> Vec<[f32; 4]> {
        unhex(v)
            .as_chunks::<16>()
            .0
            .iter()
            .map(|p| std::array::from_fn(|i| f32::from_le_bytes(p.as_chunks().0[i])))
            .collect()
    };
    let (mut differing, mut total) = (0, 0);
    let mut count = |mode: &str, kind: &str, off: usize, of: usize, first: String| {
        assert!(of >= 128, "{mode}: {of} pixels");
        (differing, total) = (differing + off, total + of);
        if off > 0 {
            println!("{mode} in {kind}: {off} of {of} pixels differ, first {first}");
        }
    };
    let (under, over) = (bytes_of(&byte["under"]), bytes_of(&byte["over"]));
    for (name, f) in bytes {
        let want = bytes_of(&byte["modes"][name]);
        let off: Vec<_> = under.iter().zip(&over).zip(&want).filter(|((a, b), w)| f(**a, **b) != **w).collect();
        count(
            name,
            "bytes",
            off.len(),
            want.len(),
            format!("{:?} {:?}", off.first(), off.first().map(|((a, b), _)| f(**a, **b))),
        );
    }
    let (under, over) = (floats_of(&float["under"]), floats_of(&float["over"]));
    for (name, f) in floats {
        let want = floats_of(&float["modes"][name]);
        let same = |a: [f32; 4], b: [f32; 4]| a.map(f32::to_bits) == b.map(f32::to_bits);
        let off: Vec<_> = under.iter().zip(&over).zip(&want).filter(|((a, b), w)| !same(f(**a, **b), **w)).collect();
        count(
            name,
            "floats",
            off.len(),
            want.len(),
            format!("{:?} {:?}", off.first(), off.first().map(|((a, b), _)| f(**a, **b))),
        );
    }
    println!("blend modes: {differing} of {total} pixels differ from the original's bits");
    assert_eq!(differing, 0);
}

/// Every case's every kind of output: the same vertices, edges and faces, in the same order, with the
/// same ways back to the input.
#[test]
fn delaunay_gives_the_originals_triangles() {
    use blenlib::delaunay_2d::{CDT_ORIG_EDGES, CDT_ORIG_FACES, CDT_ORIG_VERTS, CdtInput, CdtOutput, delaunay_2d_calc};
    let outputs = [
        CdtOutput::Full,
        CdtOutput::Inside,
        CdtOutput::InsideWithHoles,
        CdtOutput::InsideWithHolesNonzero,
        CdtOutput::Constraints,
        CdtOutput::ConstraintsValidBmesh,
        CdtOutput::ConstraintsValidBmeshWithHoles,
        CdtOutput::ConstraintsValidBmeshWithHolesNonzero,
    ];
    let file = data("v503_delaunay.json");
    let (mut differing, mut total) = (0, 0);
    for case in file["cases"].as_array().unwrap() {
        let verts: Vec<[f64; 2]> =
            case["verts"].as_array().unwrap().iter().map(|v| [floats(v)[0].into(), floats(v)[1].into()]).collect();
        let edges: Vec<[i32; 2]> = serde_json::from_value(case["edges"].clone()).unwrap();
        let faces: Vec<Vec<i32>> = serde_json::from_value(case["faces"].clone()).unwrap();
        let mut offsets = vec![0];
        faces.iter().for_each(|f| offsets.push(offsets[offsets.len() - 1] + f.len() as i32));
        let input = CdtInput {
            verts: &verts,
            edges: &edges,
            faces: OffsetIndices::new(&offsets),
            face_verts: &faces.concat(),
            epsilon: (case["epsilon"].as_f64().unwrap() as f32).into(),
            needed_ids: CDT_ORIG_VERTS | CDT_ORIG_EDGES | CDT_ORIG_FACES,
        };
        for (output, want) in outputs.into_iter().zip(case["answers"].as_array().unwrap()) {
            let r = delaunay_2d_calc(&input, output);
            let co: Vec<f32> = r.verts.iter().flatten().map(|&x| x as f32).collect();
            let got = serde_json::json!([r.edges, r.faces, r.vert_orig, r.edge_orig, r.face_orig]);
            let mut off = Vec::new();
            if co != floats(&want[0]) {
                off.push("vertices");
            }
            for (i, what) in
                ["edges", "faces", "vertices' points", "edges' edges", "faces' faces"].into_iter().enumerate()
            {
                if got[i] != want[i + 1] {
                    off.push(what);
                }
            }
            total += 6;
            differing += off.len();
            if !off.is_empty() {
                println!("{} {output:?}: other {}", case["name"], off.join(", "));
            }
        }
    }
    println!("Delaunay: {differing} of {total} answers differ");
    assert!(total >= 1000);
    assert_eq!(differing, 0);
}

/// Vertices that several operands have one number for are in an order that hangs on the original's
/// library. This gives each vertex its place in one that doesn't (`numbers` are 0 for new ones).
fn settled(numbers: &[i32], places: &[Float3]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..places.len()).collect();
    let place = |i: usize| if numbers[i] == 0 { [i as u32; 3] } else { places[i].map(f32::to_bits) };
    order.sort_by_key(|&i| (numbers[i] == 0, numbers[i], place(i)));
    let mut to = vec![0; order.len()];
    order.iter().enumerate().for_each(|(new, &old)| to[old] = new);
    to
}

/// A mesh of `v503_booleans.json`.
struct Shape {
    positions: Vec<Float3>,
    offsets: Vec<i32>,
    corner_verts: Vec<i32>,
    corner_edges: Vec<i32>,
    edges_num: usize,
    transform: Float4x4,
}

#[test]
fn booleans_give_the_originals_meshes() {
    use blenlib::mesh_boolean::{BoolOpType, Operand, boolean_polygons};
    let places = |v: &Value| -> Vec<Float3> {
        let bytes = unhex(v);
        let floats: Vec<f32> = bytes.as_chunks().0.iter().map(|&b| f32::from_le_bytes(b)).collect();
        floats.as_chunks().0.to_vec()
    };
    let ints = |v: &Value| serde_json::from_value::<Vec<i32>>(v.clone()).unwrap();
    let polygons = |v: &Value| serde_json::from_value::<Vec<Vec<i32>>>(v.clone()).unwrap();
    let read = |shape: &Value| {
        let faces = polygons(&shape["faces"]);
        let mut offsets = vec![0];
        faces.iter().for_each(|f| offsets.push(offsets[offsets.len() - 1] + f.len() as i32));
        Shape {
            positions: places(&shape["verts"]),
            offsets,
            corner_verts: faces.concat(),
            corner_edges: ints(&shape["corner_edges"]),
            edges_num: shape["edges"].as_u64().unwrap() as usize,
            transform: In(&floats(&shape["transform"])).m4(),
        }
    };
    let file = data("v503_booleans.json");
    let (mut differing, mut total) = (0, 0);
    for case in file["cases"].as_array().unwrap() {
        let flag = |name: &str| case[name].as_bool().unwrap();
        let shapes: Vec<Shape> = case["shapes"].as_array().unwrap().iter().map(read).collect();
        let operands: Vec<Operand<'_>> = shapes
            .iter()
            .map(|s| Operand {
                positions: &s.positions,
                faces: OffsetIndices::new(&s.offsets),
                corner_verts: &s.corner_verts,
                corner_edges: &s.corner_edges,
                edges_num: s.edges_num,
                transform: Some(s.transform),
            })
            .collect();
        for (operation, want) in case["answers"].as_object().unwrap() {
            let op = match operation.as_str() {
                "INTERSECT" => BoolOpType::Intersect,
                "UNION" => BoolOpType::Union,
                _ => BoolOpType::Difference,
            };
            let got = boolean_polygons(&operands, op, flag("self"), flag("hole_tolerant"));
            // The file counts from one, so that nothing is nothing.
            let numbers: Vec<i32> = got.vert_orig.iter().map(|o| o + 1).collect();
            let want_places = places(&want["verts"]);
            let want_numbers = ints(&want["numbers"]);
            let (to, want_to) = (settled(&numbers, &got.positions), settled(&want_numbers, &want_places));
            let in_order = |places: &[Float3], to: &[usize]| {
                let mut sorted: Vec<(usize, [u32; 3])> =
                    to.iter().copied().zip(places.iter().map(|p| p.map(f32::to_bits))).collect();
                sorted.sort_unstable();
                sorted
            };
            let faces: Vec<Vec<usize>> = OffsetIndices::new(&got.face_offsets)
                .iter()
                .map(|corners| got.corner_verts[corners].iter().map(|&v| to[v as usize]).collect())
                .collect();
            let want_faces: Vec<Vec<usize>> =
                polygons(&want["faces"]).iter().map(|f| f.iter().map(|&v| want_to[v as usize]).collect()).collect();
            let mut edges = BTreeMap::new();
            for (face, corners) in faces.iter().zip(OffsetIndices::new(&got.face_offsets).iter()) {
                for (i, &orig) in got.corner_edge_orig[corners].iter().enumerate() {
                    let (a, b) = (face[i], face[(i + 1) % face.len()]);
                    let of = edges.entry([a.min(b), a.max(b)]).or_insert(0);
                    if orig >= 0 {
                        *of = orig + 1;
                    }
                }
            }
            let want_edges: BTreeMap<[usize; 2], i32> = polygons(&want["edges"])
                .iter()
                .map(|e| {
                    let (a, b) = (want_to[e[0] as usize], want_to[e[1] as usize]);
                    ([a.min(b), a.max(b)], e[2])
                })
                .collect();
            let off: Vec<&str> = [
                ("places", in_order(&got.positions, &to) == in_order(&want_places, &want_to)),
                ("vertices' vertices", numbers == want_numbers),
                ("faces", faces == want_faces),
                ("faces' faces", got.face_orig == ints(&want["from"])),
                ("edges", edges == want_edges),
            ]
            .into_iter()
            .filter_map(|(what, same)| (!same).then_some(what))
            .collect();
            total += 5;
            differing += off.len();
            if !off.is_empty() {
                let sizes = [got.positions.len(), faces.len(), want_places.len(), want_faces.len()];
                println!("{} {operation}: other {}; vertices and faces {sizes:?}", case["name"], off.join(", "));
            }
        }
    }
    println!("Booleans: {differing} of {total} answers differ");
    assert!(total >= 500);
    assert_eq!(differing, 0);
}

#[test]
fn timecodes_are_the_originals() {
    use blenlib::timecode::{TimecodeStyle, timecode_string_from_time};
    let file = data("v503_timecodes.json");
    let cases: Vec<(String, i32, i32, f32, String)> = serde_json::from_value(file["cases"].clone()).unwrap();
    let mut differing = 0;
    for (style, frames, fps, base, want) in &cases {
        let style = match style.as_str() {
            "MINIMAL" => TimecodeStyle::Minimal,
            "SMPTE" => TimecodeStyle::SmpteFull,
            "SMPTE_COMPACT" => TimecodeStyle::SmpteMsf,
            "MILLISECONDS" => TimecodeStyle::Milliseconds,
            _ => TimecodeStyle::SecondsOnly,
        };
        let (fps, base) = (f64::from(*fps), f64::from(*base));
        let got = timecode_string_from_time(-2, (base * f64::from(*frames) / fps) as f32, fps / base, style);
        if got != *want {
            differing += 1;
            println!("{style:?} {frames} frames at {fps} / {base}: {got}, want {want}");
        }
    }
    println!("Timecodes: {differing} of {} differ", cases.len());
    assert_eq!((differing, cases.len()), (0, 400));
}
