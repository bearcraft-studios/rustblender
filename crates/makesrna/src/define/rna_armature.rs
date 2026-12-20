// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_armature.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_color_palettes_items: &[EnumPropertyItem] = &[
    item(0, "DEFAULT", 0, "Default Colors", ""),
    item(1, "THEME01", ICON_COLORSET_01_VEC, "01 - Theme Color Set", ""),
    item(2, "THEME02", ICON_COLORSET_02_VEC, "02 - Theme Color Set", ""),
    item(3, "THEME03", ICON_COLORSET_03_VEC, "03 - Theme Color Set", ""),
    item(4, "THEME04", ICON_COLORSET_04_VEC, "04 - Theme Color Set", ""),
    item(5, "THEME05", ICON_COLORSET_05_VEC, "05 - Theme Color Set", ""),
    item(6, "THEME06", ICON_COLORSET_06_VEC, "06 - Theme Color Set", ""),
    item(7, "THEME07", ICON_COLORSET_07_VEC, "07 - Theme Color Set", ""),
    item(8, "THEME08", ICON_COLORSET_08_VEC, "08 - Theme Color Set", ""),
    item(9, "THEME09", ICON_COLORSET_09_VEC, "09 - Theme Color Set", ""),
    item(10, "THEME10", ICON_COLORSET_10_VEC, "10 - Theme Color Set", ""),
    item(11, "THEME11", ICON_COLORSET_11_VEC, "11 - Theme Color Set", ""),
    item(12, "THEME12", ICON_COLORSET_12_VEC, "12 - Theme Color Set", ""),
    item(13, "THEME13", ICON_COLORSET_13_VEC, "13 - Theme Color Set", ""),
    item(14, "THEME14", ICON_COLORSET_14_VEC, "14 - Theme Color Set", ""),
    item(15, "THEME15", ICON_COLORSET_15_VEC, "15 - Theme Color Set", ""),
    item(16, "THEME16", ICON_COLORSET_16_VEC, "16 - Theme Color Set", ""),
    item(17, "THEME17", ICON_COLORSET_17_VEC, "17 - Theme Color Set", ""),
    item(18, "THEME18", ICON_COLORSET_18_VEC, "18 - Theme Color Set", ""),
    item(19, "THEME19", ICON_COLORSET_19_VEC, "19 - Theme Color Set", ""),
    item(20, "THEME20", ICON_COLORSET_20_VEC, "20 - Theme Color Set", ""),
    item(-1, "CUSTOM", 0, "Custom Color Set", ""),
];

