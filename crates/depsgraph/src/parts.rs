// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What other parts of the program do for the graph, each behind a trait, so that they plug in from
//! their own crates: animation, poses and constraints, geometry with its modifiers. [`Parts::default`] has what there is until then; each trait says what it waits for.

use crate::anim::DnaAnimation;
use crate::depsgraph::{Depsgraph, EvalId};
use crate::node::EvalOp;
use crate::rig::{DnaRig, EvalCurveData};
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::object_runtime::EvalData;
use blenlib::Float3;
use dna::Ptr;
use std::any::Any;
use std::sync::Arc;

/// What an evaluation step gets to look at.
#[derive(Clone, Copy)]
pub struct EvalContext<'g> {
    pub graph: &'g Depsgraph,
    /// The originals.
    pub main: &'g Main,
}

/// `PointerRNA`: some data of an ID with its type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RnaPointer {
    /// `owner_id`.
    pub owner: IdRef,
    pub data: Ptr,
    pub kind: RnaType,
}

/// `StructRNA`, as far as the graph tells them apart (`RNANodeQuery::construct_node_identifier`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RnaType {
    Object,
    PoseBone,
    Bone,
    Constraint,
    ConstraintTarget,
    Modifier,
    NodesModifier,
    Scene,
    ViewLayer,
    SceneCompositorEffect,
    ShapeKey,
    Key,
    /// Meshes, splines, text boxes, lattice points, shader effects...: anything in it is geometry.
    GeometryPart,
    /// Curves with their points, vertices, edges, corners and faces: the whole is geometry.
    GeometryElement,
    /// Strips of the sequencer, their modifiers, transforms and the like.
    Strip,
    NodeSocket,
    ShaderNode,
    ImageUser,
    /// Anything else.
    Other,
}

/// `PropertyRNA`, as far as the graph asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RnaProp {
    pub identifier: String,
    /// `RNA_property_is_idprop`: a custom property.
    pub is_idprop: bool,
    /// `PROP_FORCE_GEOMETRY_EVAL`.
    pub force_geometry_eval: bool,
    /// `RNA_property_array_check`.
    pub is_array: bool,
    /// Boolean or enum: several can be bits of one number.
    pub is_bits: bool,
}

/// Animation and drivers (`BKE_animsys_eval_*`).
pub trait Animation: Send + Sync {
    /// `BKE_animsys_eval_animdata`: the Action and NLA of an ID.
    fn eval_animdata(&self, cx: &EvalContext<'_>, id_node: u32);
    /// `BKE_animsys_eval_driver`: one driver of an ID.
    fn eval_driver(&self, cx: &EvalContext<'_>, id_node: u32, driver: u32);
    /// The values that animation and drivers gave an evaluated ID, for the original. Called after the
    /// evaluation for every ID it went through, when the graph is the active one
    /// (`animsys_write_orig_anim_rna`).
    fn write_back(&self, _eval: &EvalId, _main: &mut Main, _id: IdRef) {}
}

/// Constraints and poses: [`DnaRig`].
pub trait Rig: Send + Sync {
    /// `BKE_object_eval_constraints`: solves the constraints of an object, whose matrix is in
    /// `object.object_to_world`.
    fn object_constraints(&self, _cx: &EvalContext<'_>, _id_node: u32) {}
    /// One of the steps `Pose...` of an armature object.
    fn pose(&self, _cx: &EvalContext<'_>, _id_node: u32, _op: EvalOp) {}
}

/// Evaluated geometry (`BKE_object_handle_data_update`).
///
/// Meshes go through their modifiers ([`crate::mesh_data_update`]). **Waits for** curves as geometry (bevels,
/// paths) and geometry nodes: they share the original's.
pub trait Geometry: Send + Sync {
    /// The geometry of an evaluated object, with its modifiers. `ob` is the object; `data` its
    /// evaluated data.
    fn object_geometry(&self, _cx: &EvalContext<'_>, _ob: &EvalId, data: Option<&EvalId>) -> Option<Arc<dyn EvalData>> {
        Some(Arc::new(OriginalGeometry { data: data?.data.clone() }))
    }
    /// The geometry of object data before any object: `BKE_mesh_eval_geometry`,
    /// `BKE_curve_eval_geometry` and the like.
    fn data_geometry(&self, _cx: &EvalContext<'_>, _id_node: u32, _op: EvalOp) {}
}

/// The parts a graph works with.
#[derive(Clone)]
pub struct Parts {
    pub animation: Arc<dyn Animation>,
    pub rig: Arc<dyn Rig>,
    pub geometry: Arc<dyn Geometry>,
}

impl Default for Parts {
    fn default() -> Parts {
        let animation = Arc::new(DnaAnimation::default());
        let rig = DnaRig { animation: Arc::clone(&animation) };
        Parts { animation, rig: Arc::new(rig), geometry: Arc::new(DnaGeometry) }
    }
}

/// Geometry of the running program's data.
struct DnaGeometry;

impl Geometry for DnaGeometry {
    fn object_geometry(&self, cx: &EvalContext<'_>, ob: &EvalId, data: Option<&EvalId>) -> Option<Arc<dyn EvalData>> {
        let data = data?.data.clone();
        if &data.code == b"ME" {
            return Some(Arc::new(crate::mesh_data_update::mesh_build_data(cx, ob, &data)));
        }
        if &data.code == b"CU"
            && let Some(curve) = EvalCurveData::new(cx, &ob.data, &data)
        {
            return Some(Arc::new(curve));
        }
        if &data.code == b"MB" {
            return Some(Arc::new(crate::mball::EvalMballData::new(cx, ob, &data)));
        }
        Some(Arc::new(OriginalGeometry { data }))
    }
}

/// Geometry without modifiers: the data as it is, shared.
pub struct OriginalGeometry {
    pub data: IdData,
}

impl EvalData for OriginalGeometry {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn mesh(&self) -> Option<blenkernel::Mesh<'_>> {
        crate::geometry::mesh(&self.data)
    }

    fn uv_map(&self) -> &[[f32; 2]] {
        self.data.own::<dna::Mesh>().filter(|_| &self.data.code == b"ME").map_or(&[], |mesh| {
            crate::geometry::mesh_attribute(&self.data, mesh, &self.data.string(mesh.default_uv_map_attribute))
        })
    }

    fn parent_vertex(&self, nr: i32, _use_evaluated_indices: bool) -> Option<Float3> {
        // Points are as many as they were: both kinds of numbers are the same.
        let nr = usize::try_from(nr).ok()?;
        match &self.data.code {
            b"ME" => {
                let mesh = self.data.own::<dna::Mesh>()?;
                crate::geometry::positions(&self.data, mesh).get(nr).copied()
            }
            b"LT" => {
                let lt = self.data.own::<dna::Lattice>()?;
                self.data.all::<dna::BPoint>(lt.def).get(nr).map(|p| [p.vec[0], p.vec[1], p.vec[2]])
            }
            b"CU" => crate::geometry::curve_point(&self.data, nr),
            _ => None,
        }
    }
}
