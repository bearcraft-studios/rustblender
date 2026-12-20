// SPDX-FileCopyrightText: 2009 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_wm_api.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_window_cursor_items: &[EnumPropertyItem] = &[
    item(WM_CURSOR_DEFAULT, "DEFAULT", 0, "Default", ""),
    item(WM_CURSOR_NONE, "NONE", 0, "None", ""),
    item(WM_CURSOR_WAIT, "WAIT", 0, "Wait", ""),
    item(WM_CURSOR_EDIT, "CROSSHAIR", 0, "Crosshair", ""),
    item(WM_CURSOR_X_MOVE, "MOVE_X", 0, "Move-X", ""),
    item(WM_CURSOR_Y_MOVE, "MOVE_Y", 0, "Move-Y", ""),
    item(WM_CURSOR_KNIFE, "KNIFE", 0, "Knife", ""),
    item(WM_CURSOR_TEXT_EDIT, "TEXT", 0, "Text", ""),
    item(WM_CURSOR_PAINT_BRUSH, "PAINT_BRUSH", 0, "Paint Brush", ""),
    item(WM_CURSOR_PAINT, "PAINT_CROSS", 0, "Paint Cross", ""),
    item(WM_CURSOR_DOT, "DOT", 0, "Dot Cursor", ""),
    item(WM_CURSOR_ERASER, "ERASER", 0, "Eraser", ""),
    item(WM_CURSOR_HAND, "HAND", 0, "Open Hand", ""),
    item(WM_CURSOR_HAND_POINT, "HAND_POINT", 0, "Pointing Hand", ""),
    item(WM_CURSOR_HAND_CLOSED, "HAND_CLOSED", 0, "Closed Hand", ""),
    item(WM_CURSOR_EW_SCROLL, "SCROLL_X", 0, "Scroll-X", ""),
    item(WM_CURSOR_NS_SCROLL, "SCROLL_Y", 0, "Scroll-Y", ""),
    item(WM_CURSOR_NSEW_SCROLL, "SCROLL_XY", 0, "Scroll-XY", ""),
    item(WM_CURSOR_EYEDROPPER, "EYEDROPPER", 0, "Eyedropper", ""),
    item(WM_CURSOR_PICK_AREA, "PICK_AREA", 0, "Pick Area", ""),
    item(WM_CURSOR_STOP, "STOP", 0, "Stop", ""),
    item(WM_CURSOR_COPY, "COPY", 0, "Copy", ""),
    item(WM_CURSOR_CROSS, "CROSS", 0, "Cross", ""),
    item(WM_CURSOR_MUTE, "MUTE", 0, "Mute", ""),
    item(WM_CURSOR_ZOOM_IN, "ZOOM_IN", 0, "Zoom In", ""),
    item(WM_CURSOR_ZOOM_OUT, "ZOOM_OUT", 0, "Zoom Out", ""),
];

fn rna_generic_op_invoke(brna: &mut BlenderRna, func: FuncId, flag: i32) {
    let mut parm: PropId;
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "operator", "Operator", "", "Operator to call");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    if flag & (1 << 0) != 0 {
        parm = brna.def_pointer(func, "event", "Event", "", "Event");
        brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    }
    if flag & (1 << 1) != 0 {
        brna.def_int(func, "width", 300, 0, INT_MAX, "", "Width of the popup", 0, INT_MAX);
    }
    if flag & (1 << 2) != 0 {
        parm = brna.def_enum_flag(func, "result", rna_enum_operator_return_items, OPERATOR_FINISHED, "result", "");
        brna.def_function_return(func, parm);
    }
}