fn rna_def_bonecolor(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoneColor", None);
    brna.def_struct_ui_text(srna, "BoneColor", "Theme color or custom color of a bone");
    brna.def_struct_ui_icon(srna, ICON_BONE_DATA);
    brna.def_struct_path_func(srna, Some("rna_BoneColor_path"));
    prop = brna.def_property(srna, "palette", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("palette_index"));
    brna.def_property_enum_items(prop, rna_enum_color_palettes_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_BoneColor_palette_index_set"), None);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Color Set", "Color palette to use");
    brna.def_property_update(prop, 0, Some("rna_BoneColor_update"));
    prop = brna.def_property(srna, "is_custom", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_BoneColor_is_custom_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Use Custom Color", "A color palette is user-defined, instead of using a theme-defined one");
    prop = brna.def_property(srna, "custom", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ThemeBoneColorSet");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Custom", "The custom bone colors, used when palette is 'CUSTOM'");
    brna.def_property_update(prop, 0, Some("rna_BoneColor_update"));
}

pub fn rna_def_bone_curved_common(brna: &mut BlenderRna, srna: StructId, is_posebone: bool, is_editbone: bool) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "bbone_rollin", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("roll1"));
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 2);
    brna.def_property_ui_text(prop, "Roll In", "Roll offset for the start of the B-Bone, adjusts twist");
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    prop = brna.def_property(srna, "bbone_rollout", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("roll2"));
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 2);
    brna.def_property_ui_text(prop, "Roll Out", "Roll offset for the end of the B-Bone, adjusts twist");
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    if !is_posebone {
        prop = brna.def_property(srna, "use_endroll_as_inroll", PROP_BOOLEAN, PROP_NONE);
        brna.def_property_ui_text(prop, "Inherit End Roll", "Add Roll Out of the Start Handle bone to the Roll In value");
        brna.def_property_boolean_sdna(prop, None, Some("bbone_flag"), BBONE_ADD_PARENT_END_ROLL as i64);
        brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
        brna.def_property_update(prop, 0, Some("rna_Armature_dependency_update"));
    }
    prop = brna.def_property(srna, "bbone_curveinx", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("curve_in_x"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "In X", "X-axis handle offset for start of the B-Bone's curve, adjusts curvature");
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    prop = brna.def_property(srna, "bbone_curveinz", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("curve_in_z"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "In Z", "Z-axis handle offset for start of the B-Bone's curve, adjusts curvature");
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    prop = brna.def_property(srna, "bbone_curveoutx", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("curve_out_x"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Out X", "X-axis handle offset for end of the B-Bone's curve, adjusts curvature");
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    prop = brna.def_property(srna, "bbone_curveoutz", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("curve_out_z"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Out Z", "Z-axis handle offset for end of the B-Bone's curve, adjusts curvature");
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    prop = brna.def_property(srna, "bbone_easein", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ease1"));
    brna.def_property_ui_range(prop, -5.0, 5.0, 1.0, 3);
    brna.def_property_float_default(prop, if is_posebone { 0.0 } else { 1.0 });
    brna.def_property_ui_text(prop, "Ease In", "Length of first Bézier Handle (for B-Bones only)");
    brna.def_property_translation_context(prop, Some("Armature"));
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    prop = brna.def_property(srna, "bbone_easeout", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ease2"));
    brna.def_property_ui_range(prop, -5.0, 5.0, 1.0, 3);
    brna.def_property_float_default(prop, if is_posebone { 0.0 } else { 1.0 });
    brna.def_property_ui_text(prop, "Ease Out", "Length of second Bézier Handle (for B-Bones only)");
    brna.def_property_translation_context(prop, Some("Armature"));
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    if !is_posebone {
        prop = brna.def_property(srna, "use_scale_easing", PROP_BOOLEAN, PROP_NONE);
        brna.def_property_ui_text(prop, "Scale Easing", "Multiply the final easing values by the Scale In/Out Y factors");
        brna.def_property_boolean_sdna(prop, None, Some("bbone_flag"), BBONE_SCALE_EASING as i64);
        {
            if is_posebone {
                brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
            } else if is_editbone {
                brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
            } else {
                brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
            }
        }
    }
    prop = brna.def_property(srna, "bbone_scalein", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("scale_in"));
    brna.def_property_array(prop, 3);
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Scale In", "Scale factors for the start of the B-Bone, adjusts thickness (for tapering effects)");
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
    prop = brna.def_property(srna, "bbone_scaleout", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("scale_out"));
    brna.def_property_array(prop, 3);
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, 3);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_ui_text(prop, "Scale Out", "Scale factors for the end of the B-Bone, adjusts thickness (for tapering effects)");
    {
        if is_posebone {
            brna.def_property_update(prop, NC_OBJECT | ND_POSE, Some("rna_Pose_update"));
        } else if is_editbone {
            brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
        } else {
            brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
        }
    }
}

fn rna_def_bone_common(brna: &mut BlenderRna, srna: StructId, editbone: i32) {
    static prop_bbone_handle_type: &[EnumPropertyItem] = &[
        item(BBONE_HANDLE_AUTO, "AUTO", 0, "Automatic", "Use connected parent and children to compute the handle"),
        item(BBONE_HANDLE_ABSOLUTE, "ABSOLUTE", 0, "Absolute", "Use the position of the specified bone to compute the handle"),
        item(BBONE_HANDLE_RELATIVE, "RELATIVE", 0, "Relative", "Use the offset of the specified bone from rest pose to compute the handle"),
        item(BBONE_HANDLE_TANGENT, "TANGENT", 0, "Tangent", "Use the orientation of the specified bone to compute the handle, ignoring the location"),
    ];
    static prop_bbone_mapping_mode: &[EnumPropertyItem] = &[
        item(BBONE_MAPPING_STRAIGHT, "STRAIGHT", 0, "Straight", "Fast mapping that is good for most situations, but ignores the rest pose curvature of the B-Bone"),
        item(BBONE_MAPPING_CURVED, "CURVED", 0, "Curved", "Slower mapping that gives better deformation for B-Bones that are sharply curved in rest pose"),
    ];
    static prop_inherit_scale_mode: &[EnumPropertyItem] = &[
        item(BONE_INHERIT_SCALE_FULL, "FULL", 0, "Full", "Inherit all effects of parent scaling"),
        item(BONE_INHERIT_SCALE_FIX_SHEAR, "FIX_SHEAR", 0, "Fix Shear", "Inherit scaling, but remove shearing of the child in the rest orientation"),
        item(BONE_INHERIT_SCALE_ALIGNED, "ALIGNED", 0, "Aligned", "Rotate non-uniform parent scaling to align with the child, applying parent X scale to child X axis, and so forth"),
        item(BONE_INHERIT_SCALE_AVERAGE, "AVERAGE", 0, "Average", "Inherit uniform scaling representing the overall change in the volume of the parent"),
        item(BONE_INHERIT_SCALE_NONE, "NONE", 0, "None", "Completely ignore parent scaling"),
        item(BONE_INHERIT_SCALE_NONE_LEGACY, "NONE_LEGACY", 0, "None (Legacy)", "Ignore parent scaling without compensating for parent shear. Replicates the effect of disabling the original Inherit Scale checkbox."),
    ];
    static prop_drawtype_items: &[EnumPropertyItem] = &[
        item(ARM_DRAW_TYPE_ARMATURE_DEFINED, "ARMATURE_DEFINED", 0, "Armature Defined", "Use display mode from armature (default)"),
        item(ARM_DRAW_TYPE_OCTA, "OCTAHEDRAL", 0, "Octahedral", "Display bones as octahedral shape"),
        item(ARM_DRAW_TYPE_STICK, "STICK", 0, "Stick", "Display bones as simple 2D lines with dots"),
        item(ARM_DRAW_TYPE_B_BONE, "BBONE", 0, "B-Bone", "Display bones as boxes, showing subdivision and B-Splines"),
        item(ARM_DRAW_TYPE_ENVELOPE, "ENVELOPE", 0, "Envelope", "Display bones as extruded spheres, showing deformation influence volume"),
        item(ARM_DRAW_TYPE_WIRE, "WIRE", 0, "Wire", "Display bones as thin wires, showing subdivision and B-Splines"),
    ];
    let mut prop: PropId;
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    if editbone != 0 {
        brna.def_property_string_funcs(prop, None, None, Some("rna_EditBone_name_set"));
    } else {
        brna.def_property_string_funcs(prop, None, None, Some("rna_Bone_name_set"));
    }
    brna.def_property_update(prop, 0, Some("rna_Bone_update_renamed"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "color", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneColor");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    if editbone != 0 {
        brna.def_property_pointer_funcs(prop, Some("rna_EditBone_color_get"), None, None, None);
    }
    prop = brna.def_property(srna, "display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("drawtype"));
    brna.def_property_enum_items(prop, prop_drawtype_items);
    brna.def_property_ui_text(prop, "Display Type", "");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    prop = brna.def_property(srna, "use_connect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_CONNECTED as i64);
    if editbone != 0 {
        brna.def_property_boolean_funcs(prop, None, Some("rna_EditBone_connected_set"));
    } else {
        brna.def_property_clear_flag(prop, PROP_EDITABLE);
    }
    brna.def_property_ui_text(prop, "Connected", "When bone has a parent, bone's head is stuck to the parent's tail");
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "use_inherit_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), BONE_HINGE as i64);
    brna.def_property_ui_text(prop, "Inherit Rotation", "Bone inherits rotation or scale from parent bone");
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "use_envelope_multiply", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_MULT_VG_ENV as i64);
    brna.def_property_ui_text(prop, "Multiply Vertex Group with Envelope", "When deforming bone, multiply effects of Vertex Group weights with Envelope influence");
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "use_deform", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), BONE_NO_DEFORM as i64);
    brna.def_property_ui_text(prop, "Deform", "Enable Bone to deform geometry");
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "inherit_scale", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(prop, "Inherit Scale", "Specifies how the bone inherits scaling from the parent bone");
    brna.def_property_enum_sdna(prop, None, Some("inherit_scale_mode"));
    brna.def_property_enum_items(prop, prop_inherit_scale_mode);
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "use_local_location", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Local Location", "Bone location is set in local space");
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), BONE_NO_LOCAL_LOCATION as i64);
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "use_relative_parent", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Relative Parenting", "Object children will use relative transform, like deform");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_RELATIVE_PARENTING as i64);
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "show_wire", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_DRAWWIRE as i64);
    brna.def_property_ui_text(prop, "Display Wire", "Bone is always displayed in wireframe regardless of viewport shading mode (useful for non-obstructive custom bone shapes)");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "use_cyclic_offset", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), BONE_NO_CYCLICOFFSET as i64);
    brna.def_property_ui_text(prop, "Cyclic Offset", "When bone does not have a parent, it receives cyclic offset effects (Deprecated)");
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "hide_select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_UNSELECTABLE as i64);
    brna.def_property_ui_text(prop, "Selectable", "Bone is able to be selected");
    if editbone != 0 {
        brna.def_property_update(prop, 0, Some("rna_EditBone_hide_update"));
    } else {
        brna.def_property_update(prop, 0, Some("rna_Bone_hide_update"));
    }
    prop = brna.def_property(srna, "envelope_distance", PROP_FLOAT, PROP_DISTANCE);
    if editbone != 0 {
        brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    } else {
        brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    }
    brna.def_property_float_sdna(prop, None, Some("dist"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Envelope Deform Distance", "Bone deformation distance (for Envelope deform only)");
    prop = brna.def_property(srna, "envelope_weight", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("weight"));
    brna.def_property_range(prop, 0.0, 1000.0);
    brna.def_property_ui_text(prop, "Envelope Deform Weight", "Bone deformation weight (for Envelope deform only)");
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "head_radius", PROP_FLOAT, PROP_DISTANCE);
    if editbone != 0 {
        brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    } else {
        brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    }
    brna.def_property_float_sdna(prop, None, Some("rad_head"));
    brna.def_property_ui_range(prop, 0.01, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Envelope Head Radius", "Radius of head of bone (for Envelope deform only)");
    prop = brna.def_property(srna, "tail_radius", PROP_FLOAT, PROP_DISTANCE);
    if editbone != 0 {
        brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    } else {
        brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    }
    brna.def_property_float_sdna(prop, None, Some("rad_tail"));
    brna.def_property_ui_range(prop, 0.01, 100.0, 0.1, 3);
    brna.def_property_ui_text(prop, "Envelope Tail Radius", "Radius of tail of bone (for Envelope deform only)");
    prop = brna.def_property(srna, "bbone_segments", PROP_INT, PROP_NONE);
    if editbone != 0 {
        brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    } else {
        brna.def_property_update(prop, 0, Some("rna_Armature_dependency_update"));
    }
    brna.def_property_int_sdna(prop, None, Some("segments"));
    brna.def_property_range(prop, 1.0, 32.0);
    brna.def_property_ui_text(prop, "B-Bone Segments", "Number of subdivisions of bone (for B-Bones only)");
    prop = brna.def_property(srna, "bbone_mapping_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bbone_mapping_mode"));
    brna.def_property_enum_items(prop, prop_bbone_mapping_mode);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "B-Bone Vertex Mapping Mode", "Selects how the vertices are mapped to B-Bone segments based on their position");
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "bbone_x", PROP_FLOAT, PROP_NONE);
    if editbone != 0 {
        brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    } else {
        brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    }
    brna.def_property_float_sdna(prop, None, Some("xwidth"));
    brna.def_property_ui_range(prop, 0.0, 1000.0, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_float_default(prop, 0.1);
    brna.def_property_ui_text(prop, "B-Bone Display X Width", "B-Bone X size");
    prop = brna.def_property(srna, "bbone_z", PROP_FLOAT, PROP_NONE);
    if editbone != 0 {
        brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    } else {
        brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    }
    brna.def_property_float_sdna(prop, None, Some("zwidth"));
    brna.def_property_ui_range(prop, 0.0, 1000.0, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_float_default(prop, 0.1);
    brna.def_property_ui_text(prop, "B-Bone Display Z Width", "B-Bone Z size");
    prop = brna.def_property(srna, "bbone_handle_type_start", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bbone_prev_type"));
    brna.def_property_enum_items(prop, prop_bbone_handle_type);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "B-Bone Start Handle Type", "Selects how the start handle of the B-Bone is computed");
    brna.def_property_update(prop, 0, Some("rna_Armature_dependency_update"));
    prop = brna.def_property(srna, "bbone_custom_handle_start", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("bbone_prev"));
    brna.def_property_struct_type(prop, if editbone != 0 { "EditBone" } else { "Bone" });
    if editbone != 0 {
        brna.def_property_pointer_funcs(prop, Some("rna_EditBone_bbone_prev_get"), Some("rna_EditBone_bbone_prev_set"), None, None);
        brna.def_property_update(prop, 0, Some("rna_Armature_dependency_update"));
    } else {
        brna.def_property_pointer_funcs(prop, None, Some("rna_Bone_bbone_prev_set"), None, None);
        brna.def_property_update(prop, 0, Some("rna_Bone_bbone_handle_update"));
    }
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "B-Bone Start Handle", "Bone that serves as the start handle for the B-Bone curve");
    prop = brna.def_property(srna, "bbone_handle_use_scale_start", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Start Handle Scale", "Multiply B-Bone Scale In channels by the local scale values of the start handle. This is done after the Scale Easing option and isn't affected by it.");
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("bbone_prev_flag"), BBONE_HANDLE_SCALE_X as i64, 3);
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "bbone_handle_use_ease_start", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Start Handle Ease", "Multiply the B-Bone Ease In channel by the local Y scale value of the start handle. This is done after the Scale Easing option and isn't affected by it.");
    brna.def_property_boolean_sdna(prop, None, Some("bbone_prev_flag"), BBONE_HANDLE_SCALE_EASE as i64);
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "bbone_handle_type_end", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("bbone_next_type"));
    brna.def_property_enum_items(prop, prop_bbone_handle_type);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "B-Bone End Handle Type", "Selects how the end handle of the B-Bone is computed");
    brna.def_property_update(prop, 0, Some("rna_Armature_dependency_update"));
    prop = brna.def_property(srna, "bbone_custom_handle_end", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("bbone_next"));
    brna.def_property_struct_type(prop, if editbone != 0 { "EditBone" } else { "Bone" });
    if editbone != 0 {
        brna.def_property_pointer_funcs(prop, Some("rna_EditBone_bbone_next_get"), Some("rna_EditBone_bbone_next_set"), None, None);
        brna.def_property_update(prop, 0, Some("rna_Armature_dependency_update"));
    } else {
        brna.def_property_pointer_funcs(prop, None, Some("rna_Bone_bbone_next_set"), None, None);
        brna.def_property_update(prop, 0, Some("rna_Bone_bbone_handle_update"));
    }
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "B-Bone End Handle", "Bone that serves as the end handle for the B-Bone curve");
    prop = brna.def_property(srna, "bbone_handle_use_scale_end", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "End Handle Scale", "Multiply B-Bone Scale Out channels by the local scale values of the end handle. This is done after the Scale Easing option and isn't affected by it.");
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("bbone_next_flag"), BBONE_HANDLE_SCALE_X as i64, 3);
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    prop = brna.def_property(srna, "bbone_handle_use_ease_end", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "End Handle Ease", "Multiply the B-Bone Ease Out channel by the local Y scale value of the end handle. This is done after the Scale Easing option and isn't affected by it.");
    brna.def_property_boolean_sdna(prop, None, Some("bbone_next_flag"), BBONE_HANDLE_SCALE_EASE as i64);
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    brna.define_lib_overridable(false);
}

