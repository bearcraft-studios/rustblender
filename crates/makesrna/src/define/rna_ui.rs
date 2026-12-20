// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_ui.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_operator_context_items: &[EnumPropertyItem] = &[
    item(wm::OpCallContext::InvokeDefault, "INVOKE_DEFAULT", 0, "Invoke Default", ""),
    item(wm::OpCallContext::InvokeRegionWin, "INVOKE_REGION_WIN", 0, "Invoke Region Window", ""),
    item(wm::OpCallContext::InvokeRegionChannels, "INVOKE_REGION_CHANNELS", 0, "Invoke Region Channels", ""),
    item(wm::OpCallContext::InvokeRegionPreview, "INVOKE_REGION_PREVIEW", 0, "Invoke Region Preview", ""),
    item(wm::OpCallContext::InvokeArea, "INVOKE_AREA", 0, "Invoke Area", ""),
    item(wm::OpCallContext::InvokeScreen, "INVOKE_SCREEN", 0, "Invoke Screen", ""),
    item(wm::OpCallContext::ExecDefault, "EXEC_DEFAULT", 0, "Exec Default", ""),
    item(wm::OpCallContext::ExecRegionWin, "EXEC_REGION_WIN", 0, "Exec Region Window", ""),
    item(wm::OpCallContext::ExecRegionChannels, "EXEC_REGION_CHANNELS", 0, "Exec Region Channels", ""),
    item(wm::OpCallContext::ExecRegionPreview, "EXEC_REGION_PREVIEW", 0, "Exec Region Preview", ""),
    item(wm::OpCallContext::ExecArea, "EXEC_AREA", 0, "Exec Area", ""),
    item(wm::OpCallContext::ExecScreen, "EXEC_SCREEN", 0, "Exec Screen", ""),
];

pub static rna_enum_uilist_layout_type_items: &[EnumPropertyItem] = &[
    item(UILST_LAYOUT_DEFAULT, "DEFAULT", 0, "Default Layout", "Use the default, multi-rows layout"),
    item(UILST_LAYOUT_COMPACT, "COMPACT", 0, "Compact Layout", "Use the compact, single-row layout"),
];

