// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_sequencer.cc (v5.3.1) by hand; tools/convert.py puts it in
// src/define/rna_sequencer.rs.

fn rna_def_effects(brna: &mut BlenderRna) {
    rna_def_compositor_effect_nodes_properties(brna);
    for effect in def_effects {
        let srna = brna.def_struct(effect.struct_name, Some("EffectStrip"));
        brna.def_struct_ui_text(srna, effect.ui_name, effect.ui_desc);
        brna.def_struct_sdna(srna, "Strip");
        rna_def_effect_inputs(brna, srna, effect.inputs);
        if let Some(func) = effect.func {
            func(brna, srna);
        }
    }
}
