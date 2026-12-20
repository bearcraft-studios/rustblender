// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_node_tree_interface.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_node_tree_interface_item_type_items: &[EnumPropertyItem] = &[
    item(NodeTreeInterfaceItemType::Socket, "SOCKET", 0, "Socket", ""),
    item(NodeTreeInterfaceItemType::Panel, "PANEL", 0, "Panel", ""),
];

pub(crate) static node_tree_interface_socket_in_out_items: &[EnumPropertyItem] = &[
    item(NODE_INTERFACE_SOCKET_INPUT, "INPUT", 0, "Input", "Generate a input node socket"),
    item(NODE_INTERFACE_SOCKET_OUTPUT, "OUTPUT", 0, "Output", "Generate a output node socket"),
];

pub static rna_enum_node_socket_structure_type_items: &[EnumPropertyItem] = &[
    item(NodeSocketInterfaceStructureType::Auto, "AUTO", 0, "Auto", "Automatically detect a good structure type based on how the socket is used"),
    item(NodeSocketInterfaceStructureType::Dynamic, "DYNAMIC", 0, "Dynamic", "Socket can work with different kinds of structures"),
    item(NodeSocketInterfaceStructureType::Field, "FIELD", 0, "Field", "Socket expects a field"),
    item(NodeSocketInterfaceStructureType::Grid, "GRID", 0, "Grid", "Socket expects a grid"),
    item(NodeSocketInterfaceStructureType::List, "LIST", 0, "List", "Socket expects a list"),
    item(NodeSocketInterfaceStructureType::Single, "SINGLE", 0, "Single", "Socket expects a single value"),
];

pub(crate) static node_default_input_items: &[EnumPropertyItem] = &[
    item(NODE_DEFAULT_INPUT_VALUE, "VALUE", 0, "Default Value", "The node socket's default value"),
    item(NODE_DEFAULT_INPUT_INDEX_FIELD, "INDEX", 0, "Index", "The index from the context"),
    item(NODE_DEFAULT_INPUT_ID_INDEX_FIELD, "ID_OR_INDEX", 0, "ID or Index", "The \"id\" attribute if available, otherwise the index"),
    item(NODE_DEFAULT_INPUT_NORMAL_FIELD, "NORMAL", 0, "Normal", "The geometry's normal direction"),
    item(NODE_DEFAULT_INPUT_POSITION_FIELD, "POSITION", 0, "Position", "The position from the context"),
    item(NODE_DEFAULT_INPUT_INSTANCE_TRANSFORM_FIELD, "INSTANCE_TRANSFORM", 0, "Instance Transform", "Transformation of each instance from the geometry context"),
    item(NODE_DEFAULT_INPUT_HANDLE_LEFT_FIELD, "HANDLE_LEFT", 0, "Left Handle", "The left Bézier control point handle from the context"),
    item(NODE_DEFAULT_INPUT_HANDLE_RIGHT_FIELD, "HANDLE_RIGHT", 0, "Right Handle", "The right Bézier control point handle from the context"),
    item(NODE_DEFAULT_INPUT_SCENE_FRAME, "SCENE_FRAME", 0, "Scene Frame", "The current frame in the scene"),
    item(NODE_DEFAULT_INPUT_UNIFORM_IMAGE_COORDINATES, "UNIFORM_IMAGE_COORDINATES", 0, "Uniform Image Coordinates", "The uniform image coordinates of the compositing space"),
    item(NODE_DEFAULT_INPUT_SELF_OBJECT, "SELF_OBJECT", 0, "Self Object", "The object that contains the geometry nodes modifier currently being executed"),
];