fn rna_def_ui_layout(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static alignment_items: &[EnumPropertyItem] = &[
        item(ui::LayoutAlign::Expand, "EXPAND", 0, "Expand", ""),
        item(ui::LayoutAlign::Left, "LEFT", 0, "Left", ""),
        item(ui::LayoutAlign::Center, "CENTER", 0, "Center", ""),
        item(ui::LayoutAlign::Right, "RIGHT", 0, "Right", ""),
    ];
    static direction_items: &[EnumPropertyItem] = &[
        item(ui::LayoutDirection::Horizontal, "HORIZONTAL", 0, "Horizontal", ""),
        item(ui::LayoutDirection::Vertical, "VERTICAL", 0, "Vertical", ""),
    ];
    static emboss_items: &[EnumPropertyItem] = &[
        item(ui::EmbossType::Emboss, "NORMAL", 0, "Regular", "Draw standard button emboss style"),
        item(ui::EmbossType::None, "NONE", 0, "None", "Draw only text and icons"),
        item(ui::EmbossType::Pulldown, "PULLDOWN_MENU", 0, "Pull-down Menu", "Draw pull-down menu style"),
        item(ui::EmbossType::PieMenu, "PIE_MENU", 0, "Pie Menu", "Draw radial menu style"),
        item(ui::EmbossType::NoneOrStatus, "NONE_OR_STATUS", 0, "None or Status", "Draw with no emboss unless the button has a coloring status like an animation state"),
    ];
    srna = brna.def_struct("UILayout", None);
    brna.def_struct_sdna(srna, "ui::Layout");
    brna.def_struct_ui_text(srna, "UI Layout", "User interface layout in a panel or header");
    prop = brna.def_property(srna, "active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UILayout_active_get"), Some("rna_UILayout_active_set"));
    brna.def_property_ui_text(prop, "Active", "When false, all items within this layout are grayed out. Values can still be changed and interactions are allowed");
    prop = brna.def_property(srna, "active_default", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UILayout_active_default_get"), Some("rna_UILayout_active_default_set"));
    brna.def_property_ui_text(prop, "Active Default", "When true, an operator button defined after this will be activated when pressing return(use with popup dialogs)");
    prop = brna.def_property(srna, "activate_init", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UILayout_activate_init_get"), Some("rna_UILayout_activate_init_set"));
    brna.def_property_ui_text(prop, "Activate on Init", "When true, buttons defined in popups will be activated on first display (use so you can type into a field without having to click on it first)");
    prop = brna.def_property(srna, "operator_context", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_operator_context_items);
    brna.def_property_enum_funcs(prop, Some("rna_UILayout_op_context_get"), Some("rna_UILayout_op_context_set"), None);
    brna.def_property_ui_text(prop, "Operator Context", "Typically set to 'INVOKE_REGION_WIN', except some cases in :class:`bpy.types.Menu` when it's set to 'EXEC_REGION_WIN'.");
    prop = brna.def_property(srna, "enabled", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UILayout_enabled_get"), Some("rna_UILayout_enabled_set"));
    brna.def_property_ui_text(prop, "Enabled", "When false, all items within this layout are grayed out. Values cannot be changed and interactions are disabled");
    prop = brna.def_property(srna, "alert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UILayout_alert_get"), Some("rna_UILayout_alert_set"));
    prop = brna.def_property(srna, "alignment", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, alignment_items);
    brna.def_property_enum_funcs(prop, Some("rna_UILayout_alignment_get"), Some("rna_UILayout_alignment_set"), None);
    prop = brna.def_property(srna, "direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, direction_items);
    brna.def_property_enum_funcs(prop, Some("rna_UILayout_direction_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "scale_x", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_funcs(prop, Some("rna_UILayout_scale_x_get"), Some("rna_UILayout_scale_x_set"), None);
    brna.def_property_ui_text(prop, "Scale X", "Scale factor along the X for items in this (sub)layout");
    prop = brna.def_property(srna, "scale_y", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_funcs(prop, Some("rna_UILayout_scale_y_get"), Some("rna_UILayout_scale_y_set"), None);
    brna.def_property_ui_text(prop, "Scale Y", "Scale factor along the Y for items in this (sub)layout");
    prop = brna.def_property(srna, "ui_units_x", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_funcs(prop, Some("rna_UILayout_units_x_get"), Some("rna_UILayout_units_x_set"), None);
    brna.def_property_ui_text(prop, "Units X", "Fixed size along the X for items in this (sub)layout");
    prop = brna.def_property(srna, "ui_units_y", PROP_FLOAT, PROP_UNSIGNED);
    brna.def_property_float_funcs(prop, Some("rna_UILayout_units_y_get"), Some("rna_UILayout_units_y_set"), None);
    brna.def_property_ui_text(prop, "Units Y", "Fixed size along the Y for items in this (sub)layout");
    api_ui_layout(brna, srna);
    prop = brna.def_property(srna, "emboss", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, emboss_items);
    brna.def_property_enum_funcs(prop, Some("rna_UILayout_emboss_get"), Some("rna_UILayout_emboss_set"), None);
    prop = brna.def_property(srna, "use_property_split", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UILayout_property_split_get"), Some("rna_UILayout_property_split_set"));
    prop = brna.def_float(srna, "property_split_factor", ui::Layout::PROPERTY_SPLIT_FACTOR, ui::Layout::PROPERTY_SPLIT_FACTOR, ui::Layout::PROPERTY_SPLIT_FACTOR, "Property Split Factor", "Factor used by the layout system when property split is enabled", ui::Layout::PROPERTY_SPLIT_FACTOR, ui::Layout::PROPERTY_SPLIT_FACTOR);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_UIlayout_property_split_factor_get"), None, None);
    prop = brna.def_property(srna, "use_property_decorate", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_UILayout_property_decorate_get"), Some("rna_UILayout_property_decorate_set"));
}

fn rna_def_panel(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    static panel_flag_items: &[EnumPropertyItem] = &[
        item(PANEL_TYPE_DEFAULT_CLOSED, "DEFAULT_CLOSED", 0, "Default Closed", "Defines if the panel has to be open or collapsed at the time of its creation"),
        item(PANEL_TYPE_NO_HEADER, "HIDE_HEADER", 0, "Hide Header", "If set to False, the panel shows a header, which contains a clickable arrow to collapse the panel and the label (see bl_label)"),
        item(PANEL_TYPE_INSTANCED, "INSTANCED", 0, "Instanced Panel", "Multiple panels with this type can be used as part of a list depending on data external to the UI. Used to create panels for the modifiers and other stacks."),
        item(PANEL_TYPE_HEADER_EXPAND, "HEADER_LAYOUT_EXPAND", 0, "Expand Header Layout", "Allow buttons in the header to stretch and shrink to fill the entire layout width"),
    ];
    srna = brna.def_struct("Panel", None);
    brna.def_struct_ui_text(srna, "Panel", "Panel containing UI elements");
    brna.def_struct_sdna(srna, "Panel");
    brna.def_struct_refine_func(srna, Some("rna_Panel_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_Panel_register"), Some("rna_Panel_unregister"), None);
    brna.def_struct_translation_context(srna, Some("*"));
    brna.def_struct_flag(srna, STRUCT_PUBLIC_NAMESPACE_INHERIT);
    func = brna.def_function(srna, "poll", None);
    brna.def_function_ui_description(func, "If this method returns a non-null output, then the panel can be drawn");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "draw", None);
    brna.def_function_ui_description(func, "Draw UI elements into the panel UI layout");
    brna.def_function_flag(func, FUNC_REGISTER);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "draw_header", None);
    brna.def_function_ui_description(func, "Draw UI elements into the panel's header UI layout");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "draw_header_preset", None);
    brna.def_function_ui_description(func, "Draw UI elements for presets in the panel's header");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    prop = brna.def_property(srna, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "UILayout");
    brna.def_property_ui_text(prop, "Layout", "Defines the structure of the panel in the UI");
    prop = brna.def_property(srna, "text", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("drawname"));
    brna.def_property_ui_text(prop, "Text", "Override for the panel label in the UI");
    prop = brna.def_property(srna, "custom_data", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Constraint");
    brna.def_property_pointer_sdna(prop, None, Some("runtime.custom_data_ptr"));
    brna.def_property_pointer_funcs(prop, Some("rna_Panel_custom_data_get"), None, Some("rna_Panel_custom_data_typef"), None);
    brna.def_property_ui_text(prop, "Custom Data", "Panel data");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "If this is set, the panel gets a custom ID, otherwise it takes the name of the class used to define the panel. For example, if the class name is \"OBJECT_PT_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_PT_hello\".");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->label"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Label", "The panel label, shows up in the panel header at the right of the triangle used to collapse the panel");
    prop = brna.def_property(srna, "bl_translation_context", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->translation_context"));
    brna.def_property_string_default(prop, "*");
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "", "Specific translation context, only define when the label needs to be disambiguated from others using the exact same label");
    brna.define_verify_sdna(true);
    prop = brna.def_property(srna, "bl_description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->description"));
    brna.def_property_string_maxlength(prop, RNA_DYN_DESCR_MAX);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Panel_bl_description_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "", "The panel tooltip");
    prop = brna.def_property(srna, "bl_category", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->category"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "", "The category (tab) in which the panel will be displayed, when applicable");
    prop = brna.def_property(srna, "bl_icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type->icon"));
    brna.def_property_enum_items(prop, rna_enum_icon_items);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Icon", "Icon override for the panel category tab");
    prop = brna.def_property(srna, "bl_icon_value", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("type->icon"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Icon Value", "Icon value override for the panel category tab");
    prop = brna.def_property(srna, "bl_owner_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->owner_id"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "", "The ID owning the data displayed in the panel, if any");
    prop = brna.def_property(srna, "bl_space_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type->space_type"));
    brna.def_property_enum_items(prop, rna_enum_space_type_items);
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Space Type", "The space where the panel is going to be used in");
    prop = brna.def_property(srna, "bl_region_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type->region_type"));
    brna.def_property_enum_items(prop, rna_enum_region_type_items);
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Region Type", "The region where the panel is going to be used in");
    prop = brna.def_property(srna, "bl_context", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->context"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Context", "The context in which the panel belongs to. (TODO: explain the possible combinations bl_context/bl_region_type/bl_space_type)");
    prop = brna.def_property(srna, "bl_options", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL | PROP_ENUM_FLAG);
    brna.def_property_enum_sdna(prop, None, Some("type->flag"));
    brna.def_property_enum_items(prop, panel_flag_items);
    brna.def_property_ui_text(prop, "Options", "Options for this panel type");
    prop = brna.def_property(srna, "bl_parent_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->parent_id"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Parent ID Name", "If this is set, the panel becomes a sub-panel");
    prop = brna.def_property(srna, "bl_ui_units_x", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("type->ui_units_x"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Units X", "When set, defines popup panel width");
    prop = brna.def_property(srna, "bl_order", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("type->order"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Order", "Panels with lower numbers are default ordered before panels with higher numbers");
    prop = brna.def_property(srna, "use_pin", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PNL_PIN as i64);
    brna.def_property_ui_text(prop, "Pin Panel", "Show the panel on all tabs");
    brna.def_property_update(prop, NC_WINDOW, None);
    prop = brna.def_property(srna, "is_popover", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), PNL_POPOVER as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Popover", "");
}

fn rna_def_uilist(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("UIList", None);
    brna.def_struct_ui_text(srna, "UIList", "UI list containing the elements of a collection");
    brna.def_struct_sdna(srna, "uiList");
    brna.def_struct_refine_func(srna, Some("rna_UIList_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_UIList_register"), Some("rna_UIList_unregister"), None);
    brna.def_struct_system_idprops_func(srna, Some("rna_UIList_idprops"));
    brna.def_struct_flag(srna, STRUCT_NO_DATABLOCK_IDPROPERTIES | STRUCT_PUBLIC_NAMESPACE_INHERIT);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "If this is set, the uilist gets a custom ID, otherwise it takes the name of the class used to define the uilist (for example, if the class name is \"OBJECT_UL_vgroups\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_UL_vgroups\")");
    prop = brna.def_property(srna, "list_id", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_UIList_list_id_get"), Some("rna_UIList_list_id_length"), None);
    brna.def_property_ui_text(prop, "List Name", "Identifier of the list, if any was passed to the \"list_id\" parameter of \"template_list()\"");
    prop = brna.def_property(srna, "layout_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_uilist_layout_type_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "use_filter_show", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter_flag"), UILST_FLT_SHOW as i64);
    brna.def_property_ui_text(prop, "Show Filter", "Show filtering options");
    prop = brna.def_property(srna, "filter_name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("filter_byname"));
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_ui_text(prop, "Filter by Name", "Only show items matching this name (use '*' as wildcard)");
    prop = brna.def_property(srna, "use_filter_invert", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter_flag"), UILST_FLT_EXCLUDE as i64);
    brna.def_property_ui_text(prop, "Invert", "Invert filtering (show hidden items, and vice versa)");
    prop = brna.def_property(srna, "use_filter_sort_alpha", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter_sort_flag"), UILST_FLT_SORT_ALPHA as i64);
    brna.def_property_ui_icon(prop, ICON_SORTALPHA, 0);
    brna.def_property_ui_text(prop, "Sort by Name", "Sort items by their name");
    prop = brna.def_property(srna, "use_filter_sort_reverse", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter_sort_flag"), -2147483648);
    brna.def_property_ui_text(prop, "Reverse", "Reverse the order of shown items");
    prop = brna.def_property(srna, "use_filter_sort_lock", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("filter_sort_flag"), UILST_FLT_SORT_LOCK as i64);
    brna.def_property_ui_text(prop, "Lock Order", "Lock the order of shown items (user cannot change it)");
    func = brna.def_function(srna, "draw_item", None);
    brna.def_function_ui_description(func, "Draw an item in the list (NOTE: when you define your own draw_item function, you may want to check given 'item' is of the right type...)");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Layout to draw the item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take Collection property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_pointer(func, "item", "AnyType", "", "Item of the collection property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_int(func, "icon", 0, 0, INT_MAX, "", "Icon of the item in the collection", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "active_data", "AnyType", "", "Data from which to take property for the active element");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "active_property", None, 0, "", "Identifier of property in active_data, for the active element");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_PYFUNC_REGISTER_OPTIONAL);
    parm = brna.def_int(func, "index", 0, 0, INT_MAX, "", "Index of the item in the collection", 0, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "flt_flag", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(parm, "", "The filter-flag result for this item");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "draw_filter", None);
    brna.def_function_ui_description(func, "Draw filtering options");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "layout", "UILayout", "", "Layout to draw the item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "filter_items", None);
    brna.def_function_ui_description(func, "Filter and/or re-order items of the collection (output filter results in filter_flags, and reorder results in filter_neworder arrays)");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "data", "AnyType", "", "Data from which to take Collection property");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in data, for the collection");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    prop = brna.def_property(func, "filter_flags", PROP_INT, PROP_UNSIGNED);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_array(prop, 1);
    brna.def_property_ui_text(prop, "", "An array of filter flags, one for each item in the collection (NOTE: The upper 16 bits, including FILTER_ITEM, are reserved, only use the lower 16 bits for custom usages)");
    brna.def_function_output(func, prop);
    prop = brna.def_property(func, "filter_neworder", PROP_INT, PROP_UNSIGNED);
    brna.def_property_flag(prop, PROP_DYNAMIC);
    brna.def_property_array(prop, 1);
    brna.def_property_ui_text(prop, "", "An array of indices, one for each item in the collection, mapping the org index to the new one");
    brna.def_function_output(func, prop);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "bitflag_filter_item", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "FILTER_ITEM", "The value of the reserved bitflag 'FILTER_ITEM' (in filter_flags values)");
    brna.def_property_int_funcs(prop, Some("rna_UIList_filter_const_FILTER_ITEM_get"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "bitflag_item_never_show", PROP_INT, PROP_UNSIGNED);
    brna.def_property_ui_text(prop, "ITEM_NEVER_SHOW", "Skip the item from displaying in the list");
    brna.def_property_int_funcs(prop, Some("rna_UIList_item_never_show"), None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

fn rna_def_header(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    srna = brna.def_struct("Header", None);
    brna.def_struct_ui_text(srna, "Header", "Editor header containing UI elements");
    brna.def_struct_sdna(srna, "Header");
    brna.def_struct_refine_func(srna, Some("rna_Header_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_Header_register"), Some("rna_Header_unregister"), None);
    brna.def_struct_flag(srna, STRUCT_PUBLIC_NAMESPACE_INHERIT);
    func = brna.def_function(srna, "draw", None);
    brna.def_function_ui_description(func, "Draw UI elements into the header UI layout");
    brna.def_function_flag(func, FUNC_REGISTER);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("layout"));
    brna.def_property_struct_type(prop, "UILayout");
    brna.def_property_ui_text(prop, "Layout", "Structure of the header in the UI");
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "If this is set, the header gets a custom ID, otherwise it takes the name of the class used to define the header; for example, if the class name is \"OBJECT_HT_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_HT_hello\"");
    prop = brna.def_property(srna, "bl_space_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type->space_type"));
    brna.def_property_enum_items(prop, rna_enum_space_type_items);
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Space Type", "The space where the header is going to be used in");
    prop = brna.def_property(srna, "bl_region_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type->region_type"));
    brna.def_property_enum_default(prop, RGN_TYPE_HEADER);
    brna.def_property_enum_items(prop, rna_enum_region_type_items);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Region Type", "The region where the header is going to be used in (defaults to header region)");
    brna.define_verify_sdna(true);
}

fn rna_def_menu(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    let mut parm: PropId;
    let mut func: FuncId;
    static menu_flag_items: &[EnumPropertyItem] = &[
        item(MenuTypeFlag::SearchOnKeyPress, "SEARCH_ON_KEY_PRESS", 0, "Search on Key Press", "Open a menu search when a key pressed while the menu is open"),
    ];
    srna = brna.def_struct("Menu", None);
    brna.def_struct_ui_text(srna, "Menu", "Editor menu containing buttons");
    brna.def_struct_sdna(srna, "Menu");
    brna.def_struct_refine_func(srna, Some("rna_Menu_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_Menu_register"), Some("rna_Menu_unregister"), None);
    brna.def_struct_translation_context(srna, Some("*"));
    brna.def_struct_flag(srna, STRUCT_PUBLIC_NAMESPACE_INHERIT);
    func = brna.def_function(srna, "poll", None);
    brna.def_function_ui_description(func, "If this method returns a non-null output, then the menu can be drawn");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "draw", None);
    brna.def_function_ui_description(func, "Draw UI elements into the menu UI layout");
    brna.def_function_flag(func, FUNC_REGISTER);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("layout"));
    brna.def_property_struct_type(prop, "UILayout");
    brna.def_property_ui_text(prop, "Layout", "Defines the structure of the menu in the UI");
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "If this is set, the menu gets a custom ID, otherwise it takes the name of the class used to define the menu (for example, if the class name is \"OBJECT_MT_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_MT_hello\")");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->label"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Label", "The menu label");
    prop = brna.def_property(srna, "bl_translation_context", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->translation_context"));
    brna.def_property_string_default(prop, "*");
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    prop = brna.def_property(srna, "bl_description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->description"));
    brna.def_property_string_maxlength(prop, RNA_DYN_DESCR_MAX);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Menu_bl_description_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_clear_flag(prop, PROP_NEVER_NULL);
    prop = brna.def_property(srna, "bl_owner_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->owner_id"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    prop = brna.def_property(srna, "bl_options", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL | PROP_ENUM_FLAG);
    brna.def_property_enum_sdna(prop, None, Some("type->flag"));
    brna.def_property_enum_items(prop, menu_flag_items);
    brna.def_property_ui_text(prop, "Options", "Options for this menu type");
    brna.define_verify_sdna(true);
}

fn rna_def_asset_shelf(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static asset_shelf_flag_items: &[EnumPropertyItem] = &[
        item(ASSET_SHELF_TYPE_FLAG_NO_ASSET_DRAG, "NO_ASSET_DRAG", 0, "No Asset Dragging", "Disable the default asset dragging on drag events. Useful for implementing custom dragging via custom key-map items."),
        item(ASSET_SHELF_TYPE_FLAG_DEFAULT_VISIBLE, "DEFAULT_VISIBLE", 0, "Visible by Default", "Unhide the asset shelf when it's available for the first time, otherwise it will be hidden"),
        item(ASSET_SHELF_TYPE_FLAG_STORE_CATALOGS_IN_PREFS, "STORE_ENABLED_CATALOGS_IN_PREFERENCES", 0, "Store Enabled Catalogs in Preferences", "Store the shelf's enabled catalogs in the preferences rather than the local asset shelf settings"),
        item(ASSET_SHELF_TYPE_FLAG_ACTIVATE_FOR_CONTEXT_MENU, "ACTIVATE_FOR_CONTEXT_MENU", 0, "", "When spawning a context menu for an asset, activate the asset and call `bl_activate_operator` if present, rather than just highlighting the asset"),
    ];
    srna = brna.def_struct("AssetShelf", None);
    brna.def_struct_ui_text(srna, "Asset Shelf", "Regions for quick access to assets");
    brna.def_struct_refine_func(srna, Some("rna_AssetShelf_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_AssetShelf_register"), Some("rna_AssetShelf_unregister"), None);
    brna.def_struct_translation_context(srna, Some("*"));
    brna.def_struct_flag(srna, STRUCT_PUBLIC_NAMESPACE_INHERIT);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "If this is set, the asset gets a custom ID, otherwise it takes the name of the class used to define the asset (for example, if the class name is \"OBJECT_AST_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_AST_hello\")");
    prop = brna.def_property(srna, "bl_space_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type->space_type"));
    brna.def_property_enum_items(prop, rna_enum_space_type_items);
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Space Type", "The space where the asset shelf will show up in. Ignored for popup asset shelves which can be displayed in any space.");
    prop = brna.def_property(srna, "bl_options", PROP_ENUM, PROP_NONE);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL | PROP_ENUM_FLAG);
    brna.def_property_enum_sdna(prop, None, Some("type->flag"));
    brna.def_property_enum_items(prop, asset_shelf_flag_items);
    brna.def_property_ui_text(prop, "Options", "Options for this asset shelf type");
    prop = brna.def_property(srna, "bl_activate_operator", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_AssetShelf_activate_operator_get"), Some("rna_AssetShelf_activate_operator_length"), Some("rna_AssetShelf_activate_operator_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Activate Operator", "Operator to call when activating an item with asset reference properties");
    prop = brna.def_property(srna, "bl_drag_operator", PROP_STRING, PROP_NONE);
    brna.def_property_string_funcs(prop, Some("rna_AssetShelf_drag_operator_get"), Some("rna_AssetShelf_drag_operator_length"), Some("rna_AssetShelf_drag_operator_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Drag Operator", "Operator to call when dragging an item with asset reference properties");
    prop = brna.def_property(srna, "bl_default_preview_size", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("type->default_preview_size"));
    brna.def_property_range(prop, 32.0, 256.0);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Default Preview Size", "Default size of the asset preview thumbnails in pixels");
    for it in rna_enum_id_type_filter_items {
        let item = it;
        let mut prop: PropId = brna.def_property(srna, item.identifier, PROP_BOOLEAN, PROP_NONE);
        brna.def_property_boolean_sdna(prop, None, Some("type->id_types_prefilter"), item.flag);
        brna.def_property_ui_text(prop, item.name, item.description);
        brna.def_property_ui_icon(prop, item.icon, 0);
        brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    }
    let mut parm: PropId;
    let mut func: FuncId;
    func = brna.def_function(srna, "poll", None);
    brna.def_function_ui_description(func, "If this method returns a non-null output, the asset shelf will be visible");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_poll", None);
    brna.def_function_ui_description(func, "Determine if an asset should be visible in the asset shelf. If this method returns a non-null output, the asset will be visible.");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    let ret = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "asset", "AssetRepresentation", "", "The asset to test for visibility");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "get_active_asset", None);
    brna.def_function_ui_description(func, "Return a reference to the asset that should be highlighted as active in the asset shelf");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "asset_reference", "AssetWeakReference", "", "The weak reference to the asset to be highlighted as active, or None");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "draw_context_menu", None);
    brna.def_function_ui_description(func, "Draw UI elements into the context menu UI layout displayed on right click");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "asset", "AssetRepresentation", "", "The active asset");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "layout", "UILayout", "", "The layout to draw into");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    prop = rna_def_asset_library_ui_reference_common(brna, srna, "rna_AssetShelf_asset_library_get", "rna_AssetShelf_asset_library_set");
    brna.def_property_ui_text(prop, "Asset Library", "Choose the asset library to display assets from");
    brna.def_property_update(prop, NC_SPACE | ND_REGIONS_ASSET_SHELF, None);
    prop = brna.def_property(srna, "show_names", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("settings.display_flag"), ASSETSHELF_SHOW_NAMES as i64);
    brna.def_property_ui_text(prop, "Show Names", "Show the asset name together with the preview. Otherwise only the preview will be visible.");
    brna.def_property_update(prop, NC_SPACE | ND_REGIONS_ASSET_SHELF, None);
    prop = brna.def_property(srna, "preview_size", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("settings.preview_size"));
    brna.def_property_range(prop, 24.0, 256.0);
    brna.def_property_int_default_func(prop, Some("rna_AssetShelf_preview_size_default"));
    brna.def_property_ui_text(prop, "Preview Size", "Size of the asset preview thumbnails in pixels");
    brna.def_property_update(prop, NC_SPACE | ND_REGIONS_ASSET_SHELF, None);
    prop = brna.def_property(srna, "search_filter", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("settings.search_string"));
    brna.def_property_ui_text(prop, "Display Filter", "Filter assets by name");
    brna.def_property_flag(prop, PROP_TEXTEDIT_UPDATE);
    brna.def_property_update(prop, NC_SPACE | ND_REGIONS_ASSET_SHELF, None);
}

