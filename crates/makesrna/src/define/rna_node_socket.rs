// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_node_socket.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_node_socket_type_items: &[EnumPropertyItem] = &[
    item(SOCK_CUSTOM, "CUSTOM", 0, "Custom", ""),
    item(SOCK_FLOAT, "VALUE", ICON_NODE_SOCKET_FLOAT, "Value", ""),
    item(SOCK_INT, "INT", ICON_NODE_SOCKET_INT, "Integer", ""),
    item(SOCK_BOOLEAN, "BOOLEAN", ICON_NODE_SOCKET_BOOLEAN, "Boolean", ""),
    item(SOCK_VECTOR, "VECTOR", ICON_NODE_SOCKET_VECTOR, "Vector", ""),
    item(SOCK_ROTATION, "ROTATION", ICON_NODE_SOCKET_ROTATION, "Rotation", ""),
    item(SOCK_MATRIX, "MATRIX", ICON_NODE_SOCKET_MATRIX, "Matrix", ""),
    item(SOCK_STRING, "STRING", ICON_NODE_SOCKET_STRING, "String", ""),
    item(SOCK_RGBA, "RGBA", ICON_NODE_SOCKET_RGBA, "RGBA", ""),
    item(SOCK_SHADER, "SHADER", ICON_NODE_SOCKET_SHADER, "Shader", ""),
    item(SOCK_OBJECT, "OBJECT", ICON_NODE_SOCKET_OBJECT, "Object", ""),
    item(SOCK_IMAGE, "IMAGE", ICON_NODE_SOCKET_IMAGE, "Image", ""),
    item(SOCK_GEOMETRY, "GEOMETRY", ICON_NODE_SOCKET_GEOMETRY, "Geometry", ""),
    item(SOCK_COLLECTION, "COLLECTION", ICON_NODE_SOCKET_COLLECTION, "Collection", ""),
    item(SOCK_TEXTURE, "TEXTURE", ICON_NODE_SOCKET_TEXTURE, "Texture", ""),
    item(SOCK_MATERIAL, "MATERIAL", ICON_NODE_SOCKET_MATERIAL, "Material", ""),
    item(SOCK_MENU, "MENU", ICON_NODE_SOCKET_MENU, "Menu", ""),
    item(SOCK_BUNDLE, "BUNDLE", ICON_NODE_SOCKET_BUNDLE, "Bundle", ""),
    item(SOCK_CLOSURE, "CLOSURE", ICON_NODE_SOCKET_CLOSURE, "Closure", ""),
    item(SOCK_FONT, "FONT", ICON_NODE_SOCKET_FONT, "Font", ""),
    item(SOCK_SCENE, "SCENE", ICON_NODE_SOCKET_SCENE, "Scene", ""),
    item(SOCK_TEXT_ID, "TEXT", ICON_NODE_SOCKET_TEXT, "Text", ""),
    item(SOCK_MASK, "MASK", ICON_NODE_SOCKET_MASK, "Mask", ""),
    item(SOCK_SOUND, "SOUND", ICON_NODE_SOCKET_SOUND, "Sound", ""),
    item(SOCK_INT_VECTOR, "INT_VECTOR", ICON_NODE_SOCKET_INT_VECTOR, "Integer Vector", ""),
];

