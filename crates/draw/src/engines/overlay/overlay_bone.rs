// SPDX-FileCopyrightText: 2005-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// `UnifiedBonePtr` from source/blender/draw/engines/overlay/overlay_armature.cc, and who is visible
// from source/blender/animrig/ANIM_armature.hh and ANIM_bone_collections.hh (v5.3.1).

//! The bones of an armature as the overlays need them, posed or at rest, from the evaluated object.
//!
//! **Until the kernel's armatures are used here** (`blenkernel::armature`) bendy bones are straight.

use super::overlay_object::empty_type;
use blenkernel::bmain::IdData;
use blenkernel::scene::{DisplayScene, PosedBone};
use blenlib::{Float3x3, Float4x4};
use dna::Ptr;
use std::collections::HashSet;

/// `Bone.flag`.
pub mod bone_flag {
    pub const SELECTED: i64 = 1 << 0;
    pub const ROOTSEL: i64 = 1 << 1;
    pub const TIPSEL: i64 = 1 << 2;
    pub const CONNECTED: i64 = 1 << 4;
    /// Only while drawing.
    pub const DRAW_ACTIVE: i64 = 1 << 8;
    pub const HIDDEN_A: i64 = 1 << 10;
    pub const NO_DEFORM: i64 = 1 << 12;
    pub const DRAWWIRE: i64 = 1 << 17;
}

/// `bArmature.flag`.
pub mod armature_flag {
    pub const DRAWAXES: i64 = 1 << 2;
    pub const DRAWNAMES: i64 = 1 << 3;
    pub const DRAW_RELATION_FROM_HEAD: i64 = 1 << 5;
    pub const BCOLL_SOLO_ACTIVE: i64 = 1 << 6;
    pub const NO_CUSTOM: i64 = 1 << 10;
    pub const COL_CUSTOM: i64 = 1 << 11;
}

/// `eArmature_Drawtype`.
pub mod bone_draw_type {
    pub const ARMATURE_DEFINED: i64 = -1;
    pub const OCTA: i64 = 0;
    pub const STICK: i64 = 1;
    pub const B_BONE: i64 = 2;
    pub const ENVELOPE: i64 = 3;
    pub const WIRE: i64 = 4;
}

/// `bPoseChannel.constflag`.
pub mod const_flag {
    pub const HAS_IK: i64 = 1 << 0;
    pub const HAS_CONST: i64 = 1 << 1;
    pub const HAS_NO_TARGET: i64 = 1 << 3;
    pub const HAS_SPLINEIK: i64 = 1 << 5;
}

/// `bPoseChannel.ikflag`.
pub mod ik_flag {
    pub const XLIMIT: i64 = 1 << 3;
    pub const ZLIMIT: i64 = 1 << 5;
}

/// `ThemeWireColor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WireColor {
    pub solid: [u8; 4],
    pub select: [u8; 4],
    pub active: [u8; 4],
    /// Constraints show in it too (`TH_WIRECOLOR_CONSTCOLS`).
    pub constraints: bool,
}

/// Which colours a bone has: none of its own, one of the theme's sets (from 1), or its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BoneColor {
    #[default]
    Default,
    Theme(usize),
    Custom(WireColor),
}

/// The shape of an object instead of a bone's own.
#[derive(Debug, Clone, PartialEq)]
pub struct CustomShape {
    /// Mesh block, or the kind and size of an empty.
    pub kind: CustomShapeKind,
    /// The bone's space times the shape's place in it, as long as the bone.
    pub mat: Float4x4,
    pub wire_width: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CustomShapeKind {
    Mesh(u32),
    Empty { drawtype: i64, drawsize: f32 },
}

/// A line of a chain that inverse kinematics moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IkLine {
    pub start: [f32; 3],
    pub end: [f32; 3],
    pub is_spline: bool,
}

