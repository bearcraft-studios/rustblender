// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_grease_pencil.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_stroke_depth_order_items: &[EnumPropertyItem] = &[
    item(0, "2D", 0, "2D Layers", "Display strokes using Grease Pencil layer order and stroke order to define depth"),
    item(GREASE_PENCIL_STROKE_ORDER_3D, "3D", 0, "3D Location", "Display strokes using real 3D position in 3D space"),
];

fn rna_def_grease_pencil_drawing(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static rna_enum_drawing_type_items: &[EnumPropertyItem] = &[
        item(GP_DRAWING, "DRAWING", 0, "Drawing", ""),
        item(GP_DRAWING_REFERENCE, "REFERENCE", 0, "Reference", ""),
    ];
    srna = brna.def_struct("GreasePencilDrawing", None);
    brna.def_struct_sdna(srna, "GreasePencilDrawing");
    brna.def_struct_ui_text(srna, "Grease Pencil Drawing", "A Grease Pencil drawing");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("base.type"));
    brna.def_property_enum_items(prop, rna_enum_drawing_type_items);
    brna.def_parameter_clear_flags(prop, PROP_EDITABLE, 0);
    brna.def_property_ui_text(prop, "Type", "Drawing type");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "user_count", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_Drawing_user_count_get"), None, None);
    brna.def_parameter_clear_flags(prop, PROP_EDITABLE, 0);
    brna.def_property_ui_text(prop, "User Count", "The number of keyframes this drawing is used by");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "curve_offsets", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "IntAttributeValue");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_collection_funcs(prop, Some("rna_GreasePencilDrawing_curve_offset_data_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_GreasePencilDrawing_curve_offset_data_length"), Some("rna_GreasePencilDrawing_curve_offset_data_lookup_int"), None, None);
    brna.def_parameter_clear_flags(prop, PROP_EDITABLE, 0);
    brna.def_property_ui_text(prop, "Curve Offsets", "Offset indices of the first point of each curve");
    brna.def_property_update(prop, 0, Some("rna_grease_pencil_update"));
    api_grease_pencil_drawing(brna, srna);
    rna_def_attributes_common(brna, srna, AttributeOwnerType::GreasePencilDrawing);
}

