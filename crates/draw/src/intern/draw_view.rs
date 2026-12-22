// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_view.cc and shaders/draw_intersect.bsl.hh (v5.3.1):
// a view (or several drawn at once), its frustum, and which resources are in it. The visibility
// test runs on the GPU; `is_visible` is the same test on the CPU, for devices whose draws are
// made there and to check the shader against.

use crate::intern::draw_shader_shared::{DRW_VIEW_MAX, Mat4, ObjectBounds, ViewCullingData, ViewMatrices};
use crate::intern::until_blenlib::projmat_dimensions;
use blenlib::math_geom::planes_from_projmat;
use blenlib::{Float4x4, add_v3, cross_v3, dot_v3, len_v3, mul_v3_fl, normalize_v3, sub_v3};
use gpu::{StorageArrayBuffer, UniformBuffer};
use std::sync::atomic::{AtomicU32, Ordering};

static SYNC_COUNTER: AtomicU32 = AtomicU32::new(1);

/// A number no other view has had, never 0.
fn next_sync() -> u32 {
    SYNC_COUNTER.fetch_add(2, Ordering::Relaxed).wrapping_add(2)
}

fn xyz(v: [f32; 4]) -> [f32; 3] {
    [v[0], v[1], v[2]]
}

fn mid(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    mul_v3_fl(add_v3(a, b), 0.5)
}

fn project(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    let [x, y, z, w] = m;
    let at = |i: usize| {
        let c = |r: &[f32; 4]| r.get(i).copied().unwrap_or(0.0);
        c(x) * p[0] + c(y) * p[1] + c(z) * p[2] + c(w)
    };
    let d = at(3);
    [at(0) / d, at(1) / d, at(2) / d]
}

/// One or more view and projection matrices.
#[derive(Debug)]
pub struct View {
    data: UniformBuffer<[ViewMatrices; DRW_VIEW_MAX]>,
    culling: UniformBuffer<[ViewCullingData; DRW_VIEW_MAX]>,
    /// A bit per resource, or words per resource with a bit per view.
    visibility: StorageArrayBuffer<u32>,
    view_len: u32,
    is_inverted: bool,
    dirty: bool,
    sync_counter: u32,
    /// The manager's contents the visibility was computed for.
    pub(crate) manager_fingerprint: u64,
}

impl View {
    /// A view of `view_len` views, at most [`DRW_VIEW_MAX`].
    #[must_use]
    pub fn new(device: &wgpu::Device, label: &str, view_len: u32) -> Self {
        Self {
            data: UniformBuffer::new(device, label),
            culling: UniformBuffer::new(device, label),
            visibility: StorageArrayBuffer::new("visibility_buf"),
            view_len: view_len.clamp(1, DRW_VIEW_MAX as u32),
            is_inverted: false,
            dirty: true,
            sync_counter: 0,
            manager_fingerprint: 0,
        }
    }

    /// Sets view `id`'s matrices: world to view, and view to clip space (depth -1..1).
    ///
    /// **Not as the original**, which takes every sync for a change: with the matrices it has, a view stays
    /// as it was, on the GPU too, and so do the commands made for it.
    pub fn sync(&mut self, view_mat: &Float4x4, win_mat: &Float4x4, id: usize) {
        let is_same = |m: &ViewMatrices| m.viewmat == view_mat.0 && m.winmat == win_mat.0;
        if self.sync_counter != 0 && self.data.get(id).is_some_and(is_same) {
            return;
        }
        let matrices = ViewMatrices {
            viewmat: view_mat.0,
            viewinv: view_mat.inverted().unwrap_or(Float4x4::IDENTITY).0,
            winmat: win_mat.0,
            wininv: win_mat.inverted().unwrap_or(Float4x4::IDENTITY).0,
        };
        if let (Some(d), Some(c)) = (self.data.get_mut(id), self.culling.get_mut(id)) {
            *d = matrices;
            *c = frustum(&matrices);
        }
        self.is_inverted = view_mat.is_negative() == win_mat.is_negative();
        self.dirty = true;
        self.manager_fingerprint = 0;
        self.sync_counter = next_sync();
    }

    #[must_use]
    pub fn matrices(&self) -> &ViewMatrices {
        let [first, ..] = &*self.data;
        first
    }

    #[must_use]
    pub fn frustum(&self) -> &ViewCullingData {
        let [first, ..] = &*self.culling;
        first
    }

    #[must_use]
    pub fn view_len(&self) -> u32 {
        self.view_len
    }

    /// Whether front faces wind the other way (a mirroring view).
    #[must_use]
    pub fn is_inverted(&self) -> bool {
        self.is_inverted
    }

    #[must_use]
    pub fn fingerprint(&self) -> u32 {
        self.sync_counter
    }

