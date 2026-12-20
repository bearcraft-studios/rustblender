// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_timeline.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_timeline_marker(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("TimelineMarker", None);
    brna.def_struct_sdna(srna, "TimeMarker");
    brna.def_struct_ui_text(srna, "Marker", "Marker for noting points in the timeline");
    brna.def_struct_system_idprops_func(srna, Some("rna_TimelineMarker_idprops"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, 0, Some("rna_TimelineMarker_update"));
    prop = brna.def_property(srna, "frame", PROP_INT, PROP_TIME);
    brna.def_property_ui_text(prop, "Frame", "The frame on which the timeline marker appears");
    brna.def_property_update(prop, 0, Some("rna_TimelineMarker_update"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), 1);
    brna.def_property_ui_text(prop, "Select", "Marker selection state");
    brna.def_property_update(prop, 0, Some("rna_TimelineMarker_update"));
    prop = brna.def_property(srna, "camera", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Camera", "Camera that becomes active on this frame");
    brna.def_property_update(prop, 0, Some("rna_TimelineMarker_camera_update"));
}

pub fn def_timeline_marker(brna: &mut BlenderRna) {
    rna_def_timeline_marker(brna);
}
