// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_space_api.cc (v5.3.1) by hand; tools/convert.py puts it in
// src/define/rna_space_api.rs.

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
