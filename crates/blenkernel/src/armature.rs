// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/armature.cc (v5.3.1): bones, their spaces, bendy
// bones and poses. Bone collections, drawing bounds and edit bones are not ported yet.

//! Armatures and poses: bones at rest, the same bones posed, the spaces between a bone and its
//! parent, and bendy bones.
//!
//! The bones of an armature are in one list, parents before children, in the order the original
//! visits them (`BKE_armature_foreach_bone`). A pose has one channel for each bone in the same
//! order, so that one number means both.

use crate::anim_enums::{ROT_MODE_AXISANGLE, ROT_MODE_QUAT};
use crate::armature_shared::SharedPose;
use crate::armature_update::SplineIkTree;
use crate::constraint::{Constraint, ConstraintData, constraints_read};
use crate::id_read::IdReader;
use crate::ikplugin::PoseTree;
use crate::rig_enums::*;
use blenlib::math_base::{clamp_i, interpf, max_ff};
use blenlib::math_geom::cubic_tangent_factor_circle_v3;
use blenlib::math_rotation::{
    DualQuat, Quat, axis_angle_normalized_to_mat3, axis_angle_to_eulo, axis_angle_to_mat3, axis_angle_to_quat,
    eulo_to_axis_angle, eulo_to_mat3, eulo_to_quat, mat3_normalized_to_compatible_eulo, mat3_normalized_to_eulo,
    mat3_normalized_to_quat, mat3_to_axis_angle, mat3_to_compatible_eulo, mat3_to_quat, mat4_to_dquat, normalize_qt,
    quat_split_swing_and_twist, quat_to_axis_angle, quat_to_eulo, quat_to_mat3,
};
use blenlib::math_vector::{
    dot_v3, interp_v3, invert_v3_safe, len_squared_v3, len_v3v3, madd_v3_fl, mul_v3_fl, mul_v3_v3, negate_v3,
    normalize_v3,
};
use blenlib::{Float3, Float3x3, Float4x4, add_v3, len_v3, sub_v3};
use bytemuck::Zeroable;
use dna::{Ptr, str_of};
use rustc_hash::FxHashMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, LazyLock};

/// The most segments a bendy bone can have.
pub const MAX_BBONE_SUBDIV: usize = 32;

/// `Bone`: a bone at rest. The numbers are those of the file's struct; links are indices.
#[derive(Clone)]
pub struct Bone {
    pub name: String,
    pub parent: Option<usize>,
    /// The handles of a bendy bone that has its own (`bbone_prev`, `bbone_next`).
    pub bbone_prev: Option<usize>,
    pub bbone_next: Option<usize>,
    pub arm_mat: Float4x4,
    dna: Box<dna::Bone>,
}

impl Deref for Bone {
    type Target = dna::Bone;

    fn deref(&self) -> &dna::Bone {
        &self.dna
    }
}

impl DerefMut for Bone {
    fn deref_mut(&mut self) -> &mut dna::Bone {
        &mut self.dna
    }
}

impl Bone {
    /// A bone from the file's struct, without its links to other bones but the parent.
    #[must_use]
    pub fn new(dna: dna::Bone, parent: Option<usize>) -> Bone {
        Bone {
            name: str_of(&dna.name).into_owned(),
            parent,
            bbone_prev: None,
            bbone_next: None,
            arm_mat: Float4x4(dna.arm_mat),
            dna: Box::new(dna),
        }
    }

    /// The number of bendy segments that can be made.
    #[must_use]
    pub fn segments(&self) -> usize {
        usize::try_from(self.dna.segments).unwrap_or(0).min(MAX_BBONE_SUBDIV)
    }
}

/// `bArmature`.
#[derive(Clone)]
pub struct Armature {
    pub name: String,
    pub bones: Vec<Bone>,
    /// `eArmature_Flag`.
    pub flag: i32,
    by_name: FxHashMap<String, usize>,
    none: Bone,
}

impl Armature {
    /// Reads the armature in an ID block with code `AR`.
    #[must_use]
    pub fn read(r: &IdReader<'_>, name: &str, arm: &dna::bArmature) -> Armature {
        let mut bones = Vec::new();
        let mut at = FxHashMap::default();
        // `visit_bone_and_descendants`.
        let mut stack: Vec<_> = r.list::<dna::Bone>(arm.bonebase).into_iter().rev().map(|b| (b, None)).collect();
        while let Some(((ptr, bone), parent)) = stack.pop() {
            if at.contains_key(&ptr) {
                continue;
            }
            let i = bones.len();
            at.insert(ptr, i);
            stack.extend(r.list::<dna::Bone>(bone.childbase).into_iter().rev().map(|b| (b, Some(i))));
            bones.push(Bone::new(bone, parent));
        }
        for b in &mut bones {
            b.bbone_prev = at.get(&b.dna.bbone_prev).copied();
            b.bbone_next = at.get(&b.dna.bbone_next).copied();
        }
        Armature::from_bones(name, bones, arm.flag)
    }

    /// An armature of these bones, parents before children, in the order
    /// `BKE_armature_foreach_bone` visits them.
    #[must_use]
    pub fn from_bones(name: &str, bones: Vec<Bone>, flag: i32) -> Armature {
        let by_name = bones.iter().enumerate().map(|(i, b)| (b.name.clone(), i)).collect();
        Armature { name: name.to_owned(), bones, flag, by_name, none: Bone::new(Zeroable::zeroed(), None) }
    }

    /// The bone with an index; an empty one when there is none.
    #[must_use]
    pub fn bone(&self, i: usize) -> &Bone {
        self.bones.get(i).unwrap_or(&self.none)
    }

    /// `BKE_armature_find_bone_name`.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<usize> {
        self.by_name.get(name).copied()
    }

    /// `BKE_armature_where_is`: the rest matrices of all bones from their ends and roll.
    pub fn where_is(&mut self) {
        for i in 0..self.bones.len() {
            self.where_is_bone(i);
        }
    }

    /// `BKE_armature_where_is_bone`, for one bone whose parent is done.
    pub fn where_is_bone(&mut self, i: usize) {
        let Some(mut b) = self.bones.get(i).cloned() else { return };
        let vec = sub_v3(b.tail, b.head);
        b.length = len_v3(vec);
        b.bone_mat = vec_roll_to_mat3(vec, b.roll).0;
        // A new bone.
        if b.xwidth == 0.0 {
            (b.xwidth, b.zwidth, b.dna.segments) = (0.1, 0.1, 1);
        }
        b.arm_mat = match b.parent {
            Some(p) => self.bone(p).arm_mat.mul(&self.offset_matrix(&b)),
            None => Float3x3(b.bone_mat).to_4x4().with_location(b.head),
        };
        self.set_bone(i, b);
    }

    /// Puts a bone in the place of another of the same name.
    pub fn set_bone(&mut self, i: usize, bone: Bone) {
        if let Some(to) = self.bones.get_mut(i) {
            *to = bone;
        }
    }

    /// `BKE_bone_offset_matrix_get`: a bone at rest in the space of its parent, with the parent's
    /// length.
    #[must_use]
    pub fn offset_matrix(&self, bone: &Bone) -> Float4x4 {
        let length = bone.parent.map_or(0.0, |p| self.bone(p).length);
        Float3x3(bone.bone_mat).to_4x4().with_location([bone.head[0], bone.head[1] + length, bone.head[2]])
    }
}

/// `bPoseChannel_BBoneSegmentBoundary`.
#[derive(Clone, Copy, Default)]
pub struct BBoneSegmentBoundary {
    pub point: Float3,
    pub plane_normal: Float3,
    pub plane_offset: f32,
    pub depth_scale: f32,
}

