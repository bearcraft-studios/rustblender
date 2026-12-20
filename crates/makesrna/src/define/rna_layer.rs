// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_layer.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

fn rna_def_layer_collection(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    srna = brna.def_struct("LayerCollection", None);
    brna.def_struct_ui_text(srna, "Layer Collection", "Layer collection");
    brna.def_struct_ui_icon(srna, ICON_OUTLINER_COLLECTION);
    prop = brna.def_property(srna, "collection", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_ui_text(prop, "Collection", "Collection this layer collection is wrapping");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("collection->id.name"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Name", "Name of this layer collection (same as its collection one)");
    brna.def_property_string_funcs(prop, Some("rna_LayerCollection_name_get"), Some("rna_LayerCollection_name_length"), None);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "children", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("layer_collections"), None);
    brna.def_property_struct_type(prop, "LayerCollection");
    brna.def_property_ui_text(prop, "Children", "Layer collection children");
    brna.def_property_collection_funcs(prop, Some("rna_LayerCollection_children_begin"), None, None, None, None, Some("rna_LayerCollection_children_lookupint"), Some("rna_LayerCollection_children_lookupstring"), None);
    prop = brna.def_property(srna, "exclude", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LAYER_COLLECTION_EXCLUDE as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_LayerCollection_exclude_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Exclude from View Layer", "Exclude from view layer");
    brna.def_property_ui_icon(prop, ICON_CHECKBOX_HLT, -1);
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, Some("rna_LayerCollection_exclude_update"));
    prop = brna.def_property(srna, "holdout", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LAYER_COLLECTION_HOLDOUT as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_LayerCollection_holdout_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_icon(prop, ICON_HOLDOUT_OFF, 1);
    brna.def_property_ui_text(prop, "Holdout", "Mask out objects in collection from view layer");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, Some("rna_LayerCollection_update"));
    prop = brna.def_property(srna, "indirect_only", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LAYER_COLLECTION_INDIRECT_ONLY as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_LayerCollection_indirect_only_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_icon(prop, ICON_INDIRECT_ONLY_OFF, 1);
    brna.def_property_ui_text(prop, "Indirect Only", "Objects in collection only contribute indirectly (through shadows and reflections) in the view layer");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, Some("rna_LayerCollection_update"));
    prop = brna.def_property(srna, "hide_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LAYER_COLLECTION_HIDE as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_LayerCollection_hide_viewport_set"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    brna.def_property_ui_text(prop, "Hide in Viewport", "Temporarily hide in viewport");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER_CONTENT, Some("rna_LayerCollection_update"));
    func = brna.def_function(srna, "visible_get", Some("rna_LayerCollection_visible_get"));
    brna.def_function_ui_description(func, "Whether this collection is visible, take into account the collection parent and the viewport");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    let ret = brna.def_boolean(func, "result", false, "", "");
    brna.def_function_return(func, ret);
    prop = brna.def_property(srna, "is_visible", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("runtime_flag"), LAYER_COLLECTION_VISIBLE_VIEW_LAYER as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Visible", "Whether this collection is visible for the view layer, take into account the collection parent");
    func = brna.def_function(srna, "has_objects", Some("rna_LayerCollection_has_objects"));
    brna.def_function_ui_description(func, "");
    let ret = brna.def_boolean(func, "result", false, "", "");
    brna.def_function_return(func, ret);
    func = brna.def_function(srna, "has_selected_objects", Some("rna_LayerCollection_has_selected_objects"));
    brna.def_function_flag(func, FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "");
    prop = brna.def_pointer(func, "view_layer", "ViewLayer", "", "View layer the layer collection belongs to");
    brna.def_parameter_flags(prop, 0, PARM_REQUIRED);
    let ret = brna.def_boolean(func, "result", false, "", "");
    brna.def_function_return(func, ret);
}

fn rna_def_layer_objects(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "LayerObjects");
    srna = brna.def_struct("LayerObjects", None);
    brna.def_struct_sdna(srna, "ViewLayer");
    brna.def_struct_ui_text(srna, "Layer Objects", "Collections of objects");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_pointer_funcs(prop, Some("rna_LayerObjects_active_object_get"), Some("rna_LayerObjects_active_object_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Active Object", "Active object for this layer");
    brna.def_property_update(prop, NC_SCENE | ND_OB_ACTIVE, None);
    prop = brna.def_property(srna, "selected", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("object_bases"), None);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_collection_funcs(prop, Some("rna_LayerObjects_selected_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_ViewLayer_objects_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Selected Objects", "All the selected objects of this layer");
}

fn rna_def_object_base(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ObjectBase", None);
    brna.def_struct_sdna(srna, "Base");
    brna.def_struct_ui_text(srna, "Object Base", "An object instance in a View Layer (currently never exposed in Python API)");
    brna.def_struct_ui_icon(srna, ICON_OBJECT_DATA);
    prop = brna.def_property(srna, "object", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("object"));
    brna.def_property_ui_text(prop, "Object", "Object this base links to");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BASE_SELECTED as i64);
    brna.def_property_ui_text(prop, "Select", "Object base selection state");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ObjectBase_select_update"));
    prop = brna.def_property(srna, "hide_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BASE_HIDDEN as i64);
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    brna.def_property_ui_text(prop, "Hide in Viewport", "Temporarily hide in viewport");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_ObjectBase_hide_viewport_update"));
}

pub fn def_view_layer(brna: &mut BlenderRna) {
    let mut func: FuncId;
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ViewLayer", None);
    brna.def_struct_ui_text(srna, "View Layer", "View layer");
    brna.def_struct_ui_icon(srna, ICON_RENDER_RESULT);
    brna.def_struct_path_func(srna, Some("rna_ViewLayer_path"));
    brna.def_struct_idprops_func(srna, Some("rna_ViewLayer_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_ViewLayer_system_idprops"));
    rna_def_view_layer_common(brna, srna, true);
    func = brna.def_function(srna, "update_render_passes", Some("rna_ViewLayer_update_render_passes"));
    brna.def_function_ui_description(func, "Requery the enabled render passes from the render engine");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_NO_SELF);
    prop = brna.def_property(srna, "layer_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "LayerCollection");
    brna.def_property_pointer_sdna(prop, None, Some("layer_collections.first_"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Layer Collection", "Root of collections hierarchy of this view layer, its 'collection' pointer property is the same as the scene's master collection");
    prop = brna.def_property(srna, "active_layer_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "LayerCollection");
    brna.def_property_pointer_funcs(prop, Some("rna_ViewLayer_active_layer_collection_get"), Some("rna_ViewLayer_active_layer_collection_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "Active Layer Collection", "Active layer collection in this view layer's hierarchy");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, None);
    prop = brna.def_property(srna, "objects", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("object_bases"), None);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_collection_funcs(prop, None, None, None, Some("rna_ViewLayer_objects_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Objects", "All the objects in this layer");
    rna_def_layer_objects(brna, prop);
    prop = brna.def_property(srna, "use", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), VIEW_LAYER_RENDER as i64);
    brna.def_property_ui_text(prop, "Enabled", "Enable or disable rendering of this View Layer");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, None);
    prop = brna.def_property(srna, "has_export_collections", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), VIEW_LAYER_HAS_EXPORT_COLLECTIONS as i64);
    brna.def_property_ui_text(prop, "Has export collections", "At least one Collection in this View Layer has an exporter");
    prop = brna.def_property(srna, "use_freestyle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), VIEW_LAYER_FREESTYLE as i64);
    brna.def_property_ui_text(prop, "Freestyle", "Render stylized strokes in this Layer");
    brna.def_property_update(prop, NC_SCENE | ND_LAYER, None);
    rna_def_freestyle_settings(brna);
    prop = brna.def_property(srna, "freestyle_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("freestyle_config"));
    brna.def_property_struct_type(prop, "FreestyleSettings");
    brna.def_property_ui_text(prop, "Freestyle Settings", "");
    prop = brna.def_property(srna, "use_pass_grease_pencil", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("grease_pencil_flags"), GREASE_PENCIL_AS_SEPARATE_PASS as i64);
    brna.def_property_ui_text(prop, "Grease Pencil", "Deliver Grease Pencil render result in a separate pass");
    brna.def_property_update(prop, NC_SCENE | ND_RENDER_OPTIONS, Some("rna_ViewLayer_pass_update"));
    func = brna.def_function(srna, "update", Some("rna_ViewLayer_update_tagged"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Update data tagged to be updated from previous access to data or operators");
    prop = brna.def_property(srna, "depsgraph", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Depsgraph");
    brna.def_property_flag_hide_from_ui_workaround(prop);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Dependency Graph", "Dependencies in the scene data");
    brna.def_property_pointer_funcs(prop, Some("rna_ViewLayer_depsgraph_get"), None, None, None);
    brna.define_animate_sdna(false);
    rna_def_layer_collection(brna);
    rna_def_object_base(brna);
    brna.define_animate_sdna(true);
}