fn rna_def_grease_pencil_frame(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static rna_enum_keyframe_type_items: &[EnumPropertyItem] = &[
        item(BEZT_KEYTYPE_KEYFRAME, "KEYFRAME", ICON_KEYTYPE_KEYFRAME_VEC, "Keyframe", "Normal keyframe, e.g. for key poses"),
        item(BEZT_KEYTYPE_BREAKDOWN, "BREAKDOWN", ICON_KEYTYPE_BREAKDOWN_VEC, "Breakdown", "A breakdown pose, e.g. for transitions between key poses"),
        item(BEZT_KEYTYPE_MOVEHOLD, "MOVING_HOLD", ICON_KEYTYPE_MOVING_HOLD_VEC, "Moving Hold", "A keyframe that is part of a moving hold"),
        item(BEZT_KEYTYPE_EXTREME, "EXTREME", ICON_KEYTYPE_EXTREME_VEC, "Extreme", "An 'extreme' pose, or some other purpose as needed"),
        item(BEZT_KEYTYPE_JITTER, "JITTER", ICON_KEYTYPE_JITTER_VEC, "Jitter", "A filler or baked keyframe for keying on ones, or some other purpose as needed"),
        item(BEZT_KEYTYPE_GENERATED, "GENERATED", ICON_KEYTYPE_GENERATED_VEC, "Generated", "A key generated automatically by a tool, not manually created"),
    ];
    srna = brna.def_struct("GreasePencilFrame", None);
    brna.def_struct_sdna(srna, "GreasePencilFrame");
    brna.def_struct_ui_text(srna, "Grease Pencil Frame", "A Grease Pencil keyframe");
    prop = brna.def_property(srna, "drawing", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilDrawing");
    brna.def_property_pointer_funcs(prop, Some("rna_Frame_drawing_get"), Some("rna_Frame_drawing_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Drawing", "A Grease Pencil drawing");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "frame_number", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_Frame_frame_number_get"), None, None);
    brna.def_property_range(prop, MINAFRAME as f64, MAXFRAME as f64);
    brna.def_property_ui_text(prop, "Frame Number", "The frame number in the scene");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_FRAME_SELECTED as i64);
    brna.def_property_ui_text(prop, "Select", "Frame Selection in the Dope Sheet");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "keyframe_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_enum_items(prop, rna_enum_keyframe_type_items);
    brna.def_property_ui_text(prop, "Keyframe Type", "Type of keyframe");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
}

fn rna_def_grease_pencil_frames(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    brna.def_property_srna(cprop, "GreasePencilFrames");
    srna = brna.def_struct("GreasePencilFrames", None);
    brna.def_struct_sdna(srna, "GreasePencilLayer");
    brna.def_struct_ui_text(srna, "Grease Pencil Frames", "Collection of Grease Pencil frames");
    api_grease_pencil_frames(brna, srna);
}

fn rna_def_grease_pencil_layer_mask(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilLayerMask", None);
    brna.def_struct_sdna(srna, "GreasePencilLayerMask");
    brna.def_struct_ui_text(srna, "Grease Pencil Masking Layers", "List of Mask Layers");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Layer", "Mask layer name");
    brna.def_property_string_sdna(prop, None, Some("layer_name"));
    brna.def_property_string_funcs(prop, Some("rna_grease_pencil_layer_mask_name_get"), Some("rna_grease_pencil_layer_mask_name_length"), Some("rna_grease_pencil_layer_mask_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA | NA_RENAME, None);
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_MASK_HIDE as i64);
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    brna.def_property_ui_text(prop, "Hide", "Set mask Visibility");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_MASK_INVERT as i64);
    brna.def_property_ui_icon(prop, ICON_SELECT_INTERSECT, 1);
    brna.def_property_ui_text(prop, "Invert", "Invert mask");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
}

fn rna_def_grease_pencil_layer_masks(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "GreasePencilLayerMasks");
    srna = brna.def_struct("GreasePencilLayerMasks", None);
    brna.def_struct_sdna(srna, "GreasePencilLayer");
    brna.def_struct_ui_text(srna, "Grease Pencil Mask Layers", "Collection of Grease Pencil masking layers");
    prop = brna.def_property(srna, "active_mask_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_grease_pencil_active_mask_index_get"), Some("rna_grease_pencil_active_mask_index_set"), Some("rna_grease_pencil_active_mask_index_range"));
    brna.def_property_ui_text(prop, "Active Layer Mask Index", "Active index in layer mask array");
    api_grease_pencil_layer_masks(brna, srna);
}

