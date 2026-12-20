// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_object.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_object_mode_items: &[EnumPropertyItem] = &[
    item(OB_MODE_OBJECT, "OBJECT", ICON_OBJECT_DATAMODE, "Object Mode", ""),
    item(OB_MODE_EDIT, "EDIT", ICON_EDITMODE_HLT, "Edit Mode", ""),
    item(OB_MODE_POSE, "POSE", ICON_POSE_HLT, "Pose Mode", ""),
    item(OB_MODE_SCULPT, "SCULPT", ICON_SCULPTMODE_HLT, "Sculpt Mode", ""),
    item(OB_MODE_VERTEX_PAINT, "VERTEX_PAINT", ICON_VPAINT_HLT, "Vertex Paint", ""),
    item(OB_MODE_WEIGHT_PAINT, "WEIGHT_PAINT", ICON_WPAINT_HLT, "Weight Paint", ""),
    item(OB_MODE_TEXTURE_PAINT, "TEXTURE_PAINT", ICON_TPAINT_HLT, "Texture Paint", ""),
    item(OB_MODE_PARTICLE_EDIT, "PARTICLE_EDIT", ICON_PARTICLEMODE, "Particle Edit", ""),
    item(OB_MODE_EDIT_GPENCIL_LEGACY, "EDIT_GPENCIL", ICON_EDITMODE_HLT, "Edit Mode", "Edit Grease Pencil Strokes"),
    item(OB_MODE_SCULPT_GREASE_PENCIL, "SCULPT_GREASE_PENCIL", ICON_SCULPTMODE_HLT, "Sculpt Mode", "Sculpt Grease Pencil Strokes"),
    item(OB_MODE_PAINT_GREASE_PENCIL, "PAINT_GREASE_PENCIL", ICON_GREASEPENCIL, "Draw Mode", "Paint Grease Pencil Strokes"),
    item(OB_MODE_WEIGHT_GREASE_PENCIL, "WEIGHT_GREASE_PENCIL", ICON_WPAINT_HLT, "Weight Paint", "Grease Pencil Weight Paint Strokes"),
    item(OB_MODE_VERTEX_GREASE_PENCIL, "VERTEX_GREASE_PENCIL", ICON_VPAINT_HLT, "Vertex Paint", "Grease Pencil Vertex Paint Strokes"),
    item(OB_MODE_SCULPT_CURVES, "SCULPT_CURVES", ICON_SCULPTMODE_HLT, "Sculpt Mode", ""),
];

pub static rna_enum_workspace_object_mode_items: &[EnumPropertyItem] = &[
    item(OB_MODE_OBJECT, "OBJECT", ICON_OBJECT_DATAMODE, "Object Mode", ""),
    item(OB_MODE_EDIT, "EDIT", ICON_EDITMODE_HLT, "Edit Mode", ""),
    item(OB_MODE_POSE, "POSE", ICON_POSE_HLT, "Pose Mode", ""),
    item(OB_MODE_SCULPT, "SCULPT", ICON_SCULPTMODE_HLT, "Sculpt Mode", ""),
    item(OB_MODE_VERTEX_PAINT, "VERTEX_PAINT", ICON_VPAINT_HLT, "Vertex Paint", ""),
    item(OB_MODE_WEIGHT_PAINT, "WEIGHT_PAINT", ICON_WPAINT_HLT, "Weight Paint", ""),
    item(OB_MODE_TEXTURE_PAINT, "TEXTURE_PAINT", ICON_TPAINT_HLT, "Texture Paint", ""),
    item(OB_MODE_PARTICLE_EDIT, "PARTICLE_EDIT", ICON_PARTICLEMODE, "Particle Edit", ""),
    item(OB_MODE_EDIT_GPENCIL_LEGACY, "EDIT_GPENCIL", ICON_EDITMODE_HLT, "Grease Pencil Edit Mode", "Edit Grease Pencil Strokes"),
    item(OB_MODE_SCULPT_GREASE_PENCIL, "SCULPT_GREASE_PENCIL", ICON_SCULPTMODE_HLT, "Grease Pencil Sculpt Mode", "Sculpt Grease Pencil Strokes"),
    item(OB_MODE_PAINT_GREASE_PENCIL, "PAINT_GREASE_PENCIL", ICON_GREASEPENCIL, "Grease Pencil Draw", "Paint Grease Pencil Strokes"),
    item(OB_MODE_VERTEX_GREASE_PENCIL, "VERTEX_GREASE_PENCIL", ICON_VPAINT_HLT, "Grease Pencil Vertex Paint", "Grease Pencil Vertex Paint Strokes"),
    item(OB_MODE_WEIGHT_GREASE_PENCIL, "WEIGHT_GREASE_PENCIL", ICON_WPAINT_HLT, "Grease Pencil Weight Paint", "Grease Pencil Weight Paint Strokes"),
];

pub static rna_enum_object_empty_drawtype_items: &[EnumPropertyItem] = &[
    item(OB_PLAINAXES, "PLAIN_AXES", ICON_EMPTY_AXIS, "Plain Axes", ""),
    item(OB_ARROWS, "ARROWS", ICON_EMPTY_ARROWS, "Arrows", ""),
    item(OB_SINGLE_ARROW, "SINGLE_ARROW", ICON_EMPTY_SINGLE_ARROW, "Single Arrow", ""),
    item(OB_CIRCLE, "CIRCLE", ICON_MESH_CIRCLE, "Circle", ""),
    item(OB_CUBE, "CUBE", ICON_CUBE, "Cube", ""),
    item(OB_EMPTY_SPHERE, "SPHERE", ICON_SPHERE, "Sphere", ""),
    item(OB_EMPTY_CONE, "CONE", ICON_CONE, "Cone", ""),
    item(OB_EMPTY_IMAGE, "IMAGE", ICON_FILE_IMAGE, "Image", ""),
];

pub(crate) static rna_enum_object_empty_image_depth_items: &[EnumPropertyItem] = &[
    item(OB_EMPTY_IMAGE_DEPTH_DEFAULT, "DEFAULT", 0, "Default", ""),
    item(OB_EMPTY_IMAGE_DEPTH_FRONT, "FRONT", 0, "Front", ""),
    item(OB_EMPTY_IMAGE_DEPTH_BACK, "BACK", 0, "Back", ""),
];

pub static rna_enum_object_gpencil_type_items: &[EnumPropertyItem] = &[
    item(GP_EMPTY, "EMPTY", ICON_EMPTY_AXIS, "Blank", "Create an empty Grease Pencil object"),
    item(GP_STROKE, "STROKE", ICON_STROKE, "Stroke", "Create a simple stroke with basic colors"),
    item(GP_MONKEY, "MONKEY", ICON_MONKEY, "Monkey", "Construct a Suzanne Grease Pencil object"),
    item_opt(0, "", 0, None, None),
    item(GREASE_PENCIL_LINEART_SCENE, "LINEART_SCENE", ICON_SCENE_DATA, "Scene Line Art", "Quickly set up Line Art for the entire scene"),
    item(GREASE_PENCIL_LINEART_COLLECTION, "LINEART_COLLECTION", ICON_OUTLINER_COLLECTION, "Collection Line Art", "Quickly set up Line Art for the active collection"),
    item(GREASE_PENCIL_LINEART_OBJECT, "LINEART_OBJECT", ICON_OBJECT_DATA, "Object Line Art", "Quickly set up Line Art for the active object"),
];

pub(crate) static parent_type_items: &[EnumPropertyItem] = &[
    item(PAROBJECT, "OBJECT", 0, "Object", "The object is parented to an object"),
    item(PARSKEL, "ARMATURE", 0, "Armature", ""),
    item(PARSKEL, "LATTICE", 0, "Lattice", "The object is parented to a lattice"),
    item(PARVERT1, "VERTEX", 0, "Vertex", "The object is parented to a vertex"),
    item(PARVERT3, "VERTEX_3", 0, "3 Vertices", ""),
    item(PARBONE, "BONE", 0, "Bone", "The object is parented to a bone"),
];

