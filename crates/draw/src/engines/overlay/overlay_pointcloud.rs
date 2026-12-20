// SPDX-FileCopyrightText: 2023-2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_pointcloud.hh (v5.3.1).

//! The selected points of point clouds in edit mode.

use super::overlay_private::{Resources, State};
use super::overlay_shader as shaders;
use crate::intern::draw_handle::ResourceHandle;
use crate::intern::draw_pass::Pass;
use crate::intern::draw_pointcloud::PointCloudBatchCache;
use crate::intern::draw_state::DrawState;
use gpu::{Context, PrimType};

#[derive(Debug)]
pub struct PointClouds {
    pub ps: Pass,
}

impl Default for PointClouds {
    fn default() -> Self {
        Self { ps: Pass::main("PointCloud") }
    }
}

impl PointClouds {
    pub fn begin_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        self.ps.init();
        let name = "overlay_edit_pointcloud";
        let Some(shader) = ctx.shaders.get(name, || shaders::edit_object(name)) else { return };
        let pass_state = DrawState::WRITE_COLOR | DrawState::WRITE_DEPTH | DrawState::DEPTH_LESS_EQUAL;
        self.ps.state_set(Pass::ROOT, pass_state | state.clip_state());
        self.ps.shader_set(Pass::ROOT, &shader);
        res.bind(&mut self.ps, Pass::ROOT);
    }

    pub fn edit_object_sync(&mut self, points: &PointCloudBatchCache, handle: ResourceHandle) {
        if let Some(batch) = &points.edit_selection {
            self.ps.draw_expand(Pass::ROOT, batch, PrimType::Tris, 2, handle);
        }
    }
}
