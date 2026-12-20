// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_nodetree.cc (v5.3.1) by hand; tools/convert.py puts it in
// src/define/rna_nodetree.rs.

/// One node type of `rna_def_nodes`, with the function defining its own properties.
fn define_node(
    brna: &mut BlenderRna,
    base_name: &'static str,
    struct_name: &'static str,
    func: Option<fn(&mut BlenderRna, StructId)>,
) {
    let srna = define_specific_node(brna, struct_name, base_name);
    if let Some(func) = func {
        func(brna, srna);
    }
}

/// The name of a callback the original makes from a template for each kind of item array.
fn item_array_func(name: &str, accessor: &str) -> Option<&'static str> {
    Some(static_str(format!("rna_Node_ItemArray_{name}<{accessor}>")))
}

fn rna_def_node_item_array_socket_item_common(
    brna: &mut BlenderRna,
    srna: StructId,
    accessor: &'static str,
    add_socket_type: bool,
    add_vector_socket_dimensions: bool,
) {
    let item_update_func = item_array_func("item_update", accessor);
    let prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, None, None, item_array_func("item_name_set", accessor));
    brna.def_property_ui_text(prop, "Name", "");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, item_update_func);

    if add_socket_type {
        let prop = brna.def_property(srna, "socket_type", PROP_ENUM, PROP_NONE);
        brna.def_property_enum_items(prop, rna_enum_node_socket_data_type_items);
        brna.def_property_enum_funcs(prop, None, None, item_array_func("socket_type_itemf", accessor));
        brna.def_property_ui_text(prop, "Socket Type", "");
        brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
        brna.def_property_update(prop, NC_NODE | NA_EDITED, item_update_func);
        if add_vector_socket_dimensions {
            let prop = brna.def_property(srna, "vector_socket_dimensions", PROP_INT, PROP_NONE);
            brna.def_property_int_sdna(prop, None, Some("vector_socket_dimensions"));
            brna.def_property_range(prop, 2.0, 4.0);
            brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
            brna.def_property_ui_text(prop, "Dimensions", "Dimensions of the vector socket");
            brna.def_property_update(prop, NC_NODE | NA_EDITED, item_update_func);
        }
    }

    let prop = brna.def_property(srna, "color", PROP_FLOAT, PROP_COLOR_GAMMA);
    brna.def_property_array(prop, 4);
    brna.def_property_float_funcs(prop, item_array_func("item_color_get", accessor), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Color", "Color of the corresponding socket type in the node editor");
}

fn rna_def_node_item_array_common_functions(
    brna: &mut BlenderRna,
    srna: StructId,
    item_name: &'static str,
    accessor_name: &'static str,
) {
    let func = brna.def_function(srna, "remove", item_array_func("remove", accessor_name));
    brna.def_function_ui_description(func, "Remove an item");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    let parm = brna.def_pointer(func, "item", item_name, "Item", "The item to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);

    let func = brna.def_function(srna, "clear", item_array_func("clear", accessor_name));
    brna.def_function_ui_description(func, "Remove all items");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);

    let func = brna.def_function(srna, "move", item_array_func("move", accessor_name));
    brna.def_function_ui_description(func, "Move an item to another position");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    let parm =
        brna.def_int(func, "from_index", -1, 0, i32::MAX, "From Index", "Index of the item to move", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    let parm = brna.def_int(func, "to_index", -1, 0, i32::MAX, "To Index", "Target index for the item", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_node_item_array_new_with_socket_and_name(
    brna: &mut BlenderRna,
    srna: StructId,
    item_name: &'static str,
    accessor_name: &'static str,
) {
    let func = brna.def_function(srna, "new", item_array_func("new_with_socket_and_name", accessor_name));
    brna.def_function_ui_description(func, "Add an item at the end");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    let parm = brna.def_enum(
        func,
        "socket_type",
        rna_enum_node_socket_data_type_items,
        SOCK_GEOMETRY,
        "Socket Type",
        "Socket type of the item",
    );
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    let parm = brna.def_string(func, "name", None, MAX_NAME, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    let parm = brna.def_pointer(func, "item", item_name, "Item", "New item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
}
