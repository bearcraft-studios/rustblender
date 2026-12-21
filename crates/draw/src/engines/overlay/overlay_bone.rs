// SPDX-FileCopyrightText: 2005-2023 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// `UnifiedBonePtr` from source/blender/draw/engines/overlay/overlay_armature.cc, and who is visible
// from source/blender/animrig/ANIM_armature.hh and ANIM_bone_collections.hh (v5.3.1).

//! The bones of an armature as the overlays need them, posed or at rest, read from the file.
//!
//! **Until the kernel's armatures are used here** (`blenkernel::armature`) a pose is the one that
//! was saved, and bendy bones are straight.

use super::overlay_object::empty_type;
use blenkernel::mesh::material_slots;
use blenkernel::scene::PosedBone;
use blenlib::{Float3x3, Float4x4};
use blenloader::{BlendFile, StructRef};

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
    /// Mesh blocks that bones are shown as.
    pub fn custom_meshes(&self) -> impl Iterator<Item = u32> + '_ {
        self.bones.iter().filter_map(|b| match b.pose.as_ref()?.custom.as_ref()?.kind {
            CustomShapeKind::Mesh(m) => Some(m),
            CustomShapeKind::Empty { .. } => None,
        })
    }
}

fn f(s: &StructRef<'_>, name: &str) -> f32 {
    s.float(name).unwrap_or(0.0)
}

fn i(s: &StructRef<'_>, name: &str) -> i64 {
    s.int(name).unwrap_or(0)
}

fn name(s: &StructRef<'_>) -> String {
    s.string("name").map(|n| n.into_owned()).unwrap_or_default()
}

fn mat4(s: &StructRef<'_>, name: &str) -> Float4x4 {
    let Some(v) = s.floats::<16>(name) else { return Float4x4::IDENTITY };
    let mut m = Float4x4::IDENTITY;
    for (column, c) in m.0.iter_mut().zip(v.as_chunks::<4>().0) {
        *column = *c;
    }
    m
}

fn mat3(s: &StructRef<'_>, name: &str) -> Float3x3 {
    let mut m = Float4x4::IDENTITY.to_3x3();
    if let Some(v) = s.floats::<9>(name) {
        for (column, c) in m.0.iter_mut().zip(v.as_chunks::<3>().0) {
            *column = *c;
        }
    }
    m
}

fn read_color(s: &StructRef<'_>) -> BoneColor {
    let Some(c) = s.sub("color") else { return BoneColor::Default };
    match i(&c, "palette_index") {
        0 => BoneColor::Default,
        n if n > 0 => BoneColor::Theme(n as usize),
        _ => {
            let Some(w) = c.sub("custom") else { return BoneColor::Default };
            let bytes = |name: &str| [0, 1, 2, 3].map(|i| w.int_at(name, i).unwrap_or(0) as u8);
            BoneColor::Custom(WireColor {
                solid: bytes("solid"),
                select: bytes("select"),
                active: bytes("active"),
                constraints: i(&w, "flag") & 1 != 0,
            })
        }
    }
}

/// Names of bones that are in collections, and of those in one that is shown.
fn bone_collections(file: &BlendFile, arm: &StructRef<'_>) -> (Vec<String>, Vec<String>) {
    const VISIBLE: i64 = 1 << 0;
    const ANCESTORS_VISIBLE: i64 = 1 << 3;
    const SOLO: i64 = 1 << 4;
    let is_solo = i(arm, "flag") & armature_flag::BCOLL_SOLO_ACTIVE != 0;
    let n = usize::try_from(i(arm, "collection_array_num")).unwrap_or(0);
    let (mut any, mut shown) = (Vec::new(), Vec::new());
    for collection in material_slots(file, arm, "collection_array", n).into_iter().flatten() {
        let Some(c) = file.block(collection).and_then(|b| b.first()) else { continue };
        let flags = i(&c, "flags");
        let is_visible = if is_solo {
            flags & SOLO != 0
        } else {
            flags & (VISIBLE | ANCESTORS_VISIBLE) == VISIBLE | ANCESTORS_VISIBLE
        };
        for member in c.list("bones") {
            let Some(bone) = member.deref("bone").and_then(|b| b.first()).map(|b| name(&b)) else { continue };
            if is_visible {
                shown.push(bone.clone());
            }
            any.push(bone);
        }
    }
    any.sort_unstable();
    shown.sort_unstable();
    (any, shown)
}