/// What is calculated once for the segments of a bendy bone (the `bbone_*` members of
/// `bPoseChannel_Runtime`).
#[derive(Clone, Default)]
pub struct BBoneCache {
    /// The joints between the segments (one more than there are segments), in the bone's space: at
    /// rest, and posed.
    pub rest_mats: Vec<Float4x4>,
    pub pose_mats: Vec<Float4x4>,
    /// First the inverse of the bone's rest matrix, then the deformation at each joint.
    pub deform_mats: Vec<Float4x4>,
    pub dual_quats: Vec<DualQuat>,
    /// Only for bones that map points along their curve.
    pub boundaries: Vec<BBoneSegmentBoundary>,
    pub arc_length_reciprocal: f32,
}

impl BBoneCache {
    /// How many segments it was made for.
    #[must_use]
    pub fn segments(&self) -> usize {
        self.pose_mats.len().saturating_sub(1)
    }
}

/// `bPoseChannel`: a bone posed. The numbers are those of the file's struct; links are indices.
#[derive(Clone)]
pub struct PoseChannel {
    pub name: String,
    pub parent: Option<usize>,
    pub child: Option<usize>,
    pub bbone_prev: Option<usize>,
    pub bbone_next: Option<usize>,
    pub constraints: Vec<Constraint>,
    /// The posed bone in the armature's space.
    pub pose_mat: Float4x4,
    /// Its own transform while it is evaluated, then the change from rest to pose.
    pub chan_mat: Float4x4,
    /// The inverse of what the constraints changed.
    pub constinv: Float4x4,
    pub pose_head: Float3,
    pub pose_tail: Float3,
    pub deform_dual_quat: DualQuat,
    pub bbone: Option<Box<BBoneCache>>,
    dna: Box<dna::bPoseChannel>,
}

impl Deref for PoseChannel {
    type Target = dna::bPoseChannel;

    fn deref(&self) -> &dna::bPoseChannel {
        &self.dna
    }
}

impl DerefMut for PoseChannel {
    fn deref_mut(&mut self) -> &mut dna::bPoseChannel {
        &mut self.dna
    }
}

/// `OB_LOCK_*` of one kind of transform.
fn set_unlocked<const N: usize>(flags: i16, locks: [i16; N], to: &mut [f32; N], from: [f32; N]) {
    for ((to, from), lock) in to.iter_mut().zip(from).zip(locks) {
        if flags & lock == 0 {
            *to = from;
        }
    }
}

const LOCK_ROT: [i16; 3] = [OB_LOCK_ROTX, OB_LOCK_ROTY, OB_LOCK_ROTZ];

impl PoseChannel {
    pub(crate) fn new(dna: dna::bPoseChannel) -> PoseChannel {
        PoseChannel {
            name: str_of(&dna.name).into_owned(),
            parent: None,
            child: None,
            bbone_prev: None,
            bbone_next: None,
            constraints: Vec::new(),
            pose_mat: Float4x4(dna.pose_mat),
            chan_mat: Float4x4(dna.chan_mat),
            constinv: Float4x4(dna.constinv),
            pose_head: dna.pose_head,
            pose_tail: dna.pose_tail,
            deform_dual_quat: DualQuat::default(),
            bbone: None,
            dna: Box::new(dna),
        }
    }

    /// The list its constraints were read from.
    #[must_use]
    pub fn dna_constraints(&self) -> dna::ListBase {
        self.dna.constraints
    }

    /// Takes the numbers from the data, but for what an evaluation keeps in there.
    pub(crate) fn take_dna(&mut self, d: &dna::bPoseChannel) {
        let (flag, constflag) = (self.dna.flag, self.dna.constflag);
        *self.dna = *d;
        (self.dna.flag, self.dna.constflag) = (flag, constflag);
    }

