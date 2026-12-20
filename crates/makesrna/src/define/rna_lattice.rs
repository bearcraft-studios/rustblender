// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_lattice.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_latticepoint(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LatticePoint", None);
    brna.def_struct_sdna(srna, "BPoint");
    brna.def_struct_ui_text(srna, "LatticePoint", "Point in the lattice grid");
    brna.def_struct_path_func(srna, Some("rna_LatticePoint_path"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("f1"), SELECT as i64);
    brna.def_property_ui_text(prop, "Point selected", "Selection status");
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_LatticePoint_co_get"), None, None);
    brna.def_property_ui_text(prop, "Location", "Original undeformed location used to calculate the strength of the deform effect (edit/animate the Deformed Location instead)");
    prop = brna.def_property(srna, "co_deform", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("vec"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Deformed Location", "");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_data"));
    prop = brna.def_property(srna, "weight_softbody", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("weight"));
    brna.def_property_range(prop, 0.01, 100.0);
    brna.def_property_ui_text(prop, "Weight", "Softbody goal weight");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_data"));
    prop = brna.def_property(srna, "groups", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_LatticePoint_groups_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "VertexGroupElement");
    brna.def_property_ui_text(prop, "Groups", "Weights for the vertex groups this point is member of");
}

fn rna_def_lattice(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Lattice", Some("ID"));
    brna.def_struct_ui_text(srna, "Lattice", "Lattice data-block defining a grid for deforming other objects");
    brna.def_struct_ui_icon(srna, ICON_LATTICE_DATA);
    prop = brna.def_property(srna, "points_u", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("pntsu"));
    brna.def_property_int_funcs(prop, Some("rna_Lattice_points_u_get"), Some("rna_Lattice_points_u_set"), None);
    brna.def_property_range(prop, 1.0, 64.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "U", "Points in U direction (cannot be changed when there are shape keys)");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_size"));
    brna.def_property_editable_func(prop, Some("rna_Lattice_size_editable"));
    prop = brna.def_property(srna, "points_v", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("pntsv"));
    brna.def_property_int_funcs(prop, Some("rna_Lattice_points_v_get"), Some("rna_Lattice_points_v_set"), None);
    brna.def_property_range(prop, 1.0, 64.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "V", "Points in V direction (cannot be changed when there are shape keys)");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_size"));
    brna.def_property_editable_func(prop, Some("rna_Lattice_size_editable"));
    prop = brna.def_property(srna, "points_w", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("pntsw"));
    brna.def_property_int_funcs(prop, Some("rna_Lattice_points_w_get"), Some("rna_Lattice_points_w_set"), None);
    brna.def_property_range(prop, 1.0, 64.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "W", "Points in W direction (cannot be changed when there are shape keys)");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_size"));
    brna.def_property_editable_func(prop, Some("rna_Lattice_size_editable"));
    prop = brna.def_property(srna, "interpolation_type_u", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("typeu"));
    brna.def_property_enum_items(prop, rna_enum_keyblock_type_items);
    brna.def_property_ui_text(prop, "Interpolation Type U", "");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_data_editlatt"));
    prop = brna.def_property(srna, "interpolation_type_v", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("typev"));
    brna.def_property_enum_items(prop, rna_enum_keyblock_type_items);
    brna.def_property_ui_text(prop, "Interpolation Type V", "");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_data_editlatt"));
    prop = brna.def_property(srna, "interpolation_type_w", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("typew"));
    brna.def_property_enum_items(prop, rna_enum_keyblock_type_items);
    brna.def_property_ui_text(prop, "Interpolation Type W", "");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_data_editlatt"));
    prop = brna.def_property(srna, "use_outside", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LT_OUTSIDE as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_Lattice_use_outside_set"));
    brna.def_property_ui_text(prop, "Outside", "Only display and take into account the outer vertices");
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_data_editlatt"));
    prop = brna.def_property(srna, "vertex_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("vgroup"));
    brna.def_property_ui_text(prop, "Vertex Group", "Vertex group to apply the influence of the lattice");
    brna.def_property_string_funcs(prop, None, None, Some("rna_Lattice_vg_name_set"));
    brna.def_property_update(prop, 0, Some("rna_Lattice_update_data_editlatt"));
    prop = brna.def_property(srna, "shape_keys", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("key"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_clear_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_ui_text(prop, "Shape Keys", "");
    prop = brna.def_property(srna, "points", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "LatticePoint");
    brna.def_property_collection_funcs(prop, Some("rna_Lattice_points_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Points", "Points of the lattice");
    prop = brna.def_property(srna, "is_editmode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Lattice_is_editmode_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Editmode", "True when used in editmode");
    rna_def_animdata_common(brna, srna);
    api_lattice(brna, srna);
}

pub fn def_lattice(brna: &mut BlenderRna) {
    rna_def_lattice(brna);
    rna_def_latticepoint(brna);
}
