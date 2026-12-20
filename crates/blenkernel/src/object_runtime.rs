// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After source/blender/blenkernel/BKE_object_types.hh (v5.3.1): `ObjectRuntime`.

//! What is known of an object only while the program runs: where it is in the world, and its
//! evaluated geometry and pose.

use crate::dna_enums::*;
use blenlib::{Float3, Float4x4};
use std::any::Any;
use std::sync::Arc;

/// What the evaluated data of an object tells its children about their parent, and others by its
/// own type ([`EvalData::as_any`]): the mesh after the modifiers, the pose, the path of a curve.
pub trait EvalData: Any + Send + Sync {
    fn as_any(&self) -> &dyn Any;

    /// `give_parvert`: a vertex or control point by its number in the original geometry, or in the
    /// evaluated one when `use_evaluated_indices` is off. Nothing for data without points.
    fn parent_vertex(&self, _nr: i32, _use_evaluated_indices: bool) -> Option<Float3> {
        None
    }

    /// `ob_parcurve`: the place on the path for a child that follows it.
    fn parent_curve(&self, _child: &dna::Object) -> Option<Float4x4> {
        None
    }

    /// `ob_parbone`: the bone that a child is parented to.
    fn parent_bone(&self, _child: &dna::Object) -> Option<Float4x4> {
        None
    }

    /// `BKE_object_get_evaluated_mesh`: the mesh, where there is one.
    fn mesh(&self) -> Option<crate::Mesh<'_>> {
        None
    }

    /// The UV map that is shown first, a value for every corner of [`EvalData::mesh`].
    fn uv_map(&self) -> &[[f32; 2]] {
        &[]
    }

    /// Where the vertices of [`EvalData::mesh`] were before anything moved them (`CD_ORCO`), when some
    /// modifier asked for it.
    fn orco(&self) -> &[Float3] {
        &[]
    }

    /// Whether there are instances in it (`object_has_geometry_set_instances`).
    fn has_instances(&self) -> bool {
        false
    }
}

/// `ObjectRuntime`, with the members of the DNA struct that evaluation sets on evaluated copies
/// (`base_flag`, `constinv`, the negative scale in `transflag`): there they would make a copy of the
/// struct for every object.
#[derive(Clone)]
pub struct ObjectRuntime {
    pub object_to_world: Float4x4,
    pub world_to_object: Float4x4,
    /// What constraints changed, inverted (`Object.constinv`).
    pub constinv: Float4x4,
    /// Where the line to the parent starts.
    pub parent_display_origin: Float3,
    /// `Object.base_flag` (`eBase_Flag`): how the view layer shows the object.
    pub base_flag: i32,
    pub base_local_view_bits: u16,
    pub local_collections_bits: u16,
    /// `OB_NEG_SCALE` of `Object.transflag`.
    pub is_negative_scale: bool,
    /// The count of the evaluation that changed the transform last, the same for geometry and shading.
    pub last_update_transform: u64,
    pub last_update_geometry: u64,
    pub last_update_shading: u64,
    /// The evaluated geometry or pose (`data_eval`, `geometry_set_eval`, `curve_cache`, `Object.pose`).
    pub data_eval: Option<Arc<dyn EvalData>>,
}

impl Default for ObjectRuntime {
    fn default() -> Self {
        ObjectRuntime {
            object_to_world: Float4x4::IDENTITY,
            world_to_object: Float4x4::IDENTITY,
            constinv: Float4x4::IDENTITY,
            parent_display_origin: [0.0; 3],
            base_flag: 0,
            base_local_view_bits: 0,
            local_collections_bits: 0,
            is_negative_scale: false,
            last_update_transform: 0,
            last_update_geometry: 0,
            last_update_shading: 0,
            data_eval: None,
        }
    }
}

/// `OB_VISIBLE_SELF`.
pub const OB_VISIBLE_SELF: u8 = 1;
/// `OB_VISIBLE_PARTICLES`.
pub const OB_VISIBLE_PARTICLES: u8 = 2;
/// `OB_VISIBLE_INSTANCES`.
pub const OB_VISIBLE_INSTANCES: u8 = 4;

/// `BKE_object_visibility`: what is seen of an object, as its view layer shows it: itself, its
/// particles, the instances it makes.
#[must_use]
pub fn object_visibility(ob: &dna::Object, runtime: &ObjectRuntime, for_render: bool) -> u8 {
    if runtime.base_flag & BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT == 0 {
        return 0;
    }
    // Which components the object has.
    let mut visibility = OB_VISIBLE_SELF;
    if !ob.particlesystem.first_.is_null() {
        visibility |= OB_VISIBLE_INSTANCES | OB_VISIBLE_PARTICLES;
    } else if i32::from(ob.transflag) & OB_DUPLI != 0 {
        visibility |= OB_VISIBLE_INSTANCES;
    }
    if runtime.data_eval.as_ref().is_some_and(|d| d.has_instances()) {
        visibility |= OB_VISIBLE_INSTANCES;
    }
    // Hidden ones that only make instances.
    if visibility & (OB_VISIBLE_PARTICLES | OB_VISIBLE_INSTANCES) != 0 {
        let shown = if for_render { OB_DUPLI_FLAG_RENDER } else { OB_DUPLI_FLAG_VIEWPORT };
        if i32::from(ob.duplicator_visibility_flag) & shown == 0 {
            visibility &= !OB_VISIBLE_SELF;
        }
    }
    visibility
}