fn rna_def_node_socket(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    static rna_enum_node_socket_display_shape_items: &[EnumPropertyItem] = &[
        item(SOCK_DISPLAY_SHAPE_CIRCLE, "CIRCLE", 0, "Circle", ""),
        item(SOCK_DISPLAY_SHAPE_SQUARE, "SQUARE", 0, "Square", ""),
        item(SOCK_DISPLAY_SHAPE_DIAMOND, "DIAMOND", 0, "Diamond", ""),
        item(SOCK_DISPLAY_SHAPE_CIRCLE_DOT, "CIRCLE_DOT", 0, "Circle with inner dot", ""),
        item(SOCK_DISPLAY_SHAPE_SQUARE_DOT, "SQUARE_DOT", 0, "Square with inner dot", ""),
        item(SOCK_DISPLAY_SHAPE_DIAMOND_DOT, "DIAMOND_DOT", 0, "Diamond with inner dot", ""),
        item(SOCK_DISPLAY_SHAPE_LINE, "LINE", 0, "Line", ""),
        item(SOCK_DISPLAY_SHAPE_VOLUME_GRID, "VOLUME_GRID", 0, "Volume Grid", ""),
        item(SOCK_DISPLAY_SHAPE_LIST, "LIST", 0, "List", ""),
    ];
    static default_draw_color: &[f32] = &[0.0, 0.0, 0.0, 1.0];
    srna = brna.def_struct("NodeSocket", None);
    brna.def_struct_ui_text(srna, "Node Socket", "Input or output socket of a node");
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_refine_func(srna, Some("rna_NodeSocket_refine"));
    brna.def_struct_ui_icon(srna, ICON_NONE);
    brna.def_struct_path_func(srna, Some("rna_NodeSocket_path"));
    brna.def_struct_register_funcs(srna, Some("rna_NodeSocket_register"), Some("rna_NodeSocket_unregister"), None);
    brna.def_struct_system_idprops_func(srna, Some("rna_NodeSocket_idprops"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(prop, "Name", "Socket name");
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocket_update"));
    prop = brna.def_property(srna, "label", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeSocket_label_get"), Some("rna_NodeSocket_label_length"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Label", "Custom dynamic defined UI label for the socket. Can be translated if translation is enabled in the preferences");
    prop = brna.def_property(srna, "identifier", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("identifier"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Identifier", "Unique identifier for mapping sockets");
    prop = brna.def_property(srna, "description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("description"));
    brna.def_property_ui_text(prop, "Tooltip", "Socket tooltip");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocket_update"));
    prop = brna.def_property(srna, "is_output", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_NodeSocket_is_output_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Is Output", "True if the socket is an output, otherwise input");
    prop = brna.def_property(srna, "select", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_NodeSocket_select_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Select", "True if the socket is selected");
    prop = brna.def_property(srna, "hide", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SOCK_HIDDEN as i64);
    brna.def_property_boolean_funcs(prop, None, Some("rna_NodeSocket_hide_set"));
    brna.def_property_ui_text(prop, "Hide", "Hide the socket");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SOCK_UNAVAIL as i64);
    brna.def_property_ui_text(prop, "Enabled", "Enable the socket");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, Some("rna_NodeSocket_enabled_update"));
    prop = brna.def_property(srna, "link_limit", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("limit"));
    brna.def_property_int_funcs(prop, Some("rna_NodeSocket_link_limit_get"), Some("rna_NodeSocket_link_limit_set"), None);
    brna.def_property_range(prop, 1.0, 4095.0);
    brna.def_property_ui_text(prop, "Link Limit", "Max number of links allowed for this socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
    prop = brna.def_property(srna, "is_linked", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_NodeSocket_is_linked_get"), None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Linked", "True if the socket is connected");
    prop = brna.def_property(srna, "is_unavailable", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SOCK_UNAVAIL as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Unavailable", "True if the socket is unavailable");
    prop = brna.def_property(srna, "is_multi_input", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SOCK_MULTI_INPUT as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Multi Input", "True if the socket can accept multiple ordered input links");
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), SOCK_COLLAPSED as i64);
    brna.def_property_ui_text(prop, "Expanded", "Socket links are expanded in the user interface");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, None);
    prop = brna.def_property(srna, "is_inactive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_NodeSocket_is_inactive_get"), None);
    brna.def_property_ui_text(prop, "Inactive", "Socket is grayed out because it has been detected to not have any effect on the output");
    prop = brna.def_property(srna, "is_icon_visible", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_NodeSocket_is_icon_visible_get"), None);
    brna.def_property_ui_text(prop, "Icon Visible", "Socket is drawn as interactive icon in the node editor");
    prop = brna.def_property(srna, "hide_value", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SOCK_HIDE_VALUE as i64);
    brna.def_property_ui_text(prop, "Hide Value", "Hide the socket input value");
    brna.def_property_update(prop, NC_NODE | ND_DISPLAY, None);
    prop = brna.def_property(srna, "pin_gizmo", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), SOCK_GIZMO_PIN as i64);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Pin Gizmo", "Keep gizmo visible even when the node is not selected");
    brna.def_property_update(prop, NC_NODE | ND_NODE_GIZMO, None);
    prop = brna.def_property(srna, "node", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_funcs(prop, Some("rna_NodeSocket_node_get"), None, None, None);
    brna.def_property_struct_type(prop, "Node");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_flag(prop, PROP_PTR_NO_OWNERSHIP);
    brna.def_property_override_flag(prop, PROPOVERRIDE_NO_COMPARISON);
    brna.def_property_ui_text(prop, "Node", "Node owning this socket");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_node_socket_type_items);
    brna.def_property_enum_default(prop, SOCK_FLOAT);
    brna.def_property_enum_funcs(prop, None, Some("rna_NodeSocket_type_set"), None);
    brna.def_property_ui_text(prop, "Type", "Data type");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocket_update"));
    prop = brna.def_property(srna, "display_shape", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("display_shape"));
    brna.def_property_enum_items(prop, rna_enum_node_socket_display_shape_items);
    brna.def_property_enum_default(prop, SOCK_DISPLAY_SHAPE_CIRCLE);
    brna.def_property_ui_text(prop, "Shape", "Socket shape");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocket_update"));
    prop = brna.def_property(srna, "inferred_structure_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_node_socket_structure_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_funcs(prop, Some("rna_NodeSocket_inferred_structure_type_get"), None, None);
    brna.def_property_ui_text(prop, "Inferred Structure Type", "Best known structure type of the socket. This may not match the socket shape, e.g. for unlinked input sockets");
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeSocket_bl_idname_get"), Some("rna_NodeSocket_bl_idname_length"), Some("rna_NodeSocket_bl_idname_set"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeSocket_bl_label_get"), Some("rna_NodeSocket_bl_label_length"), Some("rna_NodeSocket_bl_label_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Type Label", "Label to display for the socket type in the UI");
    prop = brna.def_property(srna, "bl_subtype_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_NodeSocket_bl_subtype_label_get"), Some("rna_NodeSocket_bl_subtype_label_length"), Some("rna_NodeSocket_bl_subtype_label_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Subtype Label", "Label to display for the socket subtype in the UI");
    func = brna.def_function(srna, "draw", None);
    brna.def_function_ui_description(func, "Draw socket");
    brna.def_function_flag(func, FUNC_REGISTER);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "UILayout");
    brna.def_property_ui_text(parm, "Layout", "Layout in the UI");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "node", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "Node");
    brna.def_property_ui_text(parm, "Node", "Node the socket belongs to");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_property(func, "text", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(parm, "Text", "Text label to draw alongside properties");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "draw_color", None);
    brna.def_function_ui_description(func, "Color of the socket icon");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "node", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "Node");
    brna.def_property_ui_text(parm, "Node", "Node the socket belongs to");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_float_array(func, "color", 4, default_draw_color, 0.0, 1.0, "Color", "", 0.0, 1.0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "draw_color_simple", None);
    brna.def_function_ui_description(func, "Color of the socket icon. Used to draw sockets in places where the socket does not belong to a node, like the node interface panel. Also used to draw node sockets if draw_color is not defined.");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    parm = brna.def_float_array(func, "color", 4, default_draw_color, 0.0, 1.0, "Color", "", 0.0, 1.0);
    brna.def_function_output(func, parm);
}

fn rna_def_node_socket_standard(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut parm: PropId;
    let mut func: FuncId;
    static default_draw_color: &[f32] = &[0.0, 0.0, 0.0, 1.0];
    srna = brna.def_struct("NodeSocketStandard", Some("NodeSocket"));
    brna.def_struct_sdna(srna, "bNodeSocket");
    func = brna.def_function(srna, "draw", Some("rna_NodeSocketStandard_draw"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Draw socket");
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "UILayout");
    brna.def_property_ui_text(parm, "Layout", "Layout in the UI");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "node", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "Node");
    brna.def_property_ui_text(parm, "Node", "Node the socket belongs to");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_property(func, "text", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(parm, "Text", "Text label to draw alongside properties");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "draw_color", Some("rna_NodeSocketStandard_draw_color"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Color of the socket icon");
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "node", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "Node");
    brna.def_property_ui_text(parm, "Node", "Node the socket belongs to");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_float_array(func, "color", 4, default_draw_color, 0.0, 1.0, "Color", "", 0.0, 1.0);
    brna.def_function_output(func, parm);
    func = brna.def_function(srna, "draw_color_simple", Some("rna_NodeSocketStandard_draw_color_simple"));
    brna.def_function_ui_description(func, "Color of the socket icon");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_SELF_TYPE | FUNC_REGISTER_OPTIONAL);
    parm = brna.def_float_array(func, "color", 4, default_draw_color, 0.0, 1.0, "Color", "", 0.0, 1.0);
    brna.def_function_output(func, parm);
}

fn rna_def_node_tree_interface_socket_builtin(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "draw", Some("rna_NodeTreeInterfaceSocket_draw_builtin"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    brna.def_function_ui_description(func, "Draw interface socket settings");
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_property(func, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(parm, "UILayout");
    brna.def_property_ui_text(parm, "Layout", "Layout in the UI");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "init_socket", Some("rna_NodeTreeInterfaceSocket_init_socket_builtin"));
    brna.def_function_ui_description(func, "Initialize a node socket instance");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "node", "Node", "Node", "Node of the socket to initialize");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "socket", "NodeSocket", "Socket", "Socket to initialize");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_string(func, "data_path", None, 0, "Data Path", "Path to specialized socket data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "from_socket", Some("rna_NodeTreeInterfaceSocket_from_socket_builtin"));
    brna.def_function_ui_description(func, "Setup template parameters from an existing socket");
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "node", "Node", "Node", "Node of the original socket");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "socket", "NodeSocket", "Socket", "Original socket");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
}

