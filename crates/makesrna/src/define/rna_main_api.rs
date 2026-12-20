// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_main_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_main(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "pack_linked_ids_hierarchy", Some("rna_Main_pack_linked_ids_hierarchy"));
    brna.def_function_ui_description(func, "Pack the given linked ID and its dependencies into current blendfile");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "root_id", "ID", "", "Root linked ID to pack");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "packed_id", "ID", "", "The packed ID matching the given root ID");
    brna.def_function_return(func, parm);
}

pub fn def_main_cameras(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataCameras");
    srna = brna.def_struct("BlendDataCameras", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Cameras", "Collection of cameras");
    func = brna.def_function(srna, "new", Some("rna_Main_cameras_new"));
    brna.def_function_ui_description(func, "Add a new camera to the main database");
    parm = brna.def_string(func, "name", Some("Camera"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "camera", "Camera", "", "New camera data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a camera from the current blendfile");
    parm = brna.def_pointer(func, "camera", "Camera", "", "Camera to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this camera before deleting it (WARNING: will also delete objects instancing that camera data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this camera");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this camera");
    func = brna.def_function(srna, "tag", Some("rna_Main_cameras_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_scenes(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataScenes");
    srna = brna.def_struct("BlendDataScenes", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Scenes", "Collection of scenes");
    func = brna.def_function(srna, "new", Some("rna_Main_scenes_new"));
    brna.def_function_ui_description(func, "Add a new scene to the main database");
    parm = brna.def_string(func, "name", Some("Scene"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "scene", "Scene", "", "New scene data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_scenes_remove"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a scene from the current blendfile");
    parm = brna.def_pointer(func, "scene", "Scene", "", "Scene to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this scene before deleting it");
    func = brna.def_function(srna, "tag", Some("rna_Main_scenes_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_objects(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataObjects");
    srna = brna.def_struct("BlendDataObjects", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Objects", "Collection of objects");
    func = brna.def_function(srna, "new", Some("rna_Main_objects_new"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new object to the main database");
    parm = brna.def_string(func, "name", Some("Object"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "object_data", "ID", "", "Object data or None for an empty object");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "object", "Object", "", "New object data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_ui_description(func, "Remove an object from the current blendfile");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "object", "Object", "", "Object to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this object before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this object");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this object");
    func = brna.def_function(srna, "tag", Some("rna_Main_objects_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_materials(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataMaterials");
    srna = brna.def_struct("BlendDataMaterials", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Materials", "Collection of materials");
    func = brna.def_function(srna, "new", Some("rna_Main_materials_new"));
    brna.def_function_ui_description(func, "Add a new material to the main database");
    parm = brna.def_string(func, "name", Some("Material"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "material", "Material", "", "New material data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "create_gpencil_data", Some("rna_Main_materials_gpencil_data"));
    brna.def_function_ui_description(func, "Add Grease Pencil material settings");
    parm = brna.def_pointer(func, "material", "Material", "", "Material");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "remove_gpencil_data", Some("rna_Main_materials_gpencil_remove"));
    brna.def_function_ui_description(func, "Remove Grease Pencil material settings");
    parm = brna.def_pointer(func, "material", "Material", "", "Material");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a material from the current blendfile");
    parm = brna.def_pointer(func, "material", "Material", "", "Material to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this material before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this material");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this material");
    func = brna.def_function(srna, "tag", Some("rna_Main_materials_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_node_groups(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataNodeTrees");
    srna = brna.def_struct("BlendDataNodeTrees", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Node Trees", "Collection of node trees");
    func = brna.def_function(srna, "new", Some("rna_Main_nodetree_new"));
    brna.def_function_ui_description(func, "Add a new node tree to the main database");
    parm = brna.def_string(func, "name", Some("NodeGroup"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_dummy_DEFAULT_items, 0, "Type", "The type of node_group to add");
    brna.def_property_enum_funcs(parm, None, None, Some("rna_Main_nodetree_type_itemf"));
    brna.def_parameter_flags(parm, PROP_ENUM_NO_CONTEXT, PARM_REQUIRED);
    parm = brna.def_pointer(func, "tree", "NodeTree", "", "New node tree data-block");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a node tree from the current blendfile");
    parm = brna.def_pointer(func, "tree", "NodeTree", "", "Node tree to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this node tree before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this node tree");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this node tree");
    func = brna.def_function(srna, "tag", Some("rna_Main_node_groups_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_meshes(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataMeshes");
    srna = brna.def_struct("BlendDataMeshes", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Meshes", "Collection of meshes");
    func = brna.def_function(srna, "new", Some("rna_Main_meshes_new"));
    brna.def_function_ui_description(func, "Add a new mesh to the main database");
    parm = brna.def_string(func, "name", Some("Mesh"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "mesh", "Mesh", "", "New mesh data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_from_object", Some("rna_Main_meshes_new_from_object"));
    brna.def_function_ui_description(func, "Add a new mesh created from given object (undeformed geometry if object is original, and final evaluated geometry, with all modifiers etc., if object is evaluated)");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "object", "Object", "", "Object to create mesh from");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_boolean(func, "preserve_all_data_layers", false, "", "Preserve all data layers in the mesh, like UV maps and vertex groups. By default Blender only computes the subset of data layers needed for viewport display and rendering, for better performance.");
    brna.def_pointer(func, "depsgraph", "Depsgraph", "Dependency Graph", "Evaluated dependency graph which is required when preserve_all_data_layers is true");
    parm = brna.def_pointer(func, "mesh", "Mesh", "", "Mesh created from object, remove it if it is only used for export");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a mesh from the current blendfile");
    parm = brna.def_pointer(func, "mesh", "Mesh", "", "Mesh to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this mesh before deleting it (WARNING: will also delete objects instancing that mesh data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this mesh data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this mesh data");
    func = brna.def_function(srna, "tag", Some("rna_Main_meshes_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_lights(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataLights");
    srna = brna.def_struct("BlendDataLights", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Lights", "Collection of lights");
    func = brna.def_function(srna, "new", Some("rna_Main_lights_new"));
    brna.def_function_ui_description(func, "Add a new light to the main database");
    parm = brna.def_string(func, "name", Some("Light"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_light_type_items, 0, "Type", "The type of light to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "light", "Light", "", "New light data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a light from the current blendfile");
    parm = brna.def_pointer(func, "light", "Light", "", "Light to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this light before deleting it (WARNING: will also delete objects instancing that light data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this light data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this light data");
    func = brna.def_function(srna, "tag", Some("rna_Main_lights_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_libraries(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataLibraries");
    srna = brna.def_struct("BlendDataLibraries", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Libraries", "Collection of libraries");
    func = brna.def_function(srna, "tag", Some("rna_Main_libraries_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a library from the current blendfile");
    parm = brna.def_pointer(func, "library", "Library", "", "Library to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this library before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this library");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this library");
}

pub fn def_main_screens(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataScreens");
    srna = brna.def_struct("BlendDataScreens", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Screens", "Collection of screens");
    func = brna.def_function(srna, "tag", Some("rna_Main_screens_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_window_managers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataWindowManagers");
    srna = brna.def_struct("BlendDataWindowManagers", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Window Managers", "Collection of window managers");
    func = brna.def_function(srna, "tag", Some("rna_Main_window_managers_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_images(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataImages");
    srna = brna.def_struct("BlendDataImages", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Images", "Collection of images");
    func = brna.def_function(srna, "new", Some("rna_Main_images_new"));
    brna.def_function_ui_description(func, "Add a new image to the main database");
    parm = brna.def_string(func, "name", Some("Image"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "width", 1024, 1, INT_MAX, "", "Width of the image", 1, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "height", 1024, 1, INT_MAX, "", "Height of the image", 1, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "alpha", false, "Alpha", "Use alpha channel");
    brna.def_boolean(func, "float_buffer", false, "Float Buffer", "Create an image with floating-point color");
    brna.def_boolean(func, "stereo3d", false, "Stereo 3D", "Create left and right views");
    brna.def_boolean(func, "is_data", false, "Is Data", "Create image with non-color data color space");
    brna.def_boolean(func, "tiled", false, "Tiled", "Create a tiled image");
    parm = brna.def_pointer(func, "image", "Image", "", "New image data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "load", Some("rna_Main_images_load"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Load a new image into the main database");
    parm = brna.def_string_file_path(func, "filepath", Some("File Path"), 0, "", "Path of the file to load");
    brna.def_parameter_flags(parm, PROP_PATH_SUPPORTS_BLEND_RELATIVE, PARM_REQUIRED);
    brna.def_boolean(func, "check_existing", false, "", "Using existing data-block if this file is already loaded");
    parm = brna.def_pointer(func, "image", "Image", "", "New image data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an image from the current blendfile");
    parm = brna.def_pointer(func, "image", "Image", "", "Image to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this image before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this image");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this image");
    func = brna.def_function(srna, "tag", Some("rna_Main_images_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_lattices(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataLattices");
    srna = brna.def_struct("BlendDataLattices", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Lattices", "Collection of lattices");
    func = brna.def_function(srna, "new", Some("rna_Main_lattices_new"));
    brna.def_function_ui_description(func, "Add a new lattice to the main database");
    parm = brna.def_string(func, "name", Some("Lattice"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "lattice", "Lattice", "", "New lattice data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a lattice from the current blendfile");
    parm = brna.def_pointer(func, "lattice", "Lattice", "", "Lattice to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this lattice before deleting it (WARNING: will also delete objects instancing that lattice data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this lattice data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this lattice data");
    func = brna.def_function(srna, "tag", Some("rna_Main_lattices_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_curves(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataCurves");
    srna = brna.def_struct("BlendDataCurves", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Curves", "Collection of curves");
    func = brna.def_function(srna, "new", Some("rna_Main_curves_new"));
    brna.def_function_ui_description(func, "Add a new curve to the main database");
    parm = brna.def_string(func, "name", Some("Curve"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_object_type_curve_items, 0, "Type", "The type of curve to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "curve", "Curve", "", "New curve data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a curve from the current blendfile");
    parm = brna.def_pointer(func, "curve", "Curve", "", "Curve to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this curve before deleting it (WARNING: will also delete objects instancing that curve data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this curve data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this curve data");
    func = brna.def_function(srna, "tag", Some("rna_Main_curves_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_metaballs(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataMetaBalls");
    srna = brna.def_struct("BlendDataMetaBalls", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Metaballs", "Collection of metaballs");
    func = brna.def_function(srna, "new", Some("rna_Main_metaballs_new"));
    brna.def_function_ui_description(func, "Add a new metaball to the main database");
    parm = brna.def_string(func, "name", Some("MetaBall"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "metaball", "MetaBall", "", "New metaball data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a metaball from the current blendfile");
    parm = brna.def_pointer(func, "metaball", "MetaBall", "", "Metaball to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this metaball before deleting it (WARNING: will also delete objects instancing that metaball data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this metaball data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this metaball data");
    func = brna.def_function(srna, "tag", Some("rna_Main_metaballs_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_fonts(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataFonts");
    srna = brna.def_struct("BlendDataFonts", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Fonts", "Collection of fonts");
    func = brna.def_function(srna, "load", Some("rna_Main_fonts_load"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Load a new font into the main database");
    parm = brna.def_string_file_path(func, "filepath", Some("File Path"), 0, "", "path of the font to load");
    brna.def_parameter_flags(parm, PROP_PATH_SUPPORTS_BLEND_RELATIVE, PARM_REQUIRED);
    brna.def_boolean(func, "check_existing", false, "", "Using existing data-block if this file is already loaded");
    parm = brna.def_pointer(func, "vfont", "VectorFont", "", "New font data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a font from the current blendfile");
    parm = brna.def_pointer(func, "vfont", "VectorFont", "", "Font to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this font before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this font");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this font");
    func = brna.def_function(srna, "tag", Some("rna_Main_fonts_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_textures(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataTextures");
    srna = brna.def_struct("BlendDataTextures", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Textures", "Collection of textures");
    func = brna.def_function(srna, "new", Some("rna_Main_textures_new"));
    brna.def_function_ui_description(func, "Add a new texture to the main database");
    parm = brna.def_string(func, "name", Some("Texture"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_texture_type_items, 0, "Type", "The type of texture to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "texture", "Texture", "", "New texture data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a texture from the current blendfile");
    parm = brna.def_pointer(func, "texture", "Texture", "", "Texture to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this texture before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this texture");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this texture");
    func = brna.def_function(srna, "tag", Some("rna_Main_textures_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_brushes(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataBrushes");
    srna = brna.def_struct("BlendDataBrushes", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Brushes", "Collection of brushes");
    func = brna.def_function(srna, "new", Some("rna_Main_brushes_new"));
    brna.def_function_ui_description(func, "Add a new brush to the main database");
    parm = brna.def_string(func, "name", Some("Brush"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "mode", rna_enum_object_mode_items, OB_MODE_TEXTURE_PAINT, "", "Paint Mode for the new brush");
    parm = brna.def_pointer(func, "brush", "Brush", "", "New brush data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a brush from the current blendfile");
    parm = brna.def_pointer(func, "brush", "Brush", "", "Brush to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this brush before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this brush");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this brush");
    func = brna.def_function(srna, "tag", Some("rna_Main_brushes_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "create_gpencil_data", Some("rna_Main_brush_gpencil_data"));
    brna.def_function_ui_description(func, "Add Grease Pencil brush settings");
    parm = brna.def_pointer(func, "brush", "Brush", "", "Brush");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
}

pub fn def_main_worlds(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataWorlds");
    srna = brna.def_struct("BlendDataWorlds", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Worlds", "Collection of worlds");
    func = brna.def_function(srna, "new", Some("rna_Main_worlds_new"));
    brna.def_function_ui_description(func, "Add a new world to the main database");
    parm = brna.def_string(func, "name", Some("World"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "world", "World", "", "New world data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a world from the current blendfile");
    parm = brna.def_pointer(func, "world", "World", "", "World to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this world before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this world");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this world");
    func = brna.def_function(srna, "tag", Some("rna_Main_worlds_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_collections(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataCollections");
    srna = brna.def_struct("BlendDataCollections", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Collections", "Collection of collections");
    func = brna.def_function(srna, "new", Some("rna_Main_collections_new"));
    brna.def_function_ui_description(func, "Add a new collection to the main database");
    parm = brna.def_string(func, "name", Some("Collection"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "collection", "Collection", "", "New collection data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_ui_description(func, "Remove a collection from the current blendfile");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "collection", "Collection", "", "Collection to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this collection before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this collection");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this collection");
    func = brna.def_function(srna, "tag", Some("rna_Main_collections_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_speakers(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataSpeakers");
    srna = brna.def_struct("BlendDataSpeakers", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Speakers", "Collection of speakers");
    func = brna.def_function(srna, "new", Some("rna_Main_speakers_new"));
    brna.def_function_ui_description(func, "Add a new speaker to the main database");
    parm = brna.def_string(func, "name", Some("Speaker"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "speaker", "Speaker", "", "New speaker data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a speaker from the current blendfile");
    parm = brna.def_pointer(func, "speaker", "Speaker", "", "Speaker to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this speaker before deleting it (WARNING: will also delete objects instancing that speaker data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this speaker data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this speaker data");
    func = brna.def_function(srna, "tag", Some("rna_Main_speakers_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_texts(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataTexts");
    srna = brna.def_struct("BlendDataTexts", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Texts", "Collection of texts");
    func = brna.def_function(srna, "new", Some("rna_Main_texts_new"));
    brna.def_function_ui_description(func, "Add a new text to the main database");
    parm = brna.def_string(func, "name", Some("Text"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "text", "Text", "", "New text data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_ui_description(func, "Remove a text from the current blendfile");
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "text", "Text", "", "Text to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this text before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this text");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this text");
    func = brna.def_function(srna, "load", Some("rna_Main_texts_load"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new text to the main database from a file");
    parm = brna.def_string_file_path(func, "filepath", Some("Path"), FILE_MAX, "", "path for the data-block");
    brna.def_parameter_flags(parm, PROP_PATH_SUPPORTS_BLEND_RELATIVE, PARM_REQUIRED);
    parm = brna.def_boolean(func, "internal", false, "Make internal", "Make text file internal after loading");
    parm = brna.def_pointer(func, "text", "Text", "", "New text data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "tag", Some("rna_Main_texts_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_sounds(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataSounds");
    srna = brna.def_struct("BlendDataSounds", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Sounds", "Collection of sounds");
    func = brna.def_function(srna, "load", Some("rna_Main_sounds_load"));
    brna.def_function_ui_description(func, "Add a new sound to the main database from a file");
    parm = brna.def_string_file_path(func, "filepath", Some("Path"), FILE_MAX, "", "path for the data-block");
    brna.def_parameter_flags(parm, PROP_PATH_SUPPORTS_BLEND_RELATIVE, PARM_REQUIRED);
    brna.def_boolean(func, "check_existing", false, "", "Using existing data-block if this file is already loaded");
    parm = brna.def_pointer(func, "sound", "Sound", "", "New text data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a sound from the current blendfile");
    parm = brna.def_pointer(func, "sound", "Sound", "", "Sound to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this sound before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this sound");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this sound");
    func = brna.def_function(srna, "tag", Some("rna_Main_sounds_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_armatures(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataArmatures");
    srna = brna.def_struct("BlendDataArmatures", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Armatures", "Collection of armatures");
    func = brna.def_function(srna, "new", Some("rna_Main_armatures_new"));
    brna.def_function_ui_description(func, "Add a new armature to the main database");
    parm = brna.def_string(func, "name", Some("Armature"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "armature", "Armature", "", "New armature data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an armature from the current blendfile");
    parm = brna.def_pointer(func, "armature", "Armature", "", "Armature to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this armature before deleting it (WARNING: will also delete objects instancing that armature data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this armature data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this armature data");
    func = brna.def_function(srna, "tag", Some("rna_Main_armatures_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_actions(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataActions");
    srna = brna.def_struct("BlendDataActions", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Actions", "Collection of actions");
    func = brna.def_function(srna, "new", Some("rna_Main_actions_new"));
    brna.def_function_ui_description(func, "Add a new action to the main database");
    parm = brna.def_string(func, "name", Some("Action"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "action", "Action", "", "New action data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove an action from the current blendfile");
    parm = brna.def_pointer(func, "action", "Action", "", "Action to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this action before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this action");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this action");
    func = brna.def_function(srna, "tag", Some("rna_Main_actions_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_particles(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataParticles");
    srna = brna.def_struct("BlendDataParticles", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Particle Settings", "Collection of particle settings");
    func = brna.def_function(srna, "new", Some("rna_Main_particles_new"));
    brna.def_function_ui_description(func, "Add a new particle settings instance to the main database");
    parm = brna.def_string(func, "name", Some("ParticleSettings"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "particle", "ParticleSettings", "", "New particle settings data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a particle settings instance from the current blendfile");
    parm = brna.def_pointer(func, "particle", "ParticleSettings", "", "Particle Settings to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of those particle settings before deleting them");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this particle settings");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this particle settings");
    func = brna.def_function(srna, "tag", Some("rna_Main_particles_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_palettes(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataPalettes");
    srna = brna.def_struct("BlendDataPalettes", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Palettes", "Collection of palettes");
    func = brna.def_function(srna, "new", Some("rna_Main_palettes_new"));
    brna.def_function_ui_description(func, "Add a new palette to the main database");
    parm = brna.def_string(func, "name", Some("Palette"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "palette", "Palette", "", "New palette data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a palette from the current blendfile");
    parm = brna.def_pointer(func, "palette", "Palette", "", "Palette to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this palette before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this palette");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this palette");
    func = brna.def_function(srna, "tag", Some("rna_Main_palettes_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_cachefiles(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataCacheFiles");
    srna = brna.def_struct("BlendDataCacheFiles", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Cache Files", "Collection of cache files");
    func = brna.def_function(srna, "tag", Some("rna_Main_cachefiles_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_paintcurves(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataPaintCurves");
    srna = brna.def_struct("BlendDataPaintCurves", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Paint Curves", "Collection of paint curves");
    func = brna.def_function(srna, "tag", Some("rna_Main_paintcurves_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_annotations(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataAnnotations");
    srna = brna.def_struct("BlendDataAnnotations", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Annotations", "Collection of annotations");
    func = brna.def_function(srna, "tag", Some("rna_Main_gpencils_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "new", Some("rna_Main_annotations_new"));
    brna.def_function_ui_description(func, "Add a new annotation data-block to the main database");
    parm = brna.def_string(func, "name", Some("Annotation"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "annotation", "Annotation", "", "New annotation data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove annotation instance from the current blendfile");
    parm = brna.def_pointer(func, "annotation", "Annotation", "", "Grease Pencil to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this annotation before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this annotation");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this annotation");
}

pub fn def_main_grease_pencil(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataGreasePencilsV3");
    srna = brna.def_struct("BlendDataGreasePencilsV3", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Grease Pencils", "Collection of Grease Pencils");
    func = brna.def_function(srna, "tag", Some("rna_Main_grease_pencils_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "new", Some("rna_Main_grease_pencils_new"));
    brna.def_function_ui_description(func, "Add a new Grease Pencil data-block to the main database");
    parm = brna.def_string(func, "name", Some("GreasePencil"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "grease_pencil", "GreasePencil", "", "New Grease Pencil data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a Grease Pencil instance from the current blendfile");
    parm = brna.def_pointer(func, "grease_pencil", "GreasePencil", "", "Grease Pencil to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this Grease Pencil before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this Grease Pencil");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this Grease Pencil");
}

pub fn def_main_movieclips(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataMovieClips");
    srna = brna.def_struct("BlendDataMovieClips", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Movie Clips", "Collection of movie clips");
    func = brna.def_function(srna, "tag", Some("rna_Main_movieclips_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a movie clip from the current blendfile.");
    parm = brna.def_pointer(func, "clip", "MovieClip", "", "Movie clip to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this movie clip before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this movie clip");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this movie clip");
    func = brna.def_function(srna, "load", Some("rna_Main_movieclip_load"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Add a new movie clip to the main database from a file (while ``check_existing`` is disabled for consistency with other load functions, behavior with multiple movie-clips using the same file may incorrectly generate proxies)");
    parm = brna.def_string_file_path(func, "filepath", Some("Path"), FILE_MAX, "", "path for the data-block");
    brna.def_parameter_flags(parm, PROP_PATH_SUPPORTS_BLEND_RELATIVE, PARM_REQUIRED);
    brna.def_boolean(func, "check_existing", false, "", "Using existing data-block if this file is already loaded");
    parm = brna.def_pointer(func, "clip", "MovieClip", "", "New movie clip data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
}

pub fn def_main_masks(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataMasks");
    srna = brna.def_struct("BlendDataMasks", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Masks", "Collection of masks");
    func = brna.def_function(srna, "tag", Some("rna_Main_masks_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "new", Some("rna_Main_mask_new"));
    brna.def_function_ui_description(func, "Add a new mask with a given name to the main database");
    parm = brna.def_string(func, "name", None, MAX_ID_NAME - 2, "Mask", "Name of new mask data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "mask", "Mask", "", "New mask data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a mask from the current blendfile");
    parm = brna.def_pointer(func, "mask", "Mask", "", "Mask to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this mask before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this mask");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this mask");
}

pub fn def_main_linestyles(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataLineStyles");
    srna = brna.def_struct("BlendDataLineStyles", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Line Styles", "Collection of line styles");
    func = brna.def_function(srna, "tag", Some("rna_Main_linestyle_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "new", Some("rna_Main_linestyles_new"));
    brna.def_function_ui_description(func, "Add a new line style instance to the main database");
    parm = brna.def_string(func, "name", Some("FreestyleLineStyle"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "linestyle", "FreestyleLineStyle", "", "New line style data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a line style instance from the current blendfile");
    parm = brna.def_pointer(func, "linestyle", "FreestyleLineStyle", "", "Line style to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this line style before deleting it");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this line style");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this line style");
}

pub fn def_main_workspaces(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataWorkSpaces");
    srna = brna.def_struct("BlendDataWorkSpaces", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Workspaces", "Collection of workspaces");
    func = brna.def_function(srna, "tag", Some("rna_Main_workspaces_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_lightprobes(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataProbes");
    srna = brna.def_struct("BlendDataProbes", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Light Probes", "Collection of light probes");
    func = brna.def_function(srna, "new", Some("rna_Main_lightprobe_new"));
    brna.def_function_ui_description(func, "Add a new light probe to the main database");
    parm = brna.def_string(func, "name", Some("Probe"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_lightprobes_type_items, 0, "Type", "The type of light probe to add");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "lightprobe", "LightProbe", "", "New light probe data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a light probe from the current blendfile");
    parm = brna.def_pointer(func, "lightprobe", "LightProbe", "", "Light probe to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this light probe before deleting it (WARNING: will also delete objects instancing that light probe data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this light probe");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this light probe");
    func = brna.def_function(srna, "tag", Some("rna_Main_lightprobes_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_hair_curves(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataHairCurves");
    srna = brna.def_struct("BlendDataHairCurves", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Hair Curves", "Collection of hair curves");
    func = brna.def_function(srna, "new", Some("rna_Main_hair_curves_new"));
    brna.def_function_ui_description(func, "Add a new hair to the main database");
    parm = brna.def_string(func, "name", Some("Curves"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "curves", "Curves", "", "New curves data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a curves data-block from the current blendfile");
    parm = brna.def_pointer(func, "curves", "Curves", "", "Curves data-block to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this curves before deleting it (WARNING: will also delete objects instancing that curves data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this curves data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this curves data");
    func = brna.def_function(srna, "tag", Some("rna_Main_hair_curves_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_pointclouds(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataPointClouds");
    srna = brna.def_struct("BlendDataPointClouds", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Point Clouds", "Collection of point clouds");
    func = brna.def_function(srna, "new", Some("rna_Main_pointclouds_new"));
    brna.def_function_ui_description(func, "Add a new point cloud to the main database");
    parm = brna.def_string(func, "name", Some("PointCloud"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "pointcloud", "PointCloud", "", "New point cloud data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a point cloud from the current blendfile");
    parm = brna.def_pointer(func, "pointcloud", "PointCloud", "", "Point cloud to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this point cloud before deleting it (WARNING: will also delete objects instancing that point cloud data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this point cloud data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this point cloud data");
    func = brna.def_function(srna, "tag", Some("rna_Main_pointclouds_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn def_main_volumes(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut func: FuncId;
    let mut parm: PropId;
    brna.def_property_srna(cprop, "BlendDataVolumes");
    srna = brna.def_struct("BlendDataVolumes", None);
    brna.def_struct_sdna(srna, "Main");
    brna.def_struct_ui_text(srna, "Main Volumes", "Collection of volumes");
    func = brna.def_function(srna, "new", Some("rna_Main_volumes_new"));
    brna.def_function_ui_description(func, "Add a new volume to the main database");
    parm = brna.def_string(func, "name", Some("Volume"), 0, "", "New name for the data-block");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "volume", "Volume", "", "New volume data-block");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_Main_ID_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Remove a volume from the current blendfile");
    parm = brna.def_pointer(func, "volume", "Volume", "", "Volume to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_boolean(func, "do_unlink", true, "", "Unlink all usages of this volume before deleting it (WARNING: will also delete objects instancing that volume data)");
    brna.def_boolean(func, "do_id_user", true, "", "Decrement user counter of all data-blocks used by this volume data");
    brna.def_boolean(func, "do_ui_user", true, "", "Make sure interface does not reference this volume data");
    func = brna.def_function(srna, "tag", Some("rna_Main_volumes_tag"));
    parm = brna.def_boolean(func, "value", false, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}
