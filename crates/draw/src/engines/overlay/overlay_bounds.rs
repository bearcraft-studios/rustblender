// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_bounds.hh (v5.3.1).

//! Boxes and other shapes around objects: their bounds, rigid bodies' collision shapes and
//! texture spaces.

use super::overlay_base::shapes_end_sync;
use super::overlay_object::bound_type;
use super::overlay_private::{ExtraInstanceBuf, Resources, ShapeInstanceBuf, State, ob_kind};
use super::overlay_shader_shared::ExtraInstanceData;
use crate::intern::draw_context::{ObjectRef, draw_type};
use crate::intern::draw_pass::Pass;
use blenlib::Float4x4;
use gpu::Context;

/// `Object.dtx`.
const OB_DRAWBOUNDOX: i64 = 1 << 0;

#[derive(Debug)]
pub struct Bounds {
    pub ps: Pass,
    box_: ExtraInstanceBuf,
    sphere: ExtraInstanceBuf,
    cylinder: ExtraInstanceBuf,
    cone: ExtraInstanceBuf,
    capsule_body: ExtraInstanceBuf,
    capsule_cap: ExtraInstanceBuf,
}

impl Default for Bounds {
    fn default() -> Self {
        Self {
            ps: Pass::simple("Bounds"),
            box_: ShapeInstanceBuf::new("bound_box"),
            sphere: ShapeInstanceBuf::new("bound_sphere"),
            cylinder: ShapeInstanceBuf::new("bound_cylinder"),
            cone: ShapeInstanceBuf::new("bound_cone"),
            capsule_body: ShapeInstanceBuf::new("bound_capsule_body"),
            capsule_cap: ShapeInstanceBuf::new("bound_capsule_cap"),
        }
    }
}

fn scale_at(size: [f32; 3], center: [f32; 3]) -> Float4x4 {
    let ([sx, sy, sz], [x, y, z]) = (size, center);
    Float4x4([[sx, 0.0, 0.0, 0.0], [0.0, sy, 0.0, 0.0], [0.0, 0.0, sz, 0.0], [x, y, z, 1.0]])
}

impl Bounds {
    pub fn begin_sync(&mut self) {
        self.ps.init();
        self.box_.clear();
        self.sphere.clear();
        self.cylinder.clear();
        self.cone.clear();
        self.capsule_body.clear();
        self.capsule_cap.clear();
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources, state: &State) {
        let has_bounds = !matches!(ob.ob_type, ob_kind::LAMP | ob_kind::CAMERA | ob_kind::SPEAKER);
        let show_extras = state.show_extras();
        let draw_bounds = has_bounds && (ob.dt == draw_type::BOUNDBOX || (ob.dtx & OB_DRAWBOUNDOX != 0 && show_extras));
        let (lo, hi) = ob.bounds.unwrap_or(([-1.0; 3], [1.0; 3]));
        let pair = |f: fn(f32, f32) -> f32| [f(lo[0], hi[0]), f(lo[1], hi[1]), f(lo[2], hi[2])];
        let size = pair(|a, b| (b - a) * 0.5);
        let center = pair(|a, b| (a + b) * 0.5);
        if draw_bounds {
            self.add(ob, res, center, size, ob.overlay.boundtype);
        }
        if !show_extras {
            return;
        }
        // Collision shapes of rigid bodies, around the object's origin (`RB_SHAPE_*`).
        let collision = match ob.overlay.rigidbody_shape {
            Some(0) => Some(bound_type::BOX),
            Some(1) => Some(bound_type::SPHERE),
            Some(2) => Some(bound_type::CAPSULE),
            Some(3) => Some(bound_type::CYLINDER),
            Some(4) => Some(bound_type::CONE),
            _ => None,
        };
        if let Some(kind) = collision {
            self.add(ob, res, [0.0; 3], size, kind);
        }
        if let Some((place, half)) = ob.overlay.texspace {
            self.add(ob, res, place, half, bound_type::BOX);
        }
    }

    /// `add_bounds_ex`
    fn add(&mut self, ob: &ObjectRef, res: &Resources, center: [f32; 3], size: [f32; 3], kind: i64) {
        let color = res.object_wire_color(ob);
        let instance = |m: &Float4x4| ExtraInstanceData::new(&ob.object_to_world.mul(m), color, 1.0);
        let ([sx, sy, sz], [cx, cy, cz]) = (size, center);
        let wide = sx.max(sy);
        match kind {
            bound_type::BOX => self.box_.append(instance(&scale_at(size, center))),
            bound_type::SPHERE => self.sphere.append(instance(&scale_at([wide.max(sz); 3], center))),
            bound_type::CYLINDER => self.cylinder.append(instance(&scale_at([wide, wide, sz], center))),
            bound_type::CONE => {
                // Standing up, where the shape lies along y.
                let [x, y, z, mut w] = scale_at([wide, wide, sz], center).0;
                w[2] -= sz;
                self.cone.append(instance(&Float4x4([x, z, y, w])));
            }
            bound_type::CAPSULE => {
                let mut m = scale_at([wide; 3], [cx, cy, cz + (sz - sx).max(0.0)]);
                self.capsule_cap.append(instance(&m));
                let [_, _, z, w] = &mut m.0;
                *z = z.map(|c| -c);
                w[2] = cz - (sz - sx).max(0.0);
                self.capsule_cap.append(instance(&m));
                let [_, _, z, _] = &mut m.0;
                z[2] = (sz * 2.0 - sx * 2.0).max(0.0);
                self.capsule_body.append(instance(&m));
            }
            _ => {}
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        let s = &res.shapes;
        let mut shapes = [
            (&mut self.box_, &s.cube),
            (&mut self.sphere, &s.empty_sphere),
            (&mut self.cylinder, &s.cylinder),
            (&mut self.cone, &s.empty_cone),
            (&mut self.capsule_body, &s.capsule_body),
            (&mut self.capsule_cap, &s.capsule_cap),
        ];
        shapes_end_sync(ctx, &mut self.ps, res, state, &mut shapes);
    }
}