fn rna_def_node_interface_item(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodeTreeInterfaceItem", None);
    brna.def_struct_ui_text(srna, "Node Tree Interface Item", "Item in a node tree interface");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceItem");
    brna.def_struct_refine_func(srna, Some("rna_NodeTreeInterfaceItem_refine"));
    brna.def_struct_path_func(srna, Some("rna_NodeTreeInterfaceItem_path"));
    prop = brna.def_property(srna, "item_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("item_type"));
    brna.def_property_enum_items(prop, rna_enum_node_tree_interface_item_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Item Type", "Type of interface item");
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeTreeInterfacePanel");
    brna.def_property_pointer_funcs(prop, Some("rna_NodeTreeInterfaceItem_parent_get"), None, None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Parent", "Panel that contains the item");
    prop = brna.def_property(srna, "position", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_NodeTreeInterfaceItem_position_get"), None, None);
    brna.def_property_range(prop, -1.0, f64::from(i32::MAX));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Position", "Position of the item in its parent panel");
    prop = brna.def_property(srna, "index", PROP_INT, PROP_NONE);
    brna.def_property_int_funcs(prop, Some("rna_NodeTreeInterfaceItem_index_get"), None, None);
    brna.def_property_range(prop, -1.0, f64::from(i32::MAX));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Index", "Global index of the item among all items in the interface");
}

fn rna_def_node_interface_socket(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut func: FuncId;
    let mut parm: PropId;
    srna = brna.def_struct("NodeTreeInterfaceSocket", Some("NodeTreeInterfaceItem"));
    brna.def_struct_ui_text(srna, "Node Tree Interface Socket", "Declaration of a node socket");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_register_funcs(srna, Some("rna_NodeTreeInterfaceSocket_register"), Some("rna_NodeTreeInterfaceSocket_unregister"), None);
    brna.def_struct_system_idprops_func(srna, Some("rna_NodeTreeInterfaceSocket_idprops"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name_"));
    brna.def_property_ui_text(prop, "Name", "Socket name");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "identifier", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeTreeInterfaceSocket_identifier_get"), Some("rna_NodeTreeInterfaceSocket_identifier_length"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Identifier", "Unique identifier for mapping sockets");
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("description_"));
    brna.def_property_ui_text(prop, "Description", "Socket description");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "socket_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_funcs(prop, Some("rna_NodeTreeInterfaceSocket_socket_type_get"), Some("rna_NodeTreeInterfaceSocket_socket_type_set"), Some("rna_NodeTreeInterfaceSocket_socket_type_itemf"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Socket Type", "Type of the socket generated by this interface item");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "in_out", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_bitflag_sdna(prop, None, Some("flag"));
    brna.def_property_enum_items(prop, node_tree_interface_socket_in_out_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Input/Output Type", "Input or output socket type");
    prop = brna.def_property(srna, "hide_value", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_HIDE_VALUE as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Hide Value", "Hide the socket input value even when the socket is not connected");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "hide_in_modifier", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_HIDE_IN_MODIFIER as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Hide in Modifier", "Don't show the input value in the geometry nodes modifier interface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "force_non_field", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_SINGLE_VALUE_ONLY_LEGACY as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_NodeTreeInterfaceSocket_force_non_field_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Single Value", "Only allow single value inputs rather than field.\nDeprecated. Will be remove in 5.0.");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "is_inspect_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_INSPECT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Is Inspect Output", "Take link out of node group to connect to root tree output node");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "is_panel_toggle", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_PANEL_TOGGLE as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_NodeTreeInterfaceSocket_is_panel_toggle_set"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Is Panel Toggle", "This socket is meant to be used as the toggle in its panel header");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "layer_selection_field", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_LAYER_SELECTION as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Layer Selection", "Take Grease Pencil Layer or Layer Group as selection field");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "menu_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_MENU_EXPANDED as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Menu Expanded", "Draw the menu socket as an expanded drop-down menu");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "optional_label", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_OPTIONAL_LABEL as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Optional Label", "Indicate that the label of this socket is not necessary to understand its meaning. This may result in the label being skipped in some cases");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_SOCKET_SELECT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Select", "Socket is selected in the interface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "attribute_domain", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_attribute_domain_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocket_attribute_domain_itemf"));
    brna.def_property_ui_text(prop, "Attribute Domain", "Attribute domain used by the geometry nodes modifier to create an attribute output");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "default_attribute_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("default_attribute_name"));
    brna.def_property_ui_text(prop, "Default Attribute", "The attribute name used by default when the node group is used by a geometry nodes modifier");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_ui_text(prop, "Structure Type", "What kind of higher order types are expected to flow through this socket");
    brna.def_property_enum_funcs(prop, None, Some("rna_NodeTreeInterfaceSocket_structure_type_set"), Some("rna_NodeTreeInterfaceSocket_structure_type_itemf"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "default_input", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, node_default_input_items);
    brna.def_property_ui_text(prop, "Default Input", "Input to use when the socket is unconnected. Requires \"Hide Value\".");
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocket_default_input_itemf"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "bl_socket_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("socket_type"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Socket Type Name", "Name of the socket type");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    func = brna.def_function(srna, "draw", None);
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    brna.def_function_ui_description(func, "Draw properties of the socket interface");
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "UILayout");
    brna.def_property_ui_text(parm, "Layout", "Layout in the UI");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "init_socket", None);
    brna.def_function_ui_description(func, "Initialize a node socket instance");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "node", "Node", "Node", "Node of the socket to initialize");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "socket", "NodeSocket", "Socket", "Socket to initialize");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "data_path", None, 0, "Data Path", "Path to specialized socket data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "from_socket", None);
    brna.def_function_ui_description(func, "Setup template parameters from an existing socket");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "node", "Node", "Node", "Node of the original socket");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "socket", "NodeSocket", "Socket", "Original socket");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
}