    /// Words of visibility per resource, 0 when there is only a bit.
    #[must_use]
    pub fn visibility_word_per_draw(&self) -> u32 {
        if self.view_len == 1 { 0 } else { self.view_len.div_ceil(32) }
    }

    /// Words of visibility for `resource_len` resources.
    #[must_use]
    pub fn visibility_words(&self, resource_len: u32) -> u32 {
        let words =
            if self.view_len == 1 { resource_len.div_ceil(32) } else { resource_len * self.visibility_word_per_draw() };
        words.max(1).next_multiple_of(4)
    }

    /// Uploads the matrices if they changed: those of the views there are (the original sends all
    /// [`DRW_VIEW_MAX`]).
    pub fn upload(&mut self, queue: &wgpu::Queue) {
        if self.dirty {
            self.dirty = false;
            let len = self.view_len as usize;
            self.data.push_first(queue, len * size_of::<ViewMatrices>());
            self.culling.push_first(queue, len * size_of::<ViewCullingData>());
        }
    }

    #[must_use]
    pub fn buffer(&self) -> &wgpu::Buffer {
        self.data.buffer()
    }

    #[must_use]
    pub fn culling_buffer(&self) -> &wgpu::Buffer {
        self.culling.buffer()
    }

    pub(crate) fn visibility_mut(&mut self) -> &mut StorageArrayBuffer<u32> {
        &mut self.visibility
    }

    /// The visibility buffer, once there is one.
    #[must_use]
    pub fn visibility_buffer(&self) -> Option<&wgpu::Buffer> {
        self.visibility.buffer()
    }

    /// Whether finished bounds are in view, as `draw_visibility.wgsl` decides it for one view.
    #[must_use]
    pub fn is_visible(&self, bounds: &ObjectBounds) -> bool {
        let [.., radius] = bounds.bounding_sphere;
        if radius < 0.0 {
            return true;
        }
        let f = self.frustum();
        let center = xyz(bounds.bounding_sphere);
        let [_, _, _, c3] = bounds.bounding_corners;
        let sphere = |r: f32| f.planes.iter().all(|p| dot_v3(xyz(*p), center) + p[3] >= -r);
        if sphere(c3[3]) {
            return true;
        }
        sphere(radius) && intersect_box(f, &box_corners(bounds))
    }

    /// `View::screen_pixel_radius`: half the size of a pixel at distance 1.
    #[must_use]
    pub fn screen_pixel_radius(&self, size: (u32, u32)) -> f32 {
        let m = self.matrices();
        let min_dim = size.0.min(size.1) as f32;
        let at = |s: u32| min_dim / s as f32 * 2.0 - 1.0;
        let mut p0 = project(&m.wininv, [-1.0, -1.0, 0.0]);
        let mut p1 = project(&m.wininv, [at(size.0), at(size.1), 0.0]);
        if m.is_perspective() {
            p0 = p0.map(|v| v / p0[2]);
            p1 = p1.map(|v| v / p1[2]);
        }
        len_v3(sub_v3(p0, p1)) / min_dim
    }
}

/// The eight corners of finished bounds, in the order of `isect_box_setup`.
#[must_use]
pub fn box_corners(bounds: &ObjectBounds) -> [[f32; 3]; 8] {
    let [o, x, y, z] = bounds.bounding_corners.map(xyz);
    let ox = add_v3(o, x);
    let oy = add_v3(o, y);
    let oxy = add_v3(oy, x);
    [o, ox, oxy, oy, add_v3(o, z), add_v3(ox, z), add_v3(oxy, z), add_v3(oy, z)]
}

fn intersect_box(f: &ViewCullingData, corners: &[[f32; 3]; 8]) -> bool {
    let outside =
        |plane: [f32; 4], points: &[[f32; 3]; 8]| points.iter().all(|p| dot_v3(xyz(plane), *p) + plane[3] <= 0.0);
    if f.planes.iter().any(|p| outside(*p, corners)) {
        return false;
    }
    let [c0, c1, _, c3, c4, _, c6, _] = corners;
    let (x, y, z) = (sub_v3(*c1, *c0), sub_v3(*c3, *c0), sub_v3(*c4, *c0));
    let frustum_corners = f.corners.map(xyz);
    for (a, b) in [(y, z), (x, y), (z, x)] {
        let n = normalize_v3(cross_v3(a, b)).0;
        let m = n.map(|v| -v);
        let near = [n[0], n[1], n[2], -dot_v3(n, *c0)];
        let far = [m[0], m[1], m[2], -dot_v3(m, *c6)];
        if outside(near, &frustum_corners) || outside(far, &frustum_corners) {
            return false;
        }
    }
    true
}

