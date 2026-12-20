// SPDX-FileCopyrightText: 2004 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/bmesh/tools/bmesh_bevel.cc (v5.3.1): where the vertices inside a corner go.

//! The grid that fills a corner: subdivided like a surface until it has enough segments.

use crate::array::Array;
use crate::bmesh_bevel::profile::{make_unit_cube_map, make_unit_square_map, snap_to_superellipsoid};
use crate::bmesh_bevel::types::{
    Affect, BevVert, Bevel, BoundVert, EPSILON, EPSILON_D, EPSILON_SQ, Grid, NewVert, PRO_SQUARE_IN_R, PRO_SQUARE_R,
    Profile,
};
use crate::math_extra::{Float3, interp_bilinear_quad_v3};
use blenlib::math_geom::{closest_to_line_segment_v3, closest_to_plane_v3, plane_from_point_normal_v3};
use blenlib::math_vector::{add_v3, compare, cross_v3, len_squared_v3, len_v3v3, madd_v3_fl, mul_v3_fl, sub_v3};
use std::f64::consts::{PI, SQRT_2};

impl Grid {
    /// `mesh_vert_canon`: every vertex of the grid is in it twice or more, as part of the corners beside
    /// each other; the place of the one that counts.
    pub fn canon(&self, i: usize, j: usize, k: usize) -> (usize, usize, usize) {
        let (n, ns) = (self.count, self.seg);
        let (ns2, odd) = (ns / 2, ns % 2);
        if odd == 0 && j == ns2 && k == ns2 {
            (0, j, k)
        } else if j < ns2 + odd && k <= ns2 {
            (i, j, k)
        } else if k <= ns2 {
            ((i + n - 1) % n, k, ns - j)
        } else {
            ((i + 1) % n, ns - k, j)
        }
    }

    /// The vertex that counts.
    pub fn at_canon(&self, i: usize, j: usize, k: usize) -> NewVert {
        let (i, j, k) = self.canon(i, j, k);
        self.at(i, j, k)
    }

    fn set_co_canon(&mut self, i: usize, j: usize, k: usize, co: Float3) {
        let (i, j, k) = self.canon(i, j, k);
        self.set_co(i, j, k, co);
    }

    /// `is_canon`.
    pub fn is_canon(&self, i: usize, j: usize, k: usize) -> bool {
        let ns2 = self.seg / 2;
        if self.seg % 2 == 1 { j <= ns2 && k <= ns2 } else { (j < ns2 && k <= ns2) || (j == ns2 && k == ns2 && i == 0) }
    }

    /// All places of the grid.
    pub fn places(&self) -> impl Iterator<Item = (usize, usize, usize)> + use<> {
        let (n, ns) = (self.count, self.seg);
        (0..n).flat_map(move |i| (0..=ns / 2).flat_map(move |j| (0..=ns).map(move |k| (i, j, k))))
    }

    /// `vmesh_copy_equiv_verts`: copies the vertices that count to the other places they are in.
    pub fn copy_equiv_verts(&mut self) {
        for (i, j, k) in self.places() {
            if !self.is_canon(i, j, k) {
                let from = self.canon(i, j, k);
                self.copy((i, j, k), from);
            }
        }
    }

    /// `vmesh_center`.
    fn center(&self) -> Float3 {
        let ns2 = self.seg / 2;
        if self.seg.is_multiple_of(2) {
            return self.co(0, ns2, ns2);
        }
        let sum = (0..self.count).fold([0.0; 3], |sum, i| add_v3(sum, self.co(i, ns2, ns2)));
        mul_v3_fl(sum, 1.0 / self.count as f32)
    }

    /// `fill_vmesh_fracs`: how far along its side each vertex of the outermost ring is, 0 to 1.
    fn fracs(&self, i: usize) -> Array<f32> {
        fractions((0..self.seg).map(|k| len_v3v3(self.co(i, 0, k), self.co(i, 0, k + 1))))
    }
}