pub(crate) static instance_items: &[EnumPropertyItem] = &[
    item(0, "NONE", 0, "None", ""),
    item(OB_DUPLIVERTS, "VERTS", 0, "Vertices", "Instantiate child objects on all vertices"),
    item(OB_DUPLIFACES, "FACES", 0, "Faces", "Instantiate child objects on all faces"),
    item(OB_DUPLICOLLECTION, "COLLECTION", 0, "Collection", "Enable collection instancing"),
];

pub static rna_enum_metaelem_type_items: &[EnumPropertyItem] = &[
    item(MB_BALL, "BALL", ICON_META_BALL, "Ball", ""),
    item(MB_TUBE, "CAPSULE", ICON_META_CAPSULE, "Capsule", ""),
    item(MB_PLANE, "PLANE", ICON_META_PLANE, "Plane", ""),
    item(MB_ELLIPSOID, "ELLIPSOID", ICON_META_ELLIPSOID, "Ellipsoid", ""),
    item(MB_CUBE, "CUBE", ICON_META_CUBE, "Cube", ""),
];

pub static rna_enum_lightprobes_type_items: &[EnumPropertyItem] = &[
    item(LIGHTPROBE_TYPE_SPHERE, "SPHERE", ICON_LIGHTPROBE_SPHERE, "Sphere", ""),
    item(LIGHTPROBE_TYPE_PLANE, "PLANE", ICON_LIGHTPROBE_PLANE, "Plane", ""),
    item(LIGHTPROBE_TYPE_VOLUME, "VOLUME", ICON_LIGHTPROBE_VOLUME, "Volume", ""),
];

pub static rna_enum_object_type_items: &[EnumPropertyItem] = &[
    item(OB_MESH, "MESH", ICON_OUTLINER_OB_MESH, "Mesh", ""),
    item(OB_CURVES_LEGACY, "CURVE", ICON_OUTLINER_OB_CURVE, "Curve", ""),
    item(OB_SURF, "SURFACE", ICON_OUTLINER_OB_SURFACE, "Surface", ""),
    item(OB_MBALL, "META", ICON_OUTLINER_OB_META, "Metaball", ""),
    item(OB_FONT, "FONT", ICON_OUTLINER_OB_FONT, "Text", ""),
    item(OB_CURVES, "CURVES", ICON_OUTLINER_OB_CURVES, "Hair Curves", ""),
    item(OB_POINTCLOUD, "POINTCLOUD", ICON_OUTLINER_OB_POINTCLOUD, "Point Cloud", ""),
    item(OB_VOLUME, "VOLUME", ICON_OUTLINER_OB_VOLUME, "Volume", ""),
    item(OB_GREASE_PENCIL, "GREASEPENCIL", ICON_OUTLINER_OB_GREASEPENCIL, "Grease Pencil", ""),
    item_opt(0, "", 0, None, None),
    item(OB_ARMATURE, "ARMATURE", ICON_OUTLINER_OB_ARMATURE, "Armature", ""),
    item(OB_LATTICE, "LATTICE", ICON_OUTLINER_OB_LATTICE, "Lattice", ""),
    item_opt(0, "", 0, None, None),
    item(OB_EMPTY, "EMPTY", ICON_OUTLINER_OB_EMPTY, "Empty", ""),
    item_opt(0, "", 0, None, None),
    item(OB_LAMP, "LIGHT", ICON_OUTLINER_OB_LIGHT, "Light", ""),
    item(OB_LIGHTPROBE, "LIGHT_PROBE", ICON_OUTLINER_OB_LIGHTPROBE, "Light Probe", ""),
    item_opt(0, "", 0, None, None),
    item(OB_CAMERA, "CAMERA", ICON_OUTLINER_OB_CAMERA, "Camera", ""),
    item_opt(0, "", 0, None, None),
    item(OB_SPEAKER, "SPEAKER", ICON_OUTLINER_OB_SPEAKER, "Speaker", ""),
];

pub static rna_enum_object_type_curve_items: &[EnumPropertyItem] = &[
    item(OB_CURVES_LEGACY, "CURVE", ICON_OUTLINER_OB_CURVE, "Curve", ""),
    item(OB_SURF, "SURFACE", ICON_OUTLINER_OB_SURFACE, "Surface", ""),
    item(OB_FONT, "FONT", ICON_OUTLINER_OB_FONT, "Text", ""),
];

pub static rna_enum_object_rotation_mode_items: &[EnumPropertyItem] = &[
    item(ROT_MODE_QUAT, "QUATERNION", 0, "Quaternion (WXYZ)", "No Gimbal Lock"),
    item(ROT_MODE_XYZ, "XYZ", 0, "XYZ Euler", "XYZ Rotation Order - prone to Gimbal Lock (default)"),
    item(ROT_MODE_XZY, "XZY", 0, "XZY Euler", "XZY Rotation Order - prone to Gimbal Lock"),
    item(ROT_MODE_YXZ, "YXZ", 0, "YXZ Euler", "YXZ Rotation Order - prone to Gimbal Lock"),
    item(ROT_MODE_YZX, "YZX", 0, "YZX Euler", "YZX Rotation Order - prone to Gimbal Lock"),
    item(ROT_MODE_ZXY, "ZXY", 0, "ZXY Euler", "ZXY Rotation Order - prone to Gimbal Lock"),
    item(ROT_MODE_ZYX, "ZYX", 0, "ZYX Euler", "ZYX Rotation Order - prone to Gimbal Lock"),
    item(ROT_MODE_AXISANGLE, "AXIS_ANGLE", 0, "Axis Angle", "Axis Angle (W+XYZ), defines a rotation around some axis defined by 3D-Vector"),
];

pub static rna_enum_object_axis_items: &[EnumPropertyItem] = &[
    item(OB_POSX, "POS_X", 0, "+X", ""),
    item(OB_POSY, "POS_Y", 0, "+Y", ""),
    item(OB_POSZ, "POS_Z", 0, "+Z", ""),
    item(OB_NEGX, "NEG_X", 0, "-X", ""),
    item(OB_NEGY, "NEG_Y", 0, "-Y", ""),
    item(OB_NEGZ, "NEG_Z", 0, "-Z", ""),
];

pub static rna_enum_object_axis_flip_items: &[EnumPropertyItem] = &[
    item(OB_POSX, "POS_X", 0, "-X to +X", ""),
    item(OB_POSY, "POS_Y", 0, "-Y to +Y", ""),
    item(OB_POSZ, "POS_Z", 0, "-Z to +Z", ""),
    item(OB_NEGX, "NEG_X", 0, "+X to -X", ""),
    item(OB_NEGY, "NEG_Y", 0, "+Y to -Y", ""),
    item(OB_NEGZ, "NEG_Z", 0, "+Z to -Z", ""),
];

