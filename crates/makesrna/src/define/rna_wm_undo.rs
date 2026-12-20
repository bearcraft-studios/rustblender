// SPDX-FileCopyrightText: 2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_wm_undo.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn def_undo(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("UndoStep", None);
    brna.def_struct_ui_text(srna, "Undo Step", "A single step in the undo history");
    brna.def_struct_flag(srna, STRUCT_NO_DATABLOCK_IDPROPERTIES);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_UndoStep_name_get"), Some("rna_UndoStep_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Label of the undo step");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, Some("rna_UndoStep_type_get"), None, Some("rna_UndoStep_type_itemf"));
    brna.def_property_ui_text(prop, "Type", "Type of the undo step");
    prop = brna.def_property(srna, "is_substep", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_UndoStep_is_substep_get"), None);
    brna.def_property_ui_text(prop, "Is Substep", "If true, this is a sub-step and should not be shown to the user for undo/redo selection as it is not accessible on its own");
    srna = brna.def_struct("UndoStack", None);
    brna.def_struct_ui_text(srna, "Undo Stack", "Read-only access to the undo stack");
    prop = brna.def_property(srna, "steps", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "UndoStep");
    brna.def_property_ui_text(prop, "Steps", "List of undo steps");
    brna.def_property_collection_funcs(prop, Some("rna_UndoStack_steps_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_UndoStack_steps_get"), Some("rna_UndoStack_steps_length"), None, None, None);
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_UndoStack_active_index_get"), None, None);
    brna.def_property_ui_text(prop, "Active Index", "Index of currently active undo step");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "UndoStep");
    brna.def_property_pointer_funcs(prop, Some("rna_UndoStack_active_get"), None, None, None);
    brna.def_property_ui_text(prop, "Active", "Currently active undo step");
}