/// The running sums of some lengths by the whole, from 0 to 1.
fn fractions(lens: impl Iterator<Item = f32>) -> Array<f32> {
    let mut total = 0.0;
    let mut frac: Array<f32> = Array::new(1);
    for len in lens {
        total += len;
        frac.push(total);
    }
    if total > 0.0 {
        frac.iter_mut().skip(1).for_each(|f| *f /= total);
    } else if let Some(last) = frac.last_mut() {
        *last = 1.0;
    }
    frac
}

/// `interp_range`: the interval a fraction is in, and how far into it.
fn interp_range(frac: &Array<f32>, f: f32) -> (usize, f32) {
    let n = frac.len() - 1;
    for i in 0..n {
        if f <= frac[i + 1] {
            let rest = f - frac[i];
            let rest = if rest == 0.0 { 0.0 } else { rest / (frac[i + 1] - frac[i]) };
            return if i == n - 1 && rest == 1.0 { (n, 0.0) } else { (i, rest) };
        }
    }
    (n, 0.0)
}

/// `avg4`.
fn avg4(v0: NewVert, v1: NewVert, v2: NewVert, v3: NewVert) -> Float3 {
    mul_v3_fl(add_v3(add_v3(add_v3(v0.co, v1.co), v2.co), v3.co), 0.25)
}

/// `sabin_gamma`: the weight that keeps a surface smooth where `n` sides meet.
fn sabin_gamma(n: usize) -> f32 {
    match n {
        0..=2 => 0.0,
        3 => 0.065_247_58,
        4 => 0.25,
        5 => 0.401_983_44,
        6 => 0.523_423_3,
        _ => {
            let k = (PI / n as f64).cos();
            let k2 = k * k;
            let k4 = k2 * k2;
            let k6 = k4 * k2;
            let root = (64.0 * k6 - 144.0 * k4 + 135.0 * k2 - 27.0).sqrt();
            let y = (3.0_f64.sqrt() * root + 9.0 * k).powf(1.0 / 3.0);
            let x = 0.480_749_856_769_136 * y - (0.231_120_424_783_545 * (12.0 * k2 - 9.0)) / y;
            ((k * x + 2.0 * k2 - 1.0) / (x * x * (k * x + 1.0))) as f32
        }
    }
}

/// A point between two others moved away from them, so that the smoothed curve goes through it.
fn pull_out(co: Float3, co1: Float3, co2: Float3) -> Float3 {
    let acc = madd_v3_fl(add_v3(co1, co2), co, -2.0);
    madd_v3_fl(co, acc, -1.0 / 6.0)
}

/// The unit vector along an axis of the cube.
fn cube_axis(i: usize) -> Float3 {
    [0, 1, 2].map(|a| if a == i { 1.0 } else { 0.0 })
}

/// A place by its coordinates along an axis and the two after it.
fn cube_co(i: usize, values: [f32; 3]) -> Float3 {
    let [a, b, c] = values;
    match i {
        0 => [a, b, c],
        1 => [c, a, b],
        _ => [b, c, a],
    }
}

/// `make_cube_corner_square`.
fn make_cube_corner_square(nseg: usize) -> Grid {
    let mut grid = Grid::new(3, nseg);
    for i in 0..3 {
        for j in 0..=nseg / 2 {
            for k in 0..=nseg / 2 {
                if grid.is_canon(i, j, k) {
                    let at = |n: usize| n as f32 * 2.0 / nseg as f32;
                    grid.set_co(i, j, k, cube_co(i, [1.0, at(k), at(j)]));
                }
            }
        }
    }
    grid.copy_equiv_verts();
    grid
}

/// `make_cube_corner_square_in`.
fn make_cube_corner_square_in(nseg: usize) -> Grid {
    let ns2 = nseg / 2;
    let b = if nseg % 2 == 1 { 2.0 / (2.0 * ns2 as f32 + SQRT_2 as f32) } else { 2.0 / nseg as f32 };
    let mut grid = Grid::new(3, nseg);
    for i in 0..3 {
        for k in 0..=ns2 {
            let at = 1.0 - k as f32 * b;
            grid.set_co(i, 0, k, cube_co(i, [at, 0.0, 0.0]));
            grid.set_co(i, 0, nseg - k, cube_co(i, [0.0, at, 0.0]));
        }
    }
    grid
}