fn rna_def_vertex_group(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    static assign_mode_items: &[EnumPropertyItem] = &[
        item(WEIGHT_REPLACE, "REPLACE", 0, "Replace", "Replace"),
        item(WEIGHT_ADD, "ADD", 0, "Add", "Add"),
        item(WEIGHT_SUBTRACT, "SUBTRACT", 0, "Subtract", "Subtract"),
    ];
    srna = brna.def_struct("VertexGroup", None);
    brna.def_struct_sdna(srna, "bDeformGroup");
    brna.def_struct_ui_text(srna, "Vertex Group", "Group of vertices, used for armature deform and other purposes");
    brna.def_struct_ui_icon(srna, ICON_GROUP_VERTEX);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Vertex group name");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_string_funcs(prop, None, None, Some("rna_VertexGroup_name_set"));
    brna.def_property_update(prop, NC_GEOM | ND_DATA | NA_RENAME, Some("rna_Object_internal_update_data_dependency"));
    prop = brna.def_property(srna, "lock_weight", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "", "Maintain the relative weights for the group");
    brna.def_property_boolean_sdna(prop, None, Some("flag"), 0);
    brna.def_property_update(prop, NC_GEOM | ND_DATA | NA_RENAME, Some("rna_Object_internal_update_data"));
    prop = brna.def_property(srna, "index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_VertexGroup_index_get"), None, None);
    brna.def_property_ui_text(prop, "Index", "Index number of the vertex group");
    func = brna.def_function(srna, "add", Some("rna_VertexGroup_vertex_add"));
    brna.def_function_ui_description(func, "Add vertices to the group");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_int_array(func, "index", 1, NO_INTS, 0, 0, "", "List of indices", 0, 0);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    parm = brna.def_float(func, "weight", 0.0, 0.0, 1.0, "", "Vertex weight", 0.0, 1.0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", assign_mode_items, 0, "", "Vertex assign mode");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "remove", Some("rna_VertexGroup_vertex_remove"));
    brna.def_function_ui_description(func, "Remove vertices from the group");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_int_array(func, "index", 1, NO_INTS, 0, 0, "", "List of indices", 0, 0);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_REQUIRED);
    func = brna.def_function(srna, "weight", Some("rna_VertexGroup_weight"));
    brna.def_function_ui_description(func, "Get a vertex weight from the group");
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_SELF_ID);
    parm = brna.def_int(func, "index", 0, 0, INT_MAX, "Index", "The index of the vertex", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "weight", 0.0, 0.0, 1.0, "", "Vertex weight", 0.0, 1.0);
    brna.def_function_return(func, parm);
}

fn rna_def_material_slot(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static link_items: &[EnumPropertyItem] = &[
        item(1, "OBJECT", ICON_OBJECT_DATAMODE, "Object", ""),
        item(0, "DATA", ICON_MESH_DATA, "Data", ""),
    ];
    srna = brna.def_struct("MaterialSlot", None);
    brna.def_struct_ui_text(srna, "Material Slot", "Material slot in an object");
    brna.def_struct_ui_icon(srna, ICON_MATERIAL_DATA);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "link", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, link_items);
    brna.def_property_enum_funcs(prop, Some("rna_MaterialSlot_link_get"), Some("rna_MaterialSlot_link_set"), None);
    brna.def_property_ui_text(prop, "Link", "Link material to object or the object's data");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_MaterialSlot_update"));
    prop = brna.def_property(srna, "material", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_editable_func(prop, Some("rna_MaterialSlot_material_editable"));
    brna.def_property_pointer_funcs(prop, Some("rna_MaterialSlot_material_get"), Some("rna_MaterialSlot_material_set"), None, Some("rna_MaterialSlot_material_poll"));
    brna.def_property_ui_text(prop, "Material", "Material data-block used by this material slot");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_MaterialSlot_update"));
    prop = brna.def_property(srna, "slot_index", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_MaterialSlot_index_get"), None, None);
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_MaterialSlot_name_get"), Some("rna_MaterialSlot_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "Material slot name");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_struct_name_property(srna, prop);
    brna.define_lib_overridable(false);
    brna.def_struct_path_func(srna, Some("rna_MaterialSlot_path"));
}

fn rna_def_object_constraints(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ObjectConstraints");
    srna = brna.def_struct("ObjectConstraints", None);
    brna.def_struct_sdna(srna, "Object");
    brna.def_struct_ui_text(srna, "Object Constraints", "Collection of object constraints");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Constraint");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_active_constraint_get"), Some("rna_Object_active_constraint_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Constraint", "Active Object constraint");
    func = brna.def_function(srna, "new", Some("rna_Object_constraints_new"));
    brna.def_function_ui_description(func, "Add a new constraint to this object");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_enum(func, "type", rna_enum_constraint_type_items, 1, "", "Constraint type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "name", None, 0, "", "Name of the new constraint. If empty, the name of the constraint type is used");
    parm = brna.def_pointer(func, "constraint", "Constraint", "", "New constraint");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Object_constraints_remove"));
    brna.def_function_ui_description(func, "Remove a constraint from this object");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "constraint", "Constraint", "", "Removed constraint");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Object_constraints_clear"));
    brna.def_function_flag(func, FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Remove all constraint from this object");
    func = brna.def_function(srna, "move", Some("rna_Object_constraints_move"));
    brna.def_function_ui_description(func, "Move a constraint to a different position");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_int(func, "from_index", -1, INT_MIN, INT_MAX, "From Index", "Index to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_index", -1, INT_MIN, INT_MAX, "To Index", "Target index", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "copy", Some("rna_Object_constraints_copy"));
    brna.def_function_ui_description(func, "Add a new constraint that is a copy of the given one");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "constraint", "Constraint", "", "Constraint to copy - may belong to a different object");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    parm = brna.def_pointer(func, "new_constraint", "Constraint", "", "New constraint");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
}

fn rna_def_object_modifiers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "ObjectModifiers");
    srna = brna.def_struct("ObjectModifiers", None);
    brna.def_struct_sdna(srna, "Object");
    brna.def_struct_ui_text(srna, "Object Modifiers", "Collection of object modifiers");
    func = brna.def_function(srna, "new", Some("rna_Object_modifier_new"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new modifier");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "New name for the modifier");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_object_modifier_type_items, 1, "", "Modifier type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "modifier", "Modifier", "", "Newly created modifier");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Object_modifier_remove"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an existing modifier from the object");
    parm = brna.def_pointer(func, "modifier", "Modifier", "", "Modifier to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Object_modifier_clear"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Remove all modifiers from the object");
    func = brna.def_function(srna, "move", Some("rna_Object_modifier_move"));
    brna.def_function_ui_description(func, "Move a modifier to a different position");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_int(func, "from_index", -1, INT_MIN, INT_MAX, "From Index", "Index to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_index", -1, INT_MIN, INT_MAX, "To Index", "Target index", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Modifier");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_active_modifier_get"), Some("rna_Object_active_modifier_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Active Modifier", "The active modifier in the list");
    brna.def_property_update(prop, NC_OBJECT | ND_MODIFIER, None);
}

fn rna_def_object_shaderfxs(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "ObjectShaderFx");
    srna = brna.def_struct("ObjectShaderFx", None);
    brna.def_struct_sdna(srna, "Object");
    brna.def_struct_ui_text(srna, "Object Shader Effects", "Collection of object effects");
    func = brna.def_function(srna, "new", Some("rna_Object_shaderfx_new"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new shader fx");
    parm = brna.def_string(func, "name", Some("Name"), 0, "", "New name for the effect");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_object_shaderfx_type_items, 1, "", "Effect type to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "shader_fx", "ShaderFx", "", "Newly created effect");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Object_shaderfx_remove"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an existing effect from the object");
    parm = brna.def_pointer(func, "shader_fx", "ShaderFx", "", "Effect to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Object_shaderfx_clear"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Remove all effects from the object");
}

fn rna_def_object_particle_systems(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "ParticleSystems");
    srna = brna.def_struct("ParticleSystems", None);
    brna.def_struct_sdna(srna, "Object");
    brna.def_struct_ui_text(srna, "Particle Systems", "Collection of particle systems");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ParticleSystem");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_active_particle_system_get"), None, None, None);
    brna.def_property_ui_text(prop, "Active Particle System", "Active particle system being displayed");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_Object_active_particle_system_index_get"), Some("rna_Object_active_particle_system_index_set"), Some("rna_Object_active_particle_system_index_range"));
    brna.def_property_ui_text(prop, "Active Particle System Index", "Index of active particle system slot");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_particle_update"));
}