/// Corners, planes and bounding sphere of a view's frustum, in world space.
fn frustum(m: &ViewMatrices) -> ViewCullingData {
    let [mut left, mut right, mut bottom, mut top, near, far] = projmat_dimensions(&m.winmat);
    let n = [[left, bottom], [left, top], [right, bottom], [right, top]];
    if m.is_perspective() {
        let sca_far = far / near;
        left *= sca_far;
        right *= sca_far;
        bottom *= sca_far;
        top *= sca_far;
    }
    let f = [[left, bottom], [left, top], [right, bottom], [right, top]];
    let [nlb, nlt, nrb, nrt] = n;
    let [flb, flt, frb, frt] = f;
    let inv = Float4x4(m.viewinv);
    let world = |c: [f32; 2], z: f32| {
        let p = inv.transform_point([c[0], c[1], -z]);
        [p[0], p[1], p[2], 1.0]
    };
    let corners = [
        world(nlb, near),
        world(flb, far),
        world(flt, far),
        world(nlt, near),
        world(nrb, near),
        world(frb, far),
        world(frt, far),
        world(nrt, near),
    ];
    let [l, r, b, t, nr, fr] = planes_from_projmat(&m.persmat()).map(|p| {
        let len = len_v3(xyz(p));
        if len != 0.0 { p.map(|v| v / len) } else { p }
    });
    ViewCullingData { corners, planes: [l, b, fr, t, nr, r], bound_sphere: bounding_sphere(m, &corners) }
}

fn bounding_sphere(m: &ViewMatrices, corners: &[[f32; 4]; 8]) -> [f32; 4] {
    let [c0, c1, c2, c3, c4, c5, c6, _] = corners.map(xyz);
    let sphere = |c: [f32; 3], r: f32| [c[0], c[1], c[2], r];
    let [_, _, z, _] = m.winmat;
    if !m.is_perspective() {
        // The most extreme points on the near and far plane.
        let center = mid(c6, c0);
        return sphere(center, len_v3(sub_v3(center, c6)));
    }
    if z[0] == 0.0 && z[1] == 0.0 {
        // Symmetric frustum: on the line between the centres of two opposite edges.
        let (mid_min, mid_max) = (mid(c3, c4), mid(c2, c5));
        let sq = |a: [f32; 3], b: [f32; 3]| {
            let d = sub_v3(a, b);
            dot_v3(d, d)
        };
        let (a_sq, b_sq, h_sq) = (sq(c3, c4), sq(c2, c5), sq(mid_min, mid_max));
        let fac = ((4.0 * h_sq + b_sq - a_sq) / (8.0 * h_sq)).clamp(0.0, 1.0);
        let center = add_v3(mul_v3_fl(mid_min, 1.0 - fac), mul_v3_fl(mid_max, fac));
        return sphere(center, len_v3(sub_v3(center, c1)));
    }
    // Asymmetric: the sphere through the farthest corners of the near and far plane, with its
    // centre on the ray through the centre of the far plane.
    let sq2 = |p: [f32; 3]| dot_v3(p, p);
    let mut corner = [1.0f32, 1.0, 1.0];
    let (mut farthest, mut farpoint, mut f_len) = (corner, [0.0f32; 3], -1.0f32);
    let mut farcenter = [0.0f32; 3];
    for _ in 0..4 {
        let point = project(&m.wininv, corner);
        let len = sq2(point);
        if len > f_len {
            farthest = corner;
            farpoint = point;
            f_len = len;
        }
        farcenter = add_v3(farcenter, point);
        corner = [-corner[1], corner[0], corner[2]];
    }
    farcenter = mul_v3_fl(farcenter, 0.25);
    // The opposite corner of the near plane.
    let mut nearpoint = project(&m.wininv, [-farthest[0], -farthest[1], -1.0]);
    let n_len = sq2(nearpoint);
    let (e, s) = (farpoint[2], nearpoint[2]);
    let len2 = |x: f32, y: f32| (x * x + y * y).sqrt();
    let f = len2(farpoint[0], farpoint[1]);
    nearpoint[0] -= farpoint[0] * (s / e);
    nearpoint[1] -= farpoint[1] * (s / e);
    let n = f * s / e - len2(nearpoint[0], nearpoint[1]);
    let c = len2(farcenter[0], farcenter[1]) / e;
    let z = (f_len - n_len) / (2.0 * (e - s + c * (f - n)));
    let inv = Float4x4(m.viewinv);
    let center = inv.transform_point([farcenter[0] * z / e, farcenter[1] * z / e, z]);
    let farpoint = inv.transform_point(farpoint);
    sphere(center, len_v3(sub_v3(center, farpoint)))
}
