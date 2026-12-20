// SPDX-FileCopyrightText: 2013 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/depsgraph/intern/builder/deg_builder_rna.cc and
// `driver_get_target_property` of source/blender/blenkernel/intern/fcurve_driver.cc (v5.3.1).

//! Which operation stands for a property: where a driver's or an animation's value goes, and what has
//! to be done before a driver reads one.

use super::Base_;
use super::rna_paths::rna_id_pointer;
use crate::depsgraph::Depsgraph;
use crate::node::{NodeType, OperationCode};
use crate::parts::{RnaPointer, RnaProp, RnaType};
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::*;
use dna::{Ptr, bConstraint, bPoseChannel, str_of};

/// `RNAPointerSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    /// The property is written to.
    Entry,
    /// The property is read.
    Exit,
}

/// `RNANodeIdentifier`: an operation, or a whole component without `opcode`.
pub(super) struct NodeIdentifier {
    pub id: IdRef,
    pub kind: NodeType,
    pub component: String,
    pub opcode: Option<OperationCode>,
    pub name: String,
}

/// `rna_prop_affects_parameters_node`: a custom property, which has an operation of its own.
pub(super) fn affects_parameters_node(ptr: &RnaPointer, prop: Option<&RnaProp>) -> bool {
    prop.is_some_and(|p| p.is_idprop) && ptr.kind != RnaType::NodesModifier
}

/// What a driver's context property starts from, by `eDriverTarget_ContextProperty`.
pub(crate) fn context_pointer(main: &Main, graph: &Depsgraph, which: i32) -> Option<RnaPointer> {
    match which {
        DTAR_CONTEXT_PROPERTY_ACTIVE_SCENE => rna_id_pointer(main, graph.scene),
        DTAR_CONTEXT_PROPERTY_ACTIVE_VIEW_LAYER => {
            Some(RnaPointer { owner: graph.scene, data: graph.view_layer, kind: RnaType::ViewLayer })
        }
        _ => None,
    }
}

/// `driver_get_target_property`: what the path of a driver's target starts from.
pub(super) fn driver_target(
    main: &Main,
    graph: &Depsgraph,
    var: &dna::DriverVar,
    target: &dna::DriverTarget,
) -> Option<RnaPointer> {
    if i32::from(var.r#type) == DVAR_TYPE_CONTEXT_PROP {
        return context_pointer(main, graph, target.context_property);
    }
    rna_id_pointer(main, main.find(target.id)?)
}

/// `RNANodeQuery::contains`: whether a word of a path is in a property's name.
fn contains(prop: &str, word: &str) -> bool {
    let Some(at) = prop.find(word) else { return false };
    let is_start = prop.get(..at).is_some_and(|before| before.is_empty() || before.ends_with('.'));
    is_start && prop.get(at + word.len()..).is_some_and(|rest| rest.is_empty() || rest.starts_with(['.', '[']))
}

/// The bone of a pose that has a constraint (`get_pchan_for_constraint`), or one that a target belongs to
/// (`BKE_constraint_find_from_target`).
fn pchan_of_constraint(main: &Main, ob: IdRef, constraint: Ptr) -> Option<String> {
    let data = &main.id(ob)?.data;
    let pose = data.one::<dna::bPose>(data.own::<dna::Object>()?.pose)?;
    let has_target = |con: &bConstraint| {
        let targets = data.one::<dna::bArmatureConstraint>(con.data).map(|c| c.targets);
        targets.is_some_and(|t| data.list::<dna::bConstraintTarget>(t).any(|(at, _)| at == constraint))
    };
    let is_in =
        |p: &bPoseChannel| data.list::<bConstraint>(p.constraints).any(|(at, con)| at == constraint || has_target(con));
    data.list::<bPoseChannel>(pose.chanbase).find(|(_, p)| is_in(p)).map(|(_, p)| str_of(&p.name).into_owned())
}

