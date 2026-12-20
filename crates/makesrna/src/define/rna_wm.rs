// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_wm.cc (v5.3.1): the definitions, converted by
// crates/makesrna/tools/convert.py (change it or tools/by_hand, not this file).

#[allow(clippy::wildcard_imports)]
use super::prelude::*;

pub static rna_enum_wm_job_type_items: &[EnumPropertyItem] = &[
    item(WM_JOB_TYPE_RENDER, "RENDER", 0, "Regular rendering", ""),
    item(WM_JOB_TYPE_RENDER_PREVIEW, "RENDER_PREVIEW", 0, "Rendering previews", ""),
    item(WM_JOB_TYPE_OBJECT_BAKE, "OBJECT_BAKE", 0, "Object Baking", ""),
    item(WM_JOB_TYPE_COMPOSITE, "COMPOSITE", 0, "Compositing", ""),
    item(WM_JOB_TYPE_SHADER_COMPILATION, "SHADER_COMPILATION", 0, "Shader compilation", ""),
];

pub static rna_enum_event_type_items: &[EnumPropertyItem] = &[
    item(0, "NONE", 0, "", ""),
    item(LEFTMOUSE, "LEFTMOUSE", 0, "Left Mouse", "LMB"),
    item(MIDDLEMOUSE, "MIDDLEMOUSE", 0, "Middle Mouse", "MMB"),
    item(RIGHTMOUSE, "RIGHTMOUSE", 0, "Right Mouse", "RMB"),
    item(BUTTON4MOUSE, "BUTTON4MOUSE", 0, "Button4 Mouse", "MB4"),
    item(BUTTON5MOUSE, "BUTTON5MOUSE", 0, "Button5 Mouse", "MB5"),
    item(BUTTON6MOUSE, "BUTTON6MOUSE", 0, "Button6 Mouse", "MB6"),
    item(BUTTON7MOUSE, "BUTTON7MOUSE", 0, "Button7 Mouse", "MB7"),
    item_opt(0, "", 0, None, None),
    item(TABLET_STYLUS, "PEN", 0, "Pen", ""),
    item(TABLET_ERASER, "ERASER", 0, "Eraser", ""),
    item_opt(0, "", 0, None, None),
    item(MOUSEMOVE, "MOUSEMOVE", 0, "Mouse Move", "MsMov"),
    item(INBETWEEN_MOUSEMOVE, "INBETWEEN_MOUSEMOVE", 0, "In-between Move", "MsSubMov"),
    item(MOUSEPAN, "TRACKPADPAN", 0, "Mouse/Trackpad Pan", "MsPan"),
    item(MOUSEZOOM, "TRACKPADZOOM", 0, "Mouse/Trackpad Zoom", "MsZoom"),
    item(MOUSEROTATE, "MOUSEROTATE", 0, "Mouse/Trackpad Rotate", "MsRot"),
    item(MOUSESMARTZOOM, "MOUSESMARTZOOM", 0, "Mouse/Trackpad Smart Zoom", "MsSmartZoom"),
    item_opt(0, "", 0, None, None),
    item(WHEELUPMOUSE, "WHEELUPMOUSE", 0, "Wheel Up", "WhUp"),
    item(WHEELDOWNMOUSE, "WHEELDOWNMOUSE", 0, "Wheel Down", "WhDown"),
    item(WHEELINMOUSE, "WHEELINMOUSE", 0, "Wheel In", "WhIn"),
    item(WHEELOUTMOUSE, "WHEELOUTMOUSE", 0, "Wheel Out", "WhOut"),
    item(WHEELLEFTMOUSE, "WHEELLEFTMOUSE", 0, "Wheel Left", "WhLeft"),
    item(WHEELRIGHTMOUSE, "WHEELRIGHTMOUSE", 0, "Wheel Right", "WhRight"),
    item_opt(0, "", 0, None, None),
    item(EVT_AKEY, "A", 0, "A", ""),
    item(EVT_BKEY, "B", 0, "B", ""),
    item(EVT_CKEY, "C", 0, "C", ""),
    item(EVT_DKEY, "D", 0, "D", ""),
    item(EVT_EKEY, "E", 0, "E", ""),
    item(EVT_FKEY, "F", 0, "F", ""),
    item(EVT_GKEY, "G", 0, "G", ""),
    item(EVT_HKEY, "H", 0, "H", ""),
    item(EVT_IKEY, "I", 0, "I", ""),
    item(EVT_JKEY, "J", 0, "J", ""),
    item(EVT_KKEY, "K", 0, "K", ""),
    item(EVT_LKEY, "L", 0, "L", ""),
    item(EVT_MKEY, "M", 0, "M", ""),
    item(EVT_NKEY, "N", 0, "N", ""),
    item(EVT_OKEY, "O", 0, "O", ""),
    item(EVT_PKEY, "P", 0, "P", ""),
    item(EVT_QKEY, "Q", 0, "Q", ""),
    item(EVT_RKEY, "R", 0, "R", ""),
    item(EVT_SKEY, "S", 0, "S", ""),
    item(EVT_TKEY, "T", 0, "T", ""),
    item(EVT_UKEY, "U", 0, "U", ""),
    item(EVT_VKEY, "V", 0, "V", ""),
    item(EVT_WKEY, "W", 0, "W", ""),
    item(EVT_XKEY, "X", 0, "X", ""),
    item(EVT_YKEY, "Y", 0, "Y", ""),
    item(EVT_ZKEY, "Z", 0, "Z", ""),
    item_opt(0, "", 0, None, None),
    item(EVT_ZEROKEY, "ZERO", 0, "0", ""),
    item(EVT_ONEKEY, "ONE", 0, "1", ""),
    item(EVT_TWOKEY, "TWO", 0, "2", ""),
    item(EVT_THREEKEY, "THREE", 0, "3", ""),
    item(EVT_FOURKEY, "FOUR", 0, "4", ""),
    item(EVT_FIVEKEY, "FIVE", 0, "5", ""),
    item(EVT_SIXKEY, "SIX", 0, "6", ""),
    item(EVT_SEVENKEY, "SEVEN", 0, "7", ""),
    item(EVT_EIGHTKEY, "EIGHT", 0, "8", ""),
    item(EVT_NINEKEY, "NINE", 0, "9", ""),
    item_opt(0, "", 0, None, None),
    item(EVT_LEFTCTRLKEY, "LEFT_CTRL", 0, "Left Ctrl", "CtrlL"),
    item(EVT_LEFTALTKEY, "LEFT_ALT", 0, "Left Alt", "AltL"),
    item(EVT_LEFTSHIFTKEY, "LEFT_SHIFT", 0, "Left Shift", "ShiftL"),
    item(EVT_RIGHTALTKEY, "RIGHT_ALT", 0, "Right Alt", "AltR"),
    item(EVT_RIGHTCTRLKEY, "RIGHT_CTRL", 0, "Right Ctrl", "CtrlR"),
    item(EVT_RIGHTSHIFTKEY, "RIGHT_SHIFT", 0, "Right Shift", "ShiftR"),
    item_opt(0, "", 0, None, None),
    item(EVT_OSKEY, "OSKEY", 0, "OS Key", "Cmd"),
    item(EVT_HYPER, "HYPER", 0, "Hyper", "Hyp"),
    item(EVT_APPKEY, "APP", 0, "Application", "App"),
    item(EVT_GRLESSKEY, "GRLESS", 0, "Grless", ""),
    item(EVT_ESCKEY, "ESC", 0, "Esc", ""),
    item(EVT_TABKEY, "TAB", 0, "Tab", ""),
    item(EVT_RETKEY, "RET", 0, "Return", "Enter"),
    item(EVT_SPACEKEY, "SPACE", 0, "Space Bar", "Spacebar"),
    item(EVT_LINEFEEDKEY, "LINE_FEED", 0, "Line Feed", ""),
    item(EVT_BACKSPACEKEY, "BACK_SPACE", 0, "Backspace", "BkSpace"),
    item(EVT_DELKEY, "DEL", 0, "Delete", "Del"),
    item(EVT_SEMICOLONKEY, "SEMI_COLON", 0, ";", ""),
    item(EVT_PERIODKEY, "PERIOD", 0, ".", ""),
    item(EVT_COMMAKEY, "COMMA", 0, ",", ""),
    item(EVT_QUOTEKEY, "QUOTE", 0, "\"", ""),
    item(EVT_ACCENTGRAVEKEY, "ACCENT_GRAVE", 0, "`", ""),
    item(EVT_MINUSKEY, "MINUS", 0, "-", ""),
    item(EVT_PLUSKEY, "PLUS", 0, "+", ""),
    item(EVT_SLASHKEY, "SLASH", 0, "/", ""),
    item(EVT_BACKSLASHKEY, "BACK_SLASH", 0, "\\", ""),
    item(EVT_EQUALKEY, "EQUAL", 0, "=", ""),
    item(EVT_LEFTBRACKETKEY, "LEFT_BRACKET", 0, "[", ""),
    item(EVT_RIGHTBRACKETKEY, "RIGHT_BRACKET", 0, "]", ""),
    item(EVT_LEFTARROWKEY, "LEFT_ARROW", 0, "Left Arrow", "←"),
    item(EVT_DOWNARROWKEY, "DOWN_ARROW", 0, "Down Arrow", "↓"),
    item(EVT_RIGHTARROWKEY, "RIGHT_ARROW", 0, "Right Arrow", "→"),
    item(EVT_UPARROWKEY, "UP_ARROW", 0, "Up Arrow", "↑"),
    item(EVT_PAD2, "NUMPAD_2", 0, "Numpad 2", "Pad2"),
    item(EVT_PAD4, "NUMPAD_4", 0, "Numpad 4", "Pad4"),
    item(EVT_PAD6, "NUMPAD_6", 0, "Numpad 6", "Pad6"),
    item(EVT_PAD8, "NUMPAD_8", 0, "Numpad 8", "Pad8"),
    item(EVT_PAD1, "NUMPAD_1", 0, "Numpad 1", "Pad1"),
    item(EVT_PAD3, "NUMPAD_3", 0, "Numpad 3", "Pad3"),
    item(EVT_PAD5, "NUMPAD_5", 0, "Numpad 5", "Pad5"),
    item(EVT_PAD7, "NUMPAD_7", 0, "Numpad 7", "Pad7"),
    item(EVT_PAD9, "NUMPAD_9", 0, "Numpad 9", "Pad9"),
    item(EVT_PADPERIOD, "NUMPAD_PERIOD", 0, "Numpad .", "Pad."),
    item(EVT_PADSLASHKEY, "NUMPAD_SLASH", 0, "Numpad /", "Pad/"),
    item(EVT_PADASTERKEY, "NUMPAD_ASTERIX", 0, "Numpad *", "Pad*"),
    item(EVT_PAD0, "NUMPAD_0", 0, "Numpad 0", "Pad0"),
    item(EVT_PADMINUS, "NUMPAD_MINUS", 0, "Numpad -", "Pad-"),
    item(EVT_PADENTER, "NUMPAD_ENTER", 0, "Numpad Enter", "PadEnter"),
    item(EVT_PADPLUSKEY, "NUMPAD_PLUS", 0, "Numpad +", "Pad+"),
    item(EVT_F1KEY, "F1", 0, "F1", ""),
    item(EVT_F2KEY, "F2", 0, "F2", ""),
    item(EVT_F3KEY, "F3", 0, "F3", ""),
    item(EVT_F4KEY, "F4", 0, "F4", ""),
    item(EVT_F5KEY, "F5", 0, "F5", ""),
    item(EVT_F6KEY, "F6", 0, "F6", ""),
    item(EVT_F7KEY, "F7", 0, "F7", ""),
    item(EVT_F8KEY, "F8", 0, "F8", ""),
    item(EVT_F9KEY, "F9", 0, "F9", ""),
    item(EVT_F10KEY, "F10", 0, "F10", ""),
    item(EVT_F11KEY, "F11", 0, "F11", ""),
    item(EVT_F12KEY, "F12", 0, "F12", ""),
    item(EVT_F13KEY, "F13", 0, "F13", ""),
    item(EVT_F14KEY, "F14", 0, "F14", ""),
    item(EVT_F15KEY, "F15", 0, "F15", ""),
    item(EVT_F16KEY, "F16", 0, "F16", ""),
    item(EVT_F17KEY, "F17", 0, "F17", ""),
    item(EVT_F18KEY, "F18", 0, "F18", ""),
    item(EVT_F19KEY, "F19", 0, "F19", ""),
    item(EVT_F20KEY, "F20", 0, "F20", ""),
    item(EVT_F21KEY, "F21", 0, "F21", ""),
    item(EVT_F22KEY, "F22", 0, "F22", ""),
    item(EVT_F23KEY, "F23", 0, "F23", ""),
    item(EVT_F24KEY, "F24", 0, "F24", ""),
    item(EVT_PAUSEKEY, "PAUSE", 0, "Pause", ""),
    item(EVT_INSERTKEY, "INSERT", 0, "Insert", "Ins"),
    item(EVT_HOMEKEY, "HOME", 0, "Home", ""),
    item(EVT_PAGEUPKEY, "PAGE_UP", 0, "Page Up", "PgUp"),
    item(EVT_PAGEDOWNKEY, "PAGE_DOWN", 0, "Page Down", "PgDown"),
    item(EVT_ENDKEY, "END", 0, "End", ""),
    item_opt(0, "", 0, None, None),
    item(EVT_MEDIAPLAY, "MEDIA_PLAY", 0, "Media Play/Pause", "⏯"),
    item(EVT_MEDIASTOP, "MEDIA_STOP", 0, "Media Stop", "⏹"),
    item(EVT_MEDIAFIRST, "MEDIA_FIRST", 0, "Media First", "⏮"),
    item(EVT_MEDIALAST, "MEDIA_LAST", 0, "Media Last", "⏭"),
    item_opt(0, "", 0, None, None),
    item(KM_TEXTINPUT, "TEXTINPUT", 0, "Text Input", "TxtIn"),
    item_opt(0, "", 0, None, None),
    item(WINDEACTIVATE, "WINDOW_DEACTIVATE", 0, "Window Deactivate", ""),
    item(TIMER, "TIMER", 0, "Timer", "Tmr"),
    item(TIMER0, "TIMER0", 0, "Timer 0", "Tmr0"),
    item(TIMER1, "TIMER1", 0, "Timer 1", "Tmr1"),
    item(TIMER2, "TIMER2", 0, "Timer 2", "Tmr2"),
    item(TIMERJOBS, "TIMER_JOBS", 0, "Timer Jobs", "TmrJob"),
    item(TIMERAUTOSAVE, "TIMER_AUTOSAVE", 0, "Timer Autosave", "TmrSave"),
    item(TIMERREPORT, "TIMER_REPORT", 0, "Timer Report", "TmrReport"),
    item(TIMERREGION, "TIMERREGION", 0, "Timer Region", "TmrReg"),
    item_opt(0, "", 0, None, None),
    item(NDOF_MOTION, "NDOF_MOTION", 0, "NDOF Motion", "NdofMov"),
    item(NDOF_BUTTON_MENU, "NDOF_BUTTON_MENU", 0, "NDOF Menu", "NdofMenu"),
    item(NDOF_BUTTON_FIT, "NDOF_BUTTON_FIT", 0, "NDOF Fit", "NdofFit"),
    item(NDOF_BUTTON_TOP, "NDOF_BUTTON_TOP", 0, "NDOF Top", "Ndof↑"),
    item(NDOF_BUTTON_BOTTOM, "NDOF_BUTTON_BOTTOM", 0, "NDOF Bottom", "Ndof↓"),
    item(NDOF_BUTTON_LEFT, "NDOF_BUTTON_LEFT", 0, "NDOF Left", "Ndof←"),
    item(NDOF_BUTTON_RIGHT, "NDOF_BUTTON_RIGHT", 0, "NDOF Right", "Ndof→"),
    item(NDOF_BUTTON_FRONT, "NDOF_BUTTON_FRONT", 0, "NDOF Front", "NdofFront"),
    item(NDOF_BUTTON_BACK, "NDOF_BUTTON_BACK", 0, "NDOF Back", "NdofBack"),
    item(NDOF_BUTTON_ISO1, "NDOF_BUTTON_ISO1", 0, "NDOF Isometric 1", "NdofIso1"),
    item(NDOF_BUTTON_ISO2, "NDOF_BUTTON_ISO2", 0, "NDOF Isometric 2", "NdofIso2"),
    item(NDOF_BUTTON_ROLL_CW, "NDOF_BUTTON_ROLL_CW", 0, "NDOF Roll CW", "NdofRCW"),
    item(NDOF_BUTTON_ROLL_CCW, "NDOF_BUTTON_ROLL_CCW", 0, "NDOF Roll CCW", "NdofRCCW"),
    item(NDOF_BUTTON_SPIN_CW, "NDOF_BUTTON_SPIN_CW", 0, "NDOF Spin CW", "NdofSCW"),
    item(NDOF_BUTTON_SPIN_CCW, "NDOF_BUTTON_SPIN_CCW", 0, "NDOF Spin CCW", "NdofSCCW"),
    item(NDOF_BUTTON_TILT_CW, "NDOF_BUTTON_TILT_CW", 0, "NDOF Tilt CW", "NdofTCW"),
    item(NDOF_BUTTON_TILT_CCW, "NDOF_BUTTON_TILT_CCW", 0, "NDOF Tilt CCW", "NdofTCCW"),
    item(NDOF_BUTTON_ROTATE, "NDOF_BUTTON_ROTATE", 0, "NDOF Rotate", "NdofRot"),
    item(NDOF_BUTTON_PANZOOM, "NDOF_BUTTON_PANZOOM", 0, "NDOF Pan/Zoom", "NdofPanZoom"),
    item(NDOF_BUTTON_DOMINANT, "NDOF_BUTTON_DOMINANT", 0, "NDOF Dominant", "NdofDom"),
    item(NDOF_BUTTON_PLUS, "NDOF_BUTTON_PLUS", 0, "NDOF Plus", "Ndof+"),
    item(NDOF_BUTTON_MINUS, "NDOF_BUTTON_MINUS", 0, "NDOF Minus", "Ndof-"),
    item(NDOF_BUTTON_V1, "NDOF_BUTTON_V1", 0, "NDOF View 1", "NdofView1"),
    item(NDOF_BUTTON_V2, "NDOF_BUTTON_V2", 0, "NDOF View 2", "NdofView2"),
    item(NDOF_BUTTON_V3, "NDOF_BUTTON_V3", 0, "NDOF View 3", "NdofView3"),
    item(NDOF_BUTTON_SAVE_V1, "NDOF_BUTTON_SAVE_V1", 0, "NDOF Save View 1", "NdofSaveView1"),
    item(NDOF_BUTTON_SAVE_V2, "NDOF_BUTTON_SAVE_V2", 0, "NDOF Save View 2", "NdofSaveView2"),
    item(NDOF_BUTTON_SAVE_V3, "NDOF_BUTTON_SAVE_V3", 0, "NDOF Save View 3", "NdofSaveView3"),
    item(NDOF_BUTTON_1, "NDOF_BUTTON_1", 0, "NDOF Button 1", "NdofB1"),
    item(NDOF_BUTTON_2, "NDOF_BUTTON_2", 0, "NDOF Button 2", "NdofB2"),
    item(NDOF_BUTTON_3, "NDOF_BUTTON_3", 0, "NDOF Button 3", "NdofB3"),
    item(NDOF_BUTTON_4, "NDOF_BUTTON_4", 0, "NDOF Button 4", "NdofB4"),
    item(NDOF_BUTTON_5, "NDOF_BUTTON_5", 0, "NDOF Button 5", "NdofB5"),
    item(NDOF_BUTTON_6, "NDOF_BUTTON_6", 0, "NDOF Button 6", "NdofB6"),
    item(NDOF_BUTTON_7, "NDOF_BUTTON_7", 0, "NDOF Button 7", "NdofB7"),
    item(NDOF_BUTTON_8, "NDOF_BUTTON_8", 0, "NDOF Button 8", "NdofB8"),
    item(NDOF_BUTTON_9, "NDOF_BUTTON_9", 0, "NDOF Button 9", "NdofB9"),
    item(NDOF_BUTTON_10, "NDOF_BUTTON_10", 0, "NDOF Button 10", "NdofB10"),
    item(NDOF_BUTTON_11, "NDOF_BUTTON_11", 0, "NDOF Button 11", "NdofB11"),
    item(NDOF_BUTTON_12, "NDOF_BUTTON_12", 0, "NDOF Button 12", "NdofB12"),
    item(EVT_ACTIONZONE_AREA, "ACTIONZONE_AREA", 0, "ActionZone Area", "AZone Area"),
    item(EVT_ACTIONZONE_REGION, "ACTIONZONE_REGION", 0, "ActionZone Region", "AZone Region"),
    item(EVT_ACTIONZONE_REGION_QUAD, "ACTIONZONE_REGION_QUAD", 0, "ActionZone Quad", "AZone Quad"),
    item(EVT_ACTIONZONE_FULLSCREEN, "ACTIONZONE_FULLSCREEN", 0, "ActionZone Fullscreen", "AZone FullScr"),
    item(EVT_XR_ACTION, "XR_ACTION", 0, "XR Action", ""),
];