fn rna_def_bone_collection_memberships(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    brna.def_property_srna(cprop, "BoneCollectionMemberships");
    srna = brna.def_struct("BoneCollectionMemberships", None);
    brna.def_struct_sdna(srna, "Bone");
    brna.def_struct_ui_text(srna, "Bone Collection Memberships", "The Bone Collections that contain this Bone");
    func = brna.def_function(srna, "clear", Some("rna_BoneCollectionMemberships_clear"));
    brna.def_function_ui_description(func, "Remove this bone from all bone collections");
}

fn rna_def_bone(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Bone", None);
    brna.def_struct_ui_text(srna, "Bone", "Bone in an Armature data-block");
    brna.def_struct_ui_icon(srna, ICON_BONE_DATA);
    brna.def_struct_path_func(srna, Some("rna_Bone_path"));
    brna.def_struct_idprops_func(srna, Some("rna_Bone_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_Bone_system_idprops"));
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Bone");
    brna.def_property_pointer_sdna(prop, None, Some("parent"));
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_ui_text(prop, "Parent", "Parent bone (in same Armature)");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "children", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("childbase"), None);
    brna.def_property_struct_type(prop, "Bone");
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_ui_text(prop, "Children", "Bones which are children of this bone");
    prop = brna.def_property(srna, "collections", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneCollection");
    brna.def_property_collection_funcs(prop, Some("rna_Bone_collections_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_Bone_collections_get"), None, None, None, None);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_ui_text(prop, "Collections", "Bone Collections that contain this bone");
    rna_def_bone_collection_memberships(brna, prop);
    rna_def_bone_common(brna, srna, 0);
    rna_def_bone_curved_common(brna, srna, false, false);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_HIDDEN_A as i64);
    brna.def_property_ui_text(prop, "Hide", "Bone is not visible when it is in Edit Mode");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_OFF, -1);
    brna.def_property_update(prop, 0, Some("rna_Bone_hide_update"));
    prop = brna.def_property(srna, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("bone_mat"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_3x3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Bone Matrix", "3×3 bone matrix");
    prop = brna.def_property(srna, "matrix_local", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("arm_mat"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Bone Armature-Relative Matrix", "4×4 bone matrix relative to armature");
    prop = brna.def_property(srna, "tail", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("tail"));
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Tail", "Location of tail end of the bone relative to its parent");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    prop = brna.def_property(srna, "tail_local", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("arm_tail"));
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Armature-Relative Tail", "Location of tail end of the bone relative to armature");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    prop = brna.def_property(srna, "head", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("head"));
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Head", "Location of head end of the bone relative to its parent");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    prop = brna.def_property(srna, "head_local", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("arm_head"));
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Armature-Relative Head", "Location of head end of the bone relative to armature");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    prop = brna.def_property(srna, "length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("length"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Length", "Length of the bone");
    brna.define_lib_overridable(false);
    api_bone(brna, srna);
}

fn rna_def_edit_bone(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("EditBone", None);
    brna.def_struct_sdna(srna, "EditBone");
    brna.def_struct_path_func(srna, Some("rna_EditBone_path"));
    brna.def_struct_idprops_func(srna, Some("rna_EditBone_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_EditBone_system_idprops"));
    brna.def_struct_ui_text(srna, "Edit Bone", "Edit mode bone in an armature data-block");
    brna.def_struct_ui_icon(srna, ICON_BONE_DATA);
    prop = brna.def_property(srna, "collections", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneCollection");
    brna.def_property_collection_funcs(prop, Some("rna_EditBone_collections_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_Bone_collections_get"), None, None, None, None);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Collections", "Bone Collections that contain this bone");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "EditBone");
    brna.def_property_pointer_funcs(prop, Some("rna_EditBone_parent_get"), Some("rna_EditBone_parent_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Parent", "Parent edit bone (in same Armature)");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "roll", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_float_sdna(prop, None, Some("roll"));
    brna.def_property_ui_range(prop, -6.283185307179586, 6.283185307179586, 10.0, 2);
    brna.def_property_ui_text(prop, "Roll", "Bone rotation around head-tail axis");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    prop = brna.def_property(srna, "head", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("head"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Head", "Location of head end of the bone");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    prop = brna.def_property(srna, "tail", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("tail"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 10.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Tail", "Location of tail end of the bone");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    prop = brna.def_property(srna, "length", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_funcs(prop, Some("rna_EditBone_length_get"), Some("rna_EditBone_length_set"), None);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Length", "Length of the bone. Changing moves the tail end.");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Armature_editbone_transform_update"));
    rna_def_bone_common(brna, srna, 1);
    rna_def_bone_curved_common(brna, srna, false, true);
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_HIDDEN_A as i64);
    brna.def_property_ui_text(prop, "Hide", "Bone is not visible when in Edit Mode");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_EditBone_hide_update"));
    prop = brna.def_property(srna, "lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_EDITMODE_LOCKED as i64);
    brna.def_property_ui_text(prop, "Lock", "Bone is not able to be transformed when in Edit Mode");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_SELECTED as i64);
    brna.def_property_ui_text(prop, "Select", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "select_head", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_ROOTSEL as i64);
    brna.def_property_ui_text(prop, "Head Select", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "select_tail", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), BONE_TIPSEL as i64);
    brna.def_property_ui_text(prop, "Tail Select", "");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "matrix", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_flag(prop, PROP_THICK_WRAP);
    brna.def_property_ui_text(prop, "Edit Bone Matrix", "Matrix combining location and rotation of the bone (head position, direction and roll), in armature space (does not include/support bone's length/size)");
    brna.def_property_float_funcs(prop, Some("rna_EditBone_matrix_get"), Some("rna_EditBone_matrix_set"), None);
    api_armature_edit_bone(brna, srna);
    brna.define_verify_sdna(true);
}

fn rna_def_armature_bones(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "ArmatureBones");
    srna = brna.def_struct("ArmatureBones", None);
    brna.def_struct_sdna(srna, "bArmature");
    brna.def_struct_ui_text(srna, "Armature Bones", "Collection of armature bones");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Bone");
    brna.def_property_pointer_sdna(prop, None, Some("act_bone"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Bone", "Armature's active bone");
    brna.def_property_pointer_funcs(prop, None, Some("rna_Armature_act_bone_set"), None, None);
    brna.def_property_update(prop, 0, Some("rna_Armature_update"));
}

fn rna_def_armature_edit_bones(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ArmatureEditBones");
    srna = brna.def_struct("ArmatureEditBones", None);
    brna.def_struct_sdna(srna, "bArmature");
    brna.def_struct_ui_text(srna, "Armature EditBones", "Collection of armature edit bones");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "EditBone");
    brna.def_property_pointer_sdna(prop, None, Some("act_edbone"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active EditBone", "Armatures active edit bone");
    brna.def_property_update(prop, 0, Some("rna_Armature_update"));
    brna.def_property_pointer_funcs(prop, None, Some("rna_Armature_act_edit_bone_set"), None, None);
    func = brna.def_function(srna, "new", Some("rna_Armature_edit_bone_new"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new bone");
    parm = brna.def_string(func, "name", Some("Object"), 0, "", "New name for the bone");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "bone", "EditBone", "", "Newly created edit bone");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Armature_edit_bone_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an existing bone from the armature");
    parm = brna.def_pointer(func, "bone", "EditBone", "", "EditBone to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
}

fn rna_def_armature_collections(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BoneCollections");
    srna = brna.def_struct("BoneCollections", None);
    brna.def_struct_sdna(srna, "bArmature");
    brna.def_struct_ui_text(srna, "Armature Bone Collections", "The Bone Collections of this Armature");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneCollection");
    brna.def_property_pointer_sdna(prop, None, Some("runtime->active_collection"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, Some("rna_BoneCollections_active_get"), Some("rna_BoneCollections_active_set"), None, None);
    brna.def_property_ui_text(prop, "Active Collection", "Armature's active bone collection");
    brna.def_property_update(prop, NC_OBJECT | ND_BONE_COLLECTION, None);
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("runtime->active_collection_index"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_ui_text(prop, "Active Collection Index", "The index of the Armature's active bone collection; -1 when there is no active collection. Note that this is indexing the underlying array of bone collections, which may not be in the order you expect. Root collections are listed first, and siblings are always sequential. Apart from that, bone collections can be in any order, and thus incrementing or decrementing this index can make the active bone collection jump around in unexpected ways. For a more predictable interface, use ``active`` or ``active_name``.");
    brna.def_property_int_funcs(prop, Some("rna_BoneCollections_active_index_get"), Some("rna_BoneCollections_active_index_set"), Some("rna_BoneCollections_active_index_range"));
    brna.def_property_update(prop, NC_OBJECT | ND_BONE_COLLECTION, None);
    prop = brna.def_property(srna, "active_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("active_collection_name"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Active Collection Name", "The name of the Armature's active bone collection; empty when there is no active collection");
    brna.def_property_string_funcs(prop, None, None, Some("rna_BoneCollections_active_name_set"));
    brna.def_property_update(prop, NC_OBJECT | ND_BONE_COLLECTION, None);
    prop = brna.def_property(srna, "is_solo_active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ARM_BCOLL_SOLO_ACTIVE as i64);
    brna.def_property_ui_text(prop, "Solo Active", "Read-only flag that indicates there is at least one bone collection marked as 'solo'");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    func = brna.def_function(srna, "new", Some("rna_BoneCollections_new"));
    brna.def_function_ui_description(func, "Add a new empty bone collection to the armature");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", None, 0, "Name", "Name of the new collection. Blender will ensure it is unique within the collections of the Armature.");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "parent", "BoneCollection", "Parent Collection", "If not None, the new bone collection becomes a child of this collection");
    parm = brna.def_pointer(func, "bonecollection", "BoneCollection", "", "Newly created bone collection");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("ANIM_armature_bonecoll_remove"));
    brna.def_function_ui_description(func, "Remove the bone collection from the armature. If this bone collection has any children, they will be reassigned to their grandparent; in other words, the children will take the place of the removed bone collection.");
    parm = brna.def_pointer(func, "bone_collection", "BoneCollection", "Bone Collection", "The bone collection to remove");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "move", Some("rna_BoneCollections_move"));
    brna.def_function_ui_description(func, "Move a bone collection to a different position in the collection list. This can only be used to reorder siblings, and not to change parent-child relationships.");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "from_index", -1, INT_MIN, INT_MAX, "From Index", "Index to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_index", -1, INT_MIN, INT_MAX, "To Index", "Target index", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_armature(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static prop_drawtype_items: &[EnumPropertyItem] = &[
        item(ARM_DRAW_TYPE_OCTA, "OCTAHEDRAL", 0, "Octahedral", "Display bones as octahedral shape (default)"),
        item(ARM_DRAW_TYPE_STICK, "STICK", 0, "Stick", "Display bones as simple 2D lines with dots"),
        item(ARM_DRAW_TYPE_B_BONE, "BBONE", 0, "B-Bone", "Display bones as boxes, showing subdivision and B-Splines"),
        item(ARM_DRAW_TYPE_ENVELOPE, "ENVELOPE", 0, "Envelope", "Display bones as extruded spheres, showing deformation influence volume"),
        item(ARM_DRAW_TYPE_WIRE, "WIRE", 0, "Wire", "Display bones as thin wires, showing subdivision and B-Splines"),
    ];
    static prop_pose_position_items: &[EnumPropertyItem] = &[
        item(0, "POSE", 0, "Pose Position", "Show armature in posed state"),
        item(ARM_RESTPOS, "REST", 0, "Rest Position", "Show Armature in binding pose state (no posing possible)"),
    ];
    static prop_relation_lines_items: &[EnumPropertyItem] = &[
        item(0, "TAIL", 0, "Tail", "Draw the relationship line from the parent tail to the child head"),
        item(1, "HEAD", 0, "Head", "Draw the relationship line from the parent head to the child head"),
    ];
    srna = brna.def_struct("Armature", Some("ID"));
    brna.def_struct_ui_text(srna, "Armature", "Armature data-block containing a hierarchy of bones, usually used for rigging characters");
    brna.def_struct_ui_icon(srna, ICON_ARMATURE_DATA);
    brna.def_struct_sdna(srna, "bArmature");
    func = brna.def_function(srna, "transform", Some("rna_Armature_transform"));
    brna.def_function_ui_description(func, "Transform armature bones by a matrix");
    parm = brna.def_float_matrix(func, "matrix", 4, 4, NO_FLOATS, 0.0, 0.0, "", "Matrix", 0.0, 0.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    rna_def_animdata_common(brna, srna);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "bones", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("bonebase"), None);
    brna.def_property_collection_funcs(prop, None, Some("rna_Armature_bones_next"), None, None, None, None, Some("rna_Armature_bones_lookup_string"), None);
    brna.def_property_struct_type(prop, "Bone");
    brna.def_property_ui_text(prop, "Bones", "");
    rna_def_armature_bones(brna, prop);
    prop = brna.def_property(srna, "edit_bones", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("edbo"), None);
    brna.def_property_struct_type(prop, "EditBone");
    brna.def_property_ui_text(prop, "Edit Bones", "");
    rna_def_armature_edit_bones(brna, prop);
    prop = brna.def_property(srna, "collections", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneCollection");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_bone_collections_roots_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), Some("rna_iterator_bone_collections_roots_length"), None, None, None);
    brna.def_property_ui_text(prop, "Bone Collections (Roots)", "");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_funcs(prop, None, None, Some("rna_Armature_collections_override_apply"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY | PROPOVERRIDE_LIBRARY_INSERTION);
    rna_def_armature_collections(brna, prop);
    prop = brna.def_property(srna, "collections_all", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneCollection");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_bone_collections_all_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), Some("rna_iterator_bone_collections_all_length"), None, None, None);
    brna.def_property_ui_text(prop, "Bone Collections (All)", "List of all bone collections of the armature");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "pose_position", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, prop_pose_position_items);
    brna.def_property_ui_text(prop, "Pose Position", "Show armature in binding pose or final posed state");
    brna.def_property_update(prop, 0, Some("rna_Armature_update_data"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    prop = brna.def_property(srna, "display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("drawtype"));
    brna.def_property_enum_items(prop, prop_drawtype_items);
    brna.def_property_ui_text(prop, "Display Type", "");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    prop = brna.def_property(srna, "show_axes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ARM_DRAWAXES as i64);
    brna.def_property_ui_text(prop, "Display Axes", "Display bone axes");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    prop = brna.def_property(srna, "axes_position", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("axes_position"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 10.0, 1);
    brna.def_property_ui_text(prop, "Axes Position", "The position for the axes on the bone. Increasing the value moves it closer to the tip; decreasing moves it closer to the root.");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "relation_line_position", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_relation_lines_items);
    brna.def_property_ui_text(prop, "Relation Line Position", "The start position of the relation lines from parent to child bones");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_enum_funcs(prop, Some("rna_Armature_relation_line_position_get"), Some("rna_Armature_relation_line_position_set"), None);
    brna.define_verify_sdna(true);
    prop = brna.def_property(srna, "show_names", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ARM_DRAWNAMES as i64);
    brna.def_property_ui_text(prop, "Display Names", "Display bone names");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    prop = brna.def_property(srna, "use_mirror_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ARM_MIRROR_EDIT as i64);
    brna.def_property_ui_text(prop, "X-Axis Mirror", "Apply changes to matching bone on opposite side of X-Axis");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    prop = brna.def_property(srna, "show_bone_custom_shapes", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), ARM_NO_CUSTOM as i64);
    brna.def_property_ui_text(prop, "Display Custom Bone Shapes", "Display bones with their custom shapes");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "show_bone_colors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ARM_COL_CUSTOM as i64);
    brna.def_property_ui_text(prop, "Display Bone Colors", "Display bone colors");
    brna.def_property_update(prop, 0, Some("rna_Armature_redraw_data"));
    prop = brna.def_property(srna, "is_editmode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Armature_is_editmode_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Editmode", "True when used in editmode");
    brna.define_lib_overridable(false);
}

fn rna_def_bonecollection(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("BoneCollection", None);
    brna.def_struct_ui_text(srna, "BoneCollection", "Bone collection in an Armature data-block");
    brna.def_struct_path_func(srna, Some("rna_BoneCollection_path"));
    brna.def_struct_idprops_func(srna, Some("rna_BoneCollection_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_BoneCollection_system_idprops"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name"));
    brna.def_property_ui_text(prop, "Name", "Unique within the Armature");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, None, None, Some("rna_BoneCollection_name_set"));
    brna.def_property_update(prop, NC_OBJECT | ND_BONE_COLLECTION, None);
    prop = brna.def_property(srna, "is_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), BONE_COLLECTION_EXPANDED as i64);
    brna.def_property_ui_text(prop, "Expanded", "This bone collection is expanded in the bone collections tree view");
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_funcs(prop, None, Some("rna_BoneCollection_is_expanded_set"));
    brna.def_property_update(prop, NC_OBJECT | ND_BONE_COLLECTION, None);
    prop = brna.def_property(srna, "is_visible", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), BONE_COLLECTION_VISIBLE as i64);
    brna.def_property_ui_text(prop, "Visible", "Bones in this collection will be visible in pose/object mode");
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_funcs(prop, None, Some("rna_BoneCollection_is_visible_set"));
    brna.def_property_update(prop, NC_OBJECT | ND_BONE_COLLECTION, None);
    prop = brna.def_property(srna, "is_visible_ancestors", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), BONE_COLLECTION_ANCESTORS_VISIBLE as i64);
    brna.def_property_ui_text(prop, "Ancestors Effectively Visible", "True when all of the ancestors of this bone collection are marked as visible; always True for root bone collections");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_visible_effectively", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_BoneCollection_is_visible_effectively_get"), None);
    brna.def_property_ui_text(prop, "Effective Visibility", "Whether this bone collection is effectively visible in the viewport. This is True when this bone collection and all of its ancestors are visible, or when it is marked as 'solo'.");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_solo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), BONE_COLLECTION_SOLO as i64);
    brna.def_property_ui_text(prop, "Solo", "Show only this bone collection, and others also marked as 'solo'");
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_boolean_funcs(prop, None, Some("rna_BoneCollection_is_solo_set"));
    brna.def_property_update(prop, NC_OBJECT | ND_BONE_COLLECTION, None);
    prop = brna.def_property(srna, "is_local_override", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL as i64);
    brna.def_property_ui_text(prop, "Is Local Override", "This collection was added via a library override in the current blend file");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_editable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_BoneCollection_is_editable_get"), None);
    brna.def_property_ui_text(prop, "Is Editable", "This collection is owned by a local Armature, or was added via a library override in the current blend file");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "bones", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Bone");
    brna.def_property_collection_funcs(prop, Some("rna_BoneCollection_bones_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_BoneCollection_bones_get"), None, None, None, None);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Bones", "Bones assigned to this bone collection. In armature edit mode this will always return an empty list of bones, as the bone collection memberships are only synchronized when exiting edit mode.");
    prop = brna.def_property(srna, "children", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneCollection");
    brna.def_property_collection_funcs(prop, Some("rna_iterator_bone_collection_children_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), Some("rna_iterator_bone_collection_children_length"), None, None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "BoneCollection");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_pointer_funcs(prop, Some("rna_BoneCollection_parent_get"), Some("rna_BoneCollection_parent_set"), None, None);
    brna.def_property_ui_text(prop, "Parent", "Parent bone collection. Note that accessing this requires a scan of all the bone collections to find the parent.");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_BoneCollection_index_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Index", "Index of this bone collection in the armature.collections_all array. Note that finding this index requires a scan of all the bone collections, so do access this with care.");
    prop = brna.def_property(srna, "child_number", PROP_INT, PROP_NONE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_int_funcs(prop, Some("rna_BoneCollection_child_number_get"), Some("rna_BoneCollection_child_number_set"), None);
    brna.def_property_ui_text(prop, "Child Number", "Index of this collection into its parent's list of children. Note that finding this index requires a scan of all the bone collections, so do access this with care.");
    api_bonecollection(brna, srna);
}

pub fn def_armature(brna: &mut BlenderRna) {
    rna_def_bonecolor(brna);
    rna_def_bonecollection(brna);
    rna_def_armature(brna);
    rna_def_bone(brna);
    rna_def_edit_bone(brna);
}