fn rna_def_grease_pencil_tree_node(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilTreeNode", None);
    brna.def_struct_ui_text(srna, "Tree Node", "Grease Pencil node in the layer tree. Either a layer or a group");
    brna.def_struct_sdna(srna, "GreasePencilLayerTreeNode");
    brna.def_struct_refine_func(srna, Some("rna_GreasePencilTreeNode_refine"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "The name of the tree node");
    brna.def_property_string_funcs(prop, Some("rna_GreasePencilTreeNode_name_get"), Some("rna_GreasePencilTreeNode_name_length"), Some("rna_GreasePencilTreeNode_name_set"));
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA | NA_RENAME, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_TREE_NODE_HIDE as i64);
    brna.def_property_ui_icon(prop, ICON_HIDE_OFF, -1);
    brna.def_property_ui_text(prop, "Hide", "Set tree node visibility");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_TREE_NODE_LOCKED as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "Locked", "Protect tree node from editing");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GP_LAYER_TREE_NODE_SELECT as i64);
    brna.def_property_ui_text(prop, "Select", "Tree node is selected");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "use_onion_skinning", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_icon(prop, ICON_ONIONSKIN_OFF, 1);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), GP_LAYER_TREE_NODE_HIDE_ONION_SKINNING as i64);
    brna.def_property_ui_text(prop, "Onion Skinning", "Display onion skins before and after the current frame");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "use_masks", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_icon(prop, ICON_CLIPUV_HLT, -1);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), GP_LAYER_TREE_NODE_HIDE_MASKS as i64);
    brna.def_property_ui_text(prop, "Use Masks", "The visibility of drawings in this tree node is affected by the layers in the masks list");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "channel_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("color"));
    brna.def_property_array(prop, 3);
    brna.def_property_editable_func(prop, Some("rna_GreasePencilTreeNode_channel_color_editable"));
    brna.def_property_ui_text(prop, "Channel Color", "Color of the channel in the dope sheet");
    brna.def_property_update(prop, NC_GPENCIL | NA_EDITED, None);
    prop = brna.def_property(srna, "next_node", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("next"));
    brna.def_property_struct_type(prop, "GreasePencilTreeNode");
    brna.def_property_ui_text(prop, "Next Node", "The layer tree node after (i.e. above) this one");
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    prop = brna.def_property(srna, "prev_node", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("prev"));
    brna.def_property_struct_type(prop, "GreasePencilTreeNode");
    brna.def_property_ui_text(prop, "Previous Node", "The layer tree node before (i.e. below) this one");
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    prop = brna.def_property(srna, "parent_group", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilLayerGroup");
    brna.def_property_pointer_funcs(prop, Some("rna_GreasePencilTreeNode_parent_layer_group_get"), None, None, None);
    brna.def_property_ui_text(prop, "Parent Layer Group", "The parent group of this layer tree node");
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
}

