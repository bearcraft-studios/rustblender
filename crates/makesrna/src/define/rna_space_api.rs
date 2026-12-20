// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_space_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub fn api_region_view3d(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    func = brna.def_function(srna, "update", Some("rna_RegionView3D_update"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_CONTEXT);
    brna.def_function_ui_description(func, "Recalculate the view matrices");
}

pub fn api_space_node(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "cursor_location_from_region", Some("rna_SpaceNodeEditor_cursor_location_from_region"));
    brna.def_function_ui_description(func, "Set the cursor location using region coordinates");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_int(func, "x", 0, INT_MIN, INT_MAX, "x", "Region x coordinate", -10000, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "y", 0, INT_MIN, INT_MAX, "y", "Region y coordinate", -10000, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

pub fn api_space_text(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "region_location_from_cursor", Some("rna_SpaceTextEditor_region_location_from_cursor"));
    brna.def_function_ui_description(func, "Retrieve the region position from the given line and character position");
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_int(func, "line", 0, INT_MIN, INT_MAX, "Line", "Line index", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "column", 0, INT_MIN, INT_MAX, "Column", "Column index", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int_array(func, "result", 2, NO_INTS, -1, INT_MAX, "", "Region coordinates", -1, INT_MAX);
    brna.def_function_output(func, parm);
}

pub fn api_space_filebrowser(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "activate_asset_by_id", Some("ED_fileselect_activate_by_id"));
    brna.def_function_ui_description(func, "Activate and select the asset entry that represents the given ID");
    parm = brna.def_property(func, "id_to_activate", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "ID");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "deferred", false, "", "Whether to activate the ID immediately (false) or after the file browser refreshes (true)");
    func = brna.def_function(srna, "activate_file_by_relative_path", Some("ED_fileselect_activate_by_relpath"));
    brna.def_function_ui_description(func, "Set active file and add to selection based on relative path to current File Browser directory");
    brna.def_property(func, "relative_path", PROP_STRING, PROP_FILEPATH);
    func = brna.def_function(srna, "deselect_all", Some("rna_FileBrowser_deselect_all"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Deselect all files");
}

// By hand (tools/by_hand).

/// Object types: name, type, the properties to show and to select them, and their descriptions.
#[rustfmt::skip]
static OBJECT_TYPE_VISIBILITY: &[(&str, i32, [&str; 2], [&str; 2])] = &[
    ("Mesh", OB_MESH, ["show_object_viewport_mesh", "show_object_select_mesh"], ["Show mesh objects", "Allow selection of mesh objects"]),
    ("Curve", OB_CURVES_LEGACY, ["show_object_viewport_curve", "show_object_select_curve"], ["Show curves", "Allow selection of curves"]),
    ("Surface", OB_SURF, ["show_object_viewport_surf", "show_object_select_surf"], ["Show surfaces", "Allow selection of surfaces"]),
    ("Meta", OB_MBALL, ["show_object_viewport_meta", "show_object_select_meta"], ["Show metaballs", "Allow selection of metaballs"]),
    ("Font", OB_FONT, ["show_object_viewport_font", "show_object_select_font"], ["Show text objects", "Allow selection of text objects"]),
    ("Hair Curves", OB_CURVES, ["show_object_viewport_curves", "show_object_select_curves"], ["Show hair curves", "Allow selection of hair curves"]),
    ("Point Cloud", OB_POINTCLOUD, ["show_object_viewport_pointcloud", "show_object_select_pointcloud"], ["Show point clouds", "Allow selection of point clouds"]),
    ("Volume", OB_VOLUME, ["show_object_viewport_volume", "show_object_select_volume"], ["Show volumes", "Allow selection of volumes"]),
    ("Armature", OB_ARMATURE, ["show_object_viewport_armature", "show_object_select_armature"], ["Show armatures", "Allow selection of armatures"]),
    ("Lattice", OB_LATTICE, ["show_object_viewport_lattice", "show_object_select_lattice"], ["Show lattices", "Allow selection of lattices"]),
    ("Empty", OB_EMPTY, ["show_object_viewport_empty", "show_object_select_empty"], ["Show empties", "Allow selection of empties"]),
    ("Grease Pencil", OB_GREASE_PENCIL, ["show_object_viewport_grease_pencil", "show_object_select_grease_pencil"], ["Show Grease Pencil objects", "Allow selection of Grease Pencil objects"]),
    ("Camera", OB_CAMERA, ["show_object_viewport_camera", "show_object_select_camera"], ["Show cameras", "Allow selection of cameras"]),
    ("Light", OB_LAMP, ["show_object_viewport_light", "show_object_select_light"], ["Show lights", "Allow selection of lights"]),
    ("Speaker", OB_SPEAKER, ["show_object_viewport_speaker", "show_object_select_speaker"], ["Show speakers", "Allow selection of speakers"]),
    ("Light Probe", OB_LIGHTPROBE, ["show_object_viewport_light_probe", "show_object_select_light_probe"], ["Show light probes", "Allow selection of light probes"]),
];

pub fn rna_def_object_type_visibility_flags_common(
    brna: &mut BlenderRna,
    srna: StructId,
    noteflag: i32,
    update_func: Option<&'static str>,
) {
    for (mask_index, member) in ["object_type_exclude_viewport", "object_type_exclude_select"].into_iter().enumerate() {
        for (name, ob_type, identifier, description) in OBJECT_TYPE_VISIBILITY {
            let (Some(&identifier), Some(&description)) = (identifier.get(mask_index), description.get(mask_index))
            else {
                continue;
            };
            let prop = brna.def_property(srna, identifier, PROP_BOOLEAN, PROP_NONE);
            brna.def_property_boolean_negative_sdna(prop, None, Some(member), 1 << ob_type);
            brna.def_property_ui_text(prop, *name, description);
            brna.def_property_update(prop, noteflag, update_func);
        }
    }
}
