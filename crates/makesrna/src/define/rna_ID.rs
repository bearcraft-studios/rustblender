// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_ID.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_id_type_items: &[EnumPropertyItem] = &[
    item(ID_AC, "ACTION", ICON_ACTION, "Action", ""),
    item(ID_AR, "ARMATURE", ICON_ARMATURE_DATA, "Armature", ""),
    item(ID_BR, "BRUSH", ICON_BRUSH_DATA, "Brush", ""),
    item(ID_CF, "CACHEFILE", ICON_FILE, "Cache File", ""),
    item(ID_CA, "CAMERA", ICON_CAMERA_DATA, "Camera", ""),
    item(ID_GR, "COLLECTION", ICON_OUTLINER_COLLECTION, "Collection", ""),
    item(ID_CU_LEGACY, "CURVE", ICON_CURVE_DATA, "Curve", ""),
    item(ID_CV, "CURVES", ICON_CURVES_DATA, "Curves", ""),
    item(ID_VF, "FONT", ICON_FONT_DATA, "Font", ""),
    item(ID_GD_LEGACY, "GREASEPENCIL", ICON_GREASEPENCIL, "Grease Pencil", ""),
    item(ID_GP, "GREASEPENCIL_V3", ICON_GREASEPENCIL, "Grease Pencil v3", ""),
    item(ID_IM, "IMAGE", ICON_IMAGE_DATA, "Image", ""),
    item(ID_KE, "KEY", ICON_SHAPEKEY_DATA, "Key", ""),
    item(ID_LT, "LATTICE", ICON_LATTICE_DATA, "Lattice", ""),
    item(ID_LI, "LIBRARY", ICON_LIBRARY_DATA_DIRECT, "Library", ""),
    item(ID_LA, "LIGHT", ICON_LIGHT_DATA, "Light", ""),
    item(ID_LP, "LIGHT_PROBE", ICON_LIGHTPROBE_SPHERE, "Light Probe", ""),
    item(ID_LS, "LINESTYLE", ICON_LINE_DATA, "Line Style", ""),
    item(ID_MSK, "MASK", ICON_MOD_MASK, "Mask", ""),
    item(ID_MA, "MATERIAL", ICON_MATERIAL_DATA, "Material", ""),
    item(ID_ME, "MESH", ICON_MESH_DATA, "Mesh", ""),
    item(ID_MB, "META", ICON_META_DATA, "Metaball", ""),
    item(ID_MC, "MOVIECLIP", ICON_TRACKER, "Movie Clip", ""),
    item(ID_NT, "NODETREE", ICON_NODETREE, "Node Tree", ""),
    item(ID_OB, "OBJECT", ICON_OBJECT_DATA, "Object", ""),
    item(ID_PC, "PAINTCURVE", ICON_CURVE_BEZCURVE, "Paint Curve", ""),
    item(ID_PAL, "PALETTE", ICON_COLOR, "Palette", ""),
    item(ID_PA, "PARTICLE", ICON_PARTICLE_DATA, "Particle", ""),
    item(ID_PT, "POINTCLOUD", ICON_POINTCLOUD_DATA, "Point Cloud", ""),
    item(ID_SCE, "SCENE", ICON_SCENE_DATA, "Scene", ""),
    item(ID_SCR, "SCREEN", ICON_WORKSPACE, "Screen", ""),
    item(ID_SO, "SOUND", ICON_SOUND, "Sound", ""),
    item(ID_SPK, "SPEAKER", ICON_SPEAKER, "Speaker", ""),
    item(ID_TXT, "TEXT", ICON_TEXT, "Text", ""),
    item(ID_TE, "TEXTURE", ICON_TEXTURE_DATA, "Texture", ""),
    item(ID_VO, "VOLUME", ICON_VOLUME_DATA, "Volume", ""),
    item(ID_WM, "WINDOWMANAGER", ICON_WINDOW, "Window Manager", ""),
    item(ID_WS, "WORKSPACE", ICON_WORKSPACE, "Workspace", ""),
    item(ID_WO, "WORLD", ICON_WORLD_DATA, "World", ""),
];

pub(crate) static rna_enum_override_library_property_operation_items: &[EnumPropertyItem] = &[
    item(LIBOVERRIDE_OP_NOOP, "NOOP", 0, "No-Op", "Does nothing, prevents adding actual overrides (NOT USED)"),
    item(LIBOVERRIDE_OP_REPLACE, "REPLACE", 0, "Replace", "Replace value of reference by overriding one"),
    item(LIBOVERRIDE_OP_ADD, "DIFF_ADD", 0, "Differential", "Stores and apply difference between reference and local value (NOT USED)"),
    item(LIBOVERRIDE_OP_SUBTRACT, "DIFF_SUB", 0, "Differential", "Stores and apply difference between reference and local value (NOT USED)"),
    item(LIBOVERRIDE_OP_MULTIPLY, "FACT_MULTIPLY", 0, "Factor", "Stores and apply multiplication factor between reference and local value (NOT USED)"),
    item(LIBOVERRIDE_OP_INSERT_AFTER, "INSERT_AFTER", 0, "Insert After", "Insert a new item into collection after the one referenced in subitem_reference_name/_id or _index"),
    item(LIBOVERRIDE_OP_INSERT_BEFORE, "INSERT_BEFORE", 0, "Insert Before", "Insert a new item into collection before the one referenced in subitem_reference_name/_id or _index (NOT USED)"),
    item(LIBOVERRIDE_OP_CUSTOM, "CUSTOM", 0, "Custom", "Custom operation, specific to a RNA property, and handled through dedicated callbacks (used in specific cases, e.g. to handle data not actually exposed in RNA)"),
];