pub static rna_enum_event_value_items: &[EnumPropertyItem] = &[
    item(KM_ANY, "ANY", 0, "Any", ""),
    item(KM_PRESS, "PRESS", 0, "Press", ""),
    item(KM_RELEASE, "RELEASE", 0, "Release", ""),
    item(KM_CLICK, "CLICK", 0, "Click", ""),
    item(KM_DBL_CLICK, "DOUBLE_CLICK", 0, "Double Click", ""),
    item(KM_PRESS_DRAG, "CLICK_DRAG", 0, "Drag", ""),
    item(KM_NOTHING, "NOTHING", 0, "Nothing", ""),
];

pub static rna_enum_event_direction_items: &[EnumPropertyItem] = &[
    item(KM_ANY, "ANY", 0, "Any", ""),
    item(KM_DIRECTION_N, "NORTH", 0, "North", ""),
    item(KM_DIRECTION_NE, "NORTH_EAST", 0, "North-East", ""),
    item(KM_DIRECTION_E, "EAST", 0, "East", ""),
    item(KM_DIRECTION_SE, "SOUTH_EAST", 0, "South-East", ""),
    item(KM_DIRECTION_S, "SOUTH", 0, "South", ""),
    item(KM_DIRECTION_SW, "SOUTH_WEST", 0, "South-West", ""),
    item(KM_DIRECTION_W, "WEST", 0, "West", ""),
    item(KM_DIRECTION_NW, "NORTH_WEST", 0, "North-West", ""),
];

