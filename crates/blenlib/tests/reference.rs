// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The base library against Blender 5.3.1's answers (`tests/data/v503_math.json` and
//! `v503_trees.json`, made by `tools/blenlib_reference.py`). Every function has the number of
//! answers that may differ in their bits; that number only goes down. With `--nocapture` the table
//! of all functions is printed.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

use blenlib::kdopbvh::{BVHTree, BVHTreeNearest, BVHTreeRayHit};
use blenlib::kdtree::KDTree;
use blenlib::math_base::ulp_diff_ff;
use blenlib::math_geom as geom;
use blenlib::math_matrix::determinant_m3;
use blenlib::math_rotation as rot;
use blenlib::math_vector as vec;
use blenlib::{Float3, Float3x3, Float4x4, hash, math_color, noise, rand};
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
    let file = data("v503_math.json");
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
    println!("math: {differing} of {total} answers differ from the original's bits");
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
