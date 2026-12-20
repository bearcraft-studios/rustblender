// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_sound.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub(crate) static rna_enum_audio_channels_items: &[EnumPropertyItem] = &[
    item(SOUND_CHANNELS_INVALID, "INVALID", ICON_NONE, "Invalid", "Invalid"),
    item(SOUND_CHANNELS_MONO, "MONO", ICON_NONE, "Mono", "Mono"),
    item(SOUND_CHANNELS_STEREO, "STEREO", ICON_NONE, "Stereo", "Stereo"),
    item(SOUND_CHANNELS_STEREO_LFE, "STEREO_LFE", ICON_NONE, "Stereo LFE", "Stereo FX"),
    item(SOUND_CHANNELS_SURROUND4, "CHANNELS_4", ICON_NONE, "4 Channels", "4 Channels"),
    item(SOUND_CHANNELS_SURROUND5, "CHANNELS_5", ICON_NONE, "5 Channels", "5 Channels"),
    item(SOUND_CHANNELS_SURROUND51, "SURROUND_51", ICON_NONE, "5.1 Surround", "5.1 Surround"),
    item(SOUND_CHANNELS_SURROUND61, "SURROUND_61", ICON_NONE, "6.1 Surround", "6.1 Surround"),
    item(SOUND_CHANNELS_SURROUND71, "SURROUND_71", ICON_NONE, "7.1 Surround", "7.1 Surround"),
];

fn rna_def_sound(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Sound", Some("ID"));
    brna.def_struct_sdna(srna, "bSound");
    brna.def_struct_ui_text(srna, "Sound", "Sound data-block referencing an external or packed sound file");
    brna.def_struct_ui_icon(srna, ICON_SOUND);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("filepath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "File Path", "Sound sample file used by this Sound data-block");
    brna.def_property_update(prop, 0, Some("rna_Sound_update"));
    prop = brna.def_property(srna, "packed_file", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("packedfile"));
    brna.def_property_ui_text(prop, "Packed File", "");
    prop = brna.def_property(srna, "use_memory_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SOUND_FLAGS_CACHING as i64);
    brna.def_property_ui_text(prop, "Caching", "The sound file is decoded and loaded into RAM");
    brna.def_property_update(prop, 0, Some("rna_Sound_caching_update"));
    prop = brna.def_property(srna, "use_mono", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), SOUND_FLAGS_MONO as i64);
    brna.def_property_ui_text(prop, "Mono", "If the file contains multiple audio channels they are rendered to a single one");
    brna.def_property_update(prop, 0, Some("rna_Sound_update"));
    prop = brna.def_property(srna, "samplerate", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("samplerate"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Sample Rate", "Sample rate of the audio in Hz");
    prop = brna.def_property(srna, "channels", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("audio_channels"));
    brna.def_property_enum_items(prop, rna_enum_audio_channels_items);
    brna.def_property_enum_default(prop, SOUND_CHANNELS_INVALID);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Audio channels", "Definition of audio channels");
    api_sound(brna, srna);
}

pub fn def_sound(brna: &mut BlenderRna) {
    rna_def_sound(brna);
}