pub static rna_enum_id_type_filter_items: &[IDFilterEnumPropertyItem] = &[
    IDFilterEnumPropertyItem { flag: FILTER_ID_AC as i64, identifier: "filter_action", icon: ICON_ACTION, name: "Actions", description: "Show Action data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_AR as i64, identifier: "filter_armature", icon: ICON_ARMATURE_DATA, name: "Armatures", description: "Show Armature data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_BR as i64, identifier: "filter_brush", icon: ICON_BRUSH_DATA, name: "Brushes", description: "Show Brushes data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_CA as i64, identifier: "filter_camera", icon: ICON_CAMERA_DATA, name: "Cameras", description: "Show Camera data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_CF as i64, identifier: "filter_cachefile", icon: ICON_FILE, name: "Cache Files", description: "Show Cache File data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_CU_LEGACY as i64, identifier: "filter_curve", icon: ICON_CURVE_DATA, name: "Curves", description: "Show Curve data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_GD_LEGACY as i64, identifier: "filter_annotations", icon: ICON_OUTLINER_DATA_GREASEPENCIL, name: "Annotations", description: "Show Annotation data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_GP, identifier: "filter_grease_pencil", icon: ICON_GREASEPENCIL, name: "Grease Pencil", description: "Show Grease Pencil data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_GR as i64, identifier: "filter_group", icon: ICON_GROUP, name: "Collections", description: "Show Collection data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_CV, identifier: "filter_curves", icon: ICON_CURVES_DATA, name: "Hair Curves", description: "Show/hide Curves data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_IM as i64, identifier: "filter_image", icon: ICON_IMAGE_DATA, name: "Images", description: "Show Image data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_LA as i64, identifier: "filter_light", icon: ICON_LIGHT_DATA, name: "Lights", description: "Show Light data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_LP, identifier: "filter_light_probe", icon: ICON_OUTLINER_DATA_LIGHTPROBE, name: "Light Probes", description: "Show Light Probe data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_LS as i64, identifier: "filter_linestyle", icon: ICON_LINE_DATA, name: "Freestyle Linestyles", description: "Show Freestyle's Line Style data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_LT as i64, identifier: "filter_lattice", icon: ICON_LATTICE_DATA, name: "Lattices", description: "Show Lattice data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_MA as i64, identifier: "filter_material", icon: ICON_MATERIAL_DATA, name: "Materials", description: "Show Material data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_MB as i64, identifier: "filter_metaball", icon: ICON_META_DATA, name: "Metaballs", description: "Show Metaball data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_MC as i64, identifier: "filter_movie_clip", icon: ICON_TRACKER, name: "Movie Clips", description: "Show Movie Clip data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_ME as i64, identifier: "filter_mesh", icon: ICON_MESH_DATA, name: "Meshes", description: "Show Mesh data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_MSK as i64, identifier: "filter_mask", icon: ICON_MOD_MASK, name: "Masks", description: "Show Mask data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_NT as i64, identifier: "filter_node_tree", icon: ICON_NODETREE, name: "Node Trees", description: "Show Node Tree data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_OB as i64, identifier: "filter_object", icon: ICON_OBJECT_DATA, name: "Objects", description: "Show Object data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_PA as i64, identifier: "filter_particle_settings", icon: ICON_PARTICLE_DATA, name: "Particles Settings", description: "Show Particle Settings data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_PAL as i64, identifier: "filter_palette", icon: ICON_COLOR, name: "Palettes", description: "Show Palette data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_PC as i64, identifier: "filter_paint_curve", icon: ICON_CURVE_BEZCURVE, name: "Paint Curves", description: "Show Paint Curve data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_PT, identifier: "filter_pointcloud", icon: ICON_POINTCLOUD_DATA, name: "Point Clouds", description: "Show/hide Point Cloud data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_SCE as i64, identifier: "filter_scene", icon: ICON_SCENE_DATA, name: "Scenes", description: "Show Scene data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_SPK as i64, identifier: "filter_speaker", icon: ICON_SPEAKER, name: "Speakers", description: "Show Speaker data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_SO as i64, identifier: "filter_sound", icon: ICON_SOUND, name: "Sounds", description: "Show Sound data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_TE as i64, identifier: "filter_texture", icon: ICON_TEXTURE_DATA, name: "Textures", description: "Show Texture data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_TXT as i64, identifier: "filter_text", icon: ICON_TEXT, name: "Texts", description: "Show Text data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_VF as i64, identifier: "filter_font", icon: ICON_FONT_DATA, name: "Fonts", description: "Show Font data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_VO, identifier: "filter_volume", icon: ICON_VOLUME_DATA, name: "Volumes", description: "Show/hide Volume data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_WO as i64, identifier: "filter_world", icon: ICON_WORLD_DATA, name: "Worlds", description: "Show World data-blocks" },
    IDFilterEnumPropertyItem { flag: FILTER_ID_WS as i64, identifier: "filter_work_space", icon: ICON_WORKSPACE, name: "Workspaces", description: "Show workspace data-blocks" },
];

fn rna_def_ID_properties(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("PropertyGroupItem", None);
    brna.def_struct_sdna(srna, "IDProperty");
    brna.def_struct_ui_text(srna, "ID Property", "Property that stores arbitrary, user defined properties");
    prop = brna.def_property(srna, "string", PROP_STRING, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    prop = brna.def_property(srna, "int", PROP_INT, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    prop = brna.def_property(srna, "int_array", PROP_INT, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_array(prop, 1);
    prop = brna.def_property(srna, "float", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    prop = brna.def_property(srna, "float_array", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_array(prop, 1);
    prop = brna.def_property(srna, "double", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    prop = brna.def_property(srna, "double_array", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_array(prop, 1);
    prop = brna.def_property(srna, "bool", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    prop = brna.def_property(srna, "bool_array", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_array(prop, 1);
    prop = brna.def_property(srna, "enum", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    prop = brna.def_property(srna, "group", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "PropertyGroup");
    prop = brna.def_property(srna, "collection", PROP_COLLECTION, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_struct_type(prop, "PropertyGroup");
    prop = brna.def_property(srna, "idp_array", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "PropertyGroup");
    brna.def_property_collection_funcs(prop, Some("rna_IDPArray_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), Some("rna_IDPArray_length"), None, None, None);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    prop = brna.def_property(srna, "id", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY | PROP_EDITABLE);
    brna.def_property_struct_type(prop, "ID");
    srna = brna.def_struct("PropertyGroup", None);
    brna.def_struct_sdna(srna, "IDPropertyGroup");
    brna.def_struct_ui_text(srna, "ID Property Group", "Group of ID properties");
    brna.def_struct_idprops_func(srna, Some("rna_PropertyGroup_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_PropertyGroup_idprops"));
    brna.def_struct_register_funcs(srna, Some("rna_PropertyGroup_register"), Some("rna_PropertyGroup_unregister"), None);
    brna.def_struct_refine_func(srna, Some("rna_PropertyGroup_refine"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Name", "Unique name used in the code and scripting, can be re-defined in Python sub-classes if needed");
    brna.def_struct_name_property(srna, prop);
}

fn rna_def_ID_materials(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("IDMaterials", None);
    brna.def_struct_sdna(srna, "ID");
    brna.def_struct_ui_text(srna, "ID Materials", "Collection of materials");
    func = brna.def_function(srna, "append", Some("rna_IDMaterials_append_id"));
    brna.def_function_flag(func, FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Add a new material to the data-block");
    parm = brna.def_pointer(func, "material", "Material", "", "Material to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "pop", Some("rna_IDMaterials_pop_id"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Remove a material from the data-block");
    parm = brna.def_int(func, "index", -1, -MAXMAT, MAXMAT, "", "Index of material to remove", 0, MAXMAT);
    parm = brna.def_pointer(func, "material", "Material", "", "Material to remove");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "clear", Some("rna_IDMaterials_clear_id"));
    brna.def_function_flag(func, FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Remove all materials from the data-block");
}

fn rna_def_image_preview(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    srna = brna.def_struct("ImagePreview", None);
    brna.def_struct_sdna(srna, "PreviewImage");
    brna.def_struct_ui_text(srna, "Image Preview", "Preview image and icon");
    prop = brna.def_property(srna, "is_image_custom", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag[ICON_SIZE_PREVIEW]"), PRV_USER_EDITED as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_ImagePreview_is_image_custom_set"));
    brna.def_property_ui_text(prop, "Custom Image", "True if this preview image has been modified by py script, and is no more auto-generated by Blender");
    prop = brna.def_int_vector(srna, "image_size", 2, NO_INTS, 0, 0, "Image Size", "Width and height in pixels", 0, 0);
    brna.def_property_subtype(prop, PROP_PIXEL);
    brna.def_property_int_funcs(prop, Some("rna_ImagePreview_image_size_get"), Some("rna_ImagePreview_image_size_set"), None);
    prop = brna.def_property(srna, "image_pixels", PROP_INT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_multi_array(prop, 1, &[]);
    brna.def_property_ui_text(prop, "Image Pixels", "Image pixels, as bytes (always 32-bit RGBA)");
    brna.def_property_dynamic_array_funcs(prop, Some("rna_ImagePreview_image_pixels_get_length"));
    brna.def_property_int_funcs(prop, Some("rna_ImagePreview_image_pixels_get"), Some("rna_ImagePreview_image_pixels_set"), None);
    prop = brna.def_property(srna, "image_pixels_float", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_multi_array(prop, 1, &[]);
    brna.def_property_ui_text(prop, "Float Image Pixels", "Image pixels components, as floats (RGBA concatenated values)");
    brna.def_property_dynamic_array_funcs(prop, Some("rna_ImagePreview_image_pixels_float_get_length"));
    brna.def_property_float_funcs(prop, Some("rna_ImagePreview_image_pixels_float_get"), Some("rna_ImagePreview_image_pixels_float_set"), None);
    prop = brna.def_property(srna, "is_icon_custom", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag[ICON_SIZE_ICON]"), PRV_USER_EDITED as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_ImagePreview_is_icon_custom_set"));
    brna.def_property_ui_text(prop, "Custom Icon", "True if this preview icon has been modified by py script, and is no more auto-generated by Blender");
    prop = brna.def_int_vector(srna, "icon_size", 2, NO_INTS, 0, 0, "Icon Size", "Width and height in pixels", 0, 0);
    brna.def_property_subtype(prop, PROP_PIXEL);
    brna.def_property_int_funcs(prop, Some("rna_ImagePreview_icon_size_get"), Some("rna_ImagePreview_icon_size_set"), None);
    prop = brna.def_property(srna, "icon_pixels", PROP_INT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_multi_array(prop, 1, &[]);
    brna.def_property_ui_text(prop, "Icon Pixels", "Icon pixels, as bytes (always 32-bit RGBA)");
    brna.def_property_dynamic_array_funcs(prop, Some("rna_ImagePreview_icon_pixels_get_length"));
    brna.def_property_int_funcs(prop, Some("rna_ImagePreview_icon_pixels_get"), Some("rna_ImagePreview_icon_pixels_set"), None);
    prop = brna.def_property(srna, "icon_pixels_float", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_multi_array(prop, 1, &[]);
    brna.def_property_ui_text(prop, "Float Icon Pixels", "Icon pixels components, as floats (RGBA concatenated values)");
    brna.def_property_dynamic_array_funcs(prop, Some("rna_ImagePreview_icon_pixels_float_get_length"));
    brna.def_property_float_funcs(prop, Some("rna_ImagePreview_icon_pixels_float_get"), Some("rna_ImagePreview_icon_pixels_float_set"), None);
    prop = brna.def_int(srna, "icon_id", 0, INT_MIN, INT_MAX, "Icon ID", "Unique integer identifying this preview as an icon (zero means invalid)", INT_MIN, INT_MAX);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_ImagePreview_icon_id_get"), None, None);
    func = brna.def_function(srna, "reload", Some("rna_ImagePreview_icon_reload"));
    brna.def_function_ui_description(func, "Reload the preview from its source path");
}

fn rna_def_ID_override_library_property_operation(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static override_library_property_flag_items: &[EnumPropertyItem] = &[
        item(LIBOVERRIDE_OP_FLAG_MANDATORY, "MANDATORY", 0, "Mandatory", "For templates, prevents the user from removing predefined operation (NOT USED)"),
        item(LIBOVERRIDE_OP_FLAG_LOCKED, "LOCKED", 0, "Locked", "Prevents the user from modifying that override operation (NOT USED)"),
        item(LIBOVERRIDE_OP_FLAG_IDPOINTER_MATCH_REFERENCE, "IDPOINTER_MATCH_REFERENCE", 0, "Match Reference", "The ID pointer overridden by this operation is expected to match the reference hierarchy"),
        item(LIBOVERRIDE_OP_FLAG_IDPOINTER_ITEM_USE_ID, "IDPOINTER_ITEM_USE_ID", 0, "ID Item Use ID Pointer", "RNA collections of IDs only, the reference to the item also uses the ID pointer itself, not only its name"),
    ];
    srna = brna.def_struct("IDOverrideLibraryPropertyOperation", None);
    brna.def_struct_ui_text(srna, "ID Library Override Property Operation", "Description of an override operation over an overridden property");
    prop = brna.def_enum(srna, "operation", rna_enum_override_library_property_operation_items, LIBOVERRIDE_OP_REPLACE, "Operation", "What override operation is performed");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_enum_flag(srna, "flag", override_library_property_flag_items, 0, "Flags", "Status flags");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_string(srna, "subitem_reference_name", None, INT_MAX, "Subitem Reference Name", "Used to handle changes into collection");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_ID_override_library_property_operation_refname_get"), Some("rna_ID_override_library_property_operation_refname_length"), None);
    prop = brna.def_string(srna, "subitem_local_name", None, INT_MAX, "Subitem Local Name", "Used to handle changes into collection");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_ID_override_library_property_operation_locname_get"), Some("rna_ID_override_library_property_operation_locname_length"), None);
    prop = brna.def_pointer(srna, "subitem_reference_id", "ID", "Subitem Reference ID", "Collection of IDs only, used to disambiguate between potential IDs with same name from different libraries");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_pointer(srna, "subitem_local_id", "ID", "Subitem Local ID", "Collection of IDs only, used to disambiguate between potential IDs with same name from different libraries");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_int(srna, "subitem_reference_index", -1, -1, INT_MAX, "Subitem Reference Index", "Used to handle changes into collection", -1, INT_MAX);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_int(srna, "subitem_local_index", -1, -1, INT_MAX, "Subitem Local Index", "Used to handle changes into collection", -1, INT_MAX);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_string(srna, "label", None, 0, "UI Label", "UI label to display in dedicated view of the Outliner, in place of the actual UI widget to edit the value");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_ID_override_library_property_operation_label_get"), Some("rna_ID_override_library_property_operation_label_length"), None);
    prop = brna.def_string(srna, "tooltip", None, 0, "UI Tooltip", "UI tooltip to display in dedicated view of the Outliner, when the label itself cannot provide all required information");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_ID_override_library_property_operation_tooltip_get"), Some("rna_ID_override_library_property_operation_tooltip_length"), None);
}

fn rna_def_ID_override_library_property_operations(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "IDOverrideLibraryPropertyOperations");
    srna = brna.def_struct("IDOverrideLibraryPropertyOperations", None);
    brna.def_struct_sdna(srna, "IDOverrideLibraryProperty");
    brna.def_struct_ui_text(srna, "Override Operations", "Collection of override operations");
    func = brna.def_function(srna, "add", Some("rna_ID_override_library_property_operations_add"));
    brna.def_function_ui_description(func, "Add a new operation");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_enum(func, "operation", rna_enum_override_library_property_operation_items, LIBOVERRIDE_OP_REPLACE, "Operation", "What override operation is performed");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "use_id", false, "Use ID Pointer Subitem", "Whether the found or created liboverride operation should use ID pointers or not");
    parm = brna.def_string(func, "subitem_reference_name", None, INT_MAX, "Subitem Reference Name", "Used to handle insertions or ID replacements into collection");
    parm = brna.def_string(func, "subitem_local_name", None, INT_MAX, "Subitem Local Name", "Used to handle insertions or ID replacements into collection");
    parm = brna.def_pointer(func, "subitem_reference_id", "ID", "Subitem Reference ID", "Used to handle ID replacements into collection");
    parm = brna.def_pointer(func, "subitem_local_id", "ID", "Subitem Local ID", "Used to handle ID replacements into collection");
    parm = brna.def_int(func, "subitem_reference_index", -1, -1, INT_MAX, "Subitem Reference Index", "Used to handle insertions or ID replacements into collection", -1, INT_MAX);
    parm = brna.def_int(func, "subitem_local_index", -1, -1, INT_MAX, "Subitem Local Index", "Used to handle insertions or ID replacements into collection", -1, INT_MAX);
    parm = brna.def_pointer(func, "property", "IDOverrideLibraryPropertyOperation", "New Operation", "Created operation");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_ID_override_library_property_operations_remove"));
    brna.def_function_ui_description(func, "Remove and delete an operation");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "operation", "IDOverrideLibraryPropertyOperation", "Operation", "Override operation to be deleted");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_ID_override_library_property(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("IDOverrideLibraryProperty", None);
    brna.def_struct_ui_text(srna, "ID Library Override Property", "Description of an overridden property");
    prop = brna.def_string(srna, "rna_path", None, INT_MAX, "RNA Path", "RNA path leading to that property, from owning ID");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_collection(srna, "operations", "IDOverrideLibraryPropertyOperation", "Operations", "List of overriding operations for a property");
    brna.def_property_update(prop, NC_WM | ND_LIB_OVERRIDE_CHANGED, None);
    rna_def_ID_override_library_property_operations(brna, prop);
    rna_def_ID_override_library_property_operation(brna);
}

fn rna_def_ID_override_library_properties(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "IDOverrideLibraryProperties");
    srna = brna.def_struct("IDOverrideLibraryProperties", None);
    brna.def_struct_sdna(srna, "IDOverrideLibrary");
    brna.def_struct_ui_text(srna, "Override Properties", "Collection of override properties");
    func = brna.def_function(srna, "add", Some("rna_ID_override_library_properties_add"));
    brna.def_function_ui_description(func, "Add a property to the override library when it doesn't exist yet");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "property", "IDOverrideLibraryProperty", "New Property", "Newly created override property or existing one");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    parm = brna.def_string(func, "rna_path", None, 256, "RNA Path", "RNA-Path of the property to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "remove", Some("rna_ID_override_library_properties_remove"));
    brna.def_function_ui_description(func, "Remove and delete a property");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "property", "IDOverrideLibraryProperty", "Property", "Override property to be deleted");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_ID_override_library(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("IDOverrideLibrary", None);
    brna.def_struct_ui_text(srna, "ID Library Override", "Struct gathering all data needed by overridden linked IDs");
    prop = brna.def_pointer(srna, "reference", "ID", "Reference ID", "Linked ID used as reference by this override");
    brna.def_property_update(prop, NC_WM | ND_LIB_OVERRIDE_CHANGED, None);
    brna.def_pointer(srna, "hierarchy_root", "ID", "Hierarchy Root ID", "Library override ID used as root of the override hierarchy this ID is a member of");
    prop = brna.def_boolean(srna, "is_in_hierarchy", true, "Is In Hierarchy", "Whether this library override is defined as part of a library hierarchy, or as a single, isolated and autonomous override");
    brna.def_property_update(prop, NC_WM | ND_LIB_OVERRIDE_CHANGED, None);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), LIBOVERRIDE_FLAG_NO_HIERARCHY as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_boolean(srna, "is_system_override", false, "Is System Override", "Whether this library override exists only for the override hierarchy, or if it is actually editable by the user");
    brna.def_property_update(prop, NC_WM | ND_LIB_OVERRIDE_CHANGED, None);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIBOVERRIDE_FLAG_SYSTEM_DEFINED as i64);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_collection(srna, "properties", "IDOverrideLibraryProperty", "Properties", "List of overridden properties");
    brna.def_property_update(prop, NC_WM | ND_LIB_OVERRIDE_CHANGED, None);
    rna_def_ID_override_library_properties(brna, prop);
    func = brna.def_function(srna, "operations_update", Some("rna_ID_override_library_operations_update"));
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Update the library override operations based on the differences between this override ID and its reference");
    func = brna.def_function(srna, "reset", Some("rna_ID_override_library_reset"));
    brna.def_function_ui_description(func, "Reset this override to match again its linked reference ID");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    brna.def_boolean(func, "do_hierarchy", true, "", "Also reset all the dependencies of this override to match their reference linked IDs");
    brna.def_boolean(func, "set_system_override", false, "", "Reset all user-editable overrides as (non-editable) system overrides");
    func = brna.def_function(srna, "destroy", Some("rna_ID_override_library_destroy"));
    brna.def_function_ui_description(func, "Delete this override ID and remap its usages to its linked reference ID instead");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    brna.def_boolean(func, "do_hierarchy", true, "", "Also delete all the dependencies of this override and remap their usages to their reference linked IDs");
    func = brna.def_function(srna, "resync", Some("rna_ID_override_library_resync"));
    brna.def_function_ui_description(func, "Resync the data-block and its sub-hierarchy, or the whole hierarchy if requested");
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_boolean(func, "success", false, "Success", "Whether the resync process was successful or not");
    brna.def_function_return(func, parm);
    parm = brna.def_pointer(func, "scene", "Scene", "", "The scene to operate in (for contextual things like keeping active object active, ensuring all overridden objects remain instantiated, etc.)");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "view_layer", "ViewLayer", "", "The view layer to operate in (same usage as the ``scene`` data, in case it is not provided the scene's collection will be used instead)");
    parm = brna.def_pointer(func, "residual_storage", "Collection", "", "Collection where to store objects that are instantiated in any other collection anymore (garbage collection, will be created if needed and none is provided)");
    brna.def_boolean(func, "do_hierarchy_enforce", false, "", "Enforce restoring the dependency hierarchy between data-blocks to match the one from the reference linked hierarchy (WARNING: if some ID pointers have been purposely overridden, these will be reset to their default value)");
    brna.def_boolean(func, "do_whole_hierarchy", false, "", "Resync the whole hierarchy this data-block belongs to, not only its own sub-hierarchy");
    rna_def_ID_override_library_property(brna);
}

fn rna_def_ID(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    let mut parm: PropId;
    static update_flag_items: &[EnumPropertyItem] = &[
        item(ID_RECALC_TRANSFORM, "OBJECT", 0, "Object", ""),
        item(ID_RECALC_GEOMETRY, "DATA", 0, "Data", ""),
        item(ID_RECALC_ANIMATION, "TIME", 0, "Time", ""),
    ];
    static rename_mode_items: &[EnumPropertyItem] = &[
        item(IDNewNameMode::RenameExistingNever, "NEVER", 0, "Never Rename", "Never rename an existing ID whose name would conflict, the currently renamed ID will get a numeric suffix appended to its new name"),
        item(IDNewNameMode::RenameExistingAlways, "ALWAYS", 0, "Always Rename", "Always rename an existing ID whose name would conflict, ensuring that the currently renamed ID will get requested name"),
        item(IDNewNameMode::RenameExistingSameRoot, "SAME_ROOT", 0, "Rename If Same Root", "Only rename an existing ID whose name would conflict if its name root (everything besides the numerical suffix) is the same as the existing name of the currently renamed ID"),
    ];
    static rename_result_items: &[EnumPropertyItem] = &[
        item(IDNewNameResult::Action::UNCHANGED, "UNCHANGED", 0, "Unchanged", "The ID was not renamed, e.g. because it is already named as requested"),
        item(IDNewNameResult::Action::UNCHANGED_COLLISION, "UNCHANGED_COLLISION", 0, "Unchanged Due to Collision", "The ID was not renamed, because requested name would have collided with another existing ID's name, and the automatically adjusted name was the same as the current ID's name"),
        item(IDNewNameResult::Action::RENAMED_NO_COLLISION, "RENAMED_NO_COLLISION", 0, "Renamed Without Collision", "The ID was renamed as requested, without creating any name collision"),
        item(IDNewNameResult::Action::RENAMED_COLLISION_ADJUSTED, "RENAMED_COLLISION_ADJUSTED", 0, "Renamed With Collision", "The ID was renamed with adjustment of the requested name, to avoid a name collision"),
        item(IDNewNameResult::Action::RENAMED_COLLISION_FORCED, "RENAMED_COLLISION_FORCED", 0, "Renamed Enforced With Collision", "The ID was renamed as requested, also renaming another ID to avoid a name collision"),
    ];
    srna = brna.def_struct("ID", None);
    brna.def_struct_ui_text(srna, "ID", "Base type for data-blocks, defining a unique name, linking from other libraries and garbage collection");
    brna.def_struct_flag(srna, STRUCT_ID | STRUCT_ID_REFCOUNT);
    brna.def_struct_refine_func(srna, Some("rna_ID_refine"));
    brna.def_struct_idprops_func(srna, Some("rna_ID_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_ID_system_idprops"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Unique data-block ID name (within a same type and library)");
    brna.def_property_string_funcs(prop, Some("rna_ID_name_get"), Some("rna_ID_name_length"), Some("rna_ID_name_set"));
    brna.def_property_string_maxlength(prop, MAX_ID_NAME - 2);
    brna.def_property_editable_func(prop, Some("rna_ID_name_editable"));
    brna.def_property_update(prop, NC_ID | NA_RENAME, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "name_full", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Full Name", "Unique data-block ID name, including library one if any");
    brna.def_property_string_funcs(prop, Some("rna_ID_name_full_get"), Some("rna_ID_name_full_length"), None);
    brna.def_property_string_maxlength(prop, MAX_ID_FULL_NAME);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "id_type", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(prop, "Type", "Type identifier of this data-block");
    brna.def_property_translation_context(prop, Some("ID"));
    brna.def_property_enum_items(prop, rna_enum_id_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_ID_type_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_IGNORE);
    prop = brna.def_property(srna, "session_uid", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Session UID", "A session-wide unique identifier for the data block that remains the same across renames and internal reallocations, unchanged when reloading the file");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "deep_hash", PROP_STRING, PROP_BYTESTRING);
    brna.def_property_string_sdna(prop, None, Some("deep_hash.data"));
    brna.def_property_ui_text(prop, "Linked Packed Deep Hash", "Hash representing a unique version of a packed linked data and all of its dependencies");
    brna.def_property_string_maxlength(prop, 16 + 1);
    brna.def_property_string_funcs(prop, Some("rna_ID_deephash_get"), Some("rna_ID_deephash_len"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_evaluated", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_ui_text(prop, "Is Evaluated", "Whether this ID is runtime-only, evaluated data-block, or actual data from .blend file");
    brna.def_property_boolean_funcs(prop, Some("rna_ID_is_evaluated_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "original", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ID");
    brna.def_property_ui_text(prop, "Original ID", "Actual data-block from .blend file (Main database) that generated that evaluated one");
    brna.def_property_pointer_funcs(prop, Some("rna_ID_original_get"), None, None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE | PROP_PTR_NO_OWNERSHIP);
    brna.def_property_flag(prop, PROP_HIDDEN);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    prop = brna.def_property(srna, "users", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("us"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Users", "Number of times this data-block is referenced");
    prop = brna.def_property(srna, "use_fake_user", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ID_FLAG_FAKEUSER as i64);
    brna.def_property_ui_text(prop, "Fake User", "Save this data-block even if it has no users");
    brna.def_property_ui_icon(prop, ICON_FAKE_USER_OFF, 1);
    brna.def_property_boolean_funcs(prop, None, Some("rna_ID_fake_user_set"));
    prop = brna.def_property(srna, "use_extra_user", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("tag"), ID_TAG_EXTRAUSER as i64);
    brna.def_property_ui_text(prop, "Extra User", "Indicates whether an extra user is set or not (mainly for internal/debug usages)");
    brna.def_property_boolean_funcs(prop, None, Some("rna_ID_extra_user_set"));
    prop = brna.def_property(srna, "is_embedded_data", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), ID_FLAG_EMBEDDED_DATA as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Embedded Data", "This data-block is not an independent one, but is actually a sub-data of another ID (typical example: root node trees or master collections)");
    prop = brna.def_property(srna, "is_linked_packed", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), -32768);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Linked Packed", "This data-block is linked and packed into the .blend file");
    prop = brna.def_property(srna, "is_missing", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("tag"), ID_TAG_MISSING as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Missing Data", "This data-block is a place-holder for missing linked data (i.e. it is [an override of] a linked data that could not be found anymore)");
    prop = brna.def_property(srna, "is_runtime_data", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("tag"), ID_TAG_RUNTIME as i64);
    brna.def_property_editable_func(prop, Some("rna_ID_is_runtime_editable"));
    brna.def_property_boolean_funcs(prop, Some("rna_ID_is_runtime_get"), None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Runtime Data", "This data-block is runtime data, i.e. it won't be saved in .blend file. Note that e.g. evaluated IDs are always runtime, so this value is only editable for data-blocks in Main data-base.");
    prop = brna.def_property(srna, "is_editable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_ID_is_editable_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Editable", "This data-block is editable in the user interface. Linked data-blocks are not editable, except if they were loaded as editable assets.");
    prop = brna.def_property(srna, "tag", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("tag"), -2147483648);
    brna.def_property_flag(prop, PROP_LIB_EXCEPTION);
    brna.def_property_ui_text(prop, "Tag", "Tools can use this to tag data for their own purposes (initial state is undefined)");
    prop = brna.def_property(srna, "is_library_indirect", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("tag"), ID_TAG_INDIRECT as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Indirect", "Is this ID block linked indirectly");
    prop = brna.def_property(srna, "library", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("lib"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Library", "Library file the data-block is linked from");
    prop = brna.def_pointer(srna, "library_weak_reference", "LibraryWeakReference", "Library Weak Reference", "Weak reference to the data-block in a library .blend file this originated from. For re-use of already appended data and linked editable assets");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    prop = brna.def_property(srna, "asset_data", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, None, Some("rna_ID_asset_data_set"), None, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Asset Data", "Additional data for an asset data-block");
    prop = brna.def_pointer(srna, "override_library", "IDOverrideLibrary", "Library Override", "Library override data");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON | PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    prop = brna.def_pointer(srna, "preview", "ImagePreview", "Preview", "Preview image and icon of this data-block (always None if not supported for this type of data)");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_pointer_funcs(prop, Some("rna_IDPreview_get"), None, None, None);
    func = brna.def_function(srna, "rename", Some("rna_ID_rename"));
    brna.def_function_ui_description(func, "More refined handling in case the new name collides with another ID's name");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_string(func, "name", None, MAX_NAME, "", "New name to rename the ID to, if empty will re-use the current ID name");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "mode", rename_mode_items, IDNewNameMode::RenameExistingNever, "", "How to handle name collision, in case the requested new name is already used by another ID of the same type");
    parm = brna.def_enum(func, "id_rename_result", rename_result_items, IDNewNameResult::Action::UNCHANGED, "", "How did the renaming of the data-block went on");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "evaluated_get", Some("rna_ID_evaluated_get"));
    brna.def_function_ui_description(func, "Get corresponding evaluated ID from the given dependency graph. Note that this does not ensure the dependency graph is fully evaluated, it just returns the result of the last evaluation.");
    parm = brna.def_pointer(func, "depsgraph", "Depsgraph", "", "Dependency graph to perform lookup in");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "id", "ID", "", "New copy of the ID");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "copy", Some("rna_ID_copy"));
    brna.def_function_ui_description(func, "Create a copy of this data-block (not supported for all data-blocks). The result is added to the Blend-File Data (Main database), with all references to other data-blocks ensured to be from within the same Blend-File Data.");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "id", "ID", "", "New copy of the ID");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "asset_mark", Some("rna_ID_asset_mark"));
    brna.def_function_ui_description(func, "Enable easier reuse of the data-block through the Asset Browser, with the help of customizable metadata (like previews, descriptions and tags)");
    func = brna.def_function(srna, "asset_clear", Some("rna_ID_asset_clear"));
    brna.def_function_ui_description(func, "Delete all asset metadata and turn the asset data-block back into a normal data-block");
    func = brna.def_function(srna, "asset_generate_preview", Some("rna_ID_asset_generate_preview"));
    brna.def_function_ui_description(func, "Generate preview image (might be scheduled in a background thread)");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "override_create", Some("rna_ID_override_create"));
    brna.def_function_ui_description(func, "Create an overridden local copy of this linked data-block (not supported for all data-blocks)");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "id", "ID", "", "New overridden local copy of the ID");
    brna.def_function_return(func, parm);
    brna.def_boolean(func, "remap_local_usages", false, "", "Whether local usages of the linked ID should be remapped to the new library override of it");
    func = brna.def_function(srna, "override_hierarchy_create", Some("rna_ID_override_hierarchy_create"));
    brna.def_function_ui_description(func, "Create an overridden local copy of this linked data-block, and most of its dependencies when it is a Collection or and Object");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "id", "ID", "", "New overridden local copy of the root ID");
    brna.def_function_return(func, parm);
    parm = brna.def_pointer(func, "scene", "Scene", "", "In which scene the new overrides should be instantiated");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "view_layer", "ViewLayer", "", "In which view layer the new overrides should be instantiated");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_pointer(func, "reference", "ID", "", "Another ID (usually an Object or Collection) used as a hint to decide where to instantiate the new overrides");
    brna.def_boolean(func, "do_fully_editable", false, "", "Make all library overrides generated by this call fully editable by the user (none will be 'system overrides')");
    func = brna.def_function(srna, "user_clear", Some("rna_ID_user_clear"));
    brna.def_function_ui_description(func, "Clear the user count of a data-block so its not saved, on reload the data will be removed");
    func = brna.def_function(srna, "user_remap", Some("rna_ID_user_remap"));
    brna.def_function_ui_description(func, "Replace all usage in the .blend file of this ID by new given one");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_pointer(func, "new_id", "ID", "", "New ID to use");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "make_local", Some("rna_ID_make_local"));
    brna.def_function_ui_description(func, "Make this data-block local, return local one (may be a copy of the original, in case it is also indirectly used)");
    brna.def_function_flag(func, FUNC_USE_MAIN);
    parm = brna.def_boolean(func, "clear_proxy", true, "", "Deprecated, has no effect");
    parm = brna.def_boolean(func, "clear_liboverride", false, "", "Remove potential library override data from the newly made local data");
    brna.def_boolean(func, "clear_asset_data", true, "", "Remove potential asset metadata so the newly local data-block is not treated as asset data-block and won't show up in asset libraries");
    parm = brna.def_pointer(func, "id", "ID", "", "This ID, or the new ID if it was copied");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "user_of_id", Some("BKE_library_ID_use_ID"));
    brna.def_function_ui_description(func, "Count the number of times that ID uses/references given one");
    parm = brna.def_pointer(func, "id", "ID", "", "ID to count usages");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "count", 0, 0, INT_MAX, "", "Number of usages/references of given id by current data-block", 0, INT_MAX);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "animation_data_create", Some("rna_ID_animation_data_create"));
    brna.def_function_flag(func, FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Create animation data to this ID, note that not all ID types support this");
    parm = brna.def_pointer(func, "anim_data", "AnimData", "", "New animation data or None");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "animation_data_clear", Some("rna_ID_animation_data_free"));
    brna.def_function_flag(func, FUNC_USE_MAIN);
    brna.def_function_ui_description(func, "Clear animation on this ID");
    func = brna.def_function(srna, "update_tag", Some("rna_ID_update_tag"));
    brna.def_function_flag(func, FUNC_USE_MAIN | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Tag the ID to update its display data, e.g. when calling :class:`bpy.types.ViewLayer.update`");
    brna.def_enum_flag(func, "refresh", update_flag_items, 0, "", "Type of updates to perform");
    func = brna.def_function(srna, "preview_ensure", Some("BKE_previewimg_id_ensure"));
    brna.def_function_ui_description(func, "Ensure that this ID has preview data (if ID type supports it)");
    parm = brna.def_pointer(func, "preview_image", "ImagePreview", "", "The existing or created preview");
    brna.def_function_return(func, parm);
    brna.def_struct_register_funcs(srna, None, None, Some("rna_ID_instance"));
}

fn rna_def_library(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut prop: PropId;
    srna = brna.def_struct("Library", Some("ID"));
    brna.def_struct_ui_text(srna, "Library", "External .blend file from which data is linked");
    brna.def_struct_ui_icon(srna, ICON_LIBRARY_DATA_DIRECT);
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("filepath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "File Path", "Path to the library .blend file. WARNING: Typically, this value should be considered read-only, changing this path without proper processing afterwards can leave Blender data in an invalid state");
    brna.def_property_string_funcs(prop, None, None, Some("rna_Library_filepath_set"));
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, Some("rna_Library_parent_get"), None, None, None);
    brna.def_property_struct_type(prop, "Library");
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Parent", "");
    prop = brna.def_property(srna, "packed_file", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("packedfile"));
    brna.def_property_ui_text(prop, "Packed File", "");
    prop = brna.def_int_vector(srna, "version", 3, NO_INTS, 0, INT_MAX, "Version", "Version of Blender the library .blend was saved with", 0, INT_MAX);
    brna.def_property_int_funcs(prop, Some("rna_Library_version_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_THICK_WRAP);
    prop = brna.def_property(srna, "needs_liboverride_resync", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("runtime->tag"), LIBRARY_TAG_RESYNC_REQUIRED as i64);
    brna.def_property_ui_text(prop, "Library Overrides Need resync", "True if this library contains library overrides that are linked in current blend-file, and that had to be recursively resynced on load (it is recommended to open and re-save that library blend-file then)");
    prop = brna.def_property(srna, "is_editable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("runtime->tag"), LIBRARY_ASSET_EDITABLE as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Editable", "Data-blocks in this library are editable despite being linked. Used by brush assets and their dependencies.");
    prop = brna.def_property(srna, "is_archive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LIBRARY_FLAG_IS_ARCHIVE as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Archive", "This library is an 'archive' storage for packed linked IDs originally linked from its 'archive parent' library.");
    prop = brna.def_property(srna, "archive_parent_library", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("archive_parent_library"));
    brna.def_property_struct_type(prop, "Library");
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Parent Archive Library", "Source library from which this archive of packed IDs was generated");
    prop = brna.def_property(srna, "archive_libraries", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Library");
    brna.def_property_collection_funcs(prop, Some("rna_Library_archive_libraries_begin"), Some("rna_Library_archive_libraries_next"), None, Some("rna_Library_archive_libraries_get"), Some("rna_Library_archive_libraries_length"), Some("rna_Library_archive_libraries_lookupint"), None, None);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Archive Libraries", "Archive libraries of packed IDs, generated (and owned) by this source library");
    func = brna.def_function(srna, "reload", Some("rna_Library_reload"));
    brna.def_function_flag(func, FUNC_USE_REPORTS | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Reload this library and all its linked data-blocks");
}

fn rna_def_library_weak_reference(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LibraryWeakReference", None);
    brna.def_struct_ui_text(srna, "LibraryWeakReference", "Read-only external reference to a linked data-block and its library file");
    prop = brna.def_property(srna, "filepath", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("library_filepath"));
    brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    brna.def_property_ui_text(prop, "File Path", "Path to the library .blend file");
    prop = brna.def_property(srna, "id_name", PROP_STRING, PROP_FILEPATH);
    brna.def_property_string_sdna(prop, None, Some("library_id_name"));
    brna.def_property_ui_text(prop, "ID name", "Full ID name in the library .blend file (including the two leading 'id type' chars)");
}

fn rna_def_idproperty_wrap_ptr(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("IDPropertyWrapPtr", None);
    brna.def_struct_idprops_func(srna, Some("rna_IDPropertyWrapPtr_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_IDPropertyWrapPtr_idprops"));
    brna.def_struct_flag(srna, STRUCT_NO_DATABLOCK_IDPROPERTIES);
}

pub fn def_ID(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("UnknownType", None);
    brna.def_struct_ui_text(srna, "Unknown Type", "Stub RNA type used for pointers to unknown or internal data");
    srna = brna.def_struct("AnyType", None);
    brna.def_struct_ui_text(srna, "Any Type", "RNA type used for pointers to any possible data");
    rna_def_ID(brna);
    rna_def_ID_override_library(brna);
    rna_def_image_preview(brna);
    rna_def_ID_properties(brna);
    rna_def_ID_materials(brna);
    rna_def_library(brna);
    rna_def_library_weak_reference(brna);
    rna_def_idproperty_wrap_ptr(brna);
}