fn rna_def_object_vertex_groups(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "VertexGroups");
    srna = brna.def_struct("VertexGroups", None);
    brna.def_struct_sdna(srna, "Object");
    brna.def_struct_ui_text(srna, "Vertex Groups", "Collection of vertex groups");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "VertexGroup");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_active_vertex_group_get"), Some("rna_Object_active_vertex_group_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active Vertex Group", "Vertex groups of the object");
    brna.def_property_update(prop, NC_GEOM | ND_DATA, Some("rna_Object_vertex_groups_update"));
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_Object_active_vertex_group_index_get"), Some("rna_Object_active_vertex_group_index_set"), Some("rna_Object_active_vertex_group_index_range"));
    brna.def_property_ui_text(prop, "Active Vertex Group Index", "Active index in vertex group array");
    brna.def_property_update(prop, NC_GEOM | ND_DATA, Some("rna_Object_vertex_groups_update"));
    func = brna.def_function(srna, "new", Some("rna_Object_vgroup_new"));
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add vertex group to object");
    brna.def_string(func, "name", Some("Group"), 0, "", "Vertex group name");
    parm = brna.def_pointer(func, "group", "VertexGroup", "", "New vertex group");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Object_vgroup_remove"));
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Delete vertex group from object");
    parm = brna.def_pointer(func, "group", "VertexGroup", "", "Vertex group to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_Object_vgroup_clear"));
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Delete all vertex groups from object");
}

fn rna_def_object_display(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ObjectDisplay", None);
    brna.def_struct_ui_text(srna, "Object Display", "Object display settings for 3D viewport");
    brna.def_struct_sdna(srna, "Object");
    brna.def_struct_nested(srna, "Object");
    brna.def_struct_path_func(srna, Some("rna_ObjectDisplay_path"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "show_shadows", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("dtx"), OB_DRAW_NO_SHADOW_CAST as i64);
    brna.def_property_ui_text(prop, "Shadow", "Object cast shadows in the 3D viewport");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    brna.define_lib_overridable(false);
}

fn rna_def_object_lineart(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static prop_feature_line_usage_items: &[EnumPropertyItem] = &[
        item(OBJECT_LRT_INHERIT, "INHERIT", 0, "Inherit", "Use settings from the parent collection"),
        item(OBJECT_LRT_INCLUDE, "INCLUDE", 0, "Include", "Generate feature lines for this object's data"),
        item(OBJECT_LRT_OCCLUSION_ONLY, "OCCLUSION_ONLY", 0, "Occlusion Only", "Only use the object data to produce occlusion"),
        item(OBJECT_LRT_EXCLUDE, "EXCLUDE", 0, "Exclude", "Don't use this object for Line Art rendering"),
        item(OBJECT_LRT_INTERSECTION_ONLY, "INTERSECTION_ONLY", 0, "Intersection Only", "Only generate intersection lines for this collection"),
        item(OBJECT_LRT_NO_INTERSECTION, "NO_INTERSECTION", 0, "No Intersection", "Include this object but do not generate intersection lines"),
        item(OBJECT_LRT_FORCE_INTERSECTION, "FORCE_INTERSECTION", 0, "Force Intersection", "Generate intersection lines even with objects that disabled intersection"),
    ];
    srna = brna.def_struct("ObjectLineArt", None);
    brna.def_struct_ui_text(srna, "Object Line Art", "Object Line Art settings");
    brna.def_struct_sdna(srna, "ObjectLineArt");
    brna.def_struct_path_func(srna, Some("rna_ObjectLineArt_path"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "usage", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, prop_feature_line_usage_items);
    brna.def_property_ui_text(prop, "Usage", "How to use this object in Line Art calculation");
    brna.def_property_update(prop, 0, Some("rna_object_lineart_update"));
    prop = brna.def_property(srna, "use_crease_override", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), OBJECT_LRT_OWN_CREASE as i64);
    brna.def_property_ui_text(prop, "Use Crease", "Use this object's crease setting to overwrite scene global");
    brna.def_property_update(prop, 0, Some("rna_object_lineart_update"));
    prop = brna.def_property(srna, "crease_threshold", PROP_FLOAT, PROP_ANGLE);
    brna.def_property_range(prop, 0.0, 3.141592653589793);
    brna.def_property_ui_range(prop, 0.0, 3.141592653589793, 0.01, 1);
    brna.def_property_ui_text(prop, "Crease", "Angles smaller than this will be treated as creases");
    brna.def_property_update(prop, 0, Some("rna_object_lineart_update"));
    prop = brna.def_property(srna, "use_intersection_priority_override", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flags"), OBJECT_LRT_OWN_INTERSECTION_PRIORITY as i64);
    brna.def_property_ui_text(prop, "Use Intersection Priority", "Use this object's intersection priority to override collection setting");
    brna.def_property_update(prop, 0, Some("rna_object_lineart_update"));
    prop = brna.def_property(srna, "intersection_priority", PROP_INT, PROP_NONE);
    brna.def_property_range(prop, 0.0, 255.0);
    brna.def_property_ui_text(prop, "Intersection Priority", "The intersection line will be included into the object with the higher intersection priority value");
    brna.def_property_update(prop, NC_GPENCIL | ND_SHADING, Some("rna_object_lineart_update"));
    brna.define_lib_overridable(false);
}

fn rna_def_object_visibility(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "hide_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_HIDE_VIEWPORT as i64);
    brna.def_property_ui_text(prop, "Disable in Viewports", "Globally disable in viewports");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_VIEW_OFF, -1);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_hide_update"));
    prop = brna.def_property(srna, "hide_select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_HIDE_SELECT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Disable Selection", "Disable selection in viewport");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_SELECT_OFF, -1);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_hide_update"));
    prop = brna.def_property(srna, "hide_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_HIDE_RENDER as i64);
    brna.def_property_ui_text(prop, "Disable in Renders", "Globally disable in renders");
    brna.def_property_ui_icon(prop, ICON_RESTRICT_RENDER_OFF, -1);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_hide_update"));
    prop = brna.def_property(srna, "hide_probe_volume", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_HIDE_PROBE_VOLUME as i64);
    brna.def_property_ui_text(prop, "Disable in Volume Probes", "Globally disable in volume probes");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "hide_probe_sphere", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_HIDE_PROBE_CUBEMAP as i64);
    brna.def_property_ui_text(prop, "Disable in Spherical Light Probes", "Globally disable in spherical light probes");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "hide_probe_plane", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_HIDE_PROBE_PLANAR as i64);
    brna.def_property_ui_text(prop, "Disable in Planar Light Probes", "Globally disable in planar light probes");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "hide_surface_pick", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_HIDE_SURFACE_PICK as i64);
    brna.def_property_ui_text(prop, "Disable in Surface Picking", "Disable surface influence during selection, snapping and depth-picking operators. Usually used to avoid semi-transparent objects to affect scene navigation");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "show_instancer_for_render", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("duplicator_visibility_flag"), OB_DUPLI_FLAG_RENDER as i64);
    brna.def_property_ui_text(prop, "Render Instancer", "Make instancer visible when rendering");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_duplicator_visibility_flag_update"));
    prop = brna.def_property(srna, "show_instancer_for_viewport", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("duplicator_visibility_flag"), OB_DUPLI_FLAG_VIEWPORT as i64);
    brna.def_property_ui_text(prop, "Display Instancer", "Make instancer visible in the viewport");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_duplicator_visibility_flag_update"));
    prop = brna.def_property(srna, "visible_camera", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("visibility_flag"), OB_HIDE_CAMERA as i64);
    brna.def_property_ui_text(prop, "Camera Visibility", "Object visibility to camera rays");
    brna.def_property_ui_icon(prop, ICON_INDIRECT_ONLY_OFF, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "visible_diffuse", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("visibility_flag"), OB_HIDE_DIFFUSE as i64);
    brna.def_property_ui_text(prop, "Diffuse Visibility", "Object visibility to diffuse rays");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "visible_glossy", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("visibility_flag"), OB_HIDE_GLOSSY as i64);
    brna.def_property_ui_text(prop, "Glossy Visibility", "Object visibility to glossy rays");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "visible_transmission", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("visibility_flag"), OB_HIDE_TRANSMISSION as i64);
    brna.def_property_ui_text(prop, "Transmission Visibility", "Object visibility to transmission rays");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "visible_volume_scatter", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("visibility_flag"), OB_HIDE_VOLUME_SCATTER as i64);
    brna.def_property_ui_text(prop, "Volume Scatter Visibility", "Object visibility to volume scattering rays");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "visible_shadow", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("visibility_flag"), OB_HIDE_SHADOW as i64);
    brna.def_property_ui_text(prop, "Shadow Visibility", "Object visibility to shadow rays");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "is_holdout", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_HOLDOUT as i64);
    brna.def_property_ui_text(prop, "Holdout", "Render objects as a holdout or matte, creating a hole in the image with zero alpha, to fill out in compositing with real footage or another render");
    brna.def_property_ui_icon(prop, ICON_HOLDOUT_OFF, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_hide_update"));
    prop = brna.def_property(srna, "is_shadow_catcher", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("visibility_flag"), OB_SHADOW_CATCHER as i64);
    brna.def_property_ui_text(prop, "Shadow Catcher", "Only render shadows and reflections on this object, for compositing renders into real footage. Objects with this setting are considered to already exist in the footage, objects without it are synthetic objects being composited into it.");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "visible_raycast", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("visibility_flag"), OB_HIDE_RAYCAST as i64);
    brna.def_property_ui_text(prop, "Raycast Visibility", "Object visibility to raycast rays. Implicitly false for Blended materials in EEVEE.");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
}