    /// The channel of a bone that had none (`BKE_pose_channel_ensure`).
    fn for_bone(name: &str) -> PoseChannel {
        let mut d: dna::bPoseChannel = Zeroable::zeroed();
        for (to, from) in d.name.iter_mut().zip(name.bytes().take(63)) {
            *to = from;
        }
        (d.custom_scale_xyz, d.custom_shape_wire_width) = ([1.0; 3], 1.0);
        (d.scale_in, d.scale_out, d.scale) = ([1.0; 3], [1.0; 3], [1.0; 3]);
        (d.quat, d.rotAxis) = ([1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        (d.limitmin, d.limitmax) = ([-std::f32::consts::PI; 3], [std::f32::consts::PI; 3]);
        d.protectflag = OB_LOCK_ROT4D;
        PoseChannel::new(d)
    }

    /// `BKE_pchan_rot_to_mat3`.
    #[must_use]
    pub fn rot_to_mat3(&self) -> Float3x3 {
        match self.rotmode {
            ROT_MODE_AXISANGLE => axis_angle_to_mat3(self.rotAxis, self.rotAngle),
            order if order > 0 => eulo_to_mat3(self.eul, i32::from(order)),
            _ => quat_to_mat3(normalize_qt(self.quat)),
        }
    }

    /// `BKE_pchan_rot_to_quat`.
    #[must_use]
    pub fn rot_to_quat(&self) -> Quat {
        match self.rotmode {
            ROT_MODE_AXISANGLE => axis_angle_to_quat(self.rotAxis, self.rotAngle),
            order if order > 0 => eulo_to_quat(self.eul, i32::from(order)),
            _ => normalize_qt(self.quat),
        }
    }

    /// `BKE_pchan_quat_to_rot`.
    pub fn quat_to_rot(&mut self, quat: Quat) {
        match self.rotmode {
            ROT_MODE_QUAT => self.quat = normalize_qt(quat),
            ROT_MODE_AXISANGLE => (self.dna.rotAxis, self.dna.rotAngle) = quat_to_axis_angle(quat),
            order => self.eul = quat_to_eulo(i32::from(order), quat),
        }
    }

    /// `BKE_pchan_mat3_to_rot`: a rotation matrix into the channel's kind of rotation; angles close
    /// to the present ones with `use_compat`.
    pub fn mat3_to_rot(&mut self, mat: &Float3x3, use_compat: bool) {
        match self.rotmode {
            ROT_MODE_QUAT => self.quat = mat3_normalized_to_quat(mat),
            ROT_MODE_AXISANGLE => {
                (self.dna.rotAxis, self.dna.rotAngle) = quat_to_axis_angle(mat3_normalized_to_quat(mat));
            }
            order if use_compat => {
                self.eul = mat3_normalized_to_compatible_eulo(self.eul, i32::from(order), mat);
            }
            order => self.eul = mat3_normalized_to_eulo(i32::from(order), mat),
        }
    }

    /// `BKE_pchan_apply_mat4`.
    pub fn apply_mat4(&mut self, mat: &Float4x4, use_compat: bool) {
        let (loc, rot, scale) = mat.to_loc_rot_size();
        (self.loc, self.scale) = (loc, scale);
        self.mat3_to_rot(&rot, use_compat);
    }

    /// `BKE_pchan_protected_location_set`: what is locked stays.
    pub fn protected_location_set(&mut self, location: Float3) {
        let locks = [OB_LOCK_LOCX, OB_LOCK_LOCY, OB_LOCK_LOCZ];
        set_unlocked(self.protectflag, locks, &mut self.dna.loc, location);
    }

    /// `BKE_pchan_protected_scale_set`.
    pub fn protected_scale_set(&mut self, scale: Float3) {
        let locks = [OB_LOCK_SCALEX, OB_LOCK_SCALEY, OB_LOCK_SCALEZ];
        set_unlocked(self.protectflag, locks, &mut self.dna.scale, scale);
    }

    /// `BKE_pchan_protected_rotation_set`.
    pub fn protected_rotation_set(&mut self, mat: &Float3x3) {
        match self.rotmode {
            ROT_MODE_QUAT => self.protected_rotation_quaternion_set(mat3_to_quat(mat)),
            ROT_MODE_AXISANGLE => {
                let (axis, angle) = mat3_to_axis_angle(mat);
                self.protected_rotation_axisangle_set(axis, angle);
            }
            order => self.protected_rotation_euler_set(mat3_to_compatible_eulo(self.eul, i32::from(order), mat)),
        }
    }

    /// `BKE_pchan_protected_rotation_quaternion_set`.
    pub fn protected_rotation_quaternion_set(&mut self, quat: Quat) {
        let [x, y, z] = LOCK_ROT;
        set_unlocked(self.protectflag, [OB_LOCK_ROTW, x, y, z], &mut self.dna.quat, quat);
    }

    /// `BKE_pchan_protected_rotation_euler_set`.
    pub fn protected_rotation_euler_set(&mut self, euler: Float3) {
        set_unlocked(self.protectflag, LOCK_ROT, &mut self.dna.eul, euler);
    }

    /// `BKE_pchan_protected_rotation_axisangle_set`.
    pub fn protected_rotation_axisangle_set(&mut self, axis: Float3, angle: f32) {
        set_unlocked(self.protectflag, LOCK_ROT, &mut self.dna.rotAxis, axis);
        if self.protectflag & OB_LOCK_ROTW == 0 {
            self.rotAngle = angle;
        }
    }

    /// `BKE_rotMode_change_values`: the values of the kind of rotation changed to, from those of
    /// the present kind.
    pub fn rotation_mode_set(&mut self, new_mode: i16) {
        let (old, d) = (self.rotmode, &mut *self.dna);
        if new_mode > 0 {
            if old == ROT_MODE_AXISANGLE {
                d.eul = axis_angle_to_eulo(i32::from(new_mode), d.rotAxis, d.rotAngle);
            } else if old == ROT_MODE_QUAT {
                d.quat = normalize_qt(d.quat);
                d.eul = quat_to_eulo(i32::from(new_mode), d.quat);
            }
        } else if new_mode == ROT_MODE_QUAT {
            if old == ROT_MODE_AXISANGLE {
                d.quat = axis_angle_to_quat(d.rotAxis, d.rotAngle);
            } else if old > 0 {
                d.quat = eulo_to_quat(d.eul, i32::from(old));
            }
        } else if new_mode == ROT_MODE_AXISANGLE {
            if old > 0 {
                (d.rotAxis, d.rotAngle) = eulo_to_axis_angle(d.eul, i32::from(old));
            } else if old == ROT_MODE_QUAT {
                d.quat = normalize_qt(d.quat);
                (d.rotAxis, d.rotAngle) = quat_to_axis_angle(d.quat);
            }
            // An axis without a direction points along Y.
            let [x, y, z] = d.rotAxis;
            if crate::nla::is_eqf(x, y) && crate::nla::is_eqf(y, z) {
                d.rotAxis[1] = 1.0;
            }
        }
        d.rotmode = new_mode;
    }

    /// `BKE_pchan_to_mat4`: the channel's own transform, without the location for a bone connected
    /// to its parent.
    #[must_use]
    pub fn to_mat4(&self, bone: &Bone) -> Float4x4 {
        let m = self.rot_to_mat3().mul(&Float3x3::from_scale(self.scale)).to_4x4();
        if bone.flag & BONE_CONNECTED == 0 { m.with_location(self.loc) } else { m }
    }

    /// `BKE_pose_where_is_bone_tail`.
    pub fn where_is_tail(&mut self, bone: &Bone) {
        let y = self.pose_mat.0[1];
        self.pose_tail = add_v3(self.pose_head, mul_v3_fl([y[0], y[1], y[2]], bone.length));
    }
}

/// `bPose`.
#[derive(Clone)]
pub struct Pose {
    pub channels: Vec<PoseChannel>,
    /// `ePose_Flags`.
    pub flag: i16,
    pub cyclic_offset: Float3,
    /// `ePose_IKSolverType`.
    pub iksolver: i32,
    /// The chains to solve in this evaluation, by the channel at their root (`iktree`, `siktree`).
    pub(crate) iktrees: FxHashMap<usize, Vec<PoseTree>>,
    pub(crate) siktrees: FxHashMap<usize, Vec<SplineIkTree>>,
    none: Option<Box<PoseChannel>>,
    /// Where the channels are when this is one thread's view of a pose ([`SharedPose::view`]), and those
    /// that it has changed.
    shared: Option<Arc<SharedPose>>,
    changed: Vec<(usize, PoseChannel)>,
}

/// The channel of no bone.
static NO_CHANNEL: LazyLock<PoseChannel> = LazyLock::new(|| PoseChannel::for_bone(""));

impl Pose {
    /// Reads the pose of an object and makes it fit its armature (`BKE_pose_rebuild`): a channel
    /// for each bone, in the order of the bones.
    #[must_use]
    pub fn read(r: &IdReader<'_>, pose: &dna::bPose, arm: &Armature) -> Pose {
        let mut by_name = FxHashMap::default();
        for (_, d) in r.list::<dna::bPoseChannel>(pose.chanbase) {
            let mut c = PoseChannel::new(d);
            c.constraints = constraints_read(r, c.dna.constraints);
            by_name.insert(c.name.clone(), c);
        }
        let channels = arm
            .bones
            .iter()
            .map(|b| by_name.remove(&b.name).unwrap_or_else(|| PoseChannel::for_bone(&b.name)))
            .collect();
        let mut pose = Pose {
            channels,
            flag: pose.flag,
            cyclic_offset: pose.cyclic_offset,
            iksolver: pose.iksolver,
            iktrees: FxHashMap::default(),
            siktrees: FxHashMap::default(),
            none: None,
            shared: None,
            changed: Vec::new(),
        };
        for (i, b) in arm.bones.iter().enumerate() {
            let c = pose.at_mut(i);
            (c.parent, c.bbone_prev, c.bbone_next) = (b.parent, b.bbone_prev, b.bbone_next);
            if let Some(p) = b.parent.filter(|_| b.flag & BONE_CONNECTED != 0) {
                pose.at_mut(p).child = Some(i);
            }
        }
        pose
    }

    /// The channel with an index; an empty one when there is none.
    #[must_use]
    pub fn at(&self, i: usize) -> &PoseChannel {
        if let Some(shared) = &self.shared {
            return self.changed.iter().find(|(at, _)| *at == i).map_or_else(|| shared.at(i), |(_, c)| c);
        }
        self.channels.get(i).unwrap_or_else(|| &*NO_CHANNEL)
    }

    pub fn at_mut(&mut self, i: usize) -> &mut PoseChannel {
        if let Some(shared) = &self.shared {
            let at = self.changed.iter().position(|(at, _)| *at == i).unwrap_or(self.changed.len());
            if at == self.changed.len() {
                self.changed.push((i, shared.at(i).clone()));
            }
            if let Some((_, c)) = self.changed.get_mut(at) {
                return c;
            }
        }
        match self.channels.get_mut(i) {
            Some(c) => c,
            None => self.none.get_or_insert_with(|| Box::new(NO_CHANNEL.clone())),
        }
    }

    /// One thread's view of a pose; `base` has what all channels have in common.
    pub(crate) fn of_shared(shared: &Arc<SharedPose>, base: &Pose) -> Pose {
        Pose {
            channels: Vec::new(),
            flag: base.flag,
            cyclic_offset: base.cyclic_offset,
            iksolver: base.iksolver,
            iktrees: FxHashMap::default(),
            siktrees: FxHashMap::default(),
            none: None,
            shared: Some(Arc::clone(shared)),
            changed: Vec::new(),
        }
    }

    /// The channels a view has changed.
    pub(crate) fn into_changed(self) -> Vec<(usize, PoseChannel)> {
        self.changed
    }

    /// The chains with their root at a channel, from another pose.
    pub(crate) fn take_chains(&mut self, from: &Pose, root: usize) {
        if let Some(trees) = from.iktrees.get(&root) {
            self.iktrees.insert(root, trees.clone());
        }
        if let Some(trees) = from.siktrees.get(&root) {
            self.siktrees.insert(root, trees.clone());
        }
    }

    /// The channels that the chains with their root at a channel change, and those whose constraints make
    /// the chains.
    pub(crate) fn chain_channels(&self, root: usize) -> Vec<usize> {
        let mut all: Vec<usize> = self.iktrees.get(&root).into_iter().flatten().flat_map(PoseTree::bones).collect();
        all.extend(self.siktrees.get(&root).into_iter().flatten().flat_map(SplineIkTree::bones));
        all.sort_unstable();
        all.dedup();
        all
    }

    /// `BKE_pose_update_constraint_flags`: which channels have constraints that work on chains.
    /// `target_is_armature` tells whether an object is one.
    pub fn update_constraint_flags(&mut self, arm: &Armature, target_is_armature: impl Fn(Ptr) -> bool) {
        for c in &mut self.channels {
            c.constflag = 0;
        }
        for i in 0..self.channels.len() {
            let mut constraints = std::mem::take(&mut self.at_mut(i).constraints);
            for con in &mut constraints {
                self.at_mut(i).constflag |= PCHAN_HAS_CONST;
                match &mut con.data {
                    ConstraintData::SplineIk(_) => self.at_mut(i).constflag |= PCHAN_HAS_SPLINEIK,
                    ConstraintData::Kinematic(data) => {
                        self.at_mut(i).constflag |= PCHAN_HAS_IK;
                        if data.tar.is_null() || (target_is_armature(data.tar) && data.subtarget[0] == 0) {
                            self.at_mut(i).constflag |= PCHAN_HAS_NO_TARGET;
                        }
                        let tip = if data.flag & CONSTRAINT_IK_TIP != 0 { Some(i) } else { self.at(i).parent };
                        // A negative number asks for the length of the chain to be found again.
                        if data.rootbone < 0 {
                            data.rootbone = 0;
                            let mut bone = tip;
                            while let Some(b) = bone.map(|b| arm.bone(b)) {
                                data.rootbone += 1;
                                bone = if b.flag & BONE_CONNECTED == 0 { None } else { b.parent };
                            }
                        }
                        let (mut bone, mut n) = (tip, 0);
                        while let Some(b) = bone.filter(|_| data.rootbone == 0 || n < data.rootbone) {
                            self.at_mut(b).constflag |= PCHAN_INFLUENCED_BY_IK;
                            bone = self.at(b).parent;
                            n += 1;
                        }
                    }
                    _ => {}
                }
            }
            self.at_mut(i).constraints = constraints;
        }
        self.flag &= !POSE_CONSTRAINTS_NEED_UPDATE_FLAGS;
    }

    /// `BKE_bone_parent_transform_calc_from_pchan`.
    #[must_use]
    pub fn parent_transform(&self, arm: &Armature, i: usize) -> BoneParentTransform {
        let bone = arm.bone(i);
        match self.at(i).parent {
            Some(p) => BoneParentTransform::calc(
                bone.flag,
                bone.inherit_scale_mode,
                &arm.offset_matrix(bone),
                Some((&arm.bone(p).arm_mat, &self.at(p).pose_mat)),
            ),
            None => BoneParentTransform::calc(bone.flag, bone.inherit_scale_mode, &bone.arm_mat, None),
        }
    }

    /// `BKE_armature_mat_pose_to_bone`: a matrix in the armature's space in the space of a bone's
    /// own transform.
    #[must_use]
    pub fn mat_pose_to_bone(&self, arm: &Armature, i: usize, mat: &Float4x4) -> Float4x4 {
        self.parent_transform(arm, i).inverted().apply(mat)
    }

    /// `BKE_armature_mat_bone_to_pose`.
    #[must_use]
    pub fn mat_bone_to_pose(&self, arm: &Armature, i: usize, mat: &Float4x4) -> Float4x4 {
        self.parent_transform(arm, i).apply(mat)
    }

    /// `BKE_armature_loc_pose_to_bone`.
    #[must_use]
    pub fn loc_pose_to_bone(&self, arm: &Armature, i: usize, loc: Float3) -> Float3 {
        self.mat_pose_to_bone(arm, i, &Float4x4::IDENTITY.with_location(loc)).location()
    }

    /// The first part of `BKE_pose_where_is_bone`: where a bone is before its constraints.
    pub fn where_is_bone_without_constraints(&mut self, arm: &Armature, i: usize, do_extra: bool) {
        let bone = arm.bone(i);
        let chan_mat = if do_extra { self.at(i).to_mat4(bone) } else { Float4x4::IDENTITY };
        let mut pose_mat = self.mat_bone_to_pose(arm, i, &chan_mat);
        if self.at(i).parent.is_none() && bone.flag & BONE_NO_CYCLICOFFSET == 0 {
            pose_mat = pose_mat.with_location(add_v3(pose_mat.location(), self.cyclic_offset));
        }
        let c = self.at_mut(i);
        (c.chan_mat, c.pose_mat) = (chan_mat, pose_mat);
    }

    /// The last part of `BKE_pose_where_is_bone`: the ends of the bone.
    pub fn where_is_bone_ends(&mut self, arm: &Armature, i: usize) {
        let c = self.at_mut(i);
        c.pose_head = c.pose_mat.location();
        c.where_is_tail(arm.bone(i));
    }

    /// `BKE_pchan_bbone_handles_get`: the channels a bendy bone bends towards.
    #[must_use]
    pub fn bbone_handles(&self, arm: &Armature, i: usize) -> (Option<usize>, Option<usize>) {
        let (bone, c) = (arm.bone(i), self.at(i));
        let prev = match bone.bbone_prev_type {
            BBONE_HANDLE_AUTO => c.parent.filter(|_| bone.flag & BONE_CONNECTED != 0),
            _ => c.bbone_prev,
        };
        (prev, if bone.bbone_next_type == BBONE_HANDLE_AUTO { c.child } else { c.bbone_next })
    }

    /// `BKE_pchan_bbone_spline_params_get`: what the curve of a bendy bone is made from, posed or
    /// at rest.
    #[must_use]
    pub fn bbone_spline_params(&self, arm: &Armature, i: usize, rest: bool) -> BBoneSplineParameters {
        let (bone, c) = (arm.bone(i), self.at(i));
        let mut p = BBoneSplineParameters { segments: bone.segments(), length: bone.length, ..Default::default() };
        if !rest {
            let scale = c.pose_mat.to_size();
            if (scale[0] - scale[1]).abs() > 1e-6 || (scale[1] - scale[2]).abs() > 1e-6 {
                (p.do_scale, p.scale) = (true, scale);
            }
        }
        let (prev, next) = self.bbone_handles(arm, i);
        // The matrix of the bone without its scale when the segments take that over.
        let imat = if rest {
            inverted(&bone.arm_mat)
        } else if p.do_scale {
            inverted(&c.pose_mat.normalized_axes())
        } else {
            inverted(&c.pose_mat)
        };
        let (mut prev_scale, mut next_scale) = ([1.0; 3], [1.0; 3]);
        // The scale of a handle in the space of its own transform.
        let handle_scale = |h: usize| self.mat_pose_to_bone(arm, h, &self.at(h).pose_mat).to_size();

        if let Some(h) = prev {
            let (pchan, pbone) = (self.at(h), arm.bone(h));
            p.use_prev = true;
            // Transform the previous point to the bone's space.
            let h1 = match bone.bbone_prev_type {
                BBONE_HANDLE_RELATIVE if rest => None,
                BBONE_HANDLE_RELATIVE => Some(sub_v3(c.pose_head, sub_v3(pchan.pose_head, pbone.arm_head))),
                BBONE_HANDLE_TANGENT if rest => Some(sub_v3(bone.arm_head, sub_v3(pbone.arm_tail, pbone.arm_head))),
                BBONE_HANDLE_TANGENT => Some(sub_v3(c.pose_head, sub_v3(pchan.pose_tail, pchan.pose_head))),
                _ => {
                    // A bendy bone before it is smoothed into.
                    p.prev_bbone = pbone.segments() > 1;
                    Some(if rest { pbone.arm_head } else { pchan.pose_head })
                }
            };
            p.prev_h = h1.map_or([0.0; 3], |h1| imat.transform_point(h1));
            if !p.prev_bbone {
                // The roll of the previous handle is needed then.
                p.prev_mat = imat.mul(if rest { &pbone.arm_mat } else { &pchan.pose_mat });
                if bone.bbone_prev_flag & BBONE_HANDLE_SCALE_ANY != 0 && !rest {
                    prev_scale = handle_scale(h);
                }
            }
        }
        if let Some(h) = next {
            let (pchan, pbone) = (self.at(h), arm.bone(h));
            p.use_next = true;
            let h2 = match bone.bbone_next_type {
                BBONE_HANDLE_RELATIVE if rest => None,
                BBONE_HANDLE_RELATIVE => Some(add_v3(c.pose_tail, sub_v3(pchan.pose_head, pbone.arm_head))),
                BBONE_HANDLE_TANGENT if rest => Some(add_v3(bone.arm_tail, sub_v3(pbone.arm_tail, pbone.arm_head))),
                BBONE_HANDLE_TANGENT => Some(add_v3(c.pose_tail, sub_v3(pchan.pose_tail, pchan.pose_head))),
                _ => {
                    p.next_bbone = pbone.segments() > 1;
                    Some(if rest { pbone.arm_tail } else { pchan.pose_tail })
                }
            };
            p.next_h = h2.map_or([0.0, p.length, 0.0], |h2| imat.transform_point(h2));
            p.next_mat = imat.mul(if rest { &pbone.arm_mat } else { &pchan.pose_mat });
            if bone.bbone_next_flag & BBONE_HANDLE_SCALE_ANY != 0 && !rest {
                next_scale = handle_scale(h);
            }
        }

        // The settings of the bone with those of the pose added.
        let add = |b: f32, c: f32| b + if rest { 0.0 } else { c };
        p.ease1 = add(bone.ease1, c.ease1);
        p.ease2 = add(bone.ease2, c.ease2);
        p.roll1 = add(bone.roll1, c.roll1);
        p.roll2 = add(bone.roll2, c.roll2);
        if bone.bbone_flag & BBONE_ADD_PARENT_END_ROLL != 0
            && let Some(h) = prev
        {
            p.roll1 += arm.bone(h).roll2;
            if !rest {
                p.roll1 += self.at(h).roll2;
            }
        }
        let scaled = |b: Float3, c: Float3| if rest { b } else { mul_v3_v3(b, c) };
        p.scale_in = scaled(bone.scale_in, c.scale_in);
        p.scale_out = scaled(bone.scale_out, c.scale_out);
        // Extra curve at the ends.
        p.curve_in = [add(bone.curve_in_x, c.curve_in_x), add(bone.curve_in_z, c.curve_in_z)];
        p.curve_out = [add(bone.curve_out_x, c.curve_out_x), add(bone.curve_out_z, c.curve_out_z)];
        let ease_by = |ease: &mut f32, curve: &mut [f32; 2], by: f32| {
            *ease *= by;
            curve[0] *= by;
            curve[1] *= by;
        };
        if bone.bbone_flag & BBONE_SCALE_EASING != 0 {
            ease_by(&mut p.ease1, &mut p.curve_in, p.scale_in[1]);
            ease_by(&mut p.ease2, &mut p.curve_out, p.scale_out[1]);
        }
        // The scale of the handles.
        let axes = [BBONE_HANDLE_SCALE_X, BBONE_HANDLE_SCALE_Y, BBONE_HANDLE_SCALE_Z];
        for (flag, scale, by) in
            [(bone.bbone_prev_flag, &mut p.scale_in, prev_scale), (bone.bbone_next_flag, &mut p.scale_out, next_scale)]
        {
            for ((s, by), axis) in scale.iter_mut().zip(by).zip(axes) {
                if flag & axis != 0 {
                    *s *= by;
                }
            }
        }
        if bone.bbone_prev_flag & BBONE_HANDLE_SCALE_EASE != 0 {
            ease_by(&mut p.ease1, &mut p.curve_in, prev_scale[1]);
        }
        if bone.bbone_next_flag & BBONE_HANDLE_SCALE_EASE != 0 {
            ease_by(&mut p.ease2, &mut p.curve_out, next_scale[1]);
        }
        p
    }

    /// `BKE_pchan_bbone_segments_cache_compute`.
    pub fn bbone_segments_compute(&mut self, arm: &Armature, i: usize) {
        let bone = arm.bone(i);
        let mut cache = BBoneCache {
            pose_mats: self.bbone_spline_params(arm, i, false).compute(true),
            rest_mats: self.bbone_spline_params(arm, i, true).compute(true),
            ..Default::default()
        };
        if bone.bbone_mapping_mode == BBONE_MAPPING_CURVED {
            cache.compute_segment_boundaries(bone);
        }
        let iamat = inverted(&bone.arm_mat);
        cache.deform_mats.push(iamat);
        for (posed, rest) in cache.pose_mats.iter().zip(&cache.rest_mats) {
            let deform = self.at(i).chan_mat.mul(&bone.arm_mat).mul(posed).mul(&inverted(rest)).mul(&iamat);
            cache.deform_mats.push(deform);
            // The segment at rest, without its scale.
            let base = bone.arm_mat.mul(rest).normalized_axes();
            cache.dual_quats.push(mat4_to_dquat(&base, &deform));
        }
        self.at_mut(i).bbone = Some(Box::new(cache));
    }
}

/// `invert_m4_m4`: zeros for a matrix without an inverse.
#[must_use]
pub(crate) fn inverted(m: &Float4x4) -> Float4x4 {
    m.inverted().unwrap_or(Float4x4::ZERO)
}

/// `BoneParentTransform`: what the parent does to a bone's own transform.
#[derive(Clone, Copy, Debug)]
pub struct BoneParentTransform {
    pub rotscale_mat: Float4x4,
    pub loc_mat: Float4x4,
    pub post_scale: Float3,
}

impl Default for BoneParentTransform {
    /// `BKE_bone_parent_transform_clear`.
    fn default() -> Self {
        BoneParentTransform { rotscale_mat: Float4x4::IDENTITY, loc_mat: Float4x4::IDENTITY, post_scale: [1.0; 3] }
    }
}

impl BoneParentTransform {
    /// `BKE_bone_parent_transform_calc_from_matrices`. `parent`: its rest matrix and its pose.
    #[must_use]
    pub fn calc(
        bone_flag: i32,
        inherit_scale_mode: u8,
        offs_bone: &Float4x4,
        parent: Option<(&Float4x4, &Float4x4)>,
    ) -> BoneParentTransform {
        let mut post_scale = [1.0; 3];
        let no_local_location = bone_flag & BONE_NO_LOCAL_LOCATION != 0;
        let Some((parent_arm_mat, parent_pose_mat)) = parent else {
            // A root bone.
            let loc_mat =
                if no_local_location { Float4x4::IDENTITY.with_location(offs_bone.location()) } else { *offs_bone };
            return BoneParentTransform { rotscale_mat: *offs_bone, loc_mat, post_scale };
        };
        let use_rotation = bone_flag & BONE_HINGE == 0;
        let full_transform = use_rotation && inherit_scale_mode == BONE_INHERIT_SCALE_FULL;
        let rotscale_mat = if full_transform {
            parent_pose_mat.mul(offs_bone)
        } else {
            let mut tmat = if use_rotation {
                match inherit_scale_mode {
                    BONE_INHERIT_SCALE_NONE | BONE_INHERIT_SCALE_AVERAGE => {
                        parent_pose_mat.orthogonalized_stable(1, true)
                    }
                    BONE_INHERIT_SCALE_ALIGNED => {
                        let (m, size) = normalized_ex(&parent_pose_mat.orthogonalized_stable(1, false));
                        post_scale = size;
                        m
                    }
                    BONE_INHERIT_SCALE_NONE_LEGACY => parent_pose_mat.normalized_axes(),
                    _ => *parent_pose_mat,
                }
            } else {
                match inherit_scale_mode {
                    BONE_INHERIT_SCALE_FULL => parent_arm_mat.rescaled(parent_pose_mat.to_size()),
                    BONE_INHERIT_SCALE_FIX_SHEAR => parent_arm_mat.rescaled(parent_pose_mat.to_size_fix_shear()),
                    BONE_INHERIT_SCALE_ALIGNED => {
                        post_scale = parent_pose_mat.to_size_fix_shear();
                        *parent_arm_mat
                    }
                    _ => *parent_arm_mat,
                }
            };
            if inherit_scale_mode == BONE_INHERIT_SCALE_AVERAGE {
                tmat = tmat.rescaled([parent_pose_mat.volume_scale().abs().cbrt(); 3]);
            }
            let m = tmat.mul(offs_bone);
            // The bone's own shear goes too.
            if inherit_scale_mode == BONE_INHERIT_SCALE_FIX_SHEAR { m.orthogonalized_stable(1, false) } else { m }
        };
        let loc_mat = if no_local_location {
            // The location is in the armature's axes, with the scale and rotation of the parent.
            let bone_loc = Float4x4::IDENTITY.with_location(parent_pose_mat.transform_point(offs_bone.location()));
            bone_loc.mul(&parent_pose_mat.to_3x3().to_4x4())
        } else if full_transform {
            rotscale_mat
        } else {
            // The location is always given the whole transform of the parent.
            parent_pose_mat.mul(offs_bone)
        };
        BoneParentTransform { rotscale_mat, loc_mat, post_scale }
    }

    /// `BKE_bone_parent_transform_invert`.
    #[must_use]
    pub fn inverted(&self) -> BoneParentTransform {
        BoneParentTransform {
            rotscale_mat: inverted(&self.rotscale_mat),
            loc_mat: inverted(&self.loc_mat),
            post_scale: invert_v3_safe(self.post_scale),
        }
    }

    /// `BKE_bone_parent_transform_combine`.
    #[must_use]
    pub fn combine(&self, b: &BoneParentTransform) -> BoneParentTransform {
        BoneParentTransform {
            rotscale_mat: self.rotscale_mat.mul(&b.rotscale_mat),
            loc_mat: self.loc_mat.mul(&b.loc_mat),
            post_scale: mul_v3_v3(self.post_scale, b.post_scale),
        }
    }

    /// `BKE_bone_parent_transform_apply`.
    #[must_use]
    pub fn apply(&self, mat: &Float4x4) -> Float4x4 {
        let loc = self.loc_mat.transform_point(mat.location());
        self.rotscale_mat.mul(mat).with_location(loc).rescaled(self.post_scale)
    }
}

/// `normalize_m4_ex`: the matrix with axes of length one, and the lengths they had.
#[must_use]
pub(crate) fn normalized_ex(m: &Float4x4) -> (Float4x4, Float3) {
    let len = |c: [f32; 4]| normalize_v3([c[0], c[1], c[2]]).1;
    (m.normalized_axes(), [len(m.0[0]), len(m.0[1]), len(m.0[2])])
}

/// `mat3_vec_to_roll`: the roll of a matrix around a direction.
#[must_use]
pub fn mat3_vec_to_roll(mat: &Float3x3, vec: Float3) -> f32 {
    let vecmat = vec_roll_to_mat3(vec, 0.0);
    let rollmat = vecmat.inverted().unwrap_or(Float3x3([[0.0; 3]; 3])).mul(mat);
    quat_split_swing_and_twist(mat3_to_quat(&rollmat), 1).0
}

/// `mat3_to_vec_roll`.
#[must_use]
pub fn mat3_to_vec_roll(mat: &Float3x3) -> (Float3, f32) {
    (mat.0[1], mat3_vec_to_roll(mat, mat.0[1]))
}

/// `vec_roll_to_mat3_normalized`: the matrix whose Y axis is `nor`, turned around it by `roll`.
///
/// The bone is turned from the Y axis to `nor` around the axis that is perpendicular to both. See
/// the original for how the formula was found, and why a bone along -Y needs the other ones.
#[must_use]
pub fn vec_roll_to_mat3_normalized(nor: Float3, roll: f32) -> Float3x3 {
    /// Above this the simple formula is precise enough.
    const SAFE_THRESHOLD: f32 = 6.1e-3;
    /// Below this the bone is taken to be along -Y.
    const CRITICAL_THRESHOLD: f32 = 2.5e-4;
    let [x, y, z] = nor;
    let mut theta = 1.0 + y;
    let theta_alt = x * x + z * z;
    let b = if theta > SAFE_THRESHOLD || theta_alt > CRITICAL_THRESHOLD * CRITICAL_THRESHOLD {
        // `theta` is inexact near -Y: its series in the other two.
        if theta <= SAFE_THRESHOLD {
            theta = theta_alt * 0.5 + theta_alt * theta_alt * 0.125;
        }
        let xz = -x * z / theta;
        Float3x3([[1.0 - x * x / theta, -x, xz], [x, y, z], [xz, -z, 1.0 - z * z / theta]])
    } else {
        Float3x3([[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]])
    };
    axis_angle_normalized_to_mat3(nor, roll.sin(), roll.cos()).mul(&b)
}

/// `vec_roll_to_mat3`.
#[must_use]
pub fn vec_roll_to_mat3(vec: Float3, roll: f32) -> Float3x3 {
    vec_roll_to_mat3_normalized(normalize_v3(vec).0, roll)
}

// Bendy bones.

/// `BBoneSplineParameters`: everything the curve of a bendy bone depends on, in the bone's space.
#[derive(Clone, Copy, Debug, Default)]
pub struct BBoneSplineParameters {
    pub segments: usize,
    pub length: f32,
    /// A scale that isn't the same on all axes, for the segments to take over.
    pub do_scale: bool,
    pub scale: Float3,
    /// The handles: whether there are any, whether they are bendy bones too, and where they are.
    pub use_prev: bool,
    pub prev_bbone: bool,
    pub use_next: bool,
    pub next_bbone: bool,
    pub prev_h: Float3,
    pub next_h: Float3,
    pub prev_mat: Float4x4,
    pub next_mat: Float4x4,
    /// Control values.
    pub ease1: f32,
    pub ease2: f32,
    pub roll1: f32,
    pub roll2: f32,
    pub scale_in: Float3,
    pub scale_out: Float3,
    /// X and Z.
    pub curve_in: [f32; 2],
    pub curve_out: [f32; 2],
}

impl BBoneSplineParameters {
    /// `BKE_pchan_bbone_handles_compute`: the two handles of the curve, each with its roll.
    #[must_use]
    pub fn handles(&self, ease: bool, offsets: bool) -> [(Float3, f32); 2] {
        let epsilon = (1e-5 * f64::from(self.length)) as f32;
        let length = if self.do_scale { self.length * self.scale[1] } else { self.length };
        let (mut h1, mut roll1) = ([0.0, 1.0, 0.0], 0.0);
        if self.use_prev {
            // If the previous bone is bendy too, the handle points at the end of it.
            h1 = self.prev_h;
            if self.prev_bbone {
                h1[1] -= length;
            }
            let (n, len) = normalize_v3(h1);
            h1 = negate_v3(if len < epsilon { [0.0, -1.0, 0.0] } else { n });
            if !self.prev_bbone {
                roll1 = mat3_vec_to_roll(&self.prev_mat.to_3x3(), h1);
            }
        }
        let (mut h2, mut roll2) = ([0.0, 1.0, 0.0], 0.0);
        if self.use_next {
            h2 = self.next_h;
            if !self.next_bbone {
                h2[1] -= length;
            }
            let (n, len) = normalize_v3(h2);
            h2 = if len < epsilon { [0.0, 1.0, 0.0] } else { n };
            roll2 = mat3_vec_to_roll(&self.next_mat.to_3x3(), h2);
        }
        if ease {
            let circle_factor = length * (cubic_tangent_factor_circle_v3(h1, h2) / 0.75);
            h1 = mul_v3_fl(h1, self.ease1 * circle_factor);
            h2 = mul_v3_fl(h2, -(self.ease2 * circle_factor));
        }
        if offsets {
            roll1 += self.roll1;
            roll2 += self.roll2;
            let [x, z] = if self.do_scale { [self.scale[0], self.scale[2]] } else { [1.0, 1.0] };
            h1 = [h1[0] + self.curve_in[0] * x, h1[1], h1[2] + self.curve_in[1] * z];
            h2 = [h2[0] + self.curve_out[0] * x, h2[1], h2[2] + self.curve_out[1] * z];
        }
        [(h1, roll1), (h2, roll2)]
    }

    /// `BKE_pchan_bbone_spline_compute`: the joints between the segments for deforming, one more
    /// than there are segments; or the segments themselves for drawing.
    #[must_use]
    pub fn compute(mut self, for_deform: bool) -> Vec<Float4x4> {
        let mut length = self.length;
        // The segments take over a scale that isn't uniform.
        let scalemats = self.do_scale.then(|| {
            length *= self.scale[1];
            let scale = Float4x4::from_scale(self.scale);
            (inverted(&scale), scale)
        });
        let [(h1, roll1), (h2, roll2)] = self.handles(true, true);
        let segments = self.segments.min(MAX_BBONE_SUBDIV);
        let end = [0.0, length, 0.0];
        let controls = [[0.0; 3], h1, add_v3(end, h2), end];

        // `make_bbone_spline_matrix`.
        let matrix = |pos: Float3, axis: Float3, roll: f32, scalex: f32, scalez: f32| -> Float4x4 {
            let mut m = vec_roll_to_mat3(axis, roll).to_4x4().with_location(pos);
            // The scale is done around the bone's own axes.
            if let Some((before, after)) = &scalemats {
                m = before.mul(&m).mul(after);
            }
            m.rescaled([scalex, 1.0, scalez])
        };

        // The length of the segments goes smoothly from one end to the other.
        self.scale_in[1] = max_ff(self.scale_in[1], 0.0001);
        self.scale_out[1] = max_ff(self.scale_out[1], 0.0001);
        let (log_in, log_out) = (self.scale_in[1].ln(), self.scale_out[1].ln());
        let segment_scales: Vec<f32> =
            (0..segments).map(|i| interpf(log_out, log_in, i as f32 / (segments as f32 - 1.0)).exp()).collect();
        let points = equalize_cubic_bezier(&controls, MAX_BBONE_SUBDIV, &segment_scales);
        // Roll and scale in between.
        let between = |fac: f32| {
            [
                interpf(roll2, roll1, fac),
                interpf(self.scale_out[0], self.scale_in[0], fac),
                interpf(self.scale_out[2], self.scale_in[2], fac),
            ]
        };
        let mut result = Vec::with_capacity(segments + 1);
        if for_deform {
            // The joints: the ends from the derivatives there.
            let [c0, c1, c2, c3] = controls;
            let [d0, d1, d2] = [sub_v3(c1, c0), sub_v3(c2, c1), sub_v3(c3, c2)];
            let (dd0, dd1) = (sub_v3(d1, d0), sub_v3(d2, d1));
            result.push(matrix(c0, ease_handle_axis(d0, dd0), roll1, self.scale_in[0], self.scale_in[2]));
            for (a, t) in points.iter().enumerate().take(segments).skip(1) {
                let (cur, axis) = evaluate_cubic_bezier(&controls, *t);
                let [roll, x, z] = between(a as f32 / segments as f32);
                result.push(matrix(cur, axis, roll, x, z));
            }
            let axis = ease_handle_axis(d2, negate_v3(dd1));
            result.push(matrix(c3, axis, roll2, self.scale_out[0], self.scale_out[2]));
        } else {
            let mut prev = [0.0; 3];
            for (a, t) in points.iter().skip(1).enumerate() {
                let (cur, _) = evaluate_cubic_bezier(&controls, *t);
                let [roll, x, z] = between((a as f32 + 0.5) / segments as f32);
                result.push(matrix(prev, sub_v3(cur, prev), roll, x, z));
                prev = cur;
            }
        }
        result
    }
}

/// `equalize_cubic_bezier`: the places on a curve that divide it into parts of given lengths.
fn equalize_cubic_bezier(control: &[Float3; 4], temp_segments: usize, segment_scales: &[f32]) -> Vec<f32> {
    let coords = crate::curve::forward_diff_bezier(control, temp_segments);
    let mut pdist = Vec::with_capacity(temp_segments + 1);
    let mut total = 0.0f32;
    pdist.push(total);
    for pair in coords.windows(2) {
        if let [a, b] = pair {
            total += len_v3v3(*a, *b);
        }
        pdist.push(total);
    }
    let sum: f32 = segment_scales.iter().fold(0.0, |s, v| s + v);
    let dist_step = total / sum;
    let at = |i: usize| pdist.get(i).copied().unwrap_or(total);
    let (mut dist, mut nr) = (0.0, 1);
    let mut t = vec![0.0];
    for scale in segment_scales {
        dist += scale * dist_step;
        // Over the whole length only.
        while nr < temp_segments && dist >= at(nr) {
            nr += 1;
        }
        let fac = (at(nr) - dist) / (at(nr) - at(nr - 1));
        t.push((nr as f32 - fac) / temp_segments as f32);
    }
    if let Some(last) = t.last_mut() {
        *last = 1.0;
    }
    t
}

/// `evaluate_cubic_bezier`: a point of a curve, and its direction there.
fn evaluate_cubic_bezier(c: &[Float3; 4], t: f32) -> (Float3, Float3) {
    let (a, b, d) = (interp_v3(c[0], c[1], t), interp_v3(c[1], c[2], t), interp_v3(c[2], c[3], t));
    let (a, b) = (interp_v3(a, b, t), interp_v3(b, d, t));
    let tangent = sub_v3(b, a);
    (madd_v3_fl(a, tangent, t), tangent)
}

/// `ease_handle_axis`: the direction at the end of a curve, smoothly changing to the second
/// derivative where the handle is very short.
fn ease_handle_axis(deriv1: Float3, deriv2: Float3) -> Float3 {
    const GAP: f32 = 0.1;
    let len2 = len_squared_v3(deriv2);
    if len2 == 0.0 {
        return deriv1;
    }
    let ratio = len_squared_v3(deriv1) / len2;
    if ratio < GAP * GAP { madd_v3_fl(deriv1, deriv2, GAP - ratio.sqrt()) } else { deriv1 }
}

impl BBoneCache {
    /// `compute_bbone_segment_boundaries`: the planes between the segments at rest, for finding
    /// the segment a point belongs to by halving.
    fn compute_segment_boundaries(&mut self, bone: &Bone) {
        let axis = |c: [f32; 4]| [c[0], c[1], c[2]];
        self.boundaries = self
            .rest_mats
            .iter()
            .map(|m| {
                let point = bone.arm_mat.transform_point(m.location());
                let plane_normal = normalize_v3(bone.arm_mat.transform_direction(axis(m.0[1]))).0;
                BBoneSegmentBoundary {
                    point,
                    plane_normal,
                    plane_offset: dot_v3(point, plane_normal),
                    depth_scale: 0.0,
                }
            })
            .collect();
        let segments = self.segments() as f32;
        let arc_length = self.boundaries.windows(2).fold(0.0, |len, pair| match pair {
            [a, b] => len + len_v3v3(b.point, a.point),
            _ => len,
        });
        self.arc_length_reciprocal = 1.0 / arc_length;
        // How far the planes of each step of the search reach.
        let bsp_depth = (segments + 2.0).log2().ceil() as usize;
        const TUNING_FACTOR: f32 = 0.222;
        let straight_length = match (self.boundaries.first(), self.boundaries.last()) {
            (Some(a), Some(b)) => len_v3v3(a.point, b.point),
            _ => 0.0,
        };
        let max_depth_scale = segments * (straight_length / arc_length) * TUNING_FACTOR;
        let scale_factor = max_ff(max_depth_scale, 1.0).powf(1.0 / (bsp_depth as f32 - 1.0));
        let mut depth_scale = segments / max_depth_scale;
        for b in self.boundaries.iter_mut().take(bsp_depth) {
            b.depth_scale = depth_scale;
            depth_scale *= scale_factor;
        }
    }

    /// `find_bbone_segment_index_curved`: where along the curve of the bone a point of the armature
    /// is, from 0 to 1.
    fn head_tail_curved(&self, co: Float3) -> f32 {
        let segments = self.segments() as i32;
        let at = |i: i32| usize::try_from(i).ok().and_then(|i| self.boundaries.get(i)).copied().unwrap_or_default();
        let mut dist = [0.0f32; MAX_BBONE_SUBDIV + 1];
        let mut stack = Vec::with_capacity(8);
        // Halve the segments until the two planes the point is between are found.
        let (mut start, mut end, mut bias) = (-1, segments + 1, 0);
        while end - start > 1 {
            let mid = (start + end + bias) / 2;
            let b = at(mid);
            let d = dot_v3(co, b.plane_normal) - b.plane_offset;
            stack.push(mid);
            if let Some(to) = usize::try_from(mid).ok().and_then(|i| dist.get_mut(i)) {
                *to = d;
            }
            if d < 0.0 {
                (end, bias) = (mid, 1);
            } else {
                (start, bias) = (mid, 0);
            }
        }
        let dist = |i: i32| usize::try_from(i).ok().and_then(|i| dist.get(i)).copied().unwrap_or(0.0);
        let segment_size = 1.0 / segments as f32;
        let mut head_tail = if end <= 0 {
            0.0
        } else if start >= segments {
            1.0
        } else {
            let (d1, d2) = (dist(start).abs(), dist(end).abs());
            segment_size * (start as f32 + d1 / (d1 + d2))
        };
        // Smooth the result, for points further out than the curve bends: they move towards the
        // place that the distance to each plane tells.
        for (i, &b) in stack.iter().enumerate().rev() {
            let boundary_pos = b as f32 * segment_size;
            let point_dist = dist(b) * self.arc_length_reciprocal;
            let point_dist_abs = point_dist.abs();
            let slope_gap = (head_tail - boundary_pos).abs() - point_dist_abs;
            // Only where the slope is too steep.
            if slope_gap <= 0.0 {
                continue;
            }
            let depth_scale = self.boundaries.get(i).map_or(0.0, |b| b.depth_scale);
            let dist_coeff = 1.0 - point_dist_abs * depth_scale;
            // Only near the plane.
            if dist_coeff <= 0.0 {
                continue;
            }
            let scaled_gap = slope_gap * 3.0;
            let slope_coeff = scaled_gap / (scaled_gap + point_dist_abs);
            const DIST_TUNE: f32 = 7.0;
            let dist_coeff_smooth = dist_coeff * dist_coeff * (DIST_TUNE + 1.0) / (DIST_TUNE * dist_coeff + 1.0);
            head_tail = interpf(boundary_pos + point_dist, head_tail, slope_coeff * dist_coeff_smooth);
        }
        head_tail
    }
}

/// `BKE_pchan_bbone_deform_clamp_segment_index`: the segment at a place along the bone, and how far
/// into it.
#[must_use]
pub fn bbone_clamp_segment_index(segments: usize, head_tail: f32) -> (usize, f32) {
    let pre_blend = head_tail.clamp(0.0, 1.0) * segments as f32;
    let index = clamp_i(pre_blend.floor() as i32, 0, segments as i32 - 1);
    (usize::try_from(index).unwrap_or(0), (pre_blend - index as f32).clamp(0.0, 1.0))
}

/// `BKE_pchan_bbone_deform_segment_index`: the joint before a point in the armature's space, and
/// how much of the next one it gets.
#[must_use]
pub fn bbone_deform_segment_index(bone: &Bone, cache: &BBoneCache, co: Float3) -> (usize, f32) {
    let head_tail = if cache.boundaries.is_empty() {
        // `find_bbone_segment_index_straight`: the Y of the point in the bone's space.
        let m = cache.deform_mats.first().copied().unwrap_or(Float4x4::IDENTITY).0;
        (m[0][1] * co[0] + m[1][1] * co[1] + m[2][1] * co[2] + m[3][1]) / bone.length
    } else {
        cache.head_tail_curved(co)
    };
    bbone_clamp_segment_index(bone.segments(), head_tail)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reference values of the original's own test (armature_test.cc).
    #[test]
    fn roll_of_bones_near_minus_y() {
        // A bone along -Y is turned around Z.
        let m = vec_roll_to_mat3_normalized([0.0, -1.0, 0.0], 0.0);
        assert_eq!(m.0, [[-1.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]]);
        for v in [[1e-2, -1.0, 3e-2], [3e-3, -1.0, 1e-4], [1e-4, -1.0, 1e-4], [0.0, 1.0, 0.0], [0.3, 0.2, -0.9]] {
            let nor = normalize_v3(v).0;
            let m = vec_roll_to_mat3_normalized(nor, 0.7);
            assert!(m.is_orthonormal(), "{v:?}: {m:?}");
            // Within the critical distance of -Y it is taken as -Y.
            let off = len_v3v3(m.0[1], nor);
            assert!(off < 2.5e-4, "{v:?}: {off}");
            assert!((mat3_vec_to_roll(&m, nor) - 0.7).abs() < 2e-3);
        }
    }

    #[test]
    fn segments_of_a_straight_bone_are_even() {
        let p = BBoneSplineParameters {
            segments: 4,
            length: 2.0,
            ease1: 1.0,
            ease2: 1.0,
            scale_in: [1.0; 3],
            scale_out: [1.0; 3],
            ..Default::default()
        };
        let joints = p.compute(true);
        assert_eq!(joints.len(), 5);
        for (i, j) in joints.iter().enumerate() {
            assert!((j.location()[1] - i as f32 * 0.5).abs() < 1e-5);
        }
        assert_eq!(p.compute(false).len(), 4);
        assert_eq!(bbone_clamp_segment_index(4, 0.5), (2, 0.0));
        assert_eq!(bbone_clamp_segment_index(4, 1.0), (3, 1.0));
        assert_eq!(bbone_clamp_segment_index(4, -3.0), (0, 0.0));
    }
}
