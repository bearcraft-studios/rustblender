// SPDX-FileCopyrightText: 2019-2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/engines/overlay/overlay_name.hh, and `draw_bone_name` from
// overlay_armature.cc (v5.3.1).

//! Names of objects, and of bones, beside them.

use super::overlay_bone::{ArmatureData, armature_flag, bone_flag};
use super::overlay_private::{Resources, State};
use crate::intern::draw_context::ObjectRef;
use crate::intern::draw_manager_text::TextStore;

/// `Object.dtx`.
const OB_DRAWNAME: i64 = 1 << 3;

/// The name of an object that shows it, in the colour of its lines.
pub fn object_name(text: &mut TextStore, ob: &ObjectRef, res: &Resources, state: &State) {
    if !state.show_text || ob.dtx & OB_DRAWNAME == 0 {
        return;
    }
    let name = ob.id_name.get(2..).unwrap_or("");
    text.add(ob.object_to_world.location(), name, [10, 0], res.object_wire_color_bytes(ob), false);
}

/// The names of an armature's bones, in their middle.
pub fn bone_names(
    text: &mut TextStore,
    ob: &ObjectRef,
    armature: &ArmatureData,
    is_object_mode: bool,
    res: &Resources,
    state: &State,
) {
    if !state.show_text || armature.flag & armature_flag::DRAWNAMES == 0 {
        return;
    }
    let (plain, highlight) = res.text_colors();
    for bone in armature.bones.iter().filter(|b| b.is_visible) {
        let is_selected = bone.flag & bone_flag::SELECTED != 0 && !is_object_mode;
        let middle = blenlib::mul_v3_fl(blenlib::add_v3(bone.head, bone.tail), 0.5);
        let at = ob.object_to_world.transform_point(middle);
        text.add(at, &bone.name, [10, 0], if is_selected { highlight } else { plain }, true);
    }
}
