// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_space.cc (v5.3.1) by hand; tools/convert.py puts it in
// src/define/rna_space.rs.

/// The tabs of the properties editor, each shown or hidden.
fn rna_def_visible_tabs(brna: &mut BlenderRna, srna: StructId) {
    let filter_items = [
        "show_properties_tool",
        "show_properties_render",
        "show_properties_output",
        "show_properties_scene",
        "show_properties_view_layer",
        "show_properties_compositor",
        "show_properties_world",
        "show_properties_collection",
        "show_properties_object",
        "show_properties_constraints",
        "show_properties_modifiers",
        "show_properties_data",
        "show_properties_bone",
        "show_properties_bone_constraints",
        "show_properties_material",
        "show_properties_texture",
        "show_properties_particles",
        "show_properties_physics",
        "show_properties_effects",
        "show_properties_strip",
        "show_properties_strip_modifier",
    ];
    for (name, item) in filter_items.into_iter().zip(buttons_context_items) {
        let prop = brna.def_property(srna, name, PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("visible_tabs"), 1 << item.value);
        brna.def_property_ui_text(prop, item.name.clone().unwrap_or_default(), "");
        brna.def_property_update(
            prop,
            NC_SPACE | ND_SPACE_PROPERTIES,
            Some("rna_SpaceProperties_context_update"),
        );
    }
}

/// A filter for each kind of ID, then for the categories they are in.
fn rna_def_id_filters(brna: &mut BlenderRna, srna: StructId) {
    for item in rna_enum_id_type_filter_items.iter().chain(rna_enum_space_file_id_filter_categories) {
        let prop = brna.def_property(srna, item.identifier, PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("filter_id"), item.flag);
        brna.def_property_ui_text(prop, item.name, item.description);
        brna.def_property_ui_icon(prop, item.icon, 0);
        brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    }
}

/// The same filters for assets; those only experiments make assets of are named so.
fn rna_def_asset_id_filters(brna: &mut BlenderRna, srna: StructId) {
    for item in rna_enum_id_type_filter_items {
        let is_experimental = i64::from(ED_ASSET_TYPE_IDS_NON_EXPERIMENTAL_FLAGS) & item.flag == 0;
        let identifier =
            if is_experimental { format!("experimental_{}", item.identifier).into() } else { Str::from(item.identifier) };
        let prop = brna.def_property(srna, identifier, PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("filter_id"), item.flag);
        brna.def_property_ui_text(prop, item.name, item.description);
        brna.def_property_ui_icon(prop, item.icon, 0);
        brna.def_property_update(prop, NC_SPACE | ND_SPACE_FILE_PARAMS, None);
    }
}