impl Bevel<'_> {
    /// `fill_profile_fracs`.
    fn profile_fracs(&self, bndv: &BoundVert, ns: usize) -> Array<f32> {
        let mut co = bndv.nv.co;
        fractions((0..ns).map(|k| {
            let next = self.profile_point(&bndv.profile, k + 1, ns);
            let len = len_v3v3(co, next);
            co = next;
            len
        }))
    }

    /// `interp_vmesh`: a grid with another number of segments, by its lengths along the border.
    fn interp_vmesh(&self, grid_in: &Grid, bounds: &Array<BoundVert>, nseg: usize) -> Grid {
        let (n, ns_in) = (grid_in.count, grid_in.seg);
        let (nseg2, odd) = (nseg / 2, nseg % 2);
        let mut out = Grid::new(n, nseg);
        let mut prev_frac = grid_in.fracs(n - 1);
        let mut prev_new_frac = self.profile_fracs(&bounds[n - 1], nseg);
        for i in 0..n {
            let frac = grid_in.fracs(i);
            let new_frac = self.profile_fracs(&bounds[i], nseg);
            for j in 0..nseg2 + odd {
                for k in 0..=nseg2 {
                    let (k_in, restk) = interp_range(&frac, new_frac[k]);
                    let (k_in_prev, restkprev) = interp_range(&prev_frac, prev_new_frac[nseg - j]);
                    let mut j_in = ns_in - k_in_prev;
                    let mut restj = -restkprev;
                    if restj > -EPSILON {
                        restj = 0.0;
                    } else {
                        j_in -= 1;
                        restj += 1.0;
                    }
                    let at = |j: usize, k: usize| grid_in.at_canon(i, j, k).co;
                    let co = if restj < EPSILON && restk < EPSILON {
                        at(j_in, k_in)
                    } else {
                        let j1 = j_in + usize::from(!(restj < EPSILON || j_in == ns_in));
                        let k1 = k_in + usize::from(!(restk < EPSILON || k_in == ns_in));
                        interp_bilinear_quad_v3([at(j_in, k_in), at(j_in, k1), at(j1, k1), at(j1, k_in)], restk, restj)
                    };
                    out.set_co(i, j, k, co);
                }
            }
            (prev_frac, prev_new_frac) = (frac, new_frac);
        }
        if odd == 0 {
            out.set_co(0, nseg2, nseg2, grid_in.center());
        }
        out.copy_equiv_verts();
        out
    }

    /// `cubic_subdiv`: a grid with twice the segments, by the rules of Levin for surfaces with a border.
    fn cubic_subdiv(&self, grid_in: &mut Grid, bounds: &Array<BoundVert>) -> Grid {
        let (n, ns_in) = (grid_in.count, grid_in.seg);
        let (ns_in2, ns_out) = (ns_in / 2, 2 * ns_in);
        let mut out = Grid::new(n, ns_out);
        // The border: first its old vertices, then the new ones on the profile.
        for i in 0..n {
            out.set_co(i, 0, 0, grid_in.co(i, 0, 0));
            for k in 1..ns_in {
                let co = pull_out(grid_in.co(i, 0, k), grid_in.co(i, 0, k - 1), grid_in.co(i, 0, k + 1));
                out.set_co_canon(i, 0, 2 * k, co);
            }
        }
        for i in 0..n {
            for k in (1..ns_out).step_by(2) {
                let co = self.profile_point(&bounds[i].profile, k, ns_out);
                let co = pull_out(co, out.at_canon(i, 0, k - 1).co, out.at_canon(i, 0, k + 1).co);
                out.set_co_canon(i, 0, k, co);
            }
        }
        out.copy_equiv_verts();
        // The old grid gets the moved border too.
        for i in 0..n {
            for k in 0..ns_in {
                grid_in.set_co(i, 0, k, out.co(i, 0, 2 * k));
            }
        }
        grid_in.copy_equiv_verts();

        // Faces.
        for i in 0..n {
            for j in 0..ns_in2 {
                for k in 0..ns_in2 {
                    let co = avg4(
                        grid_in.at(i, j, k),
                        grid_in.at(i, j, k + 1),
                        grid_in.at(i, j + 1, k),
                        grid_in.at(i, j + 1, k + 1),
                    );
                    out.set_co(i, 2 * j + 1, 2 * k + 1, co);
                }
            }
        }
        // Edges between rings.
        for i in 0..n {
            for j in 0..ns_in2 {
                for k in 1..=ns_in2 {
                    let co = avg4(
                        grid_in.at(i, j, k),
                        grid_in.at(i, j + 1, k),
                        out.at_canon(i, 2 * j + 1, 2 * k - 1),
                        out.at_canon(i, 2 * j + 1, 2 * k + 1),
                    );
                    out.set_co(i, 2 * j + 1, 2 * k, co);
                }
            }
        }
        // Edges along rings.
        for i in 0..n {
            for j in 1..ns_in2 {
                for k in 0..ns_in2 {
                    let co = avg4(
                        grid_in.at(i, j, k),
                        grid_in.at(i, j, k + 1),
                        out.at_canon(i, 2 * j - 1, 2 * k + 1),
                        out.at_canon(i, 2 * j + 1, 2 * k + 1),
                    );
                    out.set_co(i, 2 * j, 2 * k + 1, co);
                }
            }
        }
        // Old vertices.
        let gamma = 0.25;
        for i in 0..n {
            for j in 1..ns_in2 {
                for k in 1..=ns_in2 {
                    let co1 = avg4(
                        out.at_canon(i, 2 * j, 2 * k - 1),
                        out.at_canon(i, 2 * j, 2 * k + 1),
                        out.at_canon(i, 2 * j - 1, 2 * k),
                        out.at_canon(i, 2 * j + 1, 2 * k),
                    );
                    let co2 = avg4(
                        out.at_canon(i, 2 * j - 1, 2 * k - 1),
                        out.at_canon(i, 2 * j + 1, 2 * k - 1),
                        out.at_canon(i, 2 * j - 1, 2 * k + 1),
                        out.at_canon(i, 2 * j + 1, 2 * k + 1),
                    );
                    let co = madd_v3_fl(madd_v3_fl(co1, co2, -gamma), grid_in.co(i, j, k), gamma);
                    out.set_co(i, 2 * j, 2 * k, co);
                }
            }
        }
        out.copy_equiv_verts();

        // The one in the middle, with as many sides as the border.
        let gamma = sabin_gamma(n);
        let (mut co1, mut co2) = ([0.0; 3], [0.0; 3]);
        for i in 0..n {
            co1 = add_v3(co1, out.co(i, ns_in, ns_in - 1));
            co2 = add_v3(co2, out.co(i, ns_in - 1, ns_in - 1));
            co2 = add_v3(co2, out.co(i, ns_in - 1, ns_in + 1));
        }
        let co = mul_v3_fl(co1, 1.0 / n as f32);
        let co = madd_v3_fl(co, co2, -gamma / (2.0 * n as f32));
        let co = madd_v3_fl(co, grid_in.co(0, ns_in2, ns_in2), gamma);
        for i in 0..n {
            out.set_co(i, ns_in, ns_in, co);
        }
        // The border goes back onto the profile.
        for i in 0..n {
            let inext = (i + 1) % n;
            for k in 0..=ns_out {
                let co = self.profile_point(&bounds[i].profile, k, ns_out);
                out.set_co(i, 0, k, co);
                if k >= ns_in && k < ns_out {
                    out.set_co(inext, ns_out - k, 0, co);
                }
            }
        }
        out
    }

    /// Subdivides a grid until it has at least `nseg` segments, then makes it have just as many.
    fn refine(&self, mut grid: Grid, bounds: &Array<BoundVert>, nseg: usize, at_least_once: bool) -> Grid {
        let mut first = at_least_once;
        while first || grid.seg < nseg {
            grid = self.cubic_subdiv(&mut grid, bounds);
            first = false;
        }
        if grid.seg == nseg { grid } else { self.interp_vmesh(&grid, bounds, nseg) }
    }

    /// `make_cube_corner_adj_vmesh`: the corner of a cube from 0 to 1, rounded as the profile.
    fn make_cube_corner_adj_vmesh(&self) -> Grid {
        let (nseg, r) = (self.seg, self.pro_super_r);
        if r == PRO_SQUARE_R {
            return make_cube_corner_square(nseg);
        }
        if r == PRO_SQUARE_IN_R {
            return make_cube_corner_square_in(nseg);
        }
        let mut grid = Grid::new(3, 2);
        let bounds: Array<BoundVert> = (0..3)
            .map(|i| {
                let (start, end) = (cube_axis(i), cube_axis((i + 1) % 3));
                let plane_no = cross_v3(start, end);
                let middle = cube_co(i, [1.0, 1.0, 0.0]);
                let mut profile = Profile {
                    super_r: r,
                    start,
                    middle,
                    end,
                    plane_co: start,
                    plane_no,
                    proj_dir: plane_no,
                    ..Profile::default()
                };
                self.calculate_profile(&mut profile);
                BoundVert { nv: NewVert { co: start, ..NewVert::default() }, profile, ..BoundVert::default() }
            })
            .collect();
        for i in 0..3 {
            grid.set_co(i, 0, 0, bounds[i].profile.start);
            grid.set_co(i, 0, 1, self.profile_point(&bounds[i].profile, 1, 2));
        }
        // The middle, moved out or in a little so that the result is even.
        let mut co = [(1.0 / 3.0_f64).sqrt() as f32; 3];
        if nseg > 2 {
            if r > 1.5 {
                co = mul_v3_fl(co, 1.4);
            } else if r < 0.75 {
                co = mul_v3_fl(co, 0.6);
            }
        }
        grid.set_co(0, 1, 1, co);
        grid.copy_equiv_verts();
        let mut grid = self.refine(grid, &bounds, nseg, false);
        for v in grid.mesh.iter_mut() {
            v.co = snap_to_superellipsoid(v.co, r, false);
        }
        grid
    }

    /// `tri_corner_test`: 1 for a corner like a cube's, 0 for one nearly so, -1 otherwise.
    pub fn tri_corner_test(&self, bv: &BevVert) -> i32 {
        use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
        if self.s.affect == Affect::Vertices {
            return -1;
        }
        if bv.vmesh.count() != 3 {
            return 0;
        }
        let offset = bv.edges[0].offset_l;
        let (mut in_plane_e, mut totang) = (0, 0.0);
        for e in bv.edges.iter() {
            let ang = self.bm.edge_calc_face_angle_signed_ex(e.e, 0.0);
            let absang = ang.abs();
            if f64::from(absang) <= std::f64::consts::FRAC_PI_4 {
                in_plane_e += 1;
            } else if absang >= 3.0 * FRAC_PI_4 {
                return -1;
            }
            if e.is_bev && (e.offset_l - offset).abs() > EPSILON {
                return -1;
            }
            totang += ang;
        }
        if in_plane_e + 3 != bv.edgecount() {
            return -1;
        }
        let angdiff = (totang.abs() - 3.0 * FRAC_PI_2).abs();
        if (self.pro_super_r == PRO_SQUARE_R && angdiff > std::f32::consts::PI / 16.0) || angdiff > FRAC_PI_4 {
            return -1;
        }
        i32::from(bv.edgecount() == 3 && bv.selcount == 3)
    }

    /// `tri_corner_adj_vmesh`: the corner of a cube, put in this one's place.
    pub fn tri_corner_adj_vmesh(&self, bv: &BevVert) -> Grid {
        let [co0, co1, co2] = [0, 1, 2].map(|i| bv.vmesh.bounds[i].nv.co);
        let mat = make_unit_cube_map(co0, co1, co2, self.co(bv.v));
        let mut grid = self.make_cube_corner_adj_vmesh();
        for v in grid.mesh.iter_mut() {
            v.co = mat.transform_point(v.co);
        }
        grid
    }

    /// `adj_vmesh`: the places of the vertices inside a corner.
    pub fn adj_vmesh(&self, bv: &BevVert) -> Grid {
        let bounds = &bv.vmesh.bounds;
        let n = bounds.len();
        if n == 3 && self.tri_corner_test(bv) != -1 && self.pro_super_r != PRO_SQUARE_IN_R {
            return self.tri_corner_adj_vmesh(bv);
        }
        let mut grid = Grid::new(n, 2);
        let mut center = [0.0; 3];
        for (i, bndv) in bounds.iter().enumerate() {
            grid.set_co(i, 0, 0, bndv.nv.co);
            grid.set_co(i, 0, 1, self.profile_point(&bndv.profile, 1, 2));
            center = add_v3(center, bndv.nv.co);
        }
        center = mul_v3_fl(center, 1.0 / n as f32);
        // Between the middle of the border and the old vertex.
        let dir = sub_v3(self.co(bv.v), center);
        if len_squared_v3(dir) > EPSILON_SQ {
            center = madd_v3_fl(center, dir, self.pro_spacing.fullness);
        }
        grid.set_co(0, 1, 1, center);
        grid.copy_equiv_verts();
        self.refine(grid, bounds, self.seg, true)
    }

    /// `snap_to_pipe_profile`: moves a place along an edge's direction onto its profile.
    fn snap_to_pipe_profile(&self, bv: &BevVert, vpipe: usize, midline: bool, co: Float3) -> Float3 {
        let bndv = &bv.vmesh.bounds[vpipe];
        let pro = &bndv.profile;
        if compare(pro.start, pro.end, EPSILON_D as f32) {
            return pro.start;
        }
        let Some(e) = bndv.ebev else { return co };
        let [v1, v2] = self.bm.verts_of_edge(bv.edges[e].e).map(|v| self.co(v));
        // The profile where the place is.
        let plane = plane_from_point_normal_v3(co, sub_v3(v1, v2));
        let [start, end, middle] = [pro.start, pro.end, pro.middle].map(|p| closest_to_plane_v3(plane, p));
        let map = make_unit_square_map(start, middle, end);
        if let Some((m, minv)) = map.and_then(|m| Some((m, m.inverted()?))) {
            m.transform_point(snap_to_superellipsoid(minv.transform_point(co), pro.super_r, midline))
        } else {
            closest_to_line_segment_v3(co, start, end).0
        }
    }

    /// `pipe_adj_vmesh`: the grid where an edge meets one that goes straight on.
    pub fn pipe_adj_vmesh(&self, bv: &BevVert, vpipe: usize) -> Grid {
        let mut grid = self.adj_vmesh(bv);
        let ns = self.seg;
        let half_ns = ns / 2;
        let ipipe2 = bv.vmesh.bounds[bv.vmesh.bounds[vpipe].next].next;
        for i in 0..bv.vmesh.count() {
            for j in 1..=half_ns {
                for k in 0..=half_ns {
                    if !grid.is_canon(i, j, k) {
                        continue;
                    }
                    let midline =
                        ns.is_multiple_of(2) && k == half_ns && ((i == 0 && j == half_ns) || i == vpipe || i == ipipe2);
                    let co = self.snap_to_pipe_profile(bv, vpipe, midline, grid.co(i, j, k));
                    grid.set_co(i, j, k, co);
                }
            }
        }
        grid
    }
}
