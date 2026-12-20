// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_speaker.hh (v5.3.1).

//! Speakers.

use super::overlay_base::shapes_end_sync;
use super::overlay_private::{ExtraInstanceBuf, Resources, ShapeInstanceBuf, State};
use super::overlay_shader_shared::ExtraInstanceData;
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_pass::Pass;
use gpu::Context;

#[derive(Debug)]
pub struct Speakers {
    pub ps: Pass,
    enabled: bool,
    speaker: ExtraInstanceBuf,
}

impl Default for Speakers {
    fn default() -> Self {
        Self { ps: Pass::simple("Speakers"), enabled: false, speaker: ShapeInstanceBuf::new("speaker_data_buf") }
    }
}

impl Speakers {
    pub fn begin_sync(&mut self, state: &State) {
        self.enabled = state.show_extras();
        self.ps.init();
        self.speaker.clear();
    }

    pub fn object_sync(&mut self, ob: &ObjectRef, res: &Resources) {
        if self.enabled {
            self.speaker.append(ExtraInstanceData::new(&ob.object_to_world, res.object_wire_color(ob), 1.0));
        }
    }

    pub fn end_sync(&mut self, ctx: &Context, res: &Resources, state: &State) {
        shapes_end_sync(ctx, &mut self.ps, res, state, &mut [(&mut self.speaker, &res.shapes.speaker)]);
    }
}