impl Base_<'_> {
    /// `RNANodeQuery::construct_node_identifier`.
    pub(super) fn node_identifier(
        &mut self,
        ptr: &RnaPointer,
        prop: Option<&RnaProp>,
        source: Source,
    ) -> Option<NodeIdentifier> {
        let pchan_name = |b: &Self| {
            let pchan = b.data(ptr.owner).and_then(|d| d.one::<bPoseChannel>(ptr.data));
            pchan.map(|p| str_of(&p.name).into_owned()).unwrap_or_default()
        };
        let at = |id: IdRef, kind: NodeType, opcode: Option<OperationCode>| {
            Some(NodeIdentifier { id, kind, component: String::new(), opcode, name: String::new() })
        };
        let of_bone = |component: String, opcode: Option<OperationCode>| {
            Some(NodeIdentifier { id: ptr.owner, kind: NodeType::Bone, component, opcode, name: String::new() })
        };
        let own = |kind: NodeType| at(ptr.owner, kind, None);

        if affects_parameters_node(ptr, prop) {
            let name = prop.map(|p| p.identifier.clone()).unwrap_or_default();
            let opcode = Some(OperationCode::IdProperty);
            // Custom properties of bones are in their components, so that others don't wait for them.
            let (kind, component) = if ptr.kind == RnaType::PoseBone {
                (NodeType::Bone, pchan_name(self))
            } else {
                (NodeType::Parameters, String::new())
            };
            return Some(NodeIdentifier { id: ptr.owner, kind, component, opcode, name });
        }
        let word = prop.map_or("", |p| p.identifier.as_str());
        match ptr.kind {
            RnaType::PoseBone => {
                let name = pchan_name(self);
                let opcode = if prop.is_none() {
                    None
                } else if word.starts_with("bbone_") {
                    let has_segments = self.check_pchan_has_bbone(ptr.owner, &name);
                    Some(if has_segments { OperationCode::BoneSegments } else { OperationCode::BoneDone })
                } else if matches!(word, "head" | "tail" | "length") || word.starts_with("matrix") {
                    // The final matrices; nothing is said for writing to them.
                    (source == Source::Exit).then_some(OperationCode::BoneDone)
                } else if word == "hide" {
                    Some(OperationCode::BoneVisibility)
                } else {
                    Some(OperationCode::BoneLocal)
                };
                return of_bone(name, opcode);
            }
            RnaType::Bone => {
                // Through the armature, also when the path came from the object.
                let mut id = ptr.owner;
                if &self.code(id) == b"OB" {
                    id = self.own::<dna::Object>(id).and_then(|o| self.find(o.data))?;
                }
                return at(id, NodeType::Armature, Some(OperationCode::ArmatureEval));
            }
            RnaType::Constraint | RnaType::ConstraintTarget => {
                return match pchan_of_constraint(self.main, ptr.owner, ptr.data) {
                    Some(name) => of_bone(name, Some(OperationCode::BoneLocal)),
                    None => at(ptr.owner, NodeType::Transform, Some(OperationCode::TransformLocal)),
                };
            }
            RnaType::Modifier | RnaType::NodesModifier
                if contains(word, "show_viewport") || contains(word, "show_render") =>
            {
                return at(ptr.owner, NodeType::Geometry, Some(OperationCode::Visibility));
            }
            RnaType::Modifier | RnaType::NodesModifier | RnaType::GeometryPart => {
                return geometry_part(ptr.owner, source);
            }
            _ if prop.is_some_and(|p| p.force_geometry_eval) => return geometry_part(ptr.owner, source),
            RnaType::Object if prop.is_some() => {
                const TRANSFORM: [&str; 15] = [
                    "location",
                    "matrix_basis",
                    "matrix_channel",
                    "matrix_inverse",
                    "matrix_local",
                    "matrix_parent_inverse",
                    "matrix_world",
                    "rotation_axis_angle",
                    "rotation_euler",
                    "rotation_mode",
                    "rotation_quaternion",
                    "scale",
                    "delta_location",
                    "delta_rotation_euler",
                    "delta_rotation_quaternion",
                ];
                if TRANSFORM.iter().any(|w| contains(word, w)) || contains(word, "delta_scale") {
                    return own(NodeType::Transform);
                }
                // The object's data, as text objects have on their surface.
                if contains(word, "data") {
                    return own(NodeType::Geometry);
                }
                if matches!(word, "hide_viewport" | "hide_render") {
                    return own(NodeType::ObjectFromLayer);
                }
                if word == "dimensions" {
                    return at(ptr.owner, NodeType::Parameters, Some(OperationCode::Dimensions));
                }
            }
            RnaType::ShapeKey => {
                let block = self.data(ptr.owner).and_then(|d| d.one::<dna::KeyBlock>(ptr.data));
                return Some(NodeIdentifier {
                    id: ptr.owner,
                    kind: NodeType::Parameters,
                    component: String::new(),
                    opcode: Some(OperationCode::ParametersEval),
                    name: block.map(|b| str_of(&b.name).into_owned()).unwrap_or_default(),
                });
            }
            RnaType::Key | RnaType::GeometryElement => return own(NodeType::Geometry),
            RnaType::Strip => return own(NodeType::Sequencer),
            RnaType::NodeSocket => return own(NodeType::NtreeOutput),
            RnaType::ShaderNode => return own(NodeType::Shading),
            RnaType::ImageUser if &self.code(ptr.owner) == b"NT" => {
                return at(ptr.owner, NodeType::ImageAnimation, Some(OperationCode::ImageAnimation));
            }
            RnaType::SceneCompositorEffect if &self.code(ptr.owner) == b"SC" => {
                return at(ptr.owner, NodeType::Compositor, Some(OperationCode::CompositorEval));
            }
            _ => {}
        }
        // All unknown data.
        prop?;
        at(ptr.owner, NodeType::Parameters, Some(OperationCode::ParametersEval))
    }
}

/// Meshes, modifiers and other parts of geometry: written to before the geometry is evaluated, read
/// as parameters.
fn geometry_part(id: IdRef, source: Source) -> Option<NodeIdentifier> {
    let (kind, opcode) = match source {
        Source::Entry => (NodeType::Geometry, None),
        Source::Exit => (NodeType::Parameters, Some(OperationCode::ParametersEval)),
    };
    Some(NodeIdentifier { id, kind, component: String::new(), opcode, name: String::new() })
}