impl ArmatureData {
    /// Reads the armature `arm` of object `ob`, as it is at rest for the edit mode. `posed`, the
    /// pose the depsgraph evaluated, takes the place of the one saved with the object.
    #[must_use]
    pub fn read(
        file: &BlendFile,
        ob: &StructRef<'_>,
        arm: &StructRef<'_>,
        is_edit: bool,
        posed: Option<&[PosedBone]>,
    ) -> Self {
        let mut bones: Vec<Bone> = Vec::new();
        let (in_any, in_shown) = bone_collections(file, arm);
        let active = arm.deref("act_bone").and_then(|b| b.first()).map(|b| name(&b));
        // Parents before children, as `BKE_armature_foreach_bone` visits them.
        let mut stack: Vec<(StructRef<'_>, Option<usize>)> = Vec::new();
        let roots: Vec<_> = arm.list("bonebase").collect();
        stack.extend(roots.into_iter().rev().map(|b| (b, None)));
        let mut rest: Vec<Float3x3> = Vec::new();
        while let Some((b, parent)) = stack.pop() {
            let index = bones.len();
            let name = name(&b);
            let in_collection = in_any.binary_search(&name).is_err() || in_shown.binary_search(&name).is_ok();
            let flag = i(&b, "flag");
            rest.push(mat3(&b, "bone_mat"));
            bones.push(Bone {
                flag,
                parent,
                mat: mat4(&b, "arm_mat"),
                head: b.floats::<3>("arm_head").unwrap_or_default(),
                tail: b.floats::<3>("arm_tail").unwrap_or_default(),
                length: f(&b, "length"),
                width: [f(&b, "xwidth"), f(&b, "zwidth")],
                rad_head: f(&b, "rad_head"),
                rad_tail: f(&b, "rad_tail"),
                dist: f(&b, "dist"),
                segments: usize::try_from(i(&b, "segments")).unwrap_or(1).max(1),
                drawtype: b.int("drawtype").unwrap_or(bone_draw_type::ARMATURE_DEFINED),
                color: read_color(&b),
                is_visible: in_collection && (!is_edit || flag & bone_flag::HIDDEN_A == 0),
                is_active: active.as_ref() == Some(&name),
                pose: None,
                name,
            });
            let children: Vec<_> = b.list("childbase").collect();
            stack.extend(children.into_iter().rev().map(|c| (c, Some(index))));
        }
        if !is_edit && let Some(pose) = ob.deref("pose").and_then(|p| p.first()) {
            read_pose(&pose, &mut bones, &rest, posed);
        }
        Self { flag: i(arm, "flag"), drawtype: i(arm, "drawtype"), axes_position: f(arm, "axes_position"), bones }
    }
}

/// Moves `bones` to where the pose has them.
fn read_pose(pose: &StructRef<'_>, bones: &mut [Bone], rest: &[Float3x3], posed: Option<&[PosedBone]>) {
    const POSE_SELECTED: i64 = 1 << 6;
    const DRAW_HIDDEN: i64 = 1 << 1;
    const DRAW_NO_CUSTOM_BONE_SIZE: i64 = 1 << 0;
    let channels: Vec<StructRef<'_>> = pose.list("chanbase").collect();
    let by_name = |n: &str| channels.iter().find(|c| c.string("name").is_some_and(|c| c == n));
    let found: Vec<Option<&StructRef<'_>>> = bones.iter().map(|b| by_name(&b.name)).collect();
    let selected: Vec<bool> = found.iter().map(|c| c.is_some_and(|c| i(c, "flag") & POSE_SELECTED != 0)).collect();
    let evaluated: Vec<Option<&PosedBone>> =
        bones.iter().map(|b| posed.and_then(|p| p.iter().find(|e| e.name == b.name))).collect();
    let mats: Vec<Float4x4> = found
        .iter()
        .zip(&evaluated)
        .map(|(c, e)| match e {
            Some(e) => e.pose_mat,
            None => c.map_or(Float4x4::IDENTITY, |c| mat4(c, "pose_mat")),
        })
        .collect();
    let ends: Vec<([f32; 3], [f32; 3])> = found
        .iter()
        .zip(&evaluated)
        .map(|(c, e)| match e {
            Some(e) => (e.head, e.tail),
            None => {
                let at = |n: &str| c.and_then(|c| c.floats::<3>(n)).unwrap_or_default();
                (at("pose_head"), at("pose_tail"))
            }
        })
        .collect();
    let parents: Vec<Option<usize>> = bones.iter().map(|b| b.parent).collect();
    let no_rest = Float4x4::IDENTITY.to_3x3();
    for (index, (bone, c)) in bones.iter_mut().zip(&found).enumerate() {
        let Some(c) = c else {
            bone.is_visible = false;
            continue;
        };
        let is_selected = |i: usize| selected.get(i).copied().unwrap_or(false);
        let drawflag = i(c, "drawflag");
        bone.is_visible &= drawflag & DRAW_HIDDEN == 0;
        bone.flag = (bone.flag & !bone_flag::SELECTED) | (i64::from(is_selected(index)) * bone_flag::SELECTED);
        bone.mat = mats.get(index).copied().unwrap_or(Float4x4::IDENTITY);
        (bone.head, bone.tail) = ends.get(index).copied().unwrap_or_default();
        let own = read_color(c);
        if own != BoneColor::Default {
            bone.color = own;
        }

        // `bone_mat = pchan->custom_tx ? pchan->custom_tx->pose_mat : pchan->pose_mat`: the other
        // channel's pose is the evaluated one when the depsgraph gave one (`mats`), by its name.
        let shape = c.deref("custom").and_then(|b| b.first());
        let custom_axes = shape.as_ref().map(|_| match c.deref("custom_tx").and_then(|b| b.first()) {
            Some(other) => {
                let name = other.string("name");
                let at = found.iter().position(|f| f.is_some_and(|f| f.string("name") == name));
                at.and_then(|i| mats.get(i).copied()).unwrap_or_else(|| mat4(&other, "pose_mat"))
            }
            None => bone.mat,
        });
        let custom = shape.and_then(|shape| {
            const OB_EMPTY: i64 = 0;
            const OB_MESH: i64 = 1;
            let kind = match i(&shape, "type") {
                OB_MESH => CustomShapeKind::Mesh(shape.deref("data")?.index),
                OB_EMPTY if i(&shape, "empty_drawtype") != empty_type::IMAGE => CustomShapeKind::Empty {
                    drawtype: i(&shape, "empty_drawtype"),
                    drawsize: f(&shape, "empty_drawsize"),
                },
                _ => return None,
            };
            // `draw_bone_update_disp_matrix_custom_shape`
            let length = if drawflag & DRAW_NO_CUSTOM_BONE_SIZE != 0 { 1.0 } else { bone.length };
            let scale = c.floats::<3>("custom_scale_xyz").unwrap_or([1.0; 3]);
            let base = custom_axes.unwrap_or(bone.mat);
            let euler = c.floats::<3>("custom_rotation_euler").unwrap_or_default();
            const ROT_MODE_XYZ: i32 = 1;
            let turn = blenlib::math_rotation::eulo_to_mat3(euler, ROT_MODE_XYZ).to_4x4();
            let mat = base.translated(c.floats::<3>("custom_translation").unwrap_or_default()).mul(&turn);
            Some(CustomShape {
                kind,
                mat: mat.rescaled(scale.map(|s| s * length)),
                wire_width: c.float("custom_shape_wire_width").unwrap_or(1.0),
            })
        });

        // `draw_bone_degrees_of_freedom`
        let mut limit_space = Float4x4::IDENTITY.translated(bone.mat.location());
        if let Some(parent) = bone.parent.and_then(|p| mats.get(p)) {
            limit_space = limit_space.mul(&parent.with_location([0.0; 3]));
        }
        limit_space = limit_space.mul(&rest.get(index).copied().unwrap_or(no_rest).to_4x4());
        let scale = bone.length * c.floats::<3>("scale").or_else(|| c.floats::<3>("size")).map_or(1.0, |[_, y, _]| y);
        limit_space = limit_space.mul(&Float4x4::from_scale([scale, -scale, scale]));

        bone.pose = Some(PoseBone {
            constflag: i(c, "constflag"),
            ikflag: i(c, "ikflag"),
            limitmin: c.floats::<3>("limitmin").unwrap_or_default(),
            limitmax: c.floats::<3>("limitmax").unwrap_or_default(),
            limit_space,
            custom,
            custom_axes,
            ik_lines: ik_lines(c, index, &parents, &ends),
            show_relation: is_selected(index) || bone.parent.is_some_and(is_selected),
        });
    }
}

/// `pchan_draw_ik_lines`: from a bone's tail to the head of the chain that its constraints move.
fn ik_lines(c: &StructRef<'_>, bone: usize, parents: &[Option<usize>], ends: &[([f32; 3], [f32; 3])]) -> Vec<IkLine> {
    const KINEMATIC: i64 = 3;
    const SPLINEIK: i64 = 23;
    const IK_TIP: i64 = 1 << 0;
    let mut lines = Vec::new();
    let parent = |i: usize| parents.get(i).copied().flatten();
    for con in c.list("constraints") {
        let (kind, data) = (i(&con, "type"), con.deref("data").and_then(|b| b.first()));
        let Some(data) = data.filter(|_| f(&con, "enforce") != 0.0) else { continue };
        let (mut at, length) = match kind {
            KINEMATIC => {
                let from_tip = i(&data, "flag") & IK_TIP != 0;
                (if from_tip { Some(bone) } else { parent(bone) }, i(&data, "rootbone"))
            }
            SPLINEIK => (Some(bone), i(&data, "chainlen")),
            _ => continue,
        };
        let Some(start) = at.and_then(|i| ends.get(i)).map(|(_, tail)| *tail) else { continue };
        let mut count = 0;
        while let Some(next) = at.and_then(parent) {
            count += 1;
            if count == length || (kind == KINEMATIC && count > 255) {
                break;
            }
            at = Some(next);
        }
        if kind == SPLINEIK && at == Some(bone) {
            continue;
        }
        if let Some((head, _)) = at.and_then(|i| ends.get(i)) {
            lines.push(IkLine { start, end: *head, is_spline: kind == SPLINEIK });
        }
    }
    lines
}
