// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_sculpt_paint.cc (v5.3.1) by hand; tools/convert.py puts it in
// src/define/rna_sculpt_paint.rs.

/// A property for each of the shared automasking flags.
fn rna_def_mesh_automasking_flags(brna: &mut BlenderRna, srna: StructId) {
    for entry in rna_enum_shared_automasking_flag_items {
        let prop = brna.def_property(srna, entry.identifier.clone(), PROP_BOOLEAN, PROP_NONE);
        brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
        brna.def_property_boolean_sdna(prop, None, Some("flags"), i64::from(entry.value));
        brna.def_property_ui_text(
            prop,
            entry.name.clone().unwrap_or_default(),
            entry.description.clone().unwrap_or_default(),
        );
        if entry.value == BRUSH_AUTOMASKING_CAVITY_NORMAL {
            brna.def_property_boolean_funcs(prop, None, Some("rna_MeshAutomaskingSettings_cavity_set"));
        } else if entry.value == BRUSH_AUTOMASKING_CAVITY_INVERTED {
            brna.def_property_boolean_funcs(prop, None, Some("rna_MeshAutomaskingSettings_invert_cavity_set"));
        }
        brna.def_property_update(prop, 0, Some("rna_MeshAutomaskingSettings_update"));
    }
}