pub(crate) static rna_enum_ndof_motion_progress_items: &[EnumPropertyItem] = &[
    item(P_STARTING, "STARTING", 0, "Starting", ""),
    item(P_IN_PROGRESS, "IN_PROGRESS", 0, "In progress", ""),
    item(P_FINISHING, "FINISHING", 0, "Finishing", ""),
];

pub static rna_enum_keymap_propvalue_items: &[EnumPropertyItem] = &[
    item(0, "NONE", 0, "", ""),
];

pub static rna_enum_event_type_mask_items: &[EnumPropertyItem] = &[
    item(EVT_TYPE_MASK_KEYBOARD_MODIFIER, "KEYBOARD_MODIFIER", 0, "Keyboard Modifier", ""),
    item(EVT_TYPE_MASK_KEYBOARD, "KEYBOARD", 0, "Keyboard", ""),
    item(EVT_TYPE_MASK_MOUSE_WHEEL, "MOUSE_WHEEL", 0, "Mouse Wheel", ""),
    item(EVT_TYPE_MASK_MOUSE_GESTURE, "MOUSE_GESTURE", 0, "Mouse Gesture", ""),
    item(EVT_TYPE_MASK_MOUSE_BUTTON, "MOUSE_BUTTON", 0, "Mouse Button", ""),
    item(EVT_TYPE_MASK_MOUSE, "MOUSE", 0, "Mouse", ""),
    item(EVT_TYPE_MASK_NDOF, "NDOF", 0, "NDOF", ""),
    item(EVT_TYPE_MASK_ACTIONZONE, "ACTIONZONE", 0, "Action Zone", ""),
];

pub static rna_enum_operator_type_flag_items: &[EnumPropertyItem] = &[
    item(OPTYPE_REGISTER, "REGISTER", 0, "Register", "Display in the info window and support the redo toolbar panel"),
    item(OPTYPE_UNDO, "UNDO", 0, "Undo", "Push an undo event when the operator returns `FINISHED` (needed for operator redo, mandatory if the operator modifies Blender data)"),
    item(OPTYPE_UNDO_GROUPED, "UNDO_GROUPED", 0, "Grouped Undo", "Push a single undo event for repeated instances of this operator"),
    item(OPTYPE_BLOCKING, "BLOCKING", 0, "Blocking", "Block anything else from using the cursor"),
    item(OPTYPE_MACRO, "MACRO", 0, "Macro", "Use to check if an operator is a macro"),
    item(OPTYPE_GRAB_CURSOR_XY, "GRAB_CURSOR", 0, "Grab Pointer", "Use so the operator grabs the mouse focus, enables wrapping when continuous grab is enabled"),
    item(OPTYPE_GRAB_CURSOR_X, "GRAB_CURSOR_X", 0, "Grab Pointer X", "Grab, only warping the X axis"),
    item(OPTYPE_GRAB_CURSOR_Y, "GRAB_CURSOR_Y", 0, "Grab Pointer Y", "Grab, only warping the Y axis"),
    item(OPTYPE_DEPENDS_ON_CURSOR, "DEPENDS_ON_CURSOR", 0, "Depends on Cursor", "The initial cursor location is used, when running from a menus or buttons the user is prompted to place the cursor before beginning the operation"),
    item(OPTYPE_PRESET, "PRESET", 0, "Preset", "Display a preset button with the operators settings"),
    item(OPTYPE_INTERNAL, "INTERNAL", 0, "Internal", "Removes the operator from search results"),
    item(OPTYPE_MODAL_PRIORITY, "MODAL_PRIORITY", 0, "Modal Priority", "Handle events before other modal operators without this option. Use with caution, do not modify data that other modal operators assume is unchanged during their operation."),
];