/// What only a posed bone has.
#[derive(Debug, Clone, PartialEq)]
pub struct PoseBone {
    pub constflag: i64,
    pub ikflag: i64,
    pub limitmin: [f32; 3],
    pub limitmax: [f32; 3],
    /// Where the limits of its rotation are drawn (without the armature's place).
    pub limit_space: Float4x4,
    pub custom: Option<CustomShape>,
    /// With any custom shape object (`pchan->custom`): `custom_tx`'s pose, else its own, which the
    /// axes are drawn in without the shape's scale (`draw_axes`).
    pub custom_axes: Option<Float4x4>,
    pub ik_lines: Vec<IkLine>,
    /// It or its parent is selected, so the line between them is shown.
    pub show_relation: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bone {
    pub name: String,
    /// [`bone_flag`], with what is selected in the pose.
    pub flag: i64,
    pub parent: Option<usize>,
    /// The bone's space in the armature's.
    pub mat: Float4x4,
    pub head: [f32; 3],
    pub tail: [f32; 3],
    pub length: f32,
    pub width: [f32; 2],
    pub rad_head: f32,
    pub rad_tail: f32,
    pub dist: f32,
    pub segments: usize,
    pub drawtype: i64,
    pub color: BoneColor,
    pub is_visible: bool,
    pub is_active: bool,
    /// `None` in edit mode.
    pub pose: Option<PoseBone>,
}

/// An armature object.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ArmatureData {
    pub flag: i64,
    pub drawtype: i64,
    pub axes_position: f32,
    pub bones: Vec<Bone>,
}

impl ArmatureData {
    /// Whether bones are drawn as other objects.
    #[must_use]
    pub fn has_shapes(&self) -> bool {
        self.bones.iter().any(|b| b.pose.as_ref().is_some_and(|p| p.custom_axes.is_some()))
    }

    /// Mesh blocks that bones are shown as.
    pub fn custom_meshes(&self) -> impl Iterator<Item = u32> + '_ {
        self.bones.iter().filter_map(|b| match b.pose.as_ref()?.custom.as_ref()?.kind {
            CustomShapeKind::Mesh(m) => Some(m),
            CustomShapeKind::Empty { .. } => None,
        })
    }
}

fn read_color(c: &dna::BoneColor) -> BoneColor {
    match c.palette_index {
        0 => BoneColor::Default,
        n if n > 0 => BoneColor::Theme(n as usize),
        _ => BoneColor::Custom(WireColor {
            solid: c.custom.solid,
            select: c.custom.select,
            active: c.custom.active,
            constraints: c.custom.flag & 1 != 0,
        }),
    }
}

/// The bones that are in collections, and those in one that is shown.
fn bone_collections(data: &IdData, arm: &dna::bArmature) -> (HashSet<Ptr>, HashSet<Ptr>) {
    const VISIBLE: u8 = 1 << 0;
    const ANCESTORS_VISIBLE: u8 = 1 << 3;
    const SOLO: u8 = 1 << 4;
    let is_solo = i64::from(arm.flag) & armature_flag::BCOLL_SOLO_ACTIVE != 0;
    let (mut any, mut shown) = (HashSet::new(), HashSet::new());
    for collection in data.array::<Ptr>(arm.collection_array, arm.collection_array_num) {
        let Some(c) = data.one::<dna::BoneCollection>(*collection) else { continue };
        let is_visible = if is_solo {
            c.flags & SOLO != 0
        } else {
            c.flags & (VISIBLE | ANCESTORS_VISIBLE) == VISIBLE | ANCESTORS_VISIBLE
        };
        for (_, member) in data.list::<dna::BoneCollectionMember>(c.bones) {
            any.insert(member.bone);
            if is_visible {
                shown.insert(member.bone);
            }
        }
    }
    (any, shown)
}