fn rna_def_file_handler(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("FileHandler", None);
    brna.def_struct_ui_text(srna, "File Handler Type", "Extends functionality to operators that manages files, such as adding drag and drop support");
    brna.def_struct_refine_func(srna, Some("rna_FileHandler_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_FileHandler_register"), Some("rna_FileHandler_unregister"), None);
    brna.def_struct_translation_context(srna, Some("*"));
    brna.def_struct_flag(srna, STRUCT_PUBLIC_NAMESPACE_INHERIT);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "ID Name", "If this is set, the file handler gets a custom ID, otherwise it takes the name of the class used to define the file handler (for example, if the class name is \"OBJECT_FH_hello\", and bl_idname is not set by the script, then bl_idname = \"OBJECT_FH_hello\")");
    prop = brna.def_property(srna, "bl_import_operator", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->import_operator"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Operator", "Operator that can handle import for files with the extensions given in bl_file_extensions");
    prop = brna.def_property(srna, "bl_export_operator", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->export_operator"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Operator", "Operator that can handle export for files with the extensions given in bl_file_extensions");
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->label"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "Label", "The file handler label");
    prop = brna.def_property(srna, "bl_file_extensions", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->file_extensions_str"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_property_ui_text(prop, "File Extensions", "Formatted string of file extensions supported by the file handler, each extension should start with a \".\" and be separated by \";\".\nFor Example: ``\".blend;.ble\"``");
    let mut parm: PropId;
    let mut func: FuncId;
    func = brna.def_function(srna, "poll_drop", None);
    brna.def_function_ui_description(func, "If this method returns True, can be used to handle the drop of a drag-and-drop action");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    let ret = brna.def_boolean(func, "is_usable", false, "", "");
    brna.def_function_return(func, ret);
    parm = brna.def_pointer(func, "context", "Context", "", "The context");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "label_with_extensions", Some("rna_FileHandler_label_with_extensions"));
    brna.def_function_ui_description(func, "Return the label of the file handler with the given ID, with its file extensions");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "idname", None, 64, "", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "result", None, (FH_MAX_FILE_EXTENSIONS_STR + OP_MAX_TYPENAME) + 3, "result", "");
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
}

fn rna_def_layout_panel_state(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("LayoutPanelState", None);
    prop = brna.def_property(srna, "is_open", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), LAYOUT_PANEL_STATE_FLAG_OPEN as i64);
    brna.def_property_ui_text(prop, "Is Open", "");
}

fn rna_def_ui_textbox_state(brna: &mut BlenderRna) {
    let mut srna: StructId = brna.def_struct("TextboxState", None);
    brna.def_struct_sdna(srna, "TextboxState");
    let mut prop: PropId;
    prop = brna.def_property(srna, "visible_lines", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "scroll", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
}

pub fn def_ui(brna: &mut BlenderRna) {
    rna_def_ui_layout(brna);
    rna_def_panel(brna);
    rna_def_uilist(brna);
    rna_def_header(brna);
    rna_def_menu(brna);
    rna_def_asset_shelf(brna);
    rna_def_file_handler(brna);
    rna_def_layout_panel_state(brna);
    rna_def_ui_textbox_state(brna);
}