fn rna_def_node_socket_float(brna: &mut BlenderRna, identifier: &'static str, subtype: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Float Node Socket", "Floating-point number socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_FLOAT);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueFloat", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, subtype);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_float_funcs(prop, None, None, Some("rna_NodeSocketStandard_float_range"));
    brna.def_property_float_default_func(prop, Some("rna_NodeSocketStandard_float_default"));
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_float(brna: &mut BlenderRna, identifier: &'static str, subtype: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut value_default: f32;
    match subtype {
        PROP_FACTOR => {
            value_default = 1.0;
        }
        PROP_PERCENTAGE => {
            value_default = 100.0;
        }
        _ => {
            value_default = 0.0;
        }
    }
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Float Node Socket Interface", "Floating-point number socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueFloat", Some("socket_data"));
    prop = brna.def_property(srna, "subtype", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_sdna(prop, None, Some("subtype"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketFloat_subtype_itemf"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Subtype", "Subtype of the default value");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_subtype_update"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, subtype);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_float_default(prop, value_default);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketFloat_default_value_range"));
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "min_value", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Minimum Value", "Minimum value");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "max_value", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Maximum Value", "Maximum value");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_int(brna: &mut BlenderRna, identifier: &'static str, subtype: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut value_default: i32;
    match subtype {
        PROP_FACTOR => {
            value_default = 1;
        }
        PROP_PERCENTAGE => {
            value_default = 100;
        }
        _ => {
            value_default = 0;
        }
    }
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Integer Node Socket", "Integer number socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_INT);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueInt", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_INT, subtype);
    brna.def_property_int_sdna(prop, None, Some("value"));
    brna.def_property_int_default(prop, value_default);
    brna.def_property_int_funcs(prop, None, None, Some("rna_NodeSocketStandard_int_range"));
    brna.def_property_int_default_func(prop, Some("rna_NodeSocketStandard_int_default"));
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_int(brna: &mut BlenderRna, identifier: &'static str, subtype: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Integer Node Socket Interface", "Integer number socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueInt", Some("socket_data"));
    prop = brna.def_property(srna, "subtype", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_sdna(prop, None, Some("subtype"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketInt_subtype_itemf"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Subtype", "Subtype of the default value");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_subtype_update"));
    prop = brna.def_property(srna, "default_value", PROP_INT, subtype);
    brna.def_property_int_sdna(prop, None, Some("value"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketInt_default_value_range"));
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "min_value", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("min"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Minimum Value", "Minimum value");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "max_value", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("max"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Maximum Value", "Maximum value");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_bool(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Boolean Node Socket", "Boolean value socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_BOOLEAN);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueBoolean", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("value"), 1);
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_boolean_default_func(prop, Some("rna_NodeSocketStandard_boolean_default"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_bool(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Boolean Node Socket Interface", "Boolean value socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueBoolean", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("value"), 1);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_rotation(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Rotation Node Socket", "Rotation value socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_ROTATION);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueRotation", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("value_euler"));
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_rotation(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Rotation Node Socket Interface", "Rotation value socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueRotation", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, PROP_EULER);
    brna.def_property_float_sdna(prop, None, Some("value_euler"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_matrix(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Matrix Node Socket", "Matrix value socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_MATRIX);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_matrix(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Matrix Node Socket Interface", "Matrix value socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_vector(brna: &mut BlenderRna, identifier: &'static str, subtype: i32, dimensions: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Vector Node Socket", "3D vector socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_VECTOR);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueVector", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, subtype);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_array(prop, dimensions);
    brna.def_property_float_default_func(prop, Some("rna_NodeSocketStandard_vector_default"));
    brna.def_property_float_funcs(prop, None, None, Some("rna_NodeSocketStandard_vector_range"));
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_vector(brna: &mut BlenderRna, identifier: &'static str, subtype: i32, dimensions: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Vector Node Socket Interface", "3D vector socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueVector", Some("socket_data"));
    prop = brna.def_property(srna, "subtype", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_sdna(prop, None, Some("subtype"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketVector_subtype_itemf"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Subtype", "Subtype of the default value");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_subtype_update"));
    prop = brna.def_property(srna, "dimensions", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("dimensions"));
    brna.def_property_range(prop, 2.0, 4.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Dimensions", "Dimensions of the vector socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_subtype_update"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, subtype);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_array(prop, dimensions);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_float_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketVector_default_value_range"));
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "min_value", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("min"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Minimum Value", "Minimum value");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "max_value", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("max"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Maximum Value", "Maximum value");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_int_vector(brna: &mut BlenderRna, identifier: &'static str, subtype: i32, dimensions: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Integer Vector Node Socket", "Integer vector socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_INT_VECTOR);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueIntVector", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_INT, subtype);
    brna.def_property_int_sdna(prop, None, Some("value"));
    brna.def_property_array(prop, dimensions);
    brna.def_property_int_default_func(prop, Some("rna_NodeSocketStandard_int_vector_default"));
    brna.def_property_int_funcs(prop, None, None, Some("rna_NodeSocketStandard_int_vector_range"));
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_int_vector(brna: &mut BlenderRna, identifier: &'static str, subtype: i32, dimensions: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Integer Vector Node Socket Interface", "Integer vector socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueIntVector", Some("socket_data"));
    prop = brna.def_property(srna, "subtype", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_sdna(prop, None, Some("subtype"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketIntVector_subtype_itemf"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Subtype", "Subtype of the default value");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_subtype_update"));
    prop = brna.def_property(srna, "dimensions", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("dimensions"));
    brna.def_property_range(prop, 2.0, 3.0);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Dimensions", "Dimensions of the integer vector socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_subtype_update"));
    prop = brna.def_property(srna, "default_value", PROP_INT, subtype);
    brna.def_property_int_sdna(prop, None, Some("value"));
    brna.def_property_array(prop, dimensions);
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_int_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketIntVector_default_value_range"));
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "min_value", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("min"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Minimum Value", "Minimum value");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    prop = brna.def_property(srna, "max_value", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("max"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Maximum Value", "Maximum value");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_color(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Color Node Socket", "RGBA color socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_RGBA);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueRGBA", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_float_default_func(prop, Some("rna_NodeSocketStandard_color_default"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_color(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Color Node Socket Interface", "RGBA color socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueRGBA", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_FLOAT, PROP_COLOR);
    brna.def_property_float_sdna(prop, None, Some("value"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_string(brna: &mut BlenderRna, identifier: &'static str, subtype: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "String Node Socket", "String socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_STRING);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueString", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_STRING, subtype);
    brna.def_property_string_sdna(prop, None, Some("value"));
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_string_default_func(prop, Some("rna_NodeSocketStandard_string_default"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    if subtype == PROP_FILEPATH {
        brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
        brna.def_property_string_filepath_filter_func(prop, Some("rna_NodeSocketString_filepath_filter"));
    }
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_string(brna: &mut BlenderRna, identifier: &'static str, subtype: i32) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "String Node Socket Interface", "String socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueString", Some("socket_data"));
    prop = brna.def_property(srna, "subtype", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_dummy_DEFAULT_items);
    brna.def_property_enum_sdna(prop, None, Some("subtype"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_NodeTreeInterfaceSocketString_subtype_itemf"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Subtype", "Subtype of the default value");
    brna.def_property_translation_context(prop, Some("Unit"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_subtype_update"));
    prop = brna.def_property(srna, "default_value", PROP_STRING, subtype);
    brna.def_property_string_sdna(prop, None, Some("value"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    if subtype == PROP_FILEPATH {
        brna.def_property_flag(prop, PROP_PATH_SUPPORTS_BLEND_RELATIVE);
    }
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_menu(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Menu Node Socket", "Menu socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_MENU);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueMenu", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("value"));
    brna.def_property_enum_items(prop, rna_enum_dummy_NULL_items);
    brna.def_property_enum_funcs(prop, None, None, Some("RNA_node_socket_menu_itemf"));
    brna.def_property_enum_default_func(prop, Some("rna_NodeSocketStandard_menu_default"));
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_update"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_struct_sdna_from(srna, "bNodeSocket", None);
}

fn rna_def_node_socket_interface_menu(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Menu Node Socket Interface", "Menu socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueMenu", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("value"));
    brna.def_property_enum_items(prop, rna_enum_dummy_NULL_items);
    brna.def_property_enum_funcs(prop, None, None, Some("RNA_node_tree_interface_socket_menu_itemf"));
    brna.def_property_enum_default_func(prop, Some("RNA_node_tree_interface_socket_menu_default"));
    brna.def_property_clear_flag(prop, PROP_ANIMATABLE);
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_struct_sdna_from(srna, "bNodeTreeInterfaceSocket", None);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_shader(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Shader Node Socket", "Shader socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_SHADER);
    brna.def_struct_sdna(srna, "bNodeSocket");
}

fn rna_def_node_socket_interface_shader(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Shader Node Socket Interface", "Shader socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_object(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Object Node Socket", "Object socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_OBJECT);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueObject", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_object(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Object Node Socket Interface", "Object socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueObject", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Object");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_image(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Image Node Socket", "Image socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_IMAGE);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueImage", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
}

fn rna_def_node_socket_interface_image(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Image Node Socket Interface", "Image socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueImage", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Image");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_Image_no_renderresult_or_viewer_poll"));
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_geometry(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Geometry Node Socket", "Geometry socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_GEOMETRY);
    brna.def_struct_sdna(srna, "bNodeSocket");
}

fn rna_def_node_socket_interface_geometry(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Geometry Node Socket Interface", "Geometry socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_bundle(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Bundle Node Socket", "Bundle socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_BUNDLE);
    brna.def_struct_sdna(srna, "bNodeSocket");
}

fn rna_def_node_socket_interface_bundle(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Bundle Node Socket Interface", "Bundle socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_closure(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Closure Node Socket", "Closure socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_CLOSURE);
    brna.def_struct_sdna(srna, "bNodeSocket");
}

fn rna_def_node_socket_interface_closure(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Closure Node Socket Interface", "Closure socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_collection(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Collection Node Socket", "Collection socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_COLLECTION);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueCollection", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_collection(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Collection Node Socket Interface", "Collection socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueCollection", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Collection");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_texture(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Texture Node Socket", "Texture socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_TEXTURE);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueTexture", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Texture");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_texture(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Texture Node Socket Interface", "Texture socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueTexture", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Texture");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_material(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Material Node Socket", "Material socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_MATERIAL);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueMaterial", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_material(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Material Node Socket Interface", "Material socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueMaterial", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Material");
    brna.def_property_pointer_funcs(prop, None, None, None, Some("rna_NodeTreeInterfaceSocketMaterial_default_value_poll"));
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
    rna_def_node_tree_interface_socket_builtin(brna, srna);
}

fn rna_def_node_socket_font(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Font Node Socket", "Font socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_FONT);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueFont", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "VectorFont");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_font(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Font Node Socket Interface", "Font socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueFont", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "VectorFont");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_scene(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Scene Node Socket", "Scene socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_SCENE);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueScene", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Scene");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_scene(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Scene Node Socket Interface", "Scene socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueScene", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Scene");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_text(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Text Node Socket", "Text socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_TEXT);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueText", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Text");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_text(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Text Node Socket Interface", "Text socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueText", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Text");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_mask(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Mask Node Socket", "Mask socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_MASK);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueMask", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Mask");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_mask(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Mask Node Socket Interface", "Mask socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueMask", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Mask");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_sound(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Sound Node Socket", "Sound socket of a node");
    brna.def_struct_ui_icon(srna, ICON_NODE_SOCKET_SOUND);
    brna.def_struct_sdna(srna, "bNodeSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueSound", Some("default_value"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Sound");
    brna.def_property_ui_name_func(prop, Some("rna_NodeSocketStandard_name_func"));
    brna.def_property_ui_description_func(prop, Some("rna_NodeSocketStandard_description_func"));
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeSocketStandard_value_and_relation_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT | PROP_CONTEXT_UPDATE);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_interface_sound(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(identifier, Some("NodeTreeInterfaceSocket"));
    brna.def_struct_ui_text(srna, "Sound Node Socket Interface", "Sound socket of a node");
    brna.def_struct_sdna(srna, "bNodeTreeInterfaceSocket");
    brna.def_struct_sdna_from(srna, "bNodeSocketValueSound", Some("socket_data"));
    prop = brna.def_property(srna, "default_value", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("value"));
    brna.def_property_struct_type(prop, "Sound");
    brna.def_property_ui_text(prop, "Default Value", "Input value used for unconnected socket");
    brna.def_property_update(prop, NC_NODE | NA_EDITED, Some("rna_NodeTreeInterfaceItem_update"));
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_ID_REFCOUNT);
    brna.def_property_override_flag(prop, PROPOVERRIDE_OVERRIDABLE_LIBRARY);
}

fn rna_def_node_socket_virtual(brna: &mut BlenderRna, identifier: &'static str) {
    let mut srna: StructId;
    srna = brna.def_struct(identifier, Some("NodeSocketStandard"));
    brna.def_struct_ui_text(srna, "Virtual Node Socket", "Virtual socket of a node");
    brna.def_struct_sdna(srna, "bNodeSocket");
}

pub(crate) static node_socket_subtypes: &[bNodeSocketStaticTypeInfo] = &[
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloat", interface_identifier: "NodeTreeInterfaceSocketFloat", type_: SOCK_FLOAT, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatUnsigned", interface_identifier: "NodeTreeInterfaceSocketFloatUnsigned", type_: SOCK_FLOAT, subtype: PROP_UNSIGNED },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatPercentage", interface_identifier: "NodeTreeInterfaceSocketFloatPercentage", type_: SOCK_FLOAT, subtype: PROP_PERCENTAGE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatFactor", interface_identifier: "NodeTreeInterfaceSocketFloatFactor", type_: SOCK_FLOAT, subtype: PROP_FACTOR },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatMass", interface_identifier: "NodeTreeInterfaceSocketFloatMass", type_: SOCK_FLOAT, subtype: PROP_MASS },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatAngle", interface_identifier: "NodeTreeInterfaceSocketFloatAngle", type_: SOCK_FLOAT, subtype: PROP_ANGLE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatTime", interface_identifier: "NodeTreeInterfaceSocketFloatTime", type_: SOCK_FLOAT, subtype: PROP_TIME },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatTimeAbsolute", interface_identifier: "NodeTreeInterfaceSocketFloatTimeAbsolute", type_: SOCK_FLOAT, subtype: PROP_TIME_ABSOLUTE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatDistance", interface_identifier: "NodeTreeInterfaceSocketFloatDistance", type_: SOCK_FLOAT, subtype: PROP_DISTANCE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatWavelength", interface_identifier: "NodeTreeInterfaceSocketFloatWavelength", type_: SOCK_FLOAT, subtype: PROP_WAVELENGTH },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatColorTemperature", interface_identifier: "NodeTreeInterfaceSocketFloatColorTemperature", type_: SOCK_FLOAT, subtype: PROP_COLOR_TEMPERATURE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatFrequency", interface_identifier: "NodeTreeInterfaceSocketFloatFrequency", type_: SOCK_FLOAT, subtype: PROP_FREQUENCY },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFloatPixel", interface_identifier: "NodeTreeInterfaceSocketFloatPixel", type_: SOCK_FLOAT, subtype: PROP_PIXEL },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketInt", interface_identifier: "NodeTreeInterfaceSocketInt", type_: SOCK_INT, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntUnsigned", interface_identifier: "NodeTreeInterfaceSocketIntUnsigned", type_: SOCK_INT, subtype: PROP_UNSIGNED },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntPercentage", interface_identifier: "NodeTreeInterfaceSocketIntPercentage", type_: SOCK_INT, subtype: PROP_PERCENTAGE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntFactor", interface_identifier: "NodeTreeInterfaceSocketIntFactor", type_: SOCK_INT, subtype: PROP_FACTOR },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntPixel", interface_identifier: "NodeTreeInterfaceSocketIntPixel", type_: SOCK_INT, subtype: PROP_PIXEL },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketBool", interface_identifier: "NodeTreeInterfaceSocketBool", type_: SOCK_BOOLEAN, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVector", interface_identifier: "NodeTreeInterfaceSocketVector", type_: SOCK_VECTOR, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorFactor", interface_identifier: "NodeTreeInterfaceSocketVectorFactor", type_: SOCK_VECTOR, subtype: PROP_FACTOR },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorPercentage", interface_identifier: "NodeTreeInterfaceSocketVectorPercentage", type_: SOCK_VECTOR, subtype: PROP_PERCENTAGE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorTranslation", interface_identifier: "NodeTreeInterfaceSocketVectorTranslation", type_: SOCK_VECTOR, subtype: PROP_TRANSLATION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorDirection", interface_identifier: "NodeTreeInterfaceSocketVectorDirection", type_: SOCK_VECTOR, subtype: PROP_DIRECTION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorVelocity", interface_identifier: "NodeTreeInterfaceSocketVectorVelocity", type_: SOCK_VECTOR, subtype: PROP_VELOCITY },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorAcceleration", interface_identifier: "NodeTreeInterfaceSocketVectorAcceleration", type_: SOCK_VECTOR, subtype: PROP_ACCELERATION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorEuler", interface_identifier: "NodeTreeInterfaceSocketVectorEuler", type_: SOCK_VECTOR, subtype: PROP_EULER },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorXYZ", interface_identifier: "NodeTreeInterfaceSocketVectorXYZ", type_: SOCK_VECTOR, subtype: PROP_XYZ },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorPixel", interface_identifier: "NodeTreeInterfaceSocketVectorPixel", type_: SOCK_VECTOR, subtype: PROP_PIXEL },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVector2D", interface_identifier: "NodeTreeInterfaceSocketVector2D", type_: SOCK_VECTOR, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorFactor2D", interface_identifier: "NodeTreeInterfaceSocketVectorFactor2D", type_: SOCK_VECTOR, subtype: PROP_FACTOR },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorPercentage2D", interface_identifier: "NodeTreeInterfaceSocketVectorPercentage2D", type_: SOCK_VECTOR, subtype: PROP_PERCENTAGE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorTranslation2D", interface_identifier: "NodeTreeInterfaceSocketVectorTranslation2D", type_: SOCK_VECTOR, subtype: PROP_TRANSLATION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorDirection2D", interface_identifier: "NodeTreeInterfaceSocketVectorDirection2D", type_: SOCK_VECTOR, subtype: PROP_DIRECTION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorVelocity2D", interface_identifier: "NodeTreeInterfaceSocketVectorVelocity2D", type_: SOCK_VECTOR, subtype: PROP_VELOCITY },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorAcceleration2D", interface_identifier: "NodeTreeInterfaceSocketVectorAcceleration2D", type_: SOCK_VECTOR, subtype: PROP_ACCELERATION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorEuler2D", interface_identifier: "NodeTreeInterfaceSocketVectorEuler2D", type_: SOCK_VECTOR, subtype: PROP_EULER },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorXYZ2D", interface_identifier: "NodeTreeInterfaceSocketVectorXYZ2D", type_: SOCK_VECTOR, subtype: PROP_XYZ },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorPixel2D", interface_identifier: "NodeTreeInterfaceSocketVectorPixel2D", type_: SOCK_VECTOR, subtype: PROP_PIXEL },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVector4D", interface_identifier: "NodeTreeInterfaceSocketVector4D", type_: SOCK_VECTOR, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorFactor4D", interface_identifier: "NodeTreeInterfaceSocketVectorFactor4D", type_: SOCK_VECTOR, subtype: PROP_FACTOR },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorPercentage4D", interface_identifier: "NodeTreeInterfaceSocketVectorPercentage4D", type_: SOCK_VECTOR, subtype: PROP_PERCENTAGE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorTranslation4D", interface_identifier: "NodeTreeInterfaceSocketVectorTranslation4D", type_: SOCK_VECTOR, subtype: PROP_TRANSLATION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorDirection4D", interface_identifier: "NodeTreeInterfaceSocketVectorDirection4D", type_: SOCK_VECTOR, subtype: PROP_DIRECTION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorVelocity4D", interface_identifier: "NodeTreeInterfaceSocketVectorVelocity4D", type_: SOCK_VECTOR, subtype: PROP_VELOCITY },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorAcceleration4D", interface_identifier: "NodeTreeInterfaceSocketVectorAcceleration4D", type_: SOCK_VECTOR, subtype: PROP_ACCELERATION },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorEuler4D", interface_identifier: "NodeTreeInterfaceSocketVectorEuler4D", type_: SOCK_VECTOR, subtype: PROP_EULER },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorXYZ4D", interface_identifier: "NodeTreeInterfaceSocketVectorXYZ4D", type_: SOCK_VECTOR, subtype: PROP_XYZ },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketVectorPixel4D", interface_identifier: "NodeTreeInterfaceSocketVectorPixel4D", type_: SOCK_VECTOR, subtype: PROP_PIXEL },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVector2D", interface_identifier: "NodeTreeInterfaceSocketIntVector2D", type_: SOCK_INT_VECTOR, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVectorUnsigned2D", interface_identifier: "NodeTreeInterfaceSocketIntVectorUnsigned2D", type_: SOCK_INT_VECTOR, subtype: PROP_UNSIGNED },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVectorPercentage2D", interface_identifier: "NodeTreeInterfaceSocketIntVectorPercentage2D", type_: SOCK_INT_VECTOR, subtype: PROP_PERCENTAGE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVectorFactor2D", interface_identifier: "NodeTreeInterfaceSocketIntVectorFactor2D", type_: SOCK_INT_VECTOR, subtype: PROP_FACTOR },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVectorPixel2D", interface_identifier: "NodeTreeInterfaceSocketIntVectorPixel2D", type_: SOCK_INT_VECTOR, subtype: PROP_PIXEL },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVector3D", interface_identifier: "NodeTreeInterfaceSocketIntVector3D", type_: SOCK_INT_VECTOR, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVectorUnsigned3D", interface_identifier: "NodeTreeInterfaceSocketIntVectorUnsigned3D", type_: SOCK_INT_VECTOR, subtype: PROP_UNSIGNED },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVectorPercentage3D", interface_identifier: "NodeTreeInterfaceSocketIntVectorPercentage3D", type_: SOCK_INT_VECTOR, subtype: PROP_PERCENTAGE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVectorFactor3D", interface_identifier: "NodeTreeInterfaceSocketIntVectorFactor3D", type_: SOCK_INT_VECTOR, subtype: PROP_FACTOR },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketIntVectorPixel3D", interface_identifier: "NodeTreeInterfaceSocketIntVectorPixel3D", type_: SOCK_INT_VECTOR, subtype: PROP_PIXEL },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketRotation", interface_identifier: "NodeTreeInterfaceSocketRotation", type_: SOCK_ROTATION, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketMatrix", interface_identifier: "NodeTreeInterfaceSocketMatrix", type_: SOCK_MATRIX, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketColor", interface_identifier: "NodeTreeInterfaceSocketColor", type_: SOCK_RGBA, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketString", interface_identifier: "NodeTreeInterfaceSocketString", type_: SOCK_STRING, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketStringFilePath", interface_identifier: "NodeTreeInterfaceSocketStringFilePath", type_: SOCK_STRING, subtype: PROP_FILEPATH },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketShader", interface_identifier: "NodeTreeInterfaceSocketShader", type_: SOCK_SHADER, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketObject", interface_identifier: "NodeTreeInterfaceSocketObject", type_: SOCK_OBJECT, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketImage", interface_identifier: "NodeTreeInterfaceSocketImage", type_: SOCK_IMAGE, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketGeometry", interface_identifier: "NodeTreeInterfaceSocketGeometry", type_: SOCK_GEOMETRY, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketCollection", interface_identifier: "NodeTreeInterfaceSocketCollection", type_: SOCK_COLLECTION, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketTexture", interface_identifier: "NodeTreeInterfaceSocketTexture", type_: SOCK_TEXTURE, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketMaterial", interface_identifier: "NodeTreeInterfaceSocketMaterial", type_: SOCK_MATERIAL, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketMenu", interface_identifier: "NodeTreeInterfaceSocketMenu", type_: SOCK_MENU, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketBundle", interface_identifier: "NodeTreeInterfaceSocketBundle", type_: SOCK_BUNDLE, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketClosure", interface_identifier: "NodeTreeInterfaceSocketClosure", type_: SOCK_CLOSURE, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketFont", interface_identifier: "NodeTreeInterfaceSocketFont", type_: SOCK_FONT, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketScene", interface_identifier: "NodeTreeInterfaceSocketScene", type_: SOCK_SCENE, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketText", interface_identifier: "NodeTreeInterfaceSocketText", type_: SOCK_TEXT_ID, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketMask", interface_identifier: "NodeTreeInterfaceSocketMask", type_: SOCK_MASK, subtype: PROP_NONE },
    bNodeSocketStaticTypeInfo { socket_identifier: "NodeSocketSound", interface_identifier: "NodeTreeInterfaceSocketSound", type_: SOCK_SOUND, subtype: PROP_NONE },
];

fn rna_def_node_socket_subtypes(brna: &mut BlenderRna) {
    for info in node_socket_subtypes {
        let mut identifier: &'static str = info.socket_identifier;
        match info.type_ {
            SOCK_FLOAT => {
                rna_def_node_socket_float(brna, identifier, info.subtype);
            }
            SOCK_INT => {
                rna_def_node_socket_int(brna, identifier, info.subtype);
            }
            SOCK_BOOLEAN => {
                rna_def_node_socket_bool(brna, identifier);
            }
            SOCK_ROTATION => {
                rna_def_node_socket_rotation(brna, identifier);
            }
            SOCK_MATRIX => {
                rna_def_node_socket_matrix(brna, identifier);
            }
            SOCK_VECTOR => {
                if identifier.ends_with("2D") {
                    rna_def_node_socket_vector(brna, identifier, info.subtype, 2);
                } else if identifier.ends_with("4D") {
                    rna_def_node_socket_vector(brna, identifier, info.subtype, 4);
                } else {
                    rna_def_node_socket_vector(brna, identifier, info.subtype, 3);
                }
            }
            SOCK_INT_VECTOR => {
                if identifier.ends_with("2D") {
                    rna_def_node_socket_int_vector(brna, identifier, info.subtype, 2);
                } else {
                    rna_def_node_socket_int_vector(brna, identifier, info.subtype, 3);
                }
            }
            SOCK_RGBA => {
                rna_def_node_socket_color(brna, identifier);
            }
            SOCK_STRING => {
                rna_def_node_socket_string(brna, identifier, info.subtype);
            }
            SOCK_SHADER => {
                rna_def_node_socket_shader(brna, identifier);
            }
            SOCK_OBJECT => {
                rna_def_node_socket_object(brna, identifier);
            }
            SOCK_IMAGE => {
                rna_def_node_socket_image(brna, identifier);
            }
            SOCK_GEOMETRY => {
                rna_def_node_socket_geometry(brna, identifier);
            }
            SOCK_COLLECTION => {
                rna_def_node_socket_collection(brna, identifier);
            }
            SOCK_TEXTURE => {
                rna_def_node_socket_texture(brna, identifier);
            }
            SOCK_MATERIAL => {
                rna_def_node_socket_material(brna, identifier);
            }
            SOCK_MENU => {
                rna_def_node_socket_menu(brna, identifier);
            }
            SOCK_BUNDLE => {
                rna_def_node_socket_bundle(brna, identifier);
            }
            SOCK_CLOSURE => {
                rna_def_node_socket_closure(brna, identifier);
            }
            SOCK_FONT => {
                rna_def_node_socket_font(brna, identifier);
            }
            SOCK_SCENE => {
                rna_def_node_socket_scene(brna, identifier);
            }
            SOCK_TEXT_ID => {
                rna_def_node_socket_text(brna, identifier);
            }
            SOCK_MASK => {
                rna_def_node_socket_mask(brna, identifier);
            }
            SOCK_SOUND => {
                rna_def_node_socket_sound(brna, identifier);
            }
            SOCK_CUSTOM => {
            }
            _ => {}
        }
    }
    rna_def_node_socket_virtual(brna, "NodeSocketVirtual");
}

pub fn rna_def_node_socket_interface_subtypes(brna: &mut BlenderRna) {
    for info in node_socket_subtypes {
        let mut identifier: &'static str = info.interface_identifier;
        match info.type_ {
            SOCK_FLOAT => {
                rna_def_node_socket_interface_float(brna, identifier, info.subtype);
            }
            SOCK_INT => {
                rna_def_node_socket_interface_int(brna, identifier, info.subtype);
            }
            SOCK_BOOLEAN => {
                rna_def_node_socket_interface_bool(brna, identifier);
            }
            SOCK_ROTATION => {
                rna_def_node_socket_interface_rotation(brna, identifier);
            }
            SOCK_MATRIX => {
                rna_def_node_socket_interface_matrix(brna, identifier);
            }
            SOCK_VECTOR => {
                if identifier.ends_with("2D") {
                    rna_def_node_socket_interface_vector(brna, identifier, info.subtype, 2);
                } else if identifier.ends_with("4D") {
                    rna_def_node_socket_interface_vector(brna, identifier, info.subtype, 4);
                } else {
                    rna_def_node_socket_interface_vector(brna, identifier, info.subtype, 3);
                }
            }
            SOCK_INT_VECTOR => {
                if identifier.ends_with("2D") {
                    rna_def_node_socket_interface_int_vector(brna, identifier, info.subtype, 2);
                } else {
                    rna_def_node_socket_interface_int_vector(brna, identifier, info.subtype, 3);
                }
            }
            SOCK_RGBA => {
                rna_def_node_socket_interface_color(brna, identifier);
            }
            SOCK_STRING => {
                rna_def_node_socket_interface_string(brna, identifier, info.subtype);
            }
            SOCK_MENU => {
                rna_def_node_socket_interface_menu(brna, identifier);
            }
            SOCK_SHADER => {
                rna_def_node_socket_interface_shader(brna, identifier);
            }
            SOCK_OBJECT => {
                rna_def_node_socket_interface_object(brna, identifier);
            }
            SOCK_IMAGE => {
                rna_def_node_socket_interface_image(brna, identifier);
            }
            SOCK_GEOMETRY => {
                rna_def_node_socket_interface_geometry(brna, identifier);
            }
            SOCK_COLLECTION => {
                rna_def_node_socket_interface_collection(brna, identifier);
            }
            SOCK_TEXTURE => {
                rna_def_node_socket_interface_texture(brna, identifier);
            }
            SOCK_MATERIAL => {
                rna_def_node_socket_interface_material(brna, identifier);
            }
            SOCK_BUNDLE => {
                rna_def_node_socket_interface_bundle(brna, identifier);
            }
            SOCK_CLOSURE => {
                rna_def_node_socket_interface_closure(brna, identifier);
            }
            SOCK_FONT => {
                rna_def_node_socket_interface_font(brna, identifier);
            }
            SOCK_SCENE => {
                rna_def_node_socket_interface_scene(brna, identifier);
            }
            SOCK_TEXT_ID => {
                rna_def_node_socket_interface_text(brna, identifier);
            }
            SOCK_MASK => {
                rna_def_node_socket_interface_mask(brna, identifier);
            }
            SOCK_SOUND => {
                rna_def_node_socket_interface_sound(brna, identifier);
            }
            SOCK_CUSTOM => {
            }
            _ => {}
        }
    }
}

pub fn def_node_socket_subtypes(brna: &mut BlenderRna) {
    rna_def_node_socket(brna);
    rna_def_node_socket_standard(brna);
    rna_def_node_socket_subtypes(brna);
}