fn rna_def_node_interface_panel(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodeTreeInterfacePanel", Some("NodeTreeInterfaceItem"));
    brna.def_struct_ui_text(srna, "Node Tree Interface Item", "Declaration of a node panel");
    brna.def_struct_sdna(srna, "bNodeTreeInterfacePanel");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("name_"));
    brna.def_property_ui_text(prop, "Name", "Panel name");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("description_"));
    brna.def_property_ui_text(prop, "Description", "Panel description");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "default_closed", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_PANEL_DEFAULT_CLOSED as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Default Closed", "Panel is closed by default on new nodes");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), NODE_INTERFACE_PANEL_SELECT as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Select", "Panel is selected in the interface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "interface_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items_array"), Some("items_num"));
    brna.def_property_struct_type(prop, "NodeTreeInterfaceItem");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Items", "Items in the node panel");
    prop = brna.def_property(srna, "persistent_uid", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("identifier"));
    brna.def_property_ui_text(prop, "Persistent Identifier", "Unique identifier for this panel within this node tree");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "identifier", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("identifier"));
    brna.def_property_ui_text(prop, "Identifier", "Unique identifier for this panel within this node tree");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_node_tree_interface_items_api(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    prop = brna.def_property(srna, "active_index", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("active_index"));
    brna.def_property_int_funcs(prop, None, Some("rna_NodeTreeInterfaceItems_active_index_set"), None);
    brna.def_property_ui_text(prop, "Active Index", "Index of the active item");
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_update(prop, NC_NODE, None);
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeTreeInterfaceItem");
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, Some("rna_NodeTreeInterfaceItems_active_get"), Some("rna_NodeTreeInterfaceItems_active_set"), None, None);
    brna.def_property_ui_text(prop, "Active", "Active item");
    brna.def_property_update(prop, NC_NODE, None);
    func = brna.def_function(srna, "new_socket", Some("rna_NodeTreeInterfaceItems_new_socket"));
    brna.def_function_ui_description(func, "Add a new socket to the interface");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", None, 0, "Name", "Name of the socket");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "description", None, 0, "Description", "Description of the socket");
    brna.def_enum(func, "in_out", node_tree_interface_socket_in_out_items, NODE_INTERFACE_SOCKET_INPUT, "Input/Output Type", "Create an input or output socket");
    parm = brna.def_enum(func, "socket_type", rna_enum_dummy_DEFAULT_items, 0, "Socket Type", "Type of socket generated on nodes");
    brna.def_property_enum_funcs(parm, None, None, Some("rna_NodeTreeInterfaceSocket_socket_type_itemf"));
    brna.def_pointer(func, "parent", "NodeTreeInterfacePanel", "Parent", "Panel to add the socket in");
    parm = brna.def_pointer(func, "item", "NodeTreeInterfaceSocket", "Socket", "New socket");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_panel", Some("rna_NodeTreeInterfaceItems_new_panel"));
    brna.def_function_ui_description(func, "Add a new panel to the interface");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "name", None, 0, "Name", "Name of the new panel");
    brna.def_string(func, "description", None, 0, "Description", "Description of the panel");
    brna.def_boolean(func, "default_closed", false, "Default Closed", "Panel is closed by default on new nodes");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "item", "NodeTreeInterfacePanel", "Panel", "New panel");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "copy", Some("rna_NodeTreeInterfaceItems_copy"));
    brna.def_function_ui_description(func, "Add a copy of an item to the interface");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "item", "NodeTreeInterfaceItem", "Item", "Item to copy");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "item_copy", "NodeTreeInterfaceItem", "Item Copy", "Copy of the item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_NodeTreeInterfaceItems_remove"));
    brna.def_function_ui_description(func, "Remove an item from the interface");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "item", "NodeTreeInterfaceItem", "Item", "The item to remove");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_boolean(func, "move_content_to_parent", true, "Move Content", "If the item is a panel, move the contents to the parent instead of deleting it");
    func = brna.def_function(srna, "clear", Some("rna_NodeTreeInterfaceItems_clear"));
    brna.def_function_ui_description(func, "Remove all items from the interface");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN);
    func = brna.def_function(srna, "move", Some("rna_NodeTreeInterfaceItems_move"));
    brna.def_function_ui_description(func, "Move an item to another position");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "item", "NodeTreeInterfaceItem", "Item", "The item to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_int(func, "to_position", -1, 0, INT_MAX, "To Position", "Target position for the item in its current panel", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "move_to_parent", Some("rna_NodeTreeInterfaceItems_move_to_parent"));
    brna.def_function_ui_description(func, "Move an item to a new panel and/or position.");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_MAIN | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "item", "NodeTreeInterfaceItem", "Item", "The item to move");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "parent", "NodeTreeInterfacePanel", "Parent", "New parent of the item");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "to_position", -1, 0, INT_MAX, "To Position", "Target position for the item in the new parent panel", 0, 10000);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
}