pub static rna_enum_operator_return_items: &[EnumPropertyItem] = &[
    item(OPERATOR_RUNNING_MODAL, "RUNNING_MODAL", 0, "Running Modal", "Keep the operator running with blender"),
    item(OPERATOR_CANCELLED, "CANCELLED", 0, "Cancelled", "The operator exited without doing anything, so no undo entry should be pushed"),
    item(OPERATOR_FINISHED, "FINISHED", 0, "Finished", "The operator exited after completing its action"),
    item(OPERATOR_PASS_THROUGH, "PASS_THROUGH", 0, "Pass Through", "Do nothing and pass the event on"),
    item(OPERATOR_INTERFACE, "INTERFACE", 0, "Interface", "Handled but not executed (popup menus)"),
];

pub static rna_enum_operator_property_tag_items: &[EnumPropertyItem] = &[
    item(OP_PROP_TAG_ADVANCED, "ADVANCED", 0, "Advanced", "The property is advanced so UI is suggested to hide it"),
];

pub static rna_enum_wm_report_items: &[EnumPropertyItem] = &[
    item(RPT_DEBUG, "DEBUG", 0, "Debug", ""),
    item(RPT_INFO, "INFO", 0, "Info", ""),
    item(RPT_OPERATOR, "OPERATOR", 0, "Operator", ""),
    item(RPT_PROPERTY, "PROPERTY", 0, "Property", ""),
    item(RPT_WARNING, "WARNING", 0, "Warning", ""),
    item(RPT_ERROR, "ERROR", 0, "Error", ""),
    item(RPT_ERROR_INVALID_INPUT, "ERROR_INVALID_INPUT", 0, "Invalid Input", ""),
    item(RPT_ERROR_INVALID_CONTEXT, "ERROR_INVALID_CONTEXT", 0, "Invalid Context", ""),
    item(RPT_ERROR_OUT_OF_MEMORY, "ERROR_OUT_OF_MEMORY", 0, "Out of Memory", ""),
];

fn rna_def_operator_options_runtime(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("OperatorOptions", None);
    brna.def_struct_ui_text(srna, "Operator Options", "Runtime options");
    brna.def_struct_sdna(srna, "wmOperator");
    prop = brna.def_property(srna, "is_grab_cursor", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), OP_IS_MODAL_GRAB_CURSOR as i64);
    brna.def_property_ui_text(prop, "Grab Cursor", "True when the cursor is grabbed");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_invoke", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), OP_IS_INVOKE as i64);
    brna.def_property_ui_text(prop, "Invoke", "True when invoked (even if only the execute callbacks available)");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_repeat", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), OP_IS_REPEAT as i64);
    brna.def_property_ui_text(prop, "Repeat", "True when run from the 'Adjust Last Operation' panel");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "is_repeat_last", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), OP_IS_REPEAT_LAST as i64);
    brna.def_property_ui_text(prop, "Repeat Call", "True when run from the operator 'Repeat Last'");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    prop = brna.def_property(srna, "use_cursor_region", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), OP_IS_MODAL_CURSOR_REGION as i64);
    brna.def_property_ui_text(prop, "Focus Region", "Enable to use the region under the cursor for modal execution");
}

