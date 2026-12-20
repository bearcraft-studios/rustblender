// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_speaker.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_speaker(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Speaker", Some("ID"));
    brna.def_struct_ui_text(srna, "Speaker", "Speaker data-block for 3D audio speaker objects");
    brna.def_struct_ui_icon(srna, ICON_SPEAKER);
    prop = brna.def_property(srna, "muted", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SPK_MUTED as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Mute", "Mute the speaker");
    brna.def_property_translation_context(prop, Some("Sound"));
    prop = brna.def_property(srna, "sound", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Sound");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Sound", "Sound data-block used by this speaker");
    prop = brna.def_property(srna, "volume_max", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Maximum Volume", "Maximum volume, no matter how near the object is");
    prop = brna.def_property(srna, "volume_min", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Minimum Volume", "Minimum volume, no matter how far away the object is");
    prop = brna.def_property(srna, "distance_max", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Maximum Distance", "Maximum distance for volume calculation, no matter how far away the object is");
    prop = brna.def_property(srna, "distance_reference", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Reference Distance", "Reference distance at which volume is 100%");
    prop = brna.def_property(srna, "attenuation", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_text(prop, "Attenuation", "How strong the distance affects volume, depending on distance model");
    prop = brna.def_property(srna, "cone_angle_outer", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 360.0);
    brna.def_property_ui_text(prop, "Outer Cone Angle", "Angle of the outer cone, in degrees, outside this cone the volume is the outer cone volume, between inner and outer cone the volume is interpolated");
    prop = brna.def_property(srna, "cone_angle_inner", PROP_FLOAT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 360.0);
    brna.def_property_ui_text(prop, "Inner Cone Angle", "Angle of the inner cone, in degrees, inside the cone the volume is 100%");
    prop = brna.def_property(srna, "cone_volume_outer", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Outer Cone Volume", "Volume outside the outer cone");
    prop = brna.def_property(srna, "volume", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Volume", "How loud the sound is");
    brna.def_property_translation_context(prop, Some("Sound"));
    prop = brna.def_property(srna, "pitch", PROP_FLOAT, PROP_NONE);
    brna.def_property_range(prop, 0.1, 10.0);
    brna.def_property_ui_text(prop, "Pitch", "Playback pitch of the sound");
    brna.def_property_translation_context(prop, Some("Sound"));
    rna_def_animdata_common(brna, srna);
}

pub fn def_speaker(brna: &mut BlenderRna) {
    rna_def_speaker(brna);
}
