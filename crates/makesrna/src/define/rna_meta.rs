// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_meta.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_metaelement(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("MetaElement", None);
    brna.def_struct_sdna(srna, "MetaElem");
    brna.def_struct_ui_text(srna, "Metaball Element", "Blobby element in a metaball data-block");
    brna.def_struct_path_func(srna, Some("rna_MetaElement_path"));
    brna.def_struct_ui_icon(srna, ICON_OUTLINER_DATA_META);
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_metaelem_type_items);
    brna.def_property_ui_text(prop, "Type", "Metaball type");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "co", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("x"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Location", "");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_float_sdna(prop, None, Some("quat"));
    brna.def_property_ui_text(prop, "Rotation", "Normalized quaternion rotation");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_rotation"));
    prop = brna.def_property(srna, "radius", PROP_FLOAT, PROP_UNSIGNED | PROP_UNIT_LENGTH);
    brna.def_property_float_sdna(prop, None, Some("rad"));
    brna.def_property_ui_text(prop, "Radius", "");
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "size_x", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("expx"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 0.0, 20.0);
    brna.def_property_ui_text(prop, "Size X", "Size of element, use of components depends on element type");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "size_y", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("expy"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 0.0, 20.0);
    brna.def_property_ui_text(prop, "Size Y", "Size of element, use of components depends on element type");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "size_z", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("expz"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_range(prop, 0.0, 20.0);
    brna.def_property_ui_text(prop, "Size Z", "Size of element, use of components depends on element type");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "stiffness", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("s"));
    brna.def_property_range(prop, 0.0, 10.0);
    brna.def_property_ui_text(prop, "Stiffness", "Stiffness defines how much of the element to fill");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "use_negative", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MB_NEGATIVE as i64);
    brna.def_property_ui_text(prop, "Negative", "Set metaball as negative one");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "use_scale_stiffness", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), MB_SCALE_RAD as i64);
    brna.def_property_ui_text(prop, "Scale Stiffness", "Scale stiffness instead of radius");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_redraw_data"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), 1);
    brna.def_property_ui_text(prop, "Select", "Select element");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_redraw_data"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), MB_HIDE as i64);
    brna.def_property_ui_text(prop, "Hide", "Hide element");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
}

fn rna_def_metaball_elements(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "MetaBallElements");
    srna = brna.def_struct("MetaBallElements", None);
    brna.def_struct_sdna(srna, "MetaBall");
    brna.def_struct_ui_text(srna, "Metaball Elements", "Collection of metaball elements");
    func = brna.def_function(srna, "new", Some("rna_MetaBall_elements_new"));
    brna.def_function_ui_description(func, "Add a new element to the metaball");
    brna.def_enum(func, "type", rna_enum_metaelem_type_items, MB_BALL, "", "Type for the new metaball element");
    parm = brna.def_pointer(func, "element", "MetaElement", "", "The newly created metaball element");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_MetaBall_elements_remove"));
    brna.def_function_ui_description(func, "Remove an element from the metaball");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "element", "MetaElement", "", "The element to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_MetaBall_elements_clear"));
    brna.def_function_ui_description(func, "Remove all elements from the metaball");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("lastelem"));
    brna.def_property_ui_text(prop, "Active Element", "Last selected element");
}

fn rna_def_metaball(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_update_items: &[EnumPropertyItem] = &[
        item(MB_UPDATE_ALWAYS, "UPDATE_ALWAYS", 0, "Always", "While editing, update metaball always"),
        item(MB_UPDATE_HALFRES, "HALFRES", 0, "Half", "While editing, update metaball in half resolution"),
        item(MB_UPDATE_FAST, "FAST", 0, "Fast", "While editing, update metaball without polygonization"),
        item(MB_UPDATE_NEVER, "NEVER", 0, "Never", "While editing, don't update metaball at all"),
    ];
    srna = brna.def_struct("MetaBall", Some("ID"));
    brna.def_struct_ui_text(srna, "MetaBall", "Metaball data-block to define blobby surfaces");
    brna.def_struct_ui_icon(srna, ICON_META_DATA);
    prop = brna.def_property(srna, "elements", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("elems"), None);
    brna.def_property_struct_type(prop, "MetaElement");
    brna.def_property_ui_text(prop, "Elements", "Metaball elements");
    rna_def_metaball_elements(brna, prop);
    prop = brna.def_property(srna, "update_method", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_update_items);
    brna.def_property_ui_text(prop, "Update", "Metaball edit update behavior");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "resolution", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("wiresize"));
    brna.def_property_range(prop, 0.005, 10000.0);
    brna.def_property_ui_range(prop, 0.05, 1000.0, 2.5, 3);
    brna.def_property_ui_text(prop, "Viewport Size", "Polygonization resolution in the 3D viewport");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "render_resolution", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("rendersize"));
    brna.def_property_range(prop, 0.005, 10000.0);
    brna.def_property_ui_range(prop, 0.025, 1000.0, 2.5, 3);
    brna.def_property_ui_text(prop, "Render Size", "Polygonization resolution in rendering");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "threshold", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("thresh"));
    brna.def_property_range(prop, 0.0, 5.0);
    brna.def_property_ui_text(prop, "Threshold", "Influence of metaball elements");
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "use_auto_texspace", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("texspace_flag"), MB_TEXSPACE_FLAG_AUTO as i64);
    brna.def_property_ui_text(prop, "Auto Texture Space", "Adjust active object's texture space automatically when transforming object");
    prop = brna.def_property(srna, "texspace_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Texture Space Location", "Texture space location");
    brna.def_property_editable_func(prop, Some("rna_Meta_texspace_editable"));
    brna.def_property_float_funcs(prop, Some("rna_Meta_texspace_location_get"), Some("rna_Meta_texspace_location_set"), None);
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "texspace_size", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 3);
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_text(prop, "Texture Space Size", "Texture space size");
    brna.def_property_editable_func(prop, Some("rna_Meta_texspace_editable"));
    brna.def_property_float_funcs(prop, Some("rna_Meta_texspace_size_get"), Some("rna_Meta_texspace_size_set"), None);
    brna.def_property_update(prop, 0, Some("rna_MetaBall_update_data"));
    prop = brna.def_property(srna, "materials", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("mat"), Some("totcol"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_ui_text(prop, "Materials", "");
    brna.def_property_srna(prop, "IDMaterials");
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, None, Some("rna_IDMaterials_assign_int"));
    prop = brna.def_property(srna, "is_editmode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Meta_is_editmode_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Editmode", "True when used in editmode");
    rna_def_animdata_common(brna, srna);
    api_meta(brna, srna);
}

pub fn def_meta(brna: &mut BlenderRna) {
    rna_def_metaelement(brna);
    rna_def_metaball(brna);
}