fn rna_def_operator_common(brna: &mut BlenderRna, srna: StructId) {
    let mut prop: PropId;
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Operator_name_get"), Some("rna_Operator_name_length"), None);
    brna.def_property_ui_text(prop, "Name", "");
    prop = brna.def_property(srna, "properties", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "OperatorProperties");
    brna.def_property_ui_text(prop, "Properties", "");
    brna.def_property_pointer_funcs(prop, Some("rna_Operator_properties_get"), None, None, None);
    prop = brna.def_property(srna, "has_reports", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Operator_has_reports_get"), None);
    brna.def_property_ui_text(prop, "Has Reports", "Operator has a set of reports (warnings and errors) from last execution");
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->idname"));
    brna.def_property_string_maxlength(prop, OP_MAX_TYPENAME);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Operator_bl_idname_set"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "bl_label", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->name"));
    brna.def_property_string_maxlength(prop, OP_MAX_TYPENAME);
    brna.def_property_string_funcs(prop, None, None, Some("rna_Operator_bl_label_set"));
    brna.def_property_flag(prop, PROP_REGISTER);
    prop = brna.def_property(srna, "bl_translation_context", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->translation_context"));
    brna.def_property_string_maxlength(prop, BKE_ST_MAXNAME);
    brna.def_property_string_funcs(prop, Some("rna_Operator_bl_translation_context_get"), Some("rna_Operator_bl_translation_context_length"), Some("rna_Operator_bl_translation_context_set"));
    brna.def_property_string_default(prop, "Operator");
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    prop = brna.def_property(srna, "bl_description", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->description"));
    brna.def_property_string_maxlength(prop, RNA_DYN_DESCR_MAX);
    brna.def_property_string_funcs(prop, Some("rna_Operator_bl_description_get"), Some("rna_Operator_bl_description_length"), Some("rna_Operator_bl_description_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    prop = brna.def_property(srna, "bl_undo_group", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("type->undo_group"));
    brna.def_property_string_maxlength(prop, OP_MAX_TYPENAME);
    brna.def_property_string_funcs(prop, Some("rna_Operator_bl_undo_group_get"), Some("rna_Operator_bl_undo_group_length"), Some("rna_Operator_bl_undo_group_set"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    prop = brna.def_property(srna, "bl_options", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type->flag"));
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL | PROP_ENUM_FLAG);
    brna.def_property_enum_items(prop, rna_enum_operator_type_flag_items);
    brna.def_property_ui_text(prop, "Options", "Options for this operator type");
    prop = brna.def_property(srna, "bl_cursor_pending", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type->cursor_pending"));
    brna.def_property_enum_items(prop, rna_enum_window_cursor_items);
    brna.def_property_flag(prop, PROP_REGISTER_OPTIONAL);
    brna.def_property_ui_text(prop, "Idle Cursor", "Cursor to use when waiting for the user to select a location to activate the operator (when ``bl_options`` has ``DEPENDS_ON_CURSOR`` set)");
}

fn rna_def_operator(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Operator", None);
    brna.def_struct_ui_text(srna, "Operator", "Storage of an operator being executed, or registered after execution");
    brna.def_struct_sdna(srna, "wmOperator");
    brna.def_struct_refine_func(srna, Some("rna_Operator_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_Operator_register"), Some("rna_Operator_unregister"), Some("rna_Operator_instance"));
    brna.def_struct_translation_context(srna, Some("Operator"));
    brna.def_struct_flag(srna, STRUCT_PUBLIC_NAMESPACE_INHERIT);
    rna_def_operator_common(brna, srna);
    prop = brna.def_property(srna, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "UILayout");
    brna.def_property_pointer_funcs(prop, Some("rna_Operator_layout_get"), None, None, None);
    prop = brna.def_property(srna, "options", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "OperatorOptions");
    brna.def_property_pointer_funcs(prop, Some("rna_Operator_options_get"), None, None, None);
    brna.def_property_ui_text(prop, "Options", "Runtime options");
    prop = brna.def_property(srna, "macros", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("macro"), None);
    brna.def_property_struct_type(prop, "Macro");
    brna.def_property_ui_text(prop, "Macros", "");
    api_operator(brna, srna);
    srna = brna.def_struct("OperatorProperties", None);
    brna.def_struct_ui_text(srna, "Operator Properties", "Input properties of an operator");
    brna.def_struct_refine_func(srna, Some("rna_OperatorProperties_refine"));
    brna.def_struct_idprops_func(srna, Some("rna_OperatorProperties_idprops"));
    brna.def_struct_system_idprops_func(srna, Some("rna_OperatorProperties_idprops"));
    brna.def_struct_property_tags(srna, rna_enum_operator_property_tag_items);
    brna.def_struct_flag(srna, STRUCT_NO_DATABLOCK_IDPROPERTIES | STRUCT_NO_CONTEXT_WITHOUT_OWNER_ID);
}

fn rna_def_macro_operator(brna: &mut BlenderRna) {
    let mut srna: StructId;
    srna = brna.def_struct("Macro", None);
    brna.def_struct_ui_text(srna, "Macro Operator", "Storage of a macro operator being executed, or registered after execution");
    brna.def_struct_sdna(srna, "wmOperator");
    brna.def_struct_refine_func(srna, Some("rna_MacroOperator_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_MacroOperator_register"), Some("rna_Operator_unregister"), Some("rna_Operator_instance"));
    brna.def_struct_translation_context(srna, Some("Operator"));
    brna.def_struct_flag(srna, STRUCT_PUBLIC_NAMESPACE_INHERIT);
    rna_def_operator_common(brna, srna);
    api_macro(brna, srna);
}

fn rna_def_operator_type_macro(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("OperatorMacro", None);
    brna.def_struct_ui_text(srna, "Operator Macro", "Storage of a sub operator in a macro after it has been added");
    brna.def_struct_sdna(srna, "wmOperatorTypeMacro");
    prop = brna.def_property(srna, "properties", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "OperatorProperties");
    brna.def_property_ui_text(prop, "Properties", "");
    brna.def_property_pointer_funcs(prop, Some("rna_OperatorMacro_properties_get"), None, None, None);
}

fn rna_def_operator_utils(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("OperatorMousePath", Some("PropertyGroup"));
    brna.def_struct_ui_text(srna, "Operator Mouse Path", "Mouse path values for operators that record such paths");
    prop = brna.def_property(srna, "loc", PROP_FLOAT, PROP_XYZ);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_array(prop, 2);
    brna.def_property_ui_text(prop, "Location", "Mouse location");
    prop = brna.def_property(srna, "time", PROP_FLOAT, PROP_NONE);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_ui_text(prop, "Time", "Time of mouse location");
}

fn rna_def_operator_filelist_element(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("OperatorFileListElement", Some("PropertyGroup"));
    brna.def_struct_ui_text(srna, "Operator File List Element", "");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_FILENAME);
    brna.def_property_string_maxlength(prop, FILE_MAX);
    brna.def_property_flag(prop, PROP_IDPROPERTY);
    brna.def_property_ui_text(prop, "Name", "Name of a file or directory within a file list");
}

fn rna_def_event_ndof_motion(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("NDOFMotionEventData", None);
    brna.def_struct_ui_text(srna, "NDOF Motion Data", "NDOF motion data for window manager events");
    prop = brna.def_property(srna, "translation", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_NDOFMotionEventData_translation_get"), None, None);
    brna.def_property_ui_text(prop, "Translation", "The translation of this motion event. The range on each axis is [-1 to 1], before being multiplied by the sensitivity preference. This is typically scaled by the time-delta before use.");
    prop = brna.def_property(srna, "rotation", PROP_FLOAT, PROP_XYZ);
    brna.def_property_array(prop, 3);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_NDOFMotionEventData_rotation_get"), None, None);
    brna.def_property_ui_text(prop, "Rotation", "Axis-angle rotation of this motion event. The vector magnitude is the angle where 1.0 represents 360 degrees. The angle is typically scaled by the time-delta before use.");
    prop = brna.def_property(srna, "progress", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_ndof_motion_progress_items);
    brna.def_property_enum_funcs(prop, Some("rna_NDOFMotionEventData_progress_get"), None, None);
    brna.def_property_ui_text(prop, "Progress", "Indicates the gesture phase");
    prop = brna.def_property(srna, "time_delta", PROP_FLOAT, PROP_TIME);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_NDOFMotionEventData_time_delta_get"), None, None);
    brna.def_property_ui_text(prop, "Time Delta", "Time since previous motion event (in seconds)");
}

fn rna_def_event(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Event", None);
    brna.def_struct_ui_text(srna, "Event", "Window Manager Event");
    brna.def_struct_sdna(srna, "wmEvent");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "ascii", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Event_ascii_get"), Some("rna_Event_ascii_length"), None);
    brna.def_property_ui_text(prop, "ASCII", "Single ASCII character for this event");
    prop = brna.def_property(srna, "unicode", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Event_unicode_get"), Some("rna_Event_unicode_length"), None);
    brna.def_property_ui_text(prop, "Unicode", "Single unicode character for this event");
    prop = brna.def_property(srna, "value", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("val"));
    brna.def_property_enum_items(prop, rna_enum_event_value_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Value", "The type of event, only applies to some");
    prop = brna.def_property(srna, "value_prev", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("prev_val"));
    brna.def_property_enum_items(prop, rna_enum_event_value_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Previous Value", "The type of event, only applies to some");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_event_type_items);
    brna.def_property_translation_context(prop, Some("UI_Events_KeyMaps"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Type", "");
    prop = brna.def_property(srna, "type_prev", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("prev_type"));
    brna.def_property_enum_items(prop, rna_enum_event_type_items);
    brna.def_property_translation_context(prop, Some("UI_Events_KeyMaps"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Previous Type", "");
    prop = brna.def_property(srna, "direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("direction"));
    brna.def_property_enum_items(prop, rna_enum_event_direction_items);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Direction", "The direction (only applies to drag events)");
    prop = brna.def_property(srna, "is_repeat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Event_is_repeat_get"), None);
    brna.def_property_ui_text(prop, "Is Repeat", "The event is generated by holding a key down");
    prop = brna.def_property(srna, "is_consecutive", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Event_is_consecutive_get"), None);
    brna.def_property_ui_text(prop, "Is Consecutive", "Part of a trackpad or NDOF motion, interrupted by cursor motion, button or key press events");
    prop = brna.def_property(srna, "mouse_x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("xy[0]"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mouse X Position", "The window relative horizontal location of the mouse");
    prop = brna.def_property(srna, "mouse_y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("xy[1]"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mouse Y Position", "The window relative vertical location of the mouse");
    prop = brna.def_property(srna, "mouse_region_x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mval[0]"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mouse X Position", "The region relative horizontal location of the mouse");
    prop = brna.def_property(srna, "mouse_region_y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("mval[1]"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mouse Y Position", "The region relative vertical location of the mouse");
    prop = brna.def_property(srna, "mouse_prev_x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("prev_xy[0]"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mouse Previous X Position", "The window relative horizontal location of the mouse");
    prop = brna.def_property(srna, "mouse_prev_y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("prev_xy[1]"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mouse Previous Y Position", "The window relative vertical location of the mouse");
    prop = brna.def_property(srna, "mouse_prev_press_x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("prev_press_xy[0]"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mouse Previous X Press Position", "The window relative horizontal location of the last press event");
    prop = brna.def_property(srna, "mouse_prev_press_y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("prev_press_xy[1]"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Mouse Previous Y Press Position", "The window relative vertical location of the last press event");
    prop = brna.def_property(srna, "pressure", PROP_FLOAT, PROP_FACTOR);
    brna.def_property_float_default(prop, 1.0);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_Event_pressure_get"), None, None);
    brna.def_property_ui_text(prop, "Tablet Pressure", "The pressure of the tablet or 1.0 if no tablet present");
    prop = brna.def_property(srna, "tilt", PROP_FLOAT, PROP_XYZ_LENGTH);
    brna.def_property_array(prop, 2);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_float_funcs(prop, Some("rna_Event_tilt_get"), None, None);
    brna.def_property_ui_text(prop, "Tablet Tilt", "The pressure of the tablet or zeroes if no tablet present");
    prop = brna.def_property(srna, "is_tablet", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_Event_is_tablet_get"), None);
    brna.def_property_ui_text(prop, "Is Tablet", "The event has tablet data");
    prop = brna.def_property(srna, "is_mouse_absolute", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("tablet.is_motion_absolute"), 1);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Absolute Motion", "The last motion event was an absolute input");
    prop = brna.def_property(srna, "ndof_motion", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "NDOFMotionEventData");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, Some("rna_Event_ndof_motion_get"), None, None, None);
    brna.def_property_ui_text(prop, "NDOF motion", "NDOF motion event data");
    prop = brna.def_property(srna, "xr", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "XrEventData");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_pointer_funcs(prop, Some("rna_Event_xr_get"), None, None, None);
    brna.def_property_ui_text(prop, "XR", "XR event data");
    prop = brna.def_property(srna, "shift", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier"), KM_SHIFT as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Shift", "True when the Shift key is held");
    brna.def_property_translation_context(prop, Some("WindowManager"));
    prop = brna.def_property(srna, "ctrl", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier"), KM_CTRL as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Ctrl", "True when the Ctrl key is held");
    prop = brna.def_property(srna, "alt", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier"), KM_ALT as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Alt", "True when the Alt/Option key is held");
    prop = brna.def_property(srna, "oskey", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier"), KM_OSKEY as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "OS Key", "True when the Cmd key is held");
    prop = brna.def_property(srna, "hyper", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("modifier"), KM_HYPER as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Hyper", "True when the Hyper key is held");
    brna.define_verify_sdna(true);
}

fn rna_def_timer(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Timer", None);
    brna.def_struct_ui_text(srna, "Timer", "Window event timer");
    brna.def_struct_sdna(srna, "wmTimer");
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "time_step", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("time_step"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Time Step", "");
    prop = brna.def_property(srna, "time_delta", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("time_delta"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Delta", "Time since last step in seconds");
    prop = brna.def_property(srna, "time_duration", PROP_FLOAT, PROP_NONE);
    brna.def_property_float_sdna(prop, None, Some("time_duration"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Delta", "Time since the timer started seconds");
    brna.define_verify_sdna(true);
}

fn rna_def_popup_menu_wrapper(brna: &mut BlenderRna, rna_type: &'static str, c_type: &'static str, layout_get_fn: &'static str) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct(rna_type, None);
    brna.def_struct_ui_text(srna, rna_type, "");
    brna.def_struct_sdna(srna, c_type);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "layout", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "UILayout");
    brna.def_property_pointer_funcs(prop, Some(layout_get_fn), None, None, None);
    brna.define_verify_sdna(true);
}

fn rna_def_popupmenu(brna: &mut BlenderRna) {
    rna_def_popup_menu_wrapper(brna, "UIPopupMenu", "ui::PopupMenu", "rna_PopupMenu_layout_get");
}

fn rna_def_popovermenu(brna: &mut BlenderRna) {
    rna_def_popup_menu_wrapper(brna, "UIPopover", "ui::Popover", "rna_PopoverMenu_layout_get");
}

fn rna_def_piemenu(brna: &mut BlenderRna) {
    rna_def_popup_menu_wrapper(brna, "UIPieMenu", "ui::PieMenu", "rna_PieMenu_layout_get");
}

fn rna_def_window_stereo3d(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Stereo3dDisplay", None);
    brna.def_struct_sdna(srna, "Stereo3dFormat");
    brna.def_struct_ui_text(srna, "Stereo 3D Display", "Settings for stereo 3D display");
    prop = brna.def_property(srna, "display_mode", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_stereo3d_display_items);
    brna.def_property_ui_text(prop, "Display Mode", "");
    prop = brna.def_property(srna, "anaglyph_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_stereo3d_anaglyph_type_items);
    brna.def_property_ui_text(prop, "Anaglyph Type", "");
    prop = brna.def_property(srna, "interlace_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_items(prop, rna_enum_stereo3d_interlace_type_items);
    brna.def_property_ui_text(prop, "Interlace Type", "");
    prop = brna.def_property(srna, "use_interlace_swap", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), S3D_INTERLACE_SWAP as i64);
    brna.def_property_ui_text(prop, "Swap Left/Right", "Swap left and right stereo channels");
    prop = brna.def_property(srna, "use_sidebyside_crosseyed", PROP_BOOLEAN, PROP_BOOLEAN as i32);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), S3D_SIDEBYSIDE_CROSSEYED as i64);
    brna.def_property_ui_text(prop, "Cross-Eyed", "Right eye should see left image and vice versa");
}

fn rna_def_window(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Window", None);
    brna.def_struct_ui_text(srna, "Window", "Open window");
    brna.def_struct_sdna(srna, "wmWindow");
    prop = brna.def_property(srna, "parent", PROP_POINTER, PROP_NONE);
    brna.def_property_ui_text(prop, "Parent Window", "Active workspace and scene follow this window");
    rna_def_window_stereo3d(brna);
    prop = brna.def_property(srna, "scene", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
    brna.def_property_pointer_funcs(prop, None, Some("rna_Window_scene_set"), None, None);
    brna.def_property_ui_text(prop, "Scene", "Active scene to be edited in the window");
    brna.def_property_flag(prop, PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_Window_scene_update"));
    prop = brna.def_property(srna, "global_areas", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("global_areas.areabase"), None);
    brna.def_property_struct_type(prop, "Area");
    brna.def_property_ui_text(prop, "Areas", "Areas at the edges of the window that are not part of the flexible screen layout (such as top and status bar)");
    prop = brna.def_property(srna, "workspace", PROP_POINTER, PROP_NONE);
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "WorkSpace");
    brna.def_property_ui_text(prop, "Workspace", "Active workspace showing in the window");
    brna.def_property_pointer_funcs(prop, Some("rna_Window_workspace_get"), Some("rna_Window_workspace_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_Window_workspace_update"));
    prop = brna.def_property(srna, "screen", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "Screen");
    brna.def_property_ui_text(prop, "Screen", "Active workspace screen showing in the window");
    brna.def_property_pointer_funcs(prop, Some("rna_Window_screen_get"), Some("rna_Window_screen_set"), None, Some("rna_Window_screen_assign_poll"));
    brna.def_property_translation_context(prop, Some("Screen"));
    brna.def_property_flag(prop, PROP_NEVER_NULL | PROP_EDITABLE | PROP_CONTEXT_UPDATE);
    brna.def_property_update(prop, 0, Some("rna_workspace_screen_update"));
    prop = brna.def_property(srna, "view_layer", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "ViewLayer");
    brna.def_property_pointer_funcs(prop, Some("rna_Window_view_layer_get"), Some("rna_Window_view_layer_set"), None, None);
    brna.def_property_ui_text(prop, "Active View Layer", "The active workspace view layer showing in the window");
    brna.def_property_flag(prop, PROP_EDITABLE | PROP_NEVER_NULL);
    brna.def_property_update(prop, NC_SCREEN | ND_LAYER, None);
    prop = brna.def_property(srna, "x", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("posx"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "X Position", "Horizontal location of the window");
    prop = brna.def_property(srna, "y", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("posy"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Y Position", "Vertical location of the window");
    prop = brna.def_property(srna, "width", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("sizex"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Width", "Window width");
    prop = brna.def_property(srna, "height", PROP_INT, PROP_UNSIGNED);
    brna.def_property_int_sdna(prop, None, Some("sizey"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Height", "Window height");
    prop = brna.def_property(srna, "stereo_3d_display", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("stereo3d_format"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_struct_type(prop, "Stereo3dDisplay");
    brna.def_property_ui_text(prop, "Stereo 3D Display", "Settings for stereo 3D display");
    prop = brna.def_property(srna, "support_hdr_color", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Support HDR Color", "The window has a HDR graphics buffer that wide gamut and high dynamic range colors can be written to, in extended sRGB color space.");
    brna.def_property_boolean_funcs(prop, Some("rna_Window_support_hdr_color_get"), None);
    prop = brna.def_property(srna, "modal_operators", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Operator");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_collection_funcs(prop, Some("rna_Window_modal_operators_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_Window_modal_operators_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Modal Operators", "A list of currently running modal operators");
    api_window(brna, srna);
}

fn rna_def_windows(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    brna.def_property_srna(cprop, "Windows");
    srna = brna.def_struct("Windows", None);
    brna.def_struct_sdna(srna, "wmWindowManager");
    brna.def_struct_ui_text(srna, "Windows", "Collection of windows");
    api_windows(brna, srna);
}

fn rna_def_wm_keyconfigs(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    let mut prop: PropId;
    brna.def_property_srna(cprop, "KeyConfigurations");
    srna = brna.def_struct("KeyConfigurations", None);
    brna.def_struct_sdna(srna, "wmWindowManager");
    brna.def_struct_ui_text(srna, "KeyConfigs", "Collection of KeyConfigs");
    prop = brna.def_property(srna, "active", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "KeyConfig");
    brna.def_property_pointer_funcs(prop, Some("rna_WindowManager_active_keyconfig_get"), Some("rna_WindowManager_active_keyconfig_set"), None, None);
    brna.def_property_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Active KeyConfig", "Active key configuration (preset)");
    prop = brna.def_property(srna, "default", PROP_POINTER, PROP_NEVER_NULL as i32);
    brna.def_property_pointer_funcs(prop, Some("rna_WindowManager_default_keyconfig_get"), None, None, None);
    brna.def_property_struct_type(prop, "KeyConfig");
    brna.def_property_ui_text(prop, "Default Key Configuration", "Default builtin key configuration");
    prop = brna.def_property(srna, "addon", PROP_POINTER, PROP_NEVER_NULL as i32);
    brna.def_property_struct_type(prop, "KeyConfig");
    brna.def_property_pointer_funcs(prop, Some("rna_WindowManager_addon_keyconfig_get"), None, None, None);
    brna.def_property_ui_text(prop, "Add-on Key Configuration", "Key configuration that can be extended by add-ons, and is added to the active configuration when handling events");
    prop = brna.def_property(srna, "user", PROP_POINTER, PROP_NEVER_NULL as i32);
    brna.def_property_struct_type(prop, "KeyConfig");
    brna.def_property_pointer_funcs(prop, Some("rna_WindowManager_user_keyconfig_get"), None, None, None);
    brna.def_property_ui_text(prop, "User Key Configuration", "Final key configuration that combines keymaps from the active and add-on configurations, and can be edited by the user");
    api_keyconfigs(brna, srna);
}

fn rna_def_report(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("Report", None);
    brna.def_struct_sdna(srna, "Report");
    brna.def_struct_ui_text(srna, "Report", "Report entry");
    prop = brna.def_property(srna, "session_uid", PROP_INT, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_int_funcs(prop, Some("rna_Report_session_uid_get"), None, None);
    brna.def_property_ui_text(prop, "Session UID", "Unique per-session report identifier");
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_wm_report_items);
    brna.def_property_enum_funcs(prop, Some("rna_Report_type_get"), None, None);
    brna.def_property_ui_text(prop, "Type", "Report type (severity)");
    prop = brna.def_property(srna, "message", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_string_funcs(prop, Some("rna_Report_message_get"), Some("rna_Report_message_length"), None);
    brna.def_property_ui_text(prop, "Message", "Report message text");
}

fn rna_def_windowmanager(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("WindowManager", Some("ID"));
    brna.def_struct_ui_text(srna, "Window Manager", "Window manager data-block defining open windows and other user interface data");
    brna.def_struct_clear_flag(srna, STRUCT_ID_REFCOUNT);
    brna.def_struct_sdna(srna, "wmWindowManager");
    prop = brna.def_property(srna, "operators", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Operator");
    brna.def_property_collection_funcs(prop, Some("rna_WindowManager_operators_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Operators", "Operator registry");
    prop = brna.def_property(srna, "reports", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Report");
    brna.def_property_collection_funcs(prop, Some("rna_WindowManager_reports_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Reports", "Collection of reports");
    prop = brna.def_property(srna, "windows", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "Window");
    brna.def_property_ui_text(prop, "Windows", "Open windows");
    rna_def_windows(brna, prop);
    prop = brna.def_property(srna, "keyconfigs", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "KeyConfig");
    brna.def_property_collection_funcs(prop, Some("rna_WindowManager_keyconfigs_begin"), Some("rna_iterator_listbase_next"), Some("rna_iterator_listbase_end"), Some("rna_iterator_listbase_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Key Configurations", "Registered key configurations");
    rna_def_wm_keyconfigs(brna, prop);
    prop = brna.def_property(srna, "undo_stack", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "UndoStack");
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Undo Stack", "Read-only access to the undo stack");
    brna.def_property_pointer_funcs(prop, Some("rna_WindowManager_undo_stack_get"), None, None, None);
    prop = brna.def_property(srna, "xr_session_settings", PROP_POINTER, PROP_NONE);
    brna.def_property_pointer_sdna(prop, None, Some("xr.session_settings"));
    brna.def_property_flag(prop, PROP_NEVER_NULL);
    brna.def_property_ui_text(prop, "XR Session Settings", "");
    prop = brna.def_property(srna, "xr_session_state", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "XrSessionState");
    brna.def_property_pointer_funcs(prop, Some("rna_WindowManager_xr_session_state_get"), None, None, None);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "XR Session State", "Runtime state information about the VR session");
    prop = brna.def_property(srna, "extensions_updates", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Extensions Updates", "Number of extensions with available update");
    brna.def_property_update(prop, 0, Some("rna_WindowManager_extensions_statusbar_update"));
    prop = brna.def_property(srna, "extensions_blocked", PROP_INT, PROP_NONE);
    brna.def_property_ui_text(prop, "Extensions Blocked", "Number of installed extensions which are blocked");
    brna.def_property_update(prop, 0, Some("rna_WindowManager_extensions_statusbar_update"));
    prop = brna.def_property(srna, "is_event_handling_break", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_boolean_funcs(prop, Some("rna_WindowManager_is_event_handling_break_get"), None);
    brna.def_property_ui_text(prop, "Event Handling Break", "Remaining events in the queue are delayed until the next main loop iteration");
    api_wm(brna, srna);
    api_asset_library_loading_status(brna, srna);
}

fn rna_def_keymap_items(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    brna.def_property_srna(cprop, "KeyMapItems");
    srna = brna.def_struct("KeyMapItems", None);
    brna.def_struct_sdna(srna, "wmKeyMap");
    brna.def_struct_ui_text(srna, "KeyMap Items", "Collection of keymap items");
    api_keymapitems(brna, srna);
}

fn rna_def_wm_keymaps(brna: &mut BlenderRna, cprop: PropId) {
    let mut srna: StructId;
    brna.def_property_srna(cprop, "KeyMaps");
    srna = brna.def_struct("KeyMaps", None);
    brna.def_struct_sdna(srna, "wmKeyConfig");
    brna.def_struct_ui_text(srna, "Key Maps", "Collection of keymaps");
    api_keymaps(brna, srna);
}

fn rna_def_keyconfig_prefs(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    srna = brna.def_struct("KeyConfigPreferences", None);
    brna.def_struct_ui_text(srna, "Key-Config Preferences", "");
    brna.def_struct_sdna(srna, "wmKeyConfigPref");
    brna.def_struct_refine_func(srna, Some("rna_wmKeyConfigPref_refine"));
    brna.def_struct_register_funcs(srna, Some("rna_wmKeyConfigPref_register"), Some("rna_wmKeyConfigPref_unregister"), None);
    brna.def_struct_system_idprops_func(srna, Some("rna_wmKeyConfigPref_idprops"));
    brna.def_struct_flag(srna, STRUCT_NO_DATABLOCK_IDPROPERTIES);
    brna.define_verify_sdna(false);
    prop = brna.def_property(srna, "bl_idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("idname"));
    brna.def_property_flag(prop, PROP_REGISTER);
    brna.define_verify_sdna(true);
}

fn rna_def_keyconfig(brna: &mut BlenderRna) {
    let mut srna: StructId;
    let mut prop: PropId;
    static map_type_items: &[EnumPropertyItem] = &[
        item(KMI_TYPE_KEYBOARD, "KEYBOARD", 0, "Keyboard", ""),
        item(KMI_TYPE_MOUSE, "MOUSE", 0, "Mouse", ""),
        item(KMI_TYPE_NDOF, "NDOF", 0, "NDOF", ""),
        item(KMI_TYPE_TEXTINPUT, "TEXTINPUT", 0, "Text Input", ""),
        item(KMI_TYPE_TIMER, "TIMER", 0, "Timer", ""),
    ];
    srna = brna.def_struct("KeyConfig", None);
    brna.def_struct_sdna(srna, "wmKeyConfig");
    brna.def_struct_ui_text(srna, "Key Configuration", "Input configuration, including keymaps");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("idname"));
    brna.def_property_ui_text(prop, "Name", "Name of the key configuration");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "keymaps", PROP_COLLECTION, PROP_NONE);
    brna.def_property_struct_type(prop, "KeyMap");
    brna.def_property_ui_text(prop, "Key Maps", "Key maps configured as part of this configuration");
    rna_def_wm_keymaps(brna, prop);
    prop = brna.def_property(srna, "is_user_defined", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYCONF_USER as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "User Defined", "Indicates that a keyconfig was defined by the user");
    prop = brna.def_property(srna, "preferences", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "KeyConfigPreferences");
    brna.def_property_pointer_funcs(prop, Some("rna_wmKeyConfig_preferences_get"), None, None, None);
    api_keyconfig(brna, srna);
    srna = brna.def_struct("KeyMap", None);
    brna.def_struct_sdna(srna, "wmKeyMap");
    brna.def_struct_ui_text(srna, "Key Map", "Input configuration, including keymaps");
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("idname"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Name", "Name of the key map");
    brna.def_struct_name_property(srna, prop);
    prop = brna.def_property(srna, "bl_owner_id", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("owner_id"));
    brna.def_property_ui_text(prop, "Owner", "Internal owner");
    prop = brna.def_property(srna, "space_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("spaceid"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_space_type_items);
    brna.def_property_ui_text(prop, "Space Type", "Optional space type keymap is associated with");
    prop = brna.def_property(srna, "region_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("regionid"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_enum_items(prop, rna_enum_region_type_items);
    brna.def_property_ui_text(prop, "Region Type", "Optional region type keymap is associated with");
    prop = brna.def_property(srna, "keymap_items", PROP_COLLECTION, PROP_NONE);
    brna.def_property_collection_sdna(prop, None, Some("items"), None);
    brna.def_property_struct_type(prop, "KeyMapItem");
    brna.def_property_ui_text(prop, "Items", "Items in the keymap, linking an operator to an input event");
    rna_def_keymap_items(brna, prop);
    prop = brna.def_property(srna, "is_user_modified", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYMAP_USER_MODIFIED as i64);
    brna.def_property_ui_text(prop, "User Defined", "Keymap is defined by the user");
    prop = brna.def_property(srna, "is_modal", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYMAP_MODAL as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Modal Keymap", "Indicates that a keymap is used for translate modal events for an operator");
    prop = brna.def_property(srna, "show_expanded_items", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYMAP_EXPANDED as i64);
    brna.def_property_ui_text(prop, "Items Expanded", "Expanded in the user interface");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    prop = brna.def_property(srna, "show_expanded_children", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KEYMAP_CHILDREN_EXPANDED as i64);
    brna.def_property_ui_text(prop, "Children Expanded", "Children expanded in the user interface");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    prop = brna.def_property(srna, "modal_event_values", PROP_COLLECTION, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_struct_type(prop, "EnumPropertyItem");
    brna.def_property_collection_funcs(prop, Some("rna_KeyMap_modal_event_values_items_begin"), Some("rna_iterator_array_next"), Some("rna_iterator_array_end"), Some("rna_iterator_array_get"), None, None, None, None);
    brna.def_property_ui_text(prop, "Modal Events", "Give access to the possible event values of this modal keymap's items (#KeyMapItem.propvalue), for API introspection");
    api_keymap(brna, srna);
    srna = brna.def_struct("KeyMapItem", None);
    brna.def_struct_sdna(srna, "wmKeyMapItem");
    brna.def_struct_ui_text(srna, "Key Map Item", "Item in a Key Map");
    prop = brna.def_property(srna, "idname", PROP_STRING, PROP_NONE);
    brna.def_property_string_sdna(prop, None, Some("idname"));
    brna.def_property_ui_text(prop, "Identifier", "Identifier of operator to call on input event");
    brna.def_property_string_funcs(prop, Some("rna_wmKeyMapItem_idname_get"), Some("rna_wmKeyMapItem_idname_length"), Some("rna_wmKeyMapItem_idname_set"));
    brna.def_property_string_search_func(prop, Some("WM_operatortype_idname_visit_for_search"), PROP_STRING_SEARCH_SORT | PROP_STRING_SEARCH_SUGGESTION);
    brna.def_struct_name_property(srna, prop);
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "name", PROP_STRING, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "Name", "Name of operator (translated) to call on input event");
    brna.def_property_string_funcs(prop, Some("rna_wmKeyMapItem_name_get"), Some("rna_wmKeyMapItem_name_length"), None);
    prop = brna.def_property(srna, "properties", PROP_POINTER, PROP_NONE);
    brna.def_property_struct_type(prop, "OperatorProperties");
    brna.def_property_pointer_funcs(prop, Some("rna_KeyMapItem_properties_get"), None, None, None);
    brna.def_property_ui_text(prop, "Properties", "Properties to set when the operator is called");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "map_type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("maptype"));
    brna.def_property_enum_items(prop, map_type_items);
    brna.def_property_enum_funcs(prop, Some("rna_wmKeyMapItem_map_type_get"), Some("rna_wmKeyMapItem_map_type_set"), None);
    brna.def_property_ui_text(prop, "Map Type", "Type of event mapping");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "type", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("type"));
    brna.def_property_enum_items(prop, rna_enum_event_type_items);
    brna.def_property_translation_context(prop, Some("UI_Events_KeyMaps"));
    brna.def_property_enum_funcs(prop, None, None, Some("rna_KeyMapItem_type_itemf"));
    brna.def_property_ui_text(prop, "Type", "Type of event");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "value", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("val"));
    brna.def_property_enum_items(prop, rna_enum_event_value_items);
    brna.def_property_ui_text(prop, "Value", "");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    brna.def_property_translation_context(prop, Some("UI_Events_KeyMaps"));
    prop = brna.def_property(srna, "direction", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("direction"));
    brna.def_property_enum_items(prop, rna_enum_event_direction_items);
    brna.def_property_ui_text(prop, "Direction", "The direction (only applies to drag events)");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "id", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("id"));
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "ID", "ID of the item");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "any", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_funcs(prop, Some("rna_KeyMapItem_any_get"), Some("rna_KeyMapItem_any_set"));
    brna.def_property_ui_text(prop, "Any", "Any modifier keys pressed");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "shift", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("shift"));
    brna.def_property_range(prop, KM_ANY as f64, KM_MOD_HELD as f64);
    brna.def_property_ui_text(prop, "Shift", "Shift key pressed, -1 for any state");
    brna.def_property_translation_context(prop, Some("WindowManager"));
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "ctrl", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("ctrl"));
    brna.def_property_range(prop, KM_ANY as f64, KM_MOD_HELD as f64);
    brna.def_property_ui_text(prop, "Ctrl", "Control key pressed, -1 for any state");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "alt", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("alt"));
    brna.def_property_range(prop, KM_ANY as f64, KM_MOD_HELD as f64);
    brna.def_property_ui_text(prop, "Alt", "Alt key pressed, -1 for any state");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "oskey", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("oskey"));
    brna.def_property_range(prop, KM_ANY as f64, KM_MOD_HELD as f64);
    brna.def_property_ui_text(prop, "OS Key", "Operating system key pressed, -1 for any state");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "hyper", PROP_INT, PROP_NONE);
    brna.def_property_int_sdna(prop, None, Some("hyper"));
    brna.def_property_range(prop, KM_ANY as f64, KM_MOD_HELD as f64);
    brna.def_property_ui_text(prop, "Hyper", "Hyper key pressed, -1 for any state");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "shift_ui", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("shift"), 0);
    brna.def_property_boolean_funcs(prop, Some("rna_KeyMapItem_shift_get"), None);
    brna.def_property_ui_text(prop, "Shift", "Shift key pressed");
    brna.def_property_translation_context(prop, Some("WindowManager"));
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "ctrl_ui", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("ctrl"), 0);
    brna.def_property_boolean_funcs(prop, Some("rna_KeyMapItem_ctrl_get"), None);
    brna.def_property_ui_text(prop, "Ctrl", "Control key pressed");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "alt_ui", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("alt"), 0);
    brna.def_property_boolean_funcs(prop, Some("rna_KeyMapItem_alt_get"), None);
    brna.def_property_ui_text(prop, "Alt", "Alt key pressed");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "oskey_ui", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("oskey"), 0);
    brna.def_property_boolean_funcs(prop, Some("rna_KeyMapItem_oskey_get"), None);
    brna.def_property_ui_text(prop, "OS Key", "Operating system key pressed");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "hyper_ui", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("hyper"), 0);
    brna.def_property_boolean_funcs(prop, Some("rna_KeyMapItem_hyper_get"), None);
    brna.def_property_ui_text(prop, "Hyper", "Hyper key pressed. An additional modifier which can be configured on Linux, typically replacing CapsLock");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "key_modifier", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("keymodifier"));
    brna.def_property_enum_items(prop, rna_enum_event_type_items);
    brna.def_property_translation_context(prop, Some("UI_Events_KeyMaps"));
    brna.def_property_enum_funcs(prop, None, Some("rna_wmKeyMapItem_keymodifier_set"), None);
    brna.def_property_ui_text(prop, "Key Modifier", "Regular key pressed as a modifier");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "repeat", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), KMI_REPEAT_IGNORE as i64);
    brna.def_property_ui_text(prop, "Repeat", "Active on key-repeat events (when a key is held)");
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "show_expanded", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_flag(prop, PROP_NO_DEG_UPDATE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KMI_EXPANDED as i64);
    brna.def_property_ui_text(prop, "Expanded", "Show key map event and property details in the user interface");
    brna.def_property_ui_icon(prop, ICON_RIGHTARROW, 1);
    prop = brna.def_property(srna, "propvalue", PROP_ENUM, PROP_NONE);
    brna.def_property_enum_sdna(prop, None, Some("propvalue"));
    brna.def_property_enum_items(prop, rna_enum_keymap_propvalue_items);
    brna.def_property_enum_funcs(prop, None, None, Some("rna_KeyMapItem_propvalue_itemf"));
    brna.def_property_ui_text(prop, "Property Value", "The value this event translates to in a modal keymap");
    brna.def_property_translation_context(prop, Some("WindowManager"));
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "active", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_negative_sdna(prop, None, Some("flag"), KMI_INACTIVE as i64);
    brna.def_property_ui_text(prop, "Active", "Activate or deactivate item");
    brna.def_property_ui_icon(prop, ICON_CHECKBOX_DEHLT, 1);
    brna.def_property_update(prop, 0, Some("rna_KeyMapItem_update"));
    prop = brna.def_property(srna, "is_user_modified", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_boolean_sdna(prop, None, Some("flag"), KMI_USER_MODIFIED as i64);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "User Modified", "Is this keymap item modified by the user");
    prop = brna.def_property(srna, "is_user_defined", PROP_BOOLEAN, PROP_NONE);
    brna.def_property_clear_flag(prop, PROP_EDITABLE);
    brna.def_property_ui_text(prop, "User Defined", "Is this keymap item user defined (does not just replace a builtin item)");
    brna.def_property_boolean_funcs(prop, Some("rna_KeyMapItem_userdefined_get"), None);
    api_keymapitem(brna, srna);
}

pub fn def_wm(brna: &mut BlenderRna) {
    rna_def_operator(brna);
    rna_def_operator_options_runtime(brna);
    rna_def_operator_utils(brna);
    rna_def_operator_filelist_element(brna);
    rna_def_macro_operator(brna);
    rna_def_operator_type_macro(brna);
    rna_def_event_ndof_motion(brna);
    rna_def_event(brna);
    rna_def_timer(brna);
    rna_def_popupmenu(brna);
    rna_def_popovermenu(brna);
    rna_def_piemenu(brna);
    rna_def_window(brna);
    rna_def_report(brna);
    rna_def_windowmanager(brna);
    rna_def_keyconfig_prefs(brna);
    rna_def_keyconfig(brna);
}