impl ArmatureData {
    /// Reads the evaluated armature `arm` of the evaluated object `ob`, as it is at rest for the edit
    /// mode. `posed`, the pose the depsgraph evaluated, takes the place of the one in the object.
    #[must_use]
    pub fn read(scene: &DisplayScene, ob: &IdData, arm: &IdData, is_edit: bool, posed: Option<&[PosedBone]>) -> Self {
        let Some(armature) = arm.own::<dna::bArmature>() else { return Self::default() };
        let mut bones: Vec<Bone> = Vec::new();
        let (in_any, in_shown) = bone_collections(arm, armature);
        // Parents before children, as `BKE_armature_foreach_bone` visits them.
        let mut stack: Vec<(Ptr, &dna::Bone, Option<usize>)> = Vec::new();
        let list = |of| arm.list::<dna::Bone>(of).collect::<Vec<_>>().into_iter().rev();
        stack.extend(list(armature.bonebase).map(|(at, b)| (at, b, None)));
        let mut rest: Vec<Float3x3> = Vec::new();
        while let Some((at, b, parent)) = stack.pop() {
            let index = bones.len();
            let in_collection = !in_any.contains(&at) || in_shown.contains(&at);
            let flag = i64::from(b.flag);
            rest.push(Float3x3(b.bone_mat));
            bones.push(Bone {
                name: dna::str_of(&b.name).into_owned(),
                flag,
                parent,
                mat: Float4x4(b.arm_mat),
                head: b.arm_head,
                tail: b.arm_tail,
                length: b.length,
                width: [b.xwidth, b.zwidth],
                rad_head: b.rad_head,
                rad_tail: b.rad_tail,
                dist: b.dist,
                segments: usize::try_from(b.segments).unwrap_or(1).max(1),
                drawtype: i64::from(b.drawtype),
                color: read_color(&b.color),
                is_visible: in_collection && (!is_edit || flag & bone_flag::HIDDEN_A == 0),
                is_active: armature.act_bone == at,
                pose: None,
            });
            stack.extend(list(b.childbase).map(|(at, c)| (at, c, Some(index))));
        }
        let pose = ob.own::<dna::Object>().and_then(|o| ob.one::<dna::bPose>(o.pose));
        if let Some(pose) = pose.filter(|_| !is_edit) {
            read_pose(scene, ob, pose, &mut bones, &rest, posed);
        }
        Self {
            flag: i64::from(armature.flag),
            drawtype: i64::from(armature.drawtype),
            axes_position: armature.axes_position,
            bones,
        }
    }
}

/// Moves `bones` to where the pose has them.
fn read_pose(
    scene: &DisplayScene,
    ob: &IdData,
    pose: &dna::bPose,
    bones: &mut [Bone],
    rest: &[Float3x3],
    posed: Option<&[PosedBone]>,
) {
    const POSE_SELECTED: i16 = 1 << 6;
    const DRAW_HIDDEN: u8 = 1 << 1;
    const DRAW_NO_CUSTOM_BONE_SIZE: u8 = 1 << 0;
    let channels: Vec<(Ptr, &dna::bPoseChannel)> = ob.list(pose.chanbase).collect();
    let by_name = |n: &str| channels.iter().find(|(_, c)| dna::str_of(&c.name) == n);
    let found: Vec<Option<&(Ptr, &dna::bPoseChannel)>> = bones.iter().map(|b| by_name(&b.name)).collect();
    let selected: Vec<bool> = found.iter().map(|c| c.is_some_and(|(_, c)| c.flag & POSE_SELECTED != 0)).collect();
    let evaluated: Vec<Option<&PosedBone>> =
        bones.iter().map(|b| posed.and_then(|p| p.iter().find(|e| e.name == b.name))).collect();
    let mats: Vec<Float4x4> = found
        .iter()
        .zip(&evaluated)
        .map(|(c, e)| match e {
            Some(e) => e.pose_mat,
            None => c.map_or(Float4x4::IDENTITY, |(_, c)| Float4x4(c.pose_mat)),
        })
        .collect();
    let ends: Vec<([f32; 3], [f32; 3])> = found
        .iter()
        .zip(&evaluated)
        .map(|(c, e)| match e {
            Some(e) => (e.head, e.tail),
            None => c.map_or_else(Default::default, |(_, c)| (c.pose_head, c.pose_tail)),
        })
        .collect();
    let parents: Vec<Option<usize>> = bones.iter().map(|b| b.parent).collect();
    let no_rest = Float4x4::IDENTITY.to_3x3();
    for (index, (bone, c)) in bones.iter_mut().zip(&found).enumerate() {
        let Some((_, c)) = c else {
            bone.is_visible = false;
            continue;
        };
        let is_selected = |i: usize| selected.get(i).copied().unwrap_or(false);
        let drawflag = c.drawflag;
        bone.is_visible &= drawflag & DRAW_HIDDEN == 0;
        bone.flag = (bone.flag & !bone_flag::SELECTED) | (i64::from(is_selected(index)) * bone_flag::SELECTED);
        bone.mat = mats.get(index).copied().unwrap_or(Float4x4::IDENTITY);
        (bone.head, bone.tail) = ends.get(index).copied().unwrap_or_default();
        let own = read_color(&c.color);
        if own != BoneColor::Default {
            bone.color = own;
        }

        // `bone_mat = pchan->custom_tx ? pchan->custom_tx->pose_mat : pchan->pose_mat`: the other
        // channel's pose is the evaluated one when the depsgraph gave one (`mats`), by its name.
        let shape = scene.evaluated_id(c.custom).and_then(|e| e.data.own::<dna::Object>());
        let custom_axes = shape.map(|_| {
            let at = found.iter().position(|f| f.is_some_and(|(at, _)| *at == c.custom_tx));
            at.and_then(|i| mats.get(i).copied()).unwrap_or(bone.mat)
        });
        let custom = shape.and_then(|shape| {
            const OB_EMPTY: i16 = 0;
            const OB_MESH: i16 = 1;
            let kind = match shape.r#type {
                OB_MESH => CustomShapeKind::Mesh(scene.evaluated_id(shape.data)?.block?),
                OB_EMPTY if i64::from(shape.empty_drawtype) != empty_type::IMAGE => {
                    CustomShapeKind::Empty { drawtype: i64::from(shape.empty_drawtype), drawsize: shape.empty_drawsize }
                }
                _ => return None,
            };
            // `draw_bone_update_disp_matrix_custom_shape`
            let length = if drawflag & DRAW_NO_CUSTOM_BONE_SIZE != 0 { 1.0 } else { bone.length };
            let base = custom_axes.unwrap_or(bone.mat);
            const ROT_MODE_XYZ: i32 = 1;
            let turn = blenlib::math_rotation::eulo_to_mat3(c.custom_rotation_euler, ROT_MODE_XYZ).to_4x4();
            let mat = base.translated(c.custom_translation).mul(&turn);
            Some(CustomShape {
                kind,
                mat: mat.rescaled(c.custom_scale_xyz.map(|s| s * length)),
                wire_width: c.custom_shape_wire_width,
            })
        });

        // `draw_bone_degrees_of_freedom`
        let mut limit_space = Float4x4::IDENTITY.translated(bone.mat.location());
        if let Some(parent) = bone.parent.and_then(|p| mats.get(p)) {
            limit_space = limit_space.mul(&parent.with_location([0.0; 3]));
        }
        limit_space = limit_space.mul(&rest.get(index).copied().unwrap_or(no_rest).to_4x4());
        let scale = bone.length * c.scale[1];
        limit_space = limit_space.mul(&Float4x4::from_scale([scale, -scale, scale]));

        bone.pose = Some(PoseBone {
            constflag: i64::from(c.constflag),
            ikflag: i64::from(c.ikflag),
            limitmin: c.limitmin,
            limitmax: c.limitmax,
            limit_space,
            custom,
            custom_axes,
            ik_lines: ik_lines(ob, c, index, &parents, &ends),
            show_relation: is_selected(index) || bone.parent.is_some_and(is_selected),
        });
    }
}

