// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_shader_shared.hh, draw_command_shared.hh and
// draw_defines.hh (v5.3.1): the structs shared with the shaders (shaders/draw_shader_shared.wgsl)
// and the slots the draw manager binds its buffers to.

use blenlib::Float4x4;
use bytemuck::{Pod, Zeroable};

pub const DRW_VIEW_MAX: usize = 64;

pub const DRW_VIEW_UBO_SLOT: u32 = 11;
pub const DRW_VIEW_CULLING_UBO_SLOT: u32 = 10;
pub const DRW_CLIPPING_UBO_SLOT: u32 = 5;
pub const DRW_RESOURCE_ID_SLOT: u32 = 11;
pub const DRW_OBJ_MAT_SLOT: u32 = 10;
pub const DRW_OBJ_INFOS_SLOT: u32 = 9;

pub const DRW_COMMAND_GROUP_SIZE: u32 = 64;
pub const DRW_FINALIZE_GROUP_SIZE: u32 = 64;
pub const DRW_VISIBILITY_GROUP_SIZE: u32 = 32;

pub type Mat4 = [[f32; 4]; 4];

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct ViewMatrices {
    pub viewmat: Mat4,
    pub viewinv: Mat4,
    pub winmat: Mat4,
    pub wininv: Mat4,
}

impl ViewMatrices {
    #[must_use]
    pub fn is_perspective(&self) -> bool {
        let [.., w] = self.winmat;
        w[3] == 0.0
    }

    /// Towards the viewer, world space.
    #[must_use]
    pub fn forward(&self) -> [f32; 3] {
        let [_, _, z, _] = self.viewinv;
        [z[0], z[1], z[2]]
    }

    #[must_use]
    pub fn persmat(&self) -> Float4x4 {
        Float4x4(self.winmat).mul(&Float4x4(self.viewmat))
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct ViewCullingData {
    /// Near bottom left, far bottom left, far top left, near top left, then the same on the right.
    pub corners: [[f32; 4]; 8],
    /// Left, bottom, far, top, near, right; normals point inside.
    pub planes: [[f32; 4]; 6],
    /// Centre and radius; a radius of -1 switches the view off.
    pub bound_sphere: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct ObjectMatrices {
    pub model: Mat4,
    pub model_inverse: Mat4,
}

pub mod object_info_flag {
    pub const SELECTED: u32 = 1 << 0;
    pub const FROM_DUPLI: u32 = 1 << 1;
    pub const FROM_SET: u32 = 1 << 2;
    pub const ACTIVE: u32 = 1 << 3;
    pub const NEGATIVE_SCALE: u32 = 1 << 4;
    pub const HOLDOUT: u32 = 1 << 5;
    pub const ACTIVE_EDIT_MODE: u32 = 1 << 6;
    pub const NO_INFO: u32 = !HOLDOUT;
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct ObjectInfos {
    pub orco_add: [f32; 3],
    pub object_attrs_offset: u32,
    pub orco_mul: [f32; 3],
    pub object_attrs_len: u32,
    pub ob_color: [f32; 4],
    pub index: u32,
    pub light_and_shadow_set_membership: u32,
    pub random: f32,
    pub flag: u32,
    pub shadow_terminator_normal_offset: f32,
    pub shadow_terminator_geometry_offset: f32,
    pub _pad: [f32; 2],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq)]
pub struct ObjectBounds {
    pub bounding_corners: [[f32; 4]; 4],
    pub bounding_sphere: [f32; 4],
}

/// A batch drawn with one state: how many instances, and where its two commands go.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, Eq)]
pub struct DrawGroup {
    pub next: u32,
    /// First instance in the resource id buffer, and how many at most.
    pub start: u32,
    pub len: u32,
    pub front_facing_len: u32,
    pub vertex_len: i32,
    pub vertex_first: i32,
    /// -1 for draws without an index buffer.
    pub base_index: i32,
    pub total_counter: u32,
    pub front_facing_counter: u32,
    pub back_facing_counter: u32,
    pub command_back: u32,
    pub command_front: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable, PartialEq, Eq)]
pub struct DrawPrototype {
    pub group_id: u32,
    /// Resource index with handedness in the highest bit.
    pub res_id: u32,
    pub custom_id: u32,
    pub instance_len: u32,
}
