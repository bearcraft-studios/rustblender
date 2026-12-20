// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_resource.hh and shaders/
// draw_resource_finalize.bsl.hh (v5.3.1): an object's entries in the draw manager's buffers.

use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_shader_shared::{ObjectBounds, ObjectInfos, ObjectMatrices, object_info_flag as flag};
use blenlib::{Float4x4, len_v3};

impl ObjectMatrices {
    #[must_use]
    pub fn sync(model: &Float4x4) -> Self {
        Self { model: model.0, model_inverse: model.inverted().unwrap_or(Float4x4::IDENTITY).0 }
    }
}

impl ObjectInfos {
    /// A resource without an object.
    #[must_use]
    pub fn none() -> Self {
        Self { flag: flag::NO_INFO, ..bytemuck::Zeroable::zeroed() }
    }

    #[must_use]
    pub fn sync(ob: &ObjectRef) -> Self {
        let set = |on: bool, f: u32| if on { f } else { 0 };
        // Centre and half size of the bounds stand in for the mesh's texture space (the original
        // takes `BKE_mesh_texspace_get`, the same for automatic texture space). Only generated
        // coordinates read it, which no engine here uses yet.
        let (orco_add, orco_mul) = ob.bounds.map_or(([0.0; 3], [1.0; 3]), |(lo, hi)| {
            let pair = |f: fn(f32, f32) -> f32| [f(lo[0], hi[0]), f(lo[1], hi[1]), f(lo[2], hi[2])];
            (pair(|a, b| (a + b) * 0.5), pair(|a, b| (b - a) * 0.5))
        });
        Self {
            orco_add,
            object_attrs_offset: 0,
            orco_mul,
            object_attrs_len: 0,
            ob_color: ob.color,
            index: ob.index as u32,
            light_and_shadow_set_membership: 0,
            random: ob.random(),
            flag: set(ob.is_active, flag::ACTIVE)
                | set(ob.is_selected, flag::SELECTED)
                | set(ob.object_to_world.is_negative(), flag::NEGATIVE_SCALE),
            shadow_terminator_normal_offset: 0.0,
            shadow_terminator_geometry_offset: 0.0,
            _pad: [0.0; 2],
        }
    }
}

impl ObjectBounds {
    /// No bounds: never culled.
    #[must_use]
    pub fn none() -> Self {
        Self { bounding_corners: [[0.0; 4]; 4], bounding_sphere: [0.0, 0.0, 0.0, -1.0] }
    }

    /// From the lowest and highest corner in object space.
    #[must_use]
    pub fn sync(bounds: Option<([f32; 3], [f32; 3])>) -> Self {
        let Some((lo, hi)) = bounds else { return Self::none() };
        Self {
            bounding_corners: [
                [lo[0], lo[1], lo[2], 0.0],
                [hi[0], lo[1], lo[2], 0.0],
                [lo[0], hi[1], lo[2], 0.0],
                [lo[0], lo[1], hi[2], 0.0],
            ],
            bounding_sphere: [0.0; 4],
        }
    }

    /// What `draw_resource_finalize.wgsl` does to an entry: corners to a world space origin and
    /// sides, and the bounding sphere.
    #[must_use]
    pub fn finalized(&self, matrices: &ObjectMatrices, infos: &ObjectInfos) -> Self {
        if self.bounding_sphere[3] == -1.0 {
            return *self;
        }
        let m = Float4x4(matrices.model);
        let xyz = |v: [f32; 4]| [v[0], v[1], v[2]];
        let [c0, c1, c2, c3] = self.bounding_corners;
        let p0 = xyz(c0);
        let mut p01 = blenlib::sub_v3(xyz(c1), p0);
        let mut p02 = blenlib::sub_v3(xyz(c2), p0);
        let mut p03 = blenlib::sub_v3(xyz(c3), p0);
        p01[0] = p01[0].max(1e-4);
        p02[1] = p02[1].max(1e-4);
        p03[2] = p03[2].max(1e-4);
        let diagonal = blenlib::add_v3(blenlib::add_v3(p01, p02), p03);
        let center = m.transform_point(blenlib::add_v3(p0, blenlib::mul_v3_fl(diagonal, 0.5)));
        let min_axis = diagonal[0].abs().min(diagonal[1].abs()).min(diagonal[2].abs());
        let mut radius = len_v3(m.transform_direction(diagonal)) * 0.5;
        let mut origin = m.transform_point(p0);
        let mut side_x = m.transform_direction(p01);
        if infos.flag & flag::NEGATIVE_SCALE != 0 {
            origin = blenlib::add_v3(origin, side_x);
            side_x = side_x.map(|v| -v);
        }
        let [a, b, c, _] = matrices.model;
        let flat = [a, b, c].iter().any(|r| r[0].abs() + r[1].abs() + r[2].abs() < 1e-10);
        if radius > 1e12 || flat {
            radius = -2.0;
        }
        let v4 = |v: [f32; 3], w: f32| [v[0], v[1], v[2], w];
        Self {
            bounding_corners: [
                v4(origin, c0[3]),
                v4(side_x, c1[3]),
                v4(m.transform_direction(p02), c2[3]),
                v4(m.transform_direction(p03), min_axis),
            ],
            bounding_sphere: v4(center, radius),
        }
    }
}