pub fn api_window(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "cursor_warp", Some("WM_cursor_warp"));
    parm = brna.def_int(func, "x", 0, INT_MIN, INT_MAX, "", "", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "y", 0, INT_MIN, INT_MAX, "", "", INT_MIN, INT_MAX);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_ui_description(func, "Set the cursor position");
    func = brna.def_function(srna, "cursor_set", Some("WM_cursor_set"));
    parm = brna.def_property(func, "cursor", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_enum_window_cursor_items);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_ui_description(func, "Set the cursor");
    func = brna.def_function(srna, "cursor_modal_set", Some("WM_cursor_modal_set"));
    parm = brna.def_property(func, "cursor", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_enum_window_cursor_items);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_function_ui_description(func, "Set the cursor, so the previous cursor can be restored");
    func = brna.def_function(srna, "cursor_modal_restore", Some("WM_cursor_modal_restore"));
    brna.def_function_ui_description(func, "Restore the previous cursor after calling ``cursor_modal_set``");
    func = brna.def_function(srna, "event_simulate", Some("rna_Window_event_add_simulate"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_enum(func, "type", rna_enum_event_type_items, 0, "Type", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "value", rna_enum_event_value_items, 0, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "unicode", None, 0, "", "");
    brna.def_parameter_clear_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_int(func, "x", 0, INT_MIN, INT_MAX, "", "", INT_MIN, INT_MAX);
    brna.def_int(func, "y", 0, INT_MIN, INT_MAX, "", "", INT_MIN, INT_MAX);
    brna.def_boolean(func, "shift", false, "Shift", "");
    brna.def_boolean(func, "ctrl", false, "Ctrl", "");
    brna.def_boolean(func, "alt", false, "Alt", "");
    brna.def_boolean(func, "oskey", false, "OS Key", "");
    brna.def_boolean(func, "hyper", false, "Hyper", "");
    parm = brna.def_pointer(func, "event", "Event", "Item", "Added key map item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "find_playing_scene", Some("rna_Window_find_playing_scene"));
    brna.def_boolean(func, "scrub", false, "Scrubbing", "Check if time in the scene is being scrubbed");
    parm = brna.def_pointer(func, "scene", "Scene", "Scene", "Scene that is currently playing");
    brna.def_function_return(func, parm);
}

pub fn api_windows(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut param: PropId;
    func = brna.def_function(srna, "find_playing", Some("rna_Windows_find_playing"));
    brna.def_boolean(func, "scrub", false, "Scrubbing", "Check if time in the window is being scrubbed");
    param = brna.def_pointer(func, "window", "Window", "Window", "Window that is currently playing");
    brna.def_function_return(func, param);
}

pub static rna_operator_popup_icon_items: &[EnumPropertyItem] = &[
    item(ui::AlertIcon::None, "NONE", 0, "None", ""),
    item(ui::AlertIcon::Warning, "WARNING", 0, "Warning", ""),
    item(ui::AlertIcon::Question, "QUESTION", 0, "Question", ""),
    item(ui::AlertIcon::Error, "ERROR", 0, "Error", ""),
    item(ui::AlertIcon::Info, "INFO", 0, "Info", ""),
];

pub static rna_button_activation: &[EnumPropertyItem] = &[
    item(ui::ActivationButtonState::Highlight, "HIGHLIGHT", 0, "HIGHLIGHT", ""),
    item(ui::ActivationButtonState::WaitKeyEvent, "WAIT_KEY_EVENT", 0, "WAIT_KEY_EVENT", ""),
    item(ui::ActivationButtonState::NumEditing, "NUM_EDITING", 0, "NUM_EDITING", ""),
    item(ui::ActivationButtonState::TextEditing, "TEXT_EDITING", 0, "TEXT_EDITING", ""),
];

pub fn api_wm(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "fileselect_add", Some("WM_event_add_fileselect"));
    brna.def_function_ui_description(func, "Opens a file selector with an operator.");
    rna_generic_op_invoke(brna, func, 0);
    func = brna.def_function(srna, "modal_handler_add", Some("rna_event_modal_handler_add"));
    brna.def_function_ui_description(func, "Add a modal handler to the window manager, for the given modal operator (called by invoke() with self, just before returning {'RUNNING_MODAL'})");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "operator", "Operator", "", "Operator to call");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    let prop = brna.def_boolean(func, "handle", true, "", "Whether adding the handler was successful");
    brna.def_function_return(func, prop);
    func = brna.def_function(srna, "event_timer_add", Some("rna_event_timer_add"));
    brna.def_function_ui_description(func, "Add a timer to the given window, to generate periodic 'TIMER' events");
    parm = brna.def_property(func, "time_step", PROP_FLOAT, PROP_NONE);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_range(parm, 0.0, FLT_MAX);
    brna.def_property_ui_text(parm, "Time Step", "Interval in seconds between timer events");
    brna.def_pointer(func, "window", "Window", "", "Window to attach the timer to, or None");
    parm = brna.def_pointer(func, "result", "Timer", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "event_timer_remove", Some("rna_event_timer_remove"));
    parm = brna.def_pointer(func, "timer", "Timer", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "gizmo_group_type_ensure", Some("rna_gizmo_group_type_ensure"));
    brna.def_function_ui_description(func, "Activate an existing widget group (when the persistent option isn't set)");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "identifier", None, 0, "", "Gizmo group type name");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "gizmo_group_type_unlink_delayed", Some("rna_gizmo_group_type_unlink_delayed"));
    brna.def_function_ui_description(func, "Unlink a widget group (when the persistent option is set)");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "identifier", None, 0, "", "Gizmo group type name");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "progress_begin", Some("rna_progress_begin"));
    brna.def_function_ui_description(func, "Start progress report");
    parm = brna.def_property(func, "min", PROP_FLOAT, PROP_NONE);
    brna.def_property_ui_text(parm, "min", "any value in range [0,9999]");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "max", PROP_FLOAT, PROP_NONE);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_ui_text(parm, "max", "any value in range [min+1,9998]");
    func = brna.def_function(srna, "progress_update", Some("rna_progress_update"));
    brna.def_function_ui_description(func, "Update the progress feedback");
    parm = brna.def_property(func, "value", PROP_FLOAT, PROP_NONE);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_ui_text(parm, "value", "Any value between min and max as set in progress_begin()");
    func = brna.def_function(srna, "progress_end", Some("rna_progress_end"));
    brna.def_function_ui_description(func, "Terminate progress report");
    func = brna.def_function(srna, "invoke_props_popup", Some("rna_Operator_props_popup"));
    brna.def_function_ui_description(func, "Operator popup invoke (show operator properties and execute it automatically on changes)");
    rna_generic_op_invoke(brna, func, (1 << 0) | (1 << 2));
    func = brna.def_function(srna, "invoke_props_dialog", Some("rna_Operator_props_dialog_popup"));
    brna.def_function_ui_description(func, "Operator dialog (non-autoexec popup) invoke (show operator properties and only execute it on click on OK button)");
    rna_generic_op_invoke(brna, func, (1 << 1) | (1 << 2));
    parm = brna.def_property(func, "title", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(parm, "Title", "Optional text to show as title of the popup");
    parm = brna.def_property(func, "confirm_text", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(parm, "Confirm Text", "Optional text to show instead to the default \"OK\" confirmation button text");
    brna.def_property(func, "cancel_default", PROP_BOOLEAN, PROP_NONE);
    api_ui_item_common_translation(brna, func);
    func = brna.def_function(srna, "invoke_search_popup", Some("rna_Operator_enum_search_invoke"));
    brna.def_function_ui_description(func, "Operator search popup invoke which searches values of the operator's :class:`bpy.types.Operator.bl_property` (which must be an EnumProperty), executing it on confirmation");
    rna_generic_op_invoke(brna, func, 0);
    func = brna.def_function(srna, "invoke_popup", Some("rna_Operator_ui_popup"));
    brna.def_function_ui_description(func, "Operator popup invoke (only shows operator's properties, without executing it)");
    rna_generic_op_invoke(brna, func, (1 << 1) | (1 << 2));
    brna.def_boolean(func, "auto_keymap", false, "Auto Keymap", "Assign accelerator keys to buttons, shown as underlined characters");
    func = brna.def_function(srna, "invoke_confirm", Some("rna_Operator_confirm"));
    brna.def_function_ui_description(func, "Operator confirmation popup (only to let user confirm the execution, no operator properties shown)");
    rna_generic_op_invoke(brna, func, (1 << 0) | (1 << 2));
    parm = brna.def_property(func, "title", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(parm, "Title", "Optional text to show as title of the popup");
    parm = brna.def_property(func, "message", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(parm, "Message", "Optional first line of content text");
    parm = brna.def_property(func, "confirm_text", PROP_STRING, PROP_NONE);
    brna.def_property_ui_text(parm, "Confirm Text", "Optional text to show instead to the default \"OK\" confirmation button text");
    parm = brna.def_property(func, "icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_operator_popup_icon_items);
    brna.def_property_enum_default(parm, ui::AlertIcon::None);
    brna.def_property_ui_text(parm, "Icon", "Optional icon displayed in the dialog");
    api_ui_item_common_translation(brna, func);
    func = brna.def_function(srna, "try_activate_rna_button", Some("rna_WM_try_activate_rna_button"));
    brna.def_function_ui_description(func, "Attempt to activate an button referencing an RNA property. If any other button in the screen is active, it will be deactivated");
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "region", "Region", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "data", "AnyType", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    parm = brna.def_string(func, "property", None, 0, "", "Identifier of property in data");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "state", PROP_ENUM, PROP_NONE);
    brna.def_property_ui_text(parm, "State", "Activation state for button. Some states are specific to certain button types; when an incompatible state is provided, the button will be activated with the 'HIGHLIGHT' state.");
    brna.def_property_enum_items(parm, rna_button_activation);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "warp_cursor_at_button", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_default(parm, true);
    parm = brna.def_property(func, "index", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(parm, "Index", "RNA index of the button when a single member of the referenced RNA property is accessed");
    brna.def_property_int_default(parm, 0);
    parm = brna.def_property(func, "xy", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(parm, "xy", "The center point of the button in window coordinates when successfully activated");
    brna.def_property_array(parm, 2);
    brna.def_parameter_flags(parm, PROP_DYNAMIC, PARM_OUTPUT);
    func = brna.def_function(srna, "popmenu_begin__internal", Some("rna_PopMenuBegin"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "title", None, 0, "", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_enum_icon_items);
    parm = brna.def_pointer(func, "menu", "UIPopupMenu", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "popmenu_end__internal", Some("rna_PopMenuEnd"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "menu", "UIPopupMenu", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR | PARM_REQUIRED);
    func = brna.def_function(srna, "popover_begin__internal", Some("rna_PopoverBegin"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    brna.def_property(func, "ui_units_x", PROP_INT, PROP_UNSIGNED);
    parm = brna.def_pointer(func, "menu", "UIPopover", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    brna.def_boolean(func, "from_active_button", false, "Use Button", "Use the active button for positioning");
    brna.def_boolean(func, "auto_keymap", false, "Auto Keymap", "Assign accelerator keys to buttons, shown as underlined characters");
    func = brna.def_function(srna, "popover_end__internal", Some("rna_PopoverEnd"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "menu", "UIPopover", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR | PARM_REQUIRED);
    brna.def_pointer(func, "keymap", "KeyMap", "Key Map", "Active key map");
    func = brna.def_function(srna, "piemenu_begin__internal", Some("rna_PieMenuBegin"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT | FUNC_USE_REPORTS);
    parm = brna.def_string(func, "title", None, 0, "", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "icon", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_enum_icon_items);
    parm = brna.def_pointer(func, "event", "Event", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    parm = brna.def_pointer(func, "menu_pie", "UIPieMenu", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "piemenu_end__internal", Some("rna_PieMenuEnd"));
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "menu", "UIPieMenu", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR | PARM_REQUIRED);
    func = brna.def_function(srna, "operator_properties_last", Some("rna_WindoManager_operator_properties_last"));
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "operator", None, 0, "", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "OperatorProperties", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    brna.def_function(srna, "print_undo_steps", Some("rna_WindowManager_print_undo_steps"));
    func = brna.def_function(srna, "tag_script_reload", Some("rna_WindowManager_tag_script_reload"));
    brna.def_function_ui_description(func, "Tag for refreshing the interface after scripts have been reloaded");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_property(srna, "is_interface_locked", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(parm, None, Some("runtime->is_interface_locked"), 0);
    brna.def_property_ui_text(parm, "Is Interface Locked", "If true, the interface is currently locked by a running job and data should not be modified from application timers. Otherwise, the running job might conflict with the handler causing unexpected results or even crashes.");
    brna.def_property_clear_flag(parm, PROP_EDITABLE);
}

pub fn api_operator(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "report", Some("rna_Operator_report"));
    parm = brna.def_enum_flag(func, "type", rna_enum_wm_report_items, 0, "Type", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "message", None, 0, "Report Message", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "is_repeat", Some("rna_Operator_is_repeat"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_boolean(func, "result", false, "result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "poll", None);
    brna.def_function_ui_description(func, "Test if the operator can be called or not");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    let prop = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, prop);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "execute", None);
    brna.def_function_ui_description(func, "Execute the operator");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_enum_flag(func, "result", rna_enum_operator_return_items, OPERATOR_FINISHED, "result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "check", None);
    brna.def_function_ui_description(func, "Check the operator settings, return True to signal a change to redraw");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "invoke", None);
    brna.def_function_ui_description(func, "Invoke the operator");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "event", "Event", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_enum_flag(func, "result", rna_enum_operator_return_items, OPERATOR_FINISHED, "result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "modal", None);
    brna.def_function_ui_description(func, "Modal operator function");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "event", "Event", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_enum_flag(func, "result", rna_enum_operator_return_items, OPERATOR_FINISHED, "result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "draw", None);
    brna.def_function_ui_description(func, "Draw function for the operator");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "cancel", None);
    brna.def_function_ui_description(func, "Called when the operator is canceled");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL | FUNC_ALLOW_WRITE);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "description", None);
    brna.def_function_ui_description(func, "Compute a description string that depends on parameters");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    parm = brna.def_string(func, "result", None, 4096, "result", "");
    brna.def_parameter_clear_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    parm = brna.def_pointer(func, "properties", "OperatorProperties", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
}

pub fn api_macro(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "report", Some("rna_Operator_report"));
    parm = brna.def_enum_flag(func, "type", rna_enum_wm_report_items, 0, "Type", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "message", None, 0, "Report Message", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "poll", None);
    brna.def_function_ui_description(func, "Test if the operator can be called or not");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_REGISTER_OPTIONAL);
    let prop = brna.def_boolean(func, "visible", false, "", "");
    brna.def_function_return(func, prop);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    func = brna.def_function(srna, "draw", None);
    brna.def_function_ui_description(func, "Draw function for the operator");
    brna.def_function_flag(func, FUNC_REGISTER_OPTIONAL);
    parm = brna.def_pointer(func, "context", "Context", "", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
}

pub fn api_keyconfig(brna: &mut BlenderRna, _: StructId) {
}

pub fn api_keymap(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "active", Some("rna_keymap_active"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "keymap", "KeyMap", "Key Map", "Active key map");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "restore_to_default", Some("rna_keymap_restore_to_default"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "restore_item_to_default", Some("rna_keymap_restore_item_to_default"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "item", "KeyMapItem", "Item", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
}

pub fn api_keymapitem(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "compare", Some("rna_KeyMapItem_compare"));
    parm = brna.def_pointer(func, "item", "KeyMapItem", "Item", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_boolean(func, "result", false, "Comparison result", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "to_string", Some("rna_KeyMapItem_to_string"));
    brna.def_boolean(func, "compact", false, "Compact", "");
    parm = brna.def_string(func, "result", None, UI_MAX_SHORTCUT_STR, "result", "");
    brna.def_parameter_flags(parm, PROP_THICK_WRAP, 0);
    brna.def_function_output(func, parm);
}

pub fn api_keymapitems(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "new", Some("rna_KeyMap_item_new"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "idname", None, 0, "Operator Identifier", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_event_type_items, 0, "Type", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "value", rna_enum_event_value_items, 0, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "any", false, "Any", "");
    brna.def_int(func, "shift", KM_NOTHING, KM_ANY, KM_MOD_HELD, "Shift", "", KM_ANY, KM_MOD_HELD);
    brna.def_int(func, "ctrl", KM_NOTHING, KM_ANY, KM_MOD_HELD, "Ctrl", "", KM_ANY, KM_MOD_HELD);
    brna.def_int(func, "alt", KM_NOTHING, KM_ANY, KM_MOD_HELD, "Alt", "", KM_ANY, KM_MOD_HELD);
    brna.def_int(func, "oskey", KM_NOTHING, KM_ANY, KM_MOD_HELD, "OS Key", "", KM_ANY, KM_MOD_HELD);
    brna.def_int(func, "hyper", KM_NOTHING, KM_ANY, KM_MOD_HELD, "Hyper", "", KM_ANY, KM_MOD_HELD);
    brna.def_enum(func, "key_modifier", rna_enum_event_type_items, 0, "Key Modifier", "");
    brna.def_enum(func, "direction", rna_enum_event_direction_items, KM_ANY, "Direction", "");
    brna.def_boolean(func, "repeat", false, "Repeat", "When set, accept key-repeat events");
    brna.def_boolean(func, "head", false, "At Head", "Force item to be added at start (not end) of key map so that it doesn't get blocked by an existing key map item");
    parm = brna.def_pointer(func, "item", "KeyMapItem", "Item", "Added key map item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_modal", Some("rna_KeyMap_item_new_modal"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_string(func, "propvalue", None, 0, "Property Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "type", rna_enum_event_type_items, 0, "Type", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_enum(func, "value", rna_enum_event_value_items, 0, "Value", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_boolean(func, "any", false, "Any", "");
    brna.def_int(func, "shift", KM_NOTHING, KM_ANY, KM_MOD_HELD, "Shift", "", KM_ANY, KM_MOD_HELD);
    brna.def_int(func, "ctrl", KM_NOTHING, KM_ANY, KM_MOD_HELD, "Ctrl", "", KM_ANY, KM_MOD_HELD);
    brna.def_int(func, "alt", KM_NOTHING, KM_ANY, KM_MOD_HELD, "Alt", "", KM_ANY, KM_MOD_HELD);
    brna.def_int(func, "oskey", KM_NOTHING, KM_ANY, KM_MOD_HELD, "OS Key", "", KM_ANY, KM_MOD_HELD);
    brna.def_int(func, "hyper", KM_NOTHING, KM_ANY, KM_MOD_HELD, "Hyper", "", KM_ANY, KM_MOD_HELD);
    brna.def_enum(func, "key_modifier", rna_enum_event_type_items, 0, "Key Modifier", "");
    brna.def_enum(func, "direction", rna_enum_event_direction_items, KM_ANY, "Direction", "");
    brna.def_boolean(func, "repeat", false, "Repeat", "When set, accept key-repeat events");
    parm = brna.def_pointer(func, "item", "KeyMapItem", "Item", "Added key map item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "new_from_item", Some("rna_KeyMap_item_new_from_item"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "item", "KeyMapItem", "Item", "Item to use as a reference");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED);
    brna.def_boolean(func, "head", false, "At Head", "");
    parm = brna.def_pointer(func, "result", "KeyMapItem", "Item", "Added key map item");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_KeyMap_item_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "item", "KeyMapItem", "Item", "");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "from_id", Some("WM_keymap_item_find_id"));
    parm = brna.def_property(func, "id", PROP_INT, PROP_NONE);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_property_ui_text(parm, "id", "ID of the item");
    parm = brna.def_pointer(func, "item", "KeyMapItem", "Item", "");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "find_from_operator", Some("rna_KeyMap_item_find_from_operator"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID);
    parm = brna.def_string(func, "idname", None, 0, "Operator Identifier", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "properties", "OperatorProperties", "", "");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_enum_flag(func, "include", rna_enum_event_type_mask_items, EVT_TYPE_MASK_ALL, "Include", "");
    brna.def_enum_flag(func, "exclude", rna_enum_event_type_mask_items, 0, "Exclude", "");
    parm = brna.def_pointer(func, "item", "KeyMapItem", "", "");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "find_match", Some("rna_KeyMap_item_find_match"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "keymap", "KeyMap", "", "The matching keymap");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "item", "KeyMapItem", "", "The matching keymap item");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "KeyMapItem", "", "The keymap item from this keymap which matches the keymap item from the arguments passed in");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "match_event", Some("rna_KeyMap_item_match_event"));
    brna.def_function_flag(func, FUNC_USE_SELF_ID | FUNC_USE_CONTEXT);
    parm = brna.def_pointer(func, "event", "Event", "", "Event to match against");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "item", "KeyMapItem", "", "");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
}

pub fn api_keymaps(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "new", Some("rna_KeyMaps_new"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    brna.def_function_ui_description(func, "Ensure the keymap exists. This will return the one with the given name/space type/region type, or create a new one if it does not exist yet.");
    parm = brna.def_string(func, "name", None, 0, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_enum(func, "space_type", rna_enum_space_type_items, SPACE_EMPTY, "Space Type", "");
    brna.def_enum(func, "region_type", rna_enum_region_type_items, RGN_TYPE_WINDOW, "Region Type", "");
    brna.def_boolean(func, "modal", false, "Modal", "Keymap for modal operators. Modal keymaps are not supported for :class:`KeyConfigs.addons`.");
    brna.def_boolean(func, "tool", false, "Tool", "Keymap for active tools");
    parm = brna.def_pointer(func, "keymap", "KeyMap", "Key Map", "Added key map");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_KeyMaps_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "keymap", "KeyMap", "Key Map", "Removed key map");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "clear", Some("rna_KeyMaps_clear"));
    brna.def_function_ui_description(func, "Remove all keymaps.");
    func = brna.def_function(srna, "find", Some("rna_KeyMaps_find"));
    parm = brna.def_string(func, "name", None, 0, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_enum(func, "space_type", rna_enum_space_type_items, SPACE_EMPTY, "Space Type", "");
    brna.def_enum(func, "region_type", rna_enum_region_type_items, RGN_TYPE_WINDOW, "Region Type", "");
    parm = brna.def_pointer(func, "keymap", "KeyMap", "Key Map", "Corresponding key map");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "find_match", Some("rna_KeyMaps_find_match"));
    parm = brna.def_pointer(func, "keymap", "KeyMap", "Key Map", "The key map for comparison");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "result", "KeyMap", "Key Map", "Corresponding key map");
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "find_modal", Some("rna_KeyMaps_find_modal"));
    parm = brna.def_string(func, "name", None, 0, "Operator Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "keymap", "KeyMap", "Key Map", "Corresponding key map");
    brna.def_function_return(func, parm);
}

pub fn api_keyconfigs(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "new", Some("rna_KeyConfig_new"));
    parm = brna.def_string(func, "name", None, 0, "Name", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_pointer(func, "keyconfig", "KeyConfig", "Key Configuration", "Added key configuration");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, 0);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "remove", Some("rna_KeyConfig_remove"));
    brna.def_function_flag(func, FUNC_USE_REPORTS);
    parm = brna.def_pointer(func, "keyconfig", "KeyConfig", "Key Configuration", "Removed key configuration");
    brna.def_parameter_flags(parm, PROP_NEVER_NULL, PARM_REQUIRED | PARM_RNAPTR);
    brna.def_parameter_clear_flags(parm, PROP_THICK_WRAP, 0);
    func = brna.def_function(srna, "find_item_from_operator", Some("rna_KeyConfig_find_item_from_operator"));
    brna.def_function_flag(func, FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "idname", None, 0, "Operator Identifier", "");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_property(func, "context", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(parm, rna_enum_operator_context_items);
    parm = brna.def_pointer(func, "properties", "OperatorProperties", "", "");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_enum_flag(func, "include", rna_enum_event_type_mask_items, EVT_TYPE_MASK_ALL, "Include", "");
    brna.def_enum_flag(func, "exclude", rna_enum_event_type_mask_items, 0, "Exclude", "");
    parm = brna.def_pointer(func, "keymap", "KeyMap", "", "");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR | PARM_OUTPUT);
    parm = brna.def_pointer(func, "item", "KeyMapItem", "", "");
    brna.def_parameter_flags(parm, 0, PARM_RNAPTR);
    brna.def_function_return(func, parm);
    func = brna.def_function(srna, "update", Some("rna_KeyConfig_update"));
    brna.def_boolean(func, "keep_properties", false, "Keep Properties", "Operator properties are kept to allow the operators to be registered again in the future");
}

pub fn api_asset_library_loading_status(brna: &mut BlenderRna, srna: StructId) {
    let mut func: FuncId;
    let mut parm: PropId;
    func = brna.def_function(srna, "asset_library_status_begin_loading", Some("rna_asset_library_status_begin_loading"));
    brna.def_function_ui_description(func, "Inform the asset system that the asset library at the given URL is being loaded.");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "library_url", None, 0, "URL", "The URL identifying the asset library being loaded");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_float(func, "timeout", 0.3, 0.0, f32::MAX, "Timeout", "Maximum time in seconds after which the asset library loading will be considered cancelled, if no further status reporting is done (e.g. by repeated calls to `asset_library_status_ping_still_loading()`).", 0.0, f32::MAX);
    func = brna.def_function(srna, "asset_library_status_ping_still_loading", Some("rna_asset_library_status_ping_still_loading"));
    brna.def_function_ui_description(func, "Inform the asset system that the loading is still ongoing. Call this regularly to prevent the loading status to timeout.");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "library_url", None, 0, "URL", "The URL identifying the asset library being loaded");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_library_status_ping_metafiles_in_place", Some("rna_asset_library_status_ping_metafiles_in_place"));
    brna.def_function_ui_description(func, "Inform the asset system that the asset meta files (_asset-library-meta.json, asset-listing.json, blender_assets.cats.txt) are in place and ready to be loaded");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "library_url", None, 0, "URL", "The URL identifying the asset library being loaded");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_library_status_ping_loaded_new_pages", Some("rna_asset_library_status_ping_loaded_new_pages"));
    brna.def_function_ui_description(func, "Inform the asset system that new content");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "library_url", None, 0, "URL", "The URL identifying the asset library being loaded");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_library_status_ping_loaded_new_preview", Some("rna_asset_library_status_ping_loaded_new_preview"));
    brna.def_function_ui_description(func, "Inform the asset system that a new preview is available and ready for display");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "preview_full_path", None, 0, "URL", "The full path (not URL!) pointing to the asset preview that should be available now");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_library_status_ping_asset_file_progress", Some("rna_asset_library_status_ping_asset_file_progress"));
    brna.def_function_ui_description(func, "Inform the asset system about the current progress of an asset file.");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "absolute_file_url", None, 0, "URL", "The absolute URL this file was downloaded from");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "size_written_high", 0, 0, INT_MAX, "Size Written to Disk (high bits)", "The high 31 bits of the number of bytes written to disk (after uncompressing the download data, if needed)", 0, 0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_int(func, "size_written_low", 0, 0, INT_MAX, "Size Written to Disk (low bits)", "The low 31 bits of the number of bytes written to disk (after uncompressing the download data, if needed)", 0, 0);
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_library_status_ping_asset_file_succeeded", Some("rna_asset_library_status_ping_asset_file_succeeded"));
    brna.def_function_ui_description(func, "Inform the asset system that a single asset file download has finished successfully.");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "library_url", None, 0, "URL", "The URL identifying the asset library being loaded");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "absolute_file_url", None, 0, "URL", "The absolute URL this file was downloaded from");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "local_file_abspath", None, 0, "Local Path", "The absolute path this file was downloaded to");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_library_status_ping_asset_file_failed", Some("rna_asset_library_status_ping_asset_file_failed"));
    brna.def_function_ui_description(func, "Inform the asset system that a single asset file download has stopped because of some failure.");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    parm = brna.def_string(func, "library_url", None, 0, "URL", "The URL identifying the asset library being loaded");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "absolute_file_url", None, 0, "URL", "The absolute URL this file was downloaded from");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    parm = brna.def_string(func, "local_file_abspath", None, 0, "Local Path", "The absolute path this file was supposed to be downloaded to");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_library_status_ping_finished_download_queue", Some("rna_asset_library_status_ping_finished_download_queue"));
    brna.def_function_ui_description(func, "Inform the asset system that there are no more pending asset file downloads for any asset library.");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
    func = brna.def_function(srna, "asset_library_status_finished_loading", Some("rna_asset_library_status_finished_loading"));
    brna.def_function_ui_description(func, "Inform the asset system that the asset library at the given URL has successfully finished loading.");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "library_url", None, 0, "URL", "The URL identifying the asset library being loaded");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    func = brna.def_function(srna, "asset_library_status_failed_loading", Some("rna_asset_library_status_failed_loading"));
    brna.def_function_ui_description(func, "Inform the asset system that the asset library at the given URL failed loading, and should be aborted.");
    brna.def_function_flag(func, FUNC_NO_SELF);
    parm = brna.def_string(func, "library_url", None, 0, "URL", "The URL identifying the asset library being loaded");
    brna.def_parameter_flags(parm, 0, PARM_REQUIRED);
    brna.def_string(func, "message", None, 0, "Message", "An error message to show to users");
    func = brna.def_function(srna, "register_node_group_operators", Some("rna_register_node_group_operators"));
    brna.def_function_ui_description(func, "Trigger manual re-registration of node group operators. Useful in background mode where this doesn't happen automatically.");
    brna.def_function_flag(func, FUNC_NO_SELF | FUNC_USE_CONTEXT);
}