fn rna_def_node_tree_interface(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NodeTreeInterface", None);
    brna.def_struct_ui_text(srna, "Node Tree Interface", "Declaration of sockets and ui panels of a node group");
    brna.def_struct_sdna(srna, "bNodeTreeInterface");
    prop = brna.def_property(srna, "items_tree", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_funcs(prop, Some("rna_NodeTreeInterface_items_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_dereference_get"), Some("rna_NodeTreeInterface_items_length"), Some("rna_NodeTreeInterface_items_lookup_int"), Some("rna_NodeTreeInterface_items_lookup_string"), None);
    brna.def_property_struct_type(prop, "NodeTreeInterfaceItem");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Items", "Items in the node interface");
    prop = brna.def_property(srna, "root_panel", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NodeTreeInterfacePanel");
    brna.def_property_pointer_funcs(prop, Some("rna_NodeTreeInterface_root_panel_get"), None, None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Root Panel", "Root panel containing all items not directly parented to another panel");
    rna_def_node_tree_interface_items_api(brna, srna);
}

pub fn def_node_tree_interface(brna: &mut BlenderRna) {
    rna_def_node_interface_item(brna);
    rna_def_node_interface_socket(brna);
    rna_def_node_interface_panel(brna);
    rna_def_node_tree_interface(brna);
    rna_def_node_socket_interface_subtypes(brna);
}