/// `pchan_draw_ik_lines`: from a bone's tail to the head of the chain that its constraints move.
fn ik_lines(
    ob: &IdData,
    c: &dna::bPoseChannel,
    bone: usize,
    parents: &[Option<usize>],
    ends: &[([f32; 3], [f32; 3])],
) -> Vec<IkLine> {
    const IK_TIP: i16 = 1 << 0;
    let mut lines = Vec::new();
    let parent = |i: usize| parents.get(i).copied().flatten();
    for (_, con) in ob.list::<dna::bConstraint>(c.constraints).filter(|(_, con)| con.enforce != 0.0) {
        let (ik, spline) =
            (ob.one::<dna::bKinematicConstraint>(con.data), ob.one::<dna::bSplineIKConstraint>(con.data));
        let is_spline = spline.is_some();
        let (mut at, length) = match (ik, spline) {
            (Some(d), _) => (if d.flag & IK_TIP != 0 { Some(bone) } else { parent(bone) }, d.rootbone),
            (_, Some(d)) => (Some(bone), d.chainlen),
            _ => continue,
        };
        let Some(start) = at.and_then(|i| ends.get(i)).map(|(_, tail)| *tail) else { continue };
        let mut count = 0;
        while let Some(next) = at.and_then(parent) {
            count += 1;
            if count == length || (!is_spline && count > 255) {
                break;
            }
            at = Some(next);
        }
        if is_spline && at == Some(bone) {
            continue;
        }
        if let Some((head, _)) = at.and_then(|i| ends.get(i)) {
            lines.push(IkLine { start, end: *head, is_spline });
        }
    }
    lines
}