fn rna_def_grease_pencil_layer(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static rna_enum_layer_blend_modes_items: &[EnumPropertyItem] = &[
        item(GP_LAYER_BLEND_NONE, "REGULAR", 0, "Regular", ""),
        item(GP_LAYER_BLEND_HARDLIGHT, "HARDLIGHT", 0, "Hard Light", ""),
        item(GP_LAYER_BLEND_ADD, "ADD", 0, "Add", ""),
        item(GP_LAYER_BLEND_SUBTRACT, "SUBTRACT", 0, "Subtract", ""),
        item(GP_LAYER_BLEND_MULTIPLY, "MULTIPLY", 0, "Multiply", ""),
        item(GP_LAYER_BLEND_DIVIDE, "DIVIDE", 0, "Divide", ""),
    ];
    srna = brna.def_struct("GreasePencilLayer", Some("GreasePencilTreeNode"));
    brna.def_struct_sdna(srna, "GreasePencilLayer");
    brna.def_struct_ui_text(srna, "Grease Pencil Layer", "Collection of related drawings");
    brna.def_struct_path_func(srna, Some("rna_GreasePencilLayer_path"));
    prop = brna.def_property(srna, "frames", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilFrame");
    brna.def_property_ui_text(prop, "Frames", "Grease Pencil frames");
    brna.def_property_collection_funcs(prop, Some("rna_GreasePencilLayer_frames_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_GreasePencilLayer_frames_get"), Some("rna_GreasePencilLayer_frames_length"), Some("rna_GreasePencilLayer_frames_lookup_int"), None, None);
    rna_def_grease_pencil_frames(brna, prop);
    prop = brna.def_property(srna, "mask_layers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("masks"), None);
    brna.def_property_struct_type(prop, "GreasePencilLayerMask");
    brna.def_property_ui_text(prop, "Masks", "List of Masking Layers");
    rna_def_grease_pencil_layer_masks(brna, prop);
    prop = brna.def_property(srna, "lock_frame", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, Some("GreasePencilLayerTreeNode"), Some("flag"), GP_LAYER_TREE_NODE_MUTE as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Frame Locked", "Lock current frame displayed by layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "opacity", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, Some("GreasePencilLayer"), Some("opacity"));
    brna.def_property_ui_text(prop, "Opacity", "Layer Opacity");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "tint_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_array(prop, 3);
    brna.def_property_float_funcs(prop, Some("rna_GreasePencilLayer_tint_color_get"), Some("rna_GreasePencilLayer_tint_color_set"), None);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Tint Color", "Color for tinting stroke colors");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "tint_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_funcs(prop, Some("rna_GreasePencilLayer_tint_factor_get"), Some("rna_GreasePencilLayer_tint_factor_set"), None);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_text(prop, "Tint Factor", "Factor of tinting color");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "radius_offset", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_funcs(prop, Some("rna_GreasePencilLayer_radius_offset_get"), Some("rna_GreasePencilLayer_radius_offset_set"), None);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Radius Offset", "Radius change to apply to current strokes");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "use_lights", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, Some("GreasePencilLayerTreeNode"), Some("flag"), GP_LAYER_TREE_NODE_USE_LIGHTS as i64);
    brna.def_property_ui_text(prop, "Use Lights", "Enable the use of lights on stroke and fill materials");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "pass_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "Pass Index", "Identifier that can be used with some modifiers to restrict their influence to only certain layers");
    brna.def_property_int_funcs(prop, Some("rna_GreasePencilLayer_pass_index_get"), Some("rna_GreasePencilLayer_pass_index_set"), None);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_pointer_funcs(prop, None, Some("rna_GreasePencilLayer_parent_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Parent", "Parent object");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_dependency_update"));
    prop = brna.def_property(srna, "parent_bone", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("parsubstr"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_GreasePencilLayer_bone_set"));
    brna.def_property_ui_text(prop, "Parent Bone", "Name of parent bone. Only used when the parent object is an armature.");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_dependency_update"));
    prop = brna.def_property(srna, "translation", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_array(prop, 3);
    brna.def_property_float_sdna(prop, None, Some("translation"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Translation", "Translation of the layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_EULER);
    brna.def_property_array(prop, 3);
    brna.def_property_float_sdna(prop, None, Some("rotation"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Rotation", "Euler rotation of the layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 3);
    brna.def_property_float_sdna(prop, None, Some("scale"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, 3);
    brna.def_property_ui_text(prop, "Scale", "Scale of the layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "viewlayer_render", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("viewlayername"));
    brna.def_property_ui_text(prop, "ViewLayer", "Only include Layer in this View Layer render output (leave blank to include always)");
    prop = brna.def_property(srna, "use_viewlayer_masks", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, Some("GreasePencilLayerTreeNode"), Some("flag"), GP_LAYER_TREE_NODE_DISABLE_MASKS_IN_VIEWLAYER as i64);
    brna.def_property_ui_text(prop, "Use Masks in Render", "Include the mask layers when rendering the view-layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "blend_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("blend_mode"));
    brna.def_property_enum_items(prop, rna_enum_layer_blend_modes_items);
    brna.def_property_ui_text(prop, "Blend Mode", "Blend mode");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "ignore_locked_materials", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, Some("GreasePencilLayerTreeNode"), Some("flag"), GP_LAYER_TREE_NODE_IGNORE_LOCKED_MATERIALS as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Ignore Material Locking", "Allow editing strokes even if they use locked materials");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, None);
    prop = brna.def_property(srna, "matrix_local", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Local Matrix", "Local transformation matrix of the layer");
    brna.def_property_float_funcs(prop, Some("rna_GreasePencilLayer_matrix_local_get"), None, None);
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "matrix_parent_inverse", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Inverse Parent Matrix", "Inverse of layer's parent transformation matrix");
    brna.def_property_float_funcs(prop, Some("rna_GreasePencilLayer_matrix_parent_inverse_get"), None, None);
    api_grease_pencil_layer(brna, srna);
}

fn rna_def_grease_pencil_layers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "GreasePencilv3Layers");
    srna = brna.def_struct("GreasePencilv3Layers", None);
    brna.def_struct_sdna(srna, "GreasePencil");
    brna.def_struct_ui_text(srna, "Grease Pencil Layers", "Collection of Grease Pencil layers");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_GreasePencil_active_layer_get"), Some("rna_GreasePencil_active_layer_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Layer", "Active Grease Pencil layer");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA | NA_SELECTED, None);
    api_grease_pencil_layers(brna, srna);
}

pub static enum_layergroup_color_items: &[EnumPropertyItem] = &[
    item(LAYERGROUP_COLOR_NONE, "NONE", ICON_X, "Reset color tag", ""),
    item(LAYERGROUP_COLOR_01, "COLOR1", ICON_LAYERGROUP_COLOR_01, "Color tag 1", ""),
    item(LAYERGROUP_COLOR_02, "COLOR2", ICON_LAYERGROUP_COLOR_02, "Color tag 2", ""),
    item(LAYERGROUP_COLOR_03, "COLOR3", ICON_LAYERGROUP_COLOR_03, "Color tag 3", ""),
    item(LAYERGROUP_COLOR_04, "COLOR4", ICON_LAYERGROUP_COLOR_04, "Color tag 4", ""),
    item(LAYERGROUP_COLOR_05, "COLOR5", ICON_LAYERGROUP_COLOR_05, "Color tag 5", ""),
    item(LAYERGROUP_COLOR_06, "COLOR6", ICON_LAYERGROUP_COLOR_06, "Color tag 6", ""),
    item(LAYERGROUP_COLOR_07, "COLOR7", ICON_LAYERGROUP_COLOR_07, "Color tag 7", ""),
    item(LAYERGROUP_COLOR_08, "COLOR8", ICON_LAYERGROUP_COLOR_08, "Color tag 8", ""),
];

fn rna_def_grease_pencil_layer_group(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencilLayerGroup", Some("GreasePencilTreeNode"));
    brna.def_struct_sdna(srna, "GreasePencilLayerTreeGroup");
    brna.def_struct_ui_text(srna, "Grease Pencil Layer Group", "Group of Grease Pencil layers");
    brna.def_struct_path_func(srna, Some("rna_GreasePencilLayerGroup_path"));
    prop = brna.def_property(srna, "is_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, Some("GreasePencilLayerTreeNode"), Some("flag"), GP_LAYER_TREE_NODE_EXPANDED as i64);
    brna.def_property_ui_text(prop, "Expanded", "The layer group is expanded in the UI");
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_funcs(prop, None, Some("rna_GreasePencilLayerGroup_is_expanded_set"));
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "color_tag", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_funcs(prop, Some("rna_group_color_tag_get"), Some("rna_group_color_tag_set"), None);
    brna.def_property_enum_items(prop, enum_layergroup_color_items);
    prop = brna.def_property(srna, "children", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilTreeNode");
    brna.def_property_collection_funcs(prop, Some("rna_GreasePencilLayerGroup_children_begin"), Some("rna_GreasePencilLayerGroup_children_next"), None, Some("rna_GreasePencilLayerGroup_children_get"), Some("rna_GreasePencilLayerGroup_children_length"), Some("rna_GreasePencilLayerGroup_children_lookup_int"), None, None);
    brna.def_property_ui_text(prop, "Children", "The direct children of this layer group. Ordered by stack order, meaning the first child is the bottom most child in the layer tree.");
}

fn rna_def_grease_pencil_layer_groups(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "GreasePencilv3LayerGroup");
    srna = brna.def_struct("GreasePencilv3LayerGroup", None);
    brna.def_struct_sdna(srna, "GreasePencil");
    brna.def_struct_ui_text(srna, "Grease Pencil Group", "Collection of Grease Pencil layers");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilLayerGroup");
    brna.def_property_pointer_funcs(prop, Some("rna_GreasePencil_active_group_get"), Some("rna_GreasePencil_active_group_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Layer Group", "Active Grease Pencil layer group");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA | NA_SELECTED, None);
    api_grease_pencil_layer_groups(brna, srna);
}

fn rna_def_grease_pencil_onion_skinning(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    static prop_enum_onion_modes_items: &[EnumPropertyItem] = &[
        item(GP_ONION_SKINNING_MODE_ABSOLUTE, "ABSOLUTE", 0, "Frames", "Frames in absolute range of the scene frame"),
        item(GP_ONION_SKINNING_MODE_RELATIVE, "RELATIVE", 0, "Keyframes", "Frames in relative range of the Grease Pencil keyframes"),
        item(GP_ONION_SKINNING_MODE_SELECTED, "SELECTED", 0, "Selected", "Only selected keyframes"),
    ];
    static prop_enum_onion_keyframe_type_items: &[EnumPropertyItem] = &[
        item(GREASE_PENCIL_ONION_SKINNING_FILTER_ALL, "ALL", 0, "All", "Include all Keyframe types"),
        item(GP_ONION_SKINNING_FILTER_KEYTYPE_KEYFRAME, "KEYFRAME", ICON_KEYTYPE_KEYFRAME_VEC, "Keyframe", "Normal keyframe, e.g. for key poses"),
        item(GP_ONION_SKINNING_FILTER_KEYTYPE_BREAKDOWN, "BREAKDOWN", ICON_KEYTYPE_BREAKDOWN_VEC, "Breakdown", "A breakdown pose, e.g. for transitions between key poses"),
        item(GP_ONION_SKINNING_FILTER_KEYTYPE_MOVEHOLD, "MOVING_HOLD", ICON_KEYTYPE_MOVING_HOLD_VEC, "Moving Hold", "A keyframe that is part of a moving hold"),
        item(GP_ONION_SKINNING_FILTER_KEYTYPE_EXTREME, "EXTREME", ICON_KEYTYPE_EXTREME_VEC, "Extreme", "An 'extreme' pose, or some other purpose as needed"),
        item(GP_ONION_SKINNING_FILTER_KEYTYPE_JITTER, "JITTER", ICON_KEYTYPE_JITTER_VEC, "Jitter", "A filler or baked keyframe for keying on ones, or some other purpose as needed"),
        item(BEZT_KEYTYPE_GENERATED, "GENERATED", ICON_KEYTYPE_GENERATED_VEC, "Generated", "A key generated automatically by a tool, not manually created"),
    ];
    prop = brna.def_property(srna, "ghost_before_range", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("onion_skinning_settings.num_frames_before"));
    brna.def_property_range(prop, 0.0, 120.0);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "Frames Before", "Maximum number of frames to show before current frame (0 = don't show any frames before current)");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "ghost_after_range", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("onion_skinning_settings.num_frames_after"));
    brna.def_property_range(prop, 0.0, 120.0);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "Frames After", "Maximum number of frames to show after current frame (0 = don't show any frames after current)");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "use_ghost_custom_colors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("onion_skinning_settings.flag"), GP_ONION_SKINNING_USE_CUSTOM_COLORS as i64);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "Use Custom Ghost Colors", "Use custom colors for ghost frames");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "before_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("onion_skinning_settings.color_before"));
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "Before Color", "Base color for ghosts before the active frame");
    brna.def_property_update(prop, NC_SCREEN | NC_SCENE | ND_TOOLSETTINGS | ND_DATA | NC_GPENCIL, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "after_color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("onion_skinning_settings.color_after"));
    brna.def_property_array(prop, 3);
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "After Color", "Base color for ghosts after the active frame");
    brna.def_property_update(prop, NC_SCREEN | NC_SCENE | ND_TOOLSETTINGS | ND_DATA | NC_GPENCIL, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "onion_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("onion_skinning_settings.mode"));
    brna.def_property_enum_items(prop, prop_enum_onion_modes_items);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "Mode", "Mode to display frames");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "onion_keyframe_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("onion_skinning_settings.filter"));
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_enum_items(prop, prop_enum_onion_keyframe_type_items);
    brna.def_property_ui_text(prop, "Filter by Type", "Type of keyframe (for filtering)");
    brna.def_property_translation_context(prop, Some("GPencil"));
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "use_onion_fade", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("onion_skinning_settings.flag"), GP_ONION_SKINNING_USE_FADE as i64);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "Fade", "Display onion keyframes with a fade in color transparency");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "use_onion_loop", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("onion_skinning_settings.flag"), GP_ONION_SKINNING_SHOW_LOOP as i64);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "Show Start Frame", "Display onion keyframes for looping animations");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "onion_factor", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("onion_skinning_settings.opacity"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_parameter_clear_flags(prop, PROP_ANIMATABLE, 0);
    brna.def_property_ui_text(prop, "Onion Opacity", "Change fade opacity of displayed onion frames");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
}

fn rna_def_grease_pencil_data(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("GreasePencil", Some("ID"));
    brna.def_struct_sdna(srna, "GreasePencil");
    brna.def_struct_ui_text(srna, "Grease Pencil", "Grease Pencil data-block");
    brna.def_struct_ui_icon(srna, ICON_OUTLINER_DATA_GREASEPENCIL);
    rna_def_attributes_common(brna, srna, AttributeOwnerType::GreasePencil);
    rna_def_animdata_common(brna, srna);
    prop = brna.def_property(srna, "materials", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("material_array"), Some("material_array_num"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_ui_text(prop, "Materials", "");
    brna.def_property_srna(prop, "IDMaterials");
    brna.def_property_collection_funcs(prop, None, None, None, None, None, None, None, Some("rna_IDMaterials_assign_int"));
    prop = brna.def_property(srna, "layers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilLayer");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_grease_pencil_layers_begin"), Some("rna_iterator_grease_pencil_layers_next"), None, Some("rna_iterator_grease_pencil_layers_get"), Some("rna_iterator_grease_pencil_layers_length"), None, None, None);
    brna.def_property_ui_text(prop, "Layers", "Grease Pencil layers");
    rna_def_grease_pencil_layers(brna, prop);
    prop = brna.def_property(srna, "layer_groups", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilLayerGroup");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_grease_pencil_layer_groups_begin"), Some("rna_iterator_grease_pencil_layer_groups_next"), None, Some("rna_iterator_grease_pencil_layer_groups_get"), Some("rna_iterator_grease_pencil_layer_groups_length"), None, None, None);
    brna.def_property_ui_text(prop, "Layer Groups", "Grease Pencil layer groups");
    rna_def_grease_pencil_layer_groups(brna, prop);
    prop = brna.def_property(srna, "root_nodes", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "GreasePencilTreeNode");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_grease_pencil_root_nodes_begin"), Some("rna_iterator_grease_pencil_root_nodes_next"), None, Some("rna_iterator_grease_pencil_root_nodes_get"), Some("rna_iterator_grease_pencil_root_nodes_length"), None, None, None);
    brna.def_property_ui_text(prop, "Root Nodes", "The root nodes of the layer tree. Ordered by stack order, meaning the first node is the bottom most node in the layer tree.");
    prop = brna.def_property(srna, "use_autolock_layers", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), GREASE_PENCIL_AUTOLOCK_LAYERS as i64);
    brna.def_property_ui_text(prop, "Auto-Lock Layers", "Automatically lock all layers except the active one to avoid accidental changes");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_autolock"));
    prop = brna.def_property(srna, "stroke_depth_order", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, rna_enum_stroke_depth_order_items);
    brna.def_property_ui_text(prop, "Stroke Depth Order", "Defines how the strokes are ordered in 3D space (for objects not displayed 'In Front')");
    brna.def_property_update(prop, NC_GPENCIL | ND_DATA, Some("rna_grease_pencil_update"));
    rna_def_grease_pencil_onion_skinning(brna, srna);
    api_grease_pencil(brna, srna);
}

pub fn def_grease_pencil(brna: &mut BlenderRna) {
    rna_def_grease_pencil_data(brna);
    rna_def_grease_pencil_tree_node(brna);
    rna_def_grease_pencil_layer(brna);
    rna_def_grease_pencil_layer_mask(brna);
    rna_def_grease_pencil_layer_group(brna);
    rna_def_grease_pencil_frame(brna);
    rna_def_grease_pencil_drawing(brna);
}