fn rna_def_object(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static up_items: &[EnumPropertyItem] = &[
        item(OB_POSX, "X", 0, "X", ""),
        item(OB_POSY, "Y", 0, "Y", ""),
        item(OB_POSZ, "Z", 0, "Z", ""),
    ];
    static drawtype_items: &[EnumPropertyItem] = &[
        item(OB_BOUNDBOX, "BOUNDS", 0, "Bounds", "Display the bounds of the object"),
        item(OB_WIRE, "WIRE", 0, "Wire", "Display the object as a wireframe"),
        item(OB_SOLID, "SOLID", 0, "Solid", "Display the object as a solid (if solid drawing is enabled in the viewport)"),
        item(OB_TEXTURE, "TEXTURED", 0, "Textured", "Display the object with textures (if textures are enabled in the viewport)"),
    ];
    static boundtype_items: &[EnumPropertyItem] = &[
        item(OB_BOUND_BOX, "BOX", 0, "Box", "Display bounds as box"),
        item(OB_BOUND_SPHERE, "SPHERE", 0, "Sphere", "Display bounds as sphere"),
        item(OB_BOUND_CYLINDER, "CYLINDER", 0, "Cylinder", "Display bounds as cylinder"),
        item(OB_BOUND_CONE, "CONE", 0, "Cone", "Display bounds as cone"),
        item(OB_BOUND_CAPSULE, "CAPSULE", 0, "Capsule", "Display bounds as capsule"),
    ];
    static boundbox_dimsize: &[i32] = &[8, 3];
    srna = brna.def_struct("Object", Some("ID"));
    brna.def_struct_ui_text(srna, "Object", "Object data-block defining an object in a scene");
    brna.def_struct_clear_flag(srna, STRUCT_ID_REFCOUNT);
    brna.def_struct_ui_icon(srna, ICON_OBJECT_DATA);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "data", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_data_get"), Some("rna_Object_data_set"), Some("rna_Object_data_typef"), None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_UNLINK);
    brna.def_property_ui_text(prop, "Data", "Object data");
    brna.def_property_update(prop, 0, Some("rna_Object_data_update"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_object_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Type", "Type of object");
    brna.def_property_translation_context(prop, Some("ID"));
    prop = brna.def_property(srna, "mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("mode"));
    brna.def_property_enum_items(prop, rna_enum_object_mode_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mode", "Object interaction mode");
    prop = brna.def_property(srna, "bound_box", PROP_FLOAT, PROP_NONE);
    brna.def_property_multi_array(prop, 2, boundbox_dimsize);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_float_funcs(prop, Some("rna_Object_boundbox_get"), None, None);
    brna.def_property_ui_text(prop, "Bounding Box", "Object's bounding box in object-space coordinates, all values are -1.0 when not available");
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, None, Some("rna_Object_parent_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_SELF_CHECK);
    brna.def_property_override_funcs(prop, None, None, Some("rna_Object_parent_override_apply"));
    brna.def_property_ui_text(prop, "Parent", "Parent object");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_dependency_update"));
    prop = brna.def_property(srna, "parent_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("partype"));
    brna.def_property_enum_items(prop, parent_type_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_Object_parent_type_set"), Some("rna_Object_parent_type_itemf"));
    brna.def_property_override_funcs(prop, None, None, Some("rna_Object_parent_type_override_apply"));
    brna.def_property_ui_text(prop, "Parent Type", "Type of parent relation");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_dependency_update"));
    prop = brna.def_property(srna, "parent_vertices", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("par1"));
    brna.def_property_array(prop, 3);
    brna.def_property_ui_text(prop, "Parent Vertices", "Indices of vertices in case of a vertex parenting relation");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "parent_bone", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("parsubstr"));
    brna.def_property_string_funcs(prop, None, None, Some("rna_Object_parent_bone_set"));
    brna.def_property_override_funcs(prop, None, None, Some("rna_Object_parent_bone_override_apply"));
    brna.def_property_ui_text(prop, "Parent Bone", "Name of parent bone in case of a bone parenting relation");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_dependency_update"));
    prop = brna.def_property(srna, "parent_bone_head_tail_factor", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_sdna(prop, None, Some("parent_bone_head_tail_factor"));
    brna.def_property_range(prop, 0.0, 1.0);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Parent Bone Head/Tail", "Position along the length of bone");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "use_parent_final_indices", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transflag"), OB_PARENT_USE_FINAL_INDICES as i64);
    brna.def_property_ui_text(prop, "Use Final Indices", "Use the final evaluated indices rather than the original mesh indices");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "use_camera_lock_parent", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transflag"), OB_TRANSFORM_ADJUST_ROOT_PARENT_FOR_VIEW_LOCK as i64);
    brna.def_property_ui_text(prop, "Camera Parent Lock", "View Lock 3D viewport camera transformation affects the object's parent instead");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "track_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("trackflag"));
    brna.def_property_enum_items(prop, rna_enum_object_axis_items);
    brna.def_property_ui_text(prop, "Track Axis", "Axis that points in the 'forward' direction (applies to Instance Vertices when Align to Vertex Normal is enabled)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "up_axis", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("upflag"));
    brna.def_property_enum_items(prop, up_items);
    brna.def_property_ui_text(prop, "Up Axis", "Axis that points in the upward direction (applies to Instance Vertices when Align to Vertex Normal is enabled)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "material_slots", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "MaterialSlot");
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_PROP_NAME);
    brna.def_property_collection_funcs(prop, Some("rna_Object_material_slots_begin"), Some("rna_Object_material_slots_next"), Some("rna_Object_material_slots_end"), Some("rna_Object_material_slots_get"), Some("rna_Object_material_slots_length"), None, None, None);
    brna.def_property_ui_text(prop, "Material Slots", "Material slots in the object");
    prop = brna.def_property(srna, "active_material", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_active_material_get"), Some("rna_Object_active_material_set"), None, Some("rna_MaterialSlot_material_poll"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_editable_func(prop, Some("rna_Object_active_material_editable"));
    brna.def_property_ui_text(prop, "Active Material", "Active material being displayed");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_MaterialSlot_update"));
    prop = brna.def_property(srna, "active_material_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("actcol"));
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_Object_active_material_index_get"), Some("rna_Object_active_material_index_set"), Some("rna_Object_active_material_index_range"));
    brna.def_property_ui_text(prop, "Active Material Index", "Index of active material slot");
    brna.def_property_update(prop, NC_MATERIAL | ND_SHADING_LINKS, None);
    prop = brna.def_property(srna, "location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("loc"));
    brna.def_property_editable_array_func(prop, Some("rna_Object_location_editable"));
    brna.def_property_ui_text(prop, "Location", "Location of the object");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "rotation_quaternion", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_float_sdna(prop, None, Some("quat"));
    brna.def_property_editable_array_func(prop, Some("rna_Object_rotation_4d_editable"));
    brna.def_property_ui_text(prop, "Quaternion Rotation", "Rotation in Quaternions");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "rotation_axis_angle", PROP_FLOAT, PROP_AXISANGLE);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, Some("rna_Object_rotation_axis_angle_get"), Some("rna_Object_rotation_axis_angle_set"), None);
    brna.def_property_editable_array_func(prop, Some("rna_Object_rotation_4d_editable"));
    brna.def_property_float_array_default(prop, rna_default_axis_angle);
    brna.def_property_ui_text(prop, "Axis-Angle Rotation", "Angle of Rotation for Axis-Angle rotation representation");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "rotation_euler", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("rot"));
    brna.def_property_editable_array_func(prop, Some("rna_Object_rotation_euler_editable"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Euler Rotation", "Rotation in Eulers");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "rotation_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("rotmode"));
    brna.def_property_enum_items(prop, rna_enum_object_rotation_mode_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_Object_rotation_mode_set"), None);
    brna.def_property_ui_text(prop, "Rotation Mode", "The kind of rotation to apply, values from other rotation modes are not used");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    let mut func: FuncId = brna.def_function(srna, "convert_rotation_mode", Some("rna_Object_convert_rotation_mode"));
    brna.def_function_ui_description(func, "Changes the rotation mode and converts all animation to match that new mode");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    let mut parm: PropId = brna.def_enum(func, "rotation_mode", rna_enum_object_rotation_mode_items, ROT_MODE_XYZ, "Rotation Mode", "The rotation mode to change to");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "bake", false, "Bake", "Insert a key on every frame to ensure interpolation is preserved");
    prop = brna.def_property(srna, "scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_editable_array_func(prop, Some("rna_Object_scale_editable"));
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, 3);
    brna.def_property_ui_text(prop, "Scale", "Scaling of the object");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "dimensions", PROP_FLOAT, PROP_XYZ_LENGTH);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, Some("rna_Object_dimensions_get"), Some("rna_Object_dimensions_set"), None);
    brna.def_property_ui_range(prop, 0.0, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_ui_text(prop, "Dimensions", "Absolute bounding box dimensions of the object.\nWarning: Assigning to it or its members multiple consecutive times will not work correctly, as this needs up-to-date evaluated data");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "delta_location", PROP_FLOAT, PROP_TRANSLATION);
    brna.def_property_float_sdna(prop, None, Some("dloc"));
    brna.def_property_ui_text(prop, "Delta Location", "Extra translation added to the location of the object");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "delta_rotation_euler", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("drot"));
    brna.def_property_ui_text(prop, "Delta Rotation (Euler)", "Extra rotation added to the rotation of the object (when using Euler rotations)");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 100.0, RNA_TRANSLATION_PREC_DEFAULT);
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "delta_rotation_quaternion", PROP_FLOAT, PROP_QUATERNION);
    brna.def_property_float_sdna(prop, None, Some("dquat"));
    brna.def_property_ui_text(prop, "Delta Rotation (Quaternion)", "Extra rotation added to the rotation of the object (when using Quaternion rotations)");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "delta_scale", PROP_FLOAT, PROP_XYZ);
    brna.def_property_float_sdna(prop, None, Some("dscale"));
    brna.def_property_flag(prop, PROP_PROPORTIONAL);
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 1.0, 3);
    brna.def_property_ui_text(prop, "Delta Scale", "Extra scaling added to the scale of the object");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "lock_location", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("protectflag"), OB_LOCK_LOCX as i64, 3);
    brna.def_property_ui_text(prop, "Lock Location", "Lock editing of location when transforming");
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "lock_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("protectflag"), OB_LOCK_ROTX as i64, 3);
    brna.def_property_ui_text(prop, "Lock Rotation", "Lock editing of rotation when transforming");
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "lock_rotation_w", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("protectflag"), OB_LOCK_ROTW as i64);
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_ui_text(prop, "Lock Rotation (4D Angle)", "Lock editing of 'angle' component of four-component rotations when transforming");
    prop = brna.def_property(srna, "lock_rotations_4d", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("protectflag"), OB_LOCK_ROT4D as i64);
    brna.def_property_ui_text(prop, "Lock Rotations (4D)", "Lock editing of four component rotations by components (instead of as Eulers)");
    prop = brna.def_property(srna, "lock_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_bitset_array_sdna(prop, None, Some("protectflag"), OB_LOCK_SCALEX as i64, 3);
    brna.def_property_ui_text(prop, "Lock Scale", "Lock editing of scale when transforming");
    brna.def_property_ui_icon(prop, ICON_UNLOCKED, 1);
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "matrix_world", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_float_funcs(prop, Some("rna_Object_matrix_world_get"), Some("rna_Object_matrix_world_set"), None);
    brna.def_property_ui_text(prop, "Matrix World", "Worldspace transformation matrix");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_matrix_world_update"));
    prop = brna.def_property(srna, "matrix_local", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Local Matrix", "Parent relative transformation matrix.\nWarning: Only takes into account object parenting, so e.g. in case of bone parenting you get a matrix relative to the Armature object, not to the actual parent bone");
    brna.def_property_float_funcs(prop, Some("rna_Object_matrix_local_get"), Some("rna_Object_matrix_local_set"), None);
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "matrix_basis", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Input Matrix", "Matrix access to location, rotation and scale (including deltas), before constraints and parenting are applied");
    brna.def_property_float_funcs(prop, Some("rna_Object_matrix_basis_get"), Some("rna_Object_matrix_basis_set"), None);
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "matrix_parent_inverse", PROP_FLOAT, PROP_MATRIX);
    brna.def_property_float_sdna(prop, None, Some("parentinv"));
    brna.def_property_multi_array(prop, 2, rna_matrix_dimsize_4x4);
    brna.def_property_ui_text(prop, "Parent Inverse Matrix", "Inverse of object's parent matrix at time of parenting");
    brna.def_property_update(prop, NC_OBJECT | ND_TRANSFORM, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "modifiers", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Modifier");
    brna.def_property_ui_text(prop, "Modifiers", "Modifiers affecting the geometric data of the object");
    brna.def_property_override_funcs(prop, None, None, Some("rna_Object_modifiers_override_apply"));
    brna.def_property_override_flag(prop, PROPOVERRIDE_LIBRARY_INSERTION);
    rna_def_object_modifiers(brna, prop);
    prop = brna.def_property(srna, "shader_effects", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("shader_fx"), None);
    brna.def_property_struct_type(prop, "ShaderFx");
    brna.def_property_ui_text(prop, "Shader Effects", "Effects affecting display of object");
    brna.define_lib_overridable(false);
    rna_def_object_shaderfxs(brna, prop);
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "constraints", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Constraint");
    brna.def_property_override_flag(prop, PROPOVERRIDE_LIBRARY_INSERTION);
    brna.def_property_ui_text(prop, "Constraints", "Constraints affecting the transformation of the object");
    brna.def_property_override_funcs(prop, None, None, Some("rna_Object_constraints_override_apply"));
    rna_def_object_constraints(brna, prop);
    prop = brna.def_property(srna, "vertex_groups", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_Object_vertex_groups_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_struct_type(prop, "VertexGroup");
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_ui_text(prop, "Vertex Groups", "Vertex groups of the object");
    rna_def_object_vertex_groups(brna, prop);
    prop = brna.def_property(srna, "empty_display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("empty_drawtype"));
    brna.def_property_enum_items(prop, rna_enum_object_empty_drawtype_items);
    brna.def_property_enum_funcs(prop, None, Some("rna_Object_empty_display_type_set"), None);
    brna.def_property_ui_text(prop, "Empty Display Type", "Viewport display style for empties");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "empty_display_size", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_float_sdna(prop, None, Some("empty_drawsize"));
    brna.def_property_range(prop, 0.0001, 1000.0);
    brna.def_property_ui_range(prop, 0.01, 100.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Empty Display Size", "Size of display for empties in the viewport");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "empty_image_offset", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("ima_ofs"));
    brna.def_property_ui_text(prop, "Origin Offset", "Origin offset distance");
    brna.def_property_ui_range(prop, -FLT_MAX, FLT_MAX, 0.1, 2);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "image_user", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_pointer_sdna(prop, None, Some("iuser"));
    brna.def_property_ui_text(prop, "Image User", "Parameters defining which layer, pass and frame of the image is displayed");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "empty_image_depth", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_object_empty_image_depth_items);
    brna.def_property_ui_text(prop, "Empty Image Depth", "Determine which other objects will occlude the image");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_empty_image_perspective", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("empty_image_visibility_flag"), OB_EMPTY_IMAGE_HIDE_PERSPECTIVE as i64);
    brna.def_property_ui_text(prop, "Display in Perspective Mode", "Display image in perspective mode");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_empty_image_orthographic", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("empty_image_visibility_flag"), OB_EMPTY_IMAGE_HIDE_ORTHOGRAPHIC as i64);
    brna.def_property_ui_text(prop, "Display in Orthographic Mode", "Display image in orthographic mode");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_empty_image_only_axis_aligned", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("empty_image_visibility_flag"), OB_EMPTY_IMAGE_HIDE_NON_AXIS_ALIGNED as i64);
    brna.def_property_ui_text(prop, "Display Only Axis Aligned", "Only display the image when it is aligned with the view axis");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "use_empty_image_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("empty_image_flag"), OB_EMPTY_IMAGE_USE_ALPHA_BLEND as i64);
    brna.def_property_ui_text(prop, "Use Alpha", "Use alpha blending instead of alpha test (can produce sorting artifacts)");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    static prop_empty_image_side_items: &[EnumPropertyItem] = &[
        item(0, "DOUBLE_SIDED", 0, "Both", ""),
        item(OB_EMPTY_IMAGE_HIDE_BACK, "FRONT", 0, "Front", ""),
        item(OB_EMPTY_IMAGE_HIDE_FRONT, "BACK", 0, "Back", ""),
    ];
    prop = brna.def_property(srna, "empty_image_side", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("empty_image_visibility_flag"));
    brna.def_property_enum_items(prop, prop_empty_image_side_items);
    brna.def_property_ui_text(prop, "Empty Image Side", "Show front/back side");
    brna.def_property_translation_context(prop, Some("Image"));
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "add_rest_position_attribute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier_flag"), OB_MODIFIER_FLAG_ADD_REST_POSITION as i64);
    brna.def_property_ui_text(prop, "Add Rest Position", "Add a \"rest_position\" attribute that is a copy of the position attribute before shape keys and modifiers are evaluated");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_data"));
    prop = brna.def_property(srna, "pass_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("index"));
    brna.def_property_ui_text(prop, "Pass Index", "Index number for the \"Object Index\" render pass");
    brna.def_property_update(prop, NC_OBJECT, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR);
    brna.def_property_ui_text(prop, "Color", "Object color and alpha, used when the Object Color mode is enabled");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "field", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("pd"));
    brna.def_property_struct_type(prop, "FieldSettings");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_field_get"), None, None, None);
    brna.def_property_ui_text(prop, "Field Settings", "Settings for using the object as a field in physics simulation");
    prop = brna.def_property(srna, "collision", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("pd"));
    brna.def_property_struct_type(prop, "CollisionSettings");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_collision_get"), None, None, None);
    brna.def_property_ui_text(prop, "Collision Settings", "Settings for using the object as a collider in physics simulation");
    prop = brna.def_property(srna, "soft_body", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("soft"));
    brna.def_property_struct_type(prop, "SoftBodySettings");
    brna.def_property_ui_text(prop, "Soft Body Settings", "Settings for soft body simulation");
    prop = brna.def_property(srna, "particle_systems", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("particlesystem"), None);
    brna.def_property_struct_type(prop, "ParticleSystem");
    brna.def_property_ui_text(prop, "Particle Systems", "Particle systems emitted from the object");
    rna_def_object_particle_systems(brna, prop);
    prop = brna.def_property(srna, "rigid_body", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("rigidbody_object"));
    brna.def_property_struct_type(prop, "RigidBodyObject");
    brna.def_property_ui_text(prop, "Rigid Body Settings", "Settings for rigid body simulation");
    prop = brna.def_property(srna, "rigid_body_constraint", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("rigidbody_constraint"));
    brna.def_property_struct_type(prop, "RigidBodyConstraint");
    brna.def_property_ui_text(prop, "Rigid Body Constraint", "Constraint constraining rigid bodies");
    prop = brna.def_property(srna, "use_simulation_cache", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), OB_FLAG_USE_SIMULATION_CACHE as i64);
    brna.def_property_ui_text(prop, "Use Simulation Cache", "Cache frames during simulation nodes playback");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    rna_def_object_visibility(brna, srna);
    prop = brna.def_property(srna, "instance_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("transflag"));
    brna.def_property_enum_items(prop, instance_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_Object_instance_type_itemf"));
    brna.def_property_ui_text(prop, "Instance Type", "If not None, object instancing method to use");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_dependency_update"));
    prop = brna.def_property(srna, "use_instance_vertices_rotation", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transflag"), OB_DUPLIROT as i64);
    brna.def_property_ui_text(prop, "Orient with Normals", "Rotate instance according to vertex normal");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "use_instance_faces_scale", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transflag"), OB_DUPLIFACES_SCALE as i64);
    brna.def_property_ui_text(prop, "Scale to Face Sizes", "Scale instance based on face size");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "instance_faces_scale", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("instance_faces_scale"));
    brna.def_property_range(prop, 0.001, 10000.0);
    brna.def_property_ui_text(prop, "Instance Faces Scale", "Scale the face instance objects");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "instance_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_pointer_sdna(prop, None, Some("instance_collection"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_pointer_funcs(prop, None, Some("rna_Object_dup_collection_set"), None, None);
    brna.def_property_ui_text(prop, "Instance Collection", "Instance an existing collection");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_dependency_update"));
    prop = brna.def_property(srna, "is_instancer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("transflag"), OB_DUPLI as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "display_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("dt"));
    brna.def_property_enum_items(prop, drawtype_items);
    brna.def_property_ui_text(prop, "Display As", "How to display object in viewport");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update"));
    prop = brna.def_property(srna, "show_bounds", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_DRAWBOUNDOX as i64);
    brna.def_property_ui_text(prop, "Display Bounds", "Display the object's bounds");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "display_bounds_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("boundtype"));
    brna.def_property_enum_items(prop, boundtype_items);
    brna.def_property_ui_text(prop, "Display Bounds Type", "Object boundary display type");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_name", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_DRAWNAME as i64);
    brna.def_property_ui_text(prop, "Display Name", "Display the object's name");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_axis", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_AXIS as i64);
    brna.def_property_ui_text(prop, "Display Axes", "Display the object's origin and axes");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_texture_space", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_TEXSPACE as i64);
    brna.def_property_ui_text(prop, "Display Texture Space", "Display the object's texture space");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_wire", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_DRAWWIRE as i64);
    brna.def_property_ui_text(prop, "Display Wire", "Display the object's wireframe over solid shading");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_all_edges", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_DRAW_ALL_EDGES as i64);
    brna.def_property_ui_text(prop, "Display All Edges", "Display all edges for mesh objects");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "use_grease_pencil_lights", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_USE_GPENCIL_LIGHTS as i64);
    brna.def_property_boolean_default(prop, true);
    brna.def_property_ui_text(prop, "Use Lights", "Lights affect Grease Pencil object");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "show_transparent", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_DRAWTRANSP as i64);
    brna.def_property_ui_text(prop, "Display Transparent", "Display material transparency in the object");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "show_in_front", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("dtx"), OB_DRAW_IN_FRONT as i64);
    brna.def_property_ui_text(prop, "In Front", "Make the object display in front of others");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_grease_pencil_update"));
    prop = brna.def_property(srna, "pose", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("pose"));
    brna.def_property_struct_type(prop, "Pose");
    brna.def_property_ui_text(prop, "Pose", "Current pose for armatures");
    prop = brna.def_property(srna, "show_only_shape_key", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shapeflag"), OB_SHAPE_LOCK as i64);
    brna.def_property_ui_text(prop, "Solo Active Shape Key", "Only show the active shape key at full value");
    brna.def_property_ui_icon(prop, ICON_SOLO_OFF, 1);
    brna.def_property_update(prop, 0, Some("rna_Object_internal_update_data"));
    prop = brna.def_property(srna, "use_shape_key_edit_mode", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shapeflag"), OB_SHAPE_EDIT_MODE as i64);
    brna.def_property_ui_text(prop, "Shape Key Edit Mode", "Display shape keys in edit mode (for meshes only)");
    brna.def_property_ui_icon(prop, ICON_EDITMODE_HLT, 0);
    brna.def_property_update(prop, 0, Some("rna_Object_internal_update_data"));
    prop = brna.def_property(srna, "active_shape_key", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ShapeKey");
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE | PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_pointer_funcs(prop, Some("rna_Object_active_shape_key_get"), None, None, None);
    brna.def_property_ui_text(prop, "Active Shape Key", "Current shape key");
    prop = brna.def_property(srna, "active_shape_key_index", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("shapenr"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, Some("rna_Object_active_shape_key_index_get"), Some("rna_Object_active_shape_key_index_set"), Some("rna_Object_active_shape_key_index_range"));
    brna.def_property_ui_text(prop, "Active Shape Key Index", "Current shape key index");
    brna.def_property_update(prop, 0, Some("rna_Object_active_shape_update"));
    prop = brna.def_property(srna, "use_dynamic_topology_sculpting", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Object_use_dynamic_topology_sculpting_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Dynamic Topology Sculpting", "");
    prop = brna.def_property(srna, "is_from_instancer", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("base_flag"), BASE_FROM_DUPLI as i64);
    brna.def_property_ui_text(prop, "Base from Instancer", "Object comes from a instancer");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "is_from_set", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("base_flag"), BASE_FROM_SET as i64);
    brna.def_property_ui_text(prop, "Base from Set", "Object comes from a background set");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_override_clear_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_property(srna, "display", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ObjectDisplay");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_display_get"), None, None, None);
    brna.def_property_ui_text(prop, "Object Display", "Object display settings for 3D viewport");
    prop = brna.def_property(srna, "lineart", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ObjectLineArt");
    brna.def_property_ui_text(prop, "Line Art", "Line Art settings for the object");
    prop = brna.def_property(srna, "use_mesh_mirror_x", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Object_mesh_symmetry_x_get"), Some("rna_Object_mesh_symmetry_x_set"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "X", "Enable mesh symmetry in the X axis");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "use_mesh_mirror_y", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Object_mesh_symmetry_y_get"), Some("rna_Object_mesh_symmetry_y_set"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_editable_func(prop, Some("rna_Object_mesh_symmetry_yz_editable"));
    brna.def_property_ui_text(prop, "Y", "Enable mesh symmetry in the Y axis");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "use_mesh_mirror_z", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_Object_mesh_symmetry_z_get"), Some("rna_Object_mesh_symmetry_z_set"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_editable_func(prop, Some("rna_Object_mesh_symmetry_yz_editable"));
    brna.def_property_ui_text(prop, "Z", "Enable mesh symmetry in the Z axis");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "lightgroup", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_Object_lightgroup_get"), Some("rna_Object_lightgroup_length"), Some("rna_Object_lightgroup_set"));
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Lightgroup", "Lightgroup that the object belongs to");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_Object_internal_update_draw"));
    prop = brna.def_property(srna, "light_linking", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "ObjectLightLinking");
    brna.def_property_pointer_funcs(prop, Some("rna_Object_light_linking_get"), None, None, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_override_funcs(prop, None, None, Some("rna_Object_light_linking_override_apply"));
    brna.def_property_ui_text(prop, "Light Linking", "Light linking settings");
    prop = brna.def_property(srna, "shadow_terminator_normal_offset", PROP_FLOAT, PROP_DISTANCE);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 10.0, 0.01, 4);
    brna.def_property_ui_text(prop, "Shadow Terminator Normal Offset", "Offset rays from the surface to reduce shadow terminator artifact on low poly geometry. Only affect triangles that are affected by the geometry offset");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "shadow_terminator_geometry_offset", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Shadow Terminator Geometry Offset", "Offset rays from the surface to reduce shadow terminator artifact on low poly geometry. Only affects triangles at grazing angles to light");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    prop = brna.def_property(srna, "shadow_terminator_shading_offset", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_range(prop, 0.0, FLT_MAX);
    brna.def_property_ui_range(prop, 0.0, 1.0, 1.0, 2);
    brna.def_property_ui_text(prop, "Shadow Terminator Shading Offset", "Push the shadow terminator towards the light to hide artifacts on low poly geometry");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, None);
    brna.define_lib_overridable(false);
    rna_def_animdata_common(brna, srna);
    rna_def_animviz_common(brna, srna);
    rna_def_motionpath_common(brna, srna);
    api_object(brna, srna);
}

fn rna_def_object_light_linking(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("ObjectLightLinking", None);
    brna.def_struct_ui_text(srna, "Object Light Linking", "");
    brna.def_struct_sdna(srna, "Object");
    brna.def_struct_nested(srna, "Object");
    brna.def_struct_path_func(srna, Some("rna_ObjectLightLinking_path"));
    brna.define_lib_overridable(true);
    prop = brna.def_property(srna, "receiver_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_pointer_funcs(prop, Some("rna_LightLinking_receiver_collection_get"), Some("rna_LightLinking_receiver_collection_set"), None, None);
    brna.def_property_ui_text(prop, "Receiver Collection", "Collection which defines light linking relation of this emitter");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_LightLinking_collection_update"));
    prop = brna.def_property(srna, "blocker_collection", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_pointer_funcs(prop, Some("rna_LightLinking_blocker_collection_get"), Some("rna_LightLinking_blocker_collection_set"), None, None);
    brna.def_property_ui_text(prop, "Blocker Collection", "Collection which defines objects which block light from this emitter");
    brna.def_property_update(prop, NC_OBJECT | ND_DRAW, Some("rna_LightLinking_collection_update"));
    brna.define_lib_overridable(false);
}

pub fn def_object(brna: &mut BlenderRna) {
    rna_def_object(brna);
    brna.define_animate_sdna(false);
    rna_def_vertex_group(brna);
    rna_def_material_slot(brna);
    rna_def_object_display(brna);
    rna_def_object_lineart(brna);
    rna_def_object_light_linking(brna);
    brna.define_animate_sdna(true);
}
