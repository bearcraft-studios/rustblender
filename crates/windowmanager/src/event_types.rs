// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! Ported from `source/blender/windowmanager/wm_event_types.hh`: the kinds of event, by the
//! numbers Blender gives them (key maps and files store these).

/// `wmEventType`.
pub type EventType = i16;

pub const EVT_DATA_TIMER: EventType = 2;
pub const EVT_DATA_DRAGDROP: EventType = 3;
pub const EVT_DATA_NDOF_MOTION: EventType = 4;
pub const EVT_DATA_XR: EventType = 5;
pub const EVT_TABLET_NONE: EventType = 0;
pub const EVT_TABLET_STYLUS: EventType = 1;
pub const EVT_TABLET_ERASER: EventType = 2;
pub const EVENT_NONE: EventType = 0x0000;
pub const LEFTMOUSE: EventType = 0x0001;
pub const MIDDLEMOUSE: EventType = 0x0002;
pub const RIGHTMOUSE: EventType = 0x0003;
pub const MOUSEMOVE: EventType = 0x0004;
pub const BUTTON4MOUSE: EventType = 0x0007;
pub const BUTTON5MOUSE: EventType = 0x0008;
pub const BUTTON6MOUSE: EventType = 0x0012;
pub const BUTTON7MOUSE: EventType = 0x0013;
pub const MOUSEPAN: EventType = 0x000e;
pub const MOUSEZOOM: EventType = 0x000f;
pub const MOUSEROTATE: EventType = 0x0010;
pub const MOUSESMARTZOOM: EventType = 0x0017;
pub const WHEELUPMOUSE: EventType = 0x000a;
pub const WHEELDOWNMOUSE: EventType = 0x000b;
pub const WHEELINMOUSE: EventType = 0x000c;
pub const WHEELOUTMOUSE: EventType = 0x000d;
pub const INBETWEEN_MOUSEMOVE: EventType = 0x0011;
pub const WHEELLEFTMOUSE: EventType = 0x0014;
pub const WHEELRIGHTMOUSE: EventType = 0x0015;
pub const WM_IME_COMPOSITE_START: EventType = 0x0016;
pub const WM_IME_COMPOSITE_EVENT: EventType = 0x0018;
pub const WM_IME_COMPOSITE_END: EventType = 0x0019;
pub const TABLET_STYLUS: EventType = 0x001a;
pub const TABLET_ERASER: EventType = 0x001b;
pub const EVT_ZEROKEY: EventType = 0x0030;
pub const EVT_ONEKEY: EventType = 0x0031;
pub const EVT_TWOKEY: EventType = 0x0032;
pub const EVT_THREEKEY: EventType = 0x0033;
pub const EVT_FOURKEY: EventType = 0x0034;
pub const EVT_FIVEKEY: EventType = 0x0035;
pub const EVT_SIXKEY: EventType = 0x0036;
pub const EVT_SEVENKEY: EventType = 0x0037;
pub const EVT_EIGHTKEY: EventType = 0x0038;
pub const EVT_NINEKEY: EventType = 0x0039;
pub const EVT_AKEY: EventType = 0x0061;
pub const EVT_BKEY: EventType = 0x0062;
pub const EVT_CKEY: EventType = 0x0063;
pub const EVT_DKEY: EventType = 0x0064;
pub const EVT_EKEY: EventType = 0x0065;
pub const EVT_FKEY: EventType = 0x0066;
pub const EVT_GKEY: EventType = 0x0067;
pub const EVT_HKEY: EventType = 0x0068;
pub const EVT_IKEY: EventType = 0x0069;
pub const EVT_JKEY: EventType = 0x006a;
pub const EVT_KKEY: EventType = 0x006b;
pub const EVT_LKEY: EventType = 0x006c;
pub const EVT_MKEY: EventType = 0x006d;
pub const EVT_NKEY: EventType = 0x006e;
pub const EVT_OKEY: EventType = 0x006f;
pub const EVT_PKEY: EventType = 0x0070;
pub const EVT_QKEY: EventType = 0x0071;
pub const EVT_RKEY: EventType = 0x0072;
pub const EVT_SKEY: EventType = 0x0073;
pub const EVT_TKEY: EventType = 0x0074;
pub const EVT_UKEY: EventType = 0x0075;
pub const EVT_VKEY: EventType = 0x0076;
pub const EVT_WKEY: EventType = 0x0077;
pub const EVT_XKEY: EventType = 0x0078;
pub const EVT_YKEY: EventType = 0x0079;
pub const EVT_ZKEY: EventType = 0x007a;
pub const EVT_LEFTARROWKEY: EventType = 0x0089;
pub const EVT_DOWNARROWKEY: EventType = 0x008a;
pub const EVT_RIGHTARROWKEY: EventType = 0x008b;
pub const EVT_UPARROWKEY: EventType = 0x008c;
pub const EVT_PAD0: EventType = 0x0096;
pub const EVT_PAD1: EventType = 0x0097;
pub const EVT_PAD2: EventType = 0x0098;
pub const EVT_PAD3: EventType = 0x0099;
pub const EVT_PAD4: EventType = 0x009a;
pub const EVT_PAD5: EventType = 0x009b;
pub const EVT_PAD6: EventType = 0x009c;
pub const EVT_PAD7: EventType = 0x009d;
pub const EVT_PAD8: EventType = 0x009e;
pub const EVT_PAD9: EventType = 0x009f;
pub const EVT_PADASTERKEY: EventType = 0x00a0;
pub const EVT_PADSLASHKEY: EventType = 0x00a1;
pub const EVT_PADMINUS: EventType = 0x00a2;
pub const EVT_PADENTER: EventType = 0x00a3;
pub const EVT_PADPLUSKEY: EventType = 0x00a4;
pub const EVT_PAUSEKEY: EventType = 0x00a5;
pub const EVT_INSERTKEY: EventType = 0x00a6;
pub const EVT_HOMEKEY: EventType = 0x00a7;
pub const EVT_PAGEUPKEY: EventType = 0x00a8;
pub const EVT_PAGEDOWNKEY: EventType = 0x00a9;
pub const EVT_ENDKEY: EventType = 0x00aa;
pub const EVT_UNKNOWNKEY: EventType = 0x00ab;
pub const EVT_OSKEY: EventType = 0x00ac;
pub const EVT_GRLESSKEY: EventType = 0x00ad;
pub const EVT_MEDIAPLAY: EventType = 0x00ae;
pub const EVT_MEDIASTOP: EventType = 0x00af;
pub const EVT_MEDIAFIRST: EventType = 0x00b0;
pub const EVT_MEDIALAST: EventType = 0x00b1;
pub const EVT_APPKEY: EventType = 0x00b2;
pub const EVT_HYPER: EventType = 0x00b3;
pub const EVT_PADPERIOD: EventType = 0x00c7;
pub const EVT_CAPSLOCKKEY: EventType = 0x00d3;
pub const EVT_LEFTCTRLKEY: EventType = 0x00d4;
pub const EVT_LEFTALTKEY: EventType = 0x00d5;
pub const EVT_RIGHTALTKEY: EventType = 0x00d6;
pub const EVT_RIGHTCTRLKEY: EventType = 0x00d7;
pub const EVT_RIGHTSHIFTKEY: EventType = 0x00d8;
pub const EVT_LEFTSHIFTKEY: EventType = 0x00d9;
pub const EVT_ESCKEY: EventType = 0x00da;
pub const EVT_TABKEY: EventType = 0x00db;
pub const EVT_RETKEY: EventType = 0x00dc;
pub const EVT_SPACEKEY: EventType = 0x00dd;
pub const EVT_LINEFEEDKEY: EventType = 0x00de;
pub const EVT_BACKSPACEKEY: EventType = 0x00df;
pub const EVT_DELKEY: EventType = 0x00e0;
pub const EVT_SEMICOLONKEY: EventType = 0x00e1;
pub const EVT_PERIODKEY: EventType = 0x00e2;
pub const EVT_COMMAKEY: EventType = 0x00e3;
pub const EVT_QUOTEKEY: EventType = 0x00e4;
pub const EVT_ACCENTGRAVEKEY: EventType = 0x00e5;
pub const EVT_MINUSKEY: EventType = 0x00e6;
pub const EVT_PLUSKEY: EventType = 0x00e7;
pub const EVT_SLASHKEY: EventType = 0x00e8;
pub const EVT_BACKSLASHKEY: EventType = 0x00e9;
pub const EVT_EQUALKEY: EventType = 0x00ea;
pub const EVT_LEFTBRACKETKEY: EventType = 0x00eb;
pub const EVT_RIGHTBRACKETKEY: EventType = 0x00ec;
pub const EVT_F1KEY: EventType = 0x012c;
pub const EVT_F2KEY: EventType = 0x012d;
pub const EVT_F3KEY: EventType = 0x012e;
pub const EVT_F4KEY: EventType = 0x012f;
pub const EVT_F5KEY: EventType = 0x0130;
pub const EVT_F6KEY: EventType = 0x0131;
pub const EVT_F7KEY: EventType = 0x0132;
pub const EVT_F8KEY: EventType = 0x0133;
pub const EVT_F9KEY: EventType = 0x0134;
pub const EVT_F10KEY: EventType = 0x0135;
pub const EVT_F11KEY: EventType = 0x0136;
pub const EVT_F12KEY: EventType = 0x0137;
pub const EVT_F13KEY: EventType = 0x0138;
pub const EVT_F14KEY: EventType = 0x0139;
pub const EVT_F15KEY: EventType = 0x013a;
pub const EVT_F16KEY: EventType = 0x013b;
pub const EVT_F17KEY: EventType = 0x013c;
pub const EVT_F18KEY: EventType = 0x013d;
pub const EVT_F19KEY: EventType = 0x013e;
pub const EVT_F20KEY: EventType = 0x013f;
pub const EVT_F21KEY: EventType = 0x0140;
pub const EVT_F22KEY: EventType = 0x0141;
pub const EVT_F23KEY: EventType = 0x0142;
pub const EVT_F24KEY: EventType = 0x0143;
pub const NDOF_MOTION: EventType = 0x0190;
pub const NDOF_BUTTON_MENU: EventType = 0x0191;
pub const NDOF_BUTTON_FIT: EventType = 0x0192;
pub const NDOF_BUTTON_TOP: EventType = 0x0193;
pub const NDOF_BUTTON_BOTTOM: EventType = 0x0194;
pub const NDOF_BUTTON_LEFT: EventType = 0x0195;
pub const NDOF_BUTTON_RIGHT: EventType = 0x0196;
pub const NDOF_BUTTON_FRONT: EventType = 0x0197;
pub const NDOF_BUTTON_BACK: EventType = 0x0198;
pub const NDOF_BUTTON_ISO1: EventType = 0x0199;
pub const NDOF_BUTTON_ISO2: EventType = 0x019a;
pub const NDOF_BUTTON_ROLL_CW: EventType = 0x019b;
pub const NDOF_BUTTON_ROLL_CCW: EventType = 0x019c;
pub const NDOF_BUTTON_SPIN_CW: EventType = 0x019d;
pub const NDOF_BUTTON_SPIN_CCW: EventType = 0x019e;
pub const NDOF_BUTTON_TILT_CW: EventType = 0x019f;
pub const NDOF_BUTTON_TILT_CCW: EventType = 0x01a0;
pub const NDOF_BUTTON_ROTATE: EventType = 0x01a1;
pub const NDOF_BUTTON_PANZOOM: EventType = 0x01a2;
pub const NDOF_BUTTON_DOMINANT: EventType = 0x01a3;
pub const NDOF_BUTTON_PLUS: EventType = 0x01a4;
pub const NDOF_BUTTON_MINUS: EventType = 0x01a5;
pub const NDOF_BUTTON_V1: EventType = 0x01a6;
pub const NDOF_BUTTON_V2: EventType = 0x01a7;
pub const NDOF_BUTTON_V3: EventType = 0x01a8;
pub const NDOF_BUTTON_1: EventType = 0x01aa;
pub const NDOF_BUTTON_2: EventType = 0x01ab;
pub const NDOF_BUTTON_3: EventType = 0x01ac;
pub const NDOF_BUTTON_4: EventType = 0x01ad;
pub const NDOF_BUTTON_5: EventType = 0x01ae;
pub const NDOF_BUTTON_6: EventType = 0x01af;
pub const NDOF_BUTTON_7: EventType = 0x01b0;
pub const NDOF_BUTTON_8: EventType = 0x01b1;
pub const NDOF_BUTTON_9: EventType = 0x01b2;
pub const NDOF_BUTTON_10: EventType = 0x01b3;
pub const NDOF_BUTTON_11: EventType = 0x01b4;
pub const NDOF_BUTTON_12: EventType = 0x01b5;
pub const NDOF_BUTTON_ESC: EventType = 0x01b6;
pub const NDOF_BUTTON_ENTER: EventType = 0x01b7;
pub const NDOF_BUTTON_DELETE: EventType = 0x01b8;
pub const NDOF_BUTTON_TAB: EventType = 0x01b9;
pub const NDOF_BUTTON_SPACE: EventType = 0x01ba;
pub const NDOF_BUTTON_ALT: EventType = 0x01bb;
pub const NDOF_BUTTON_SHIFT: EventType = 0x01bc;
pub const NDOF_BUTTON_CTRL: EventType = 0x01bd;
pub const NDOF_BUTTON_SAVE_V1: EventType = 0x01be;
pub const NDOF_BUTTON_SAVE_V2: EventType = 0x01bf;
pub const NDOF_BUTTON_SAVE_V3: EventType = 0x01c0;
pub const WINDEACTIVATE: EventType = 0x0104;
pub const TIMER: EventType = 0x0110;
pub const TIMER0: EventType = 0x0111;
pub const TIMER1: EventType = 0x0112;
pub const TIMER2: EventType = 0x0113;
pub const TIMERJOBS: EventType = 0x0114;
pub const TIMERAUTOSAVE: EventType = 0x0115;
pub const TIMERREPORT: EventType = 0x0116;
pub const TIMERREGION: EventType = 0x0117;
pub const TIMERNOTIFIER: EventType = 0x0118;
pub const EVT_ACTIONZONE_AREA: EventType = 0x5000;
pub const EVT_ACTIONZONE_REGION: EventType = 0x5001;
pub const EVT_ACTIONZONE_REGION_QUAD: EventType = 0x5002;
pub const EVT_ACTIONZONE_FULLSCREEN: EventType = 0x5011;
pub const EVT_FILESELECT: EventType = 0x5020;
pub const EVT_BUT_OPEN: EventType = 0x5021;
pub const EVT_MODAL_MAP: EventType = 0x5022;
pub const EVT_DROP: EventType = 0x5023;
pub const EVT_BUT_CANCEL: EventType = 0x5024;
pub const EVT_GIZMO_UPDATE: EventType = 0x5025;
pub const EVT_XR_ACTION: EventType = 0x5030;
pub const EVT_FILESELECT_FULL_OPEN: EventType = 1;
pub const EVT_FILESELECT_EXEC: EventType = 2;
pub const EVT_FILESELECT_CANCEL: EventType = 3;
pub const EVT_FILESELECT_EXTERNAL_CANCEL: EventType = 4;
pub const GESTURE_MODAL_CANCEL: EventType = 1;
pub const GESTURE_MODAL_CONFIRM: EventType = 2;
pub const GESTURE_MODAL_SELECT: EventType = 3;
pub const GESTURE_MODAL_DESELECT: EventType = 4;
pub const GESTURE_MODAL_NOP: EventType = 5;
pub const GESTURE_MODAL_CIRCLE_ADD: EventType = 6;
pub const GESTURE_MODAL_CIRCLE_SUB: EventType = 7;
pub const GESTURE_MODAL_BEGIN: EventType = 8;
pub const GESTURE_MODAL_IN: EventType = 9;
pub const GESTURE_MODAL_OUT: EventType = 10;
pub const GESTURE_MODAL_CIRCLE_SIZE: EventType = 11;
pub const GESTURE_MODAL_MOVE: EventType = 12;
pub const GESTURE_MODAL_SNAP: EventType = 13;
pub const GESTURE_MODAL_FLIP: EventType = 14;

pub const _NDOF_MIN: EventType = NDOF_MOTION;
pub const _NDOF_BUTTON_MIN: EventType = NDOF_BUTTON_MENU;
pub const _NDOF_MAX: EventType = NDOF_BUTTON_SAVE_V3;
pub const _NDOF_BUTTON_MAX: EventType = NDOF_BUTTON_SAVE_V3;
pub const _EVT_MOUSE_MIN: EventType = 0x0001;
pub const _EVT_MOUSE_MAX: EventType = 0x0015;
pub const _EVT_KEYBOARD_MIN: EventType = 0x0020;
pub const _EVT_KEYBOARD_MAX: EventType = 0x00ff;
pub const _TIMER_MAX: EventType = 0x011F;

// `eEventModifierFlag` and the values of `wmEvent::val` and key-map items (`WM_types.hh`).
pub const KM_SHIFT: u8 = 1 << 0;
pub const KM_CTRL: u8 = 1 << 1;
pub const KM_ALT: u8 = 1 << 2;
pub const KM_OSKEY: u8 = 1 << 3;
pub const KM_HYPER: u8 = 1 << 4;
pub const KM_TEXTINPUT: EventType = -2;
pub const KM_ANY: i16 = -1;
pub const KM_NOTHING: i16 = 0;
pub const KM_PRESS: i16 = 1;
pub const KM_RELEASE: i16 = 2;
pub const KM_CLICK: i16 = 3;
pub const KM_DBL_CLICK: i16 = 4;
/// A drag that began with a press (`KM_PRESS_DRAG`).
pub const KM_PRESS_DRAG: i16 = 5;
/// A modifier of a key-map item that has to be held; only ever compared with `KM_ANY` and `KM_NOTHING`.
pub const KM_MOD_HELD: i16 = 1;
pub const KM_DIRECTION_N: i8 = 1;
pub const KM_DIRECTION_NE: i8 = 2;
pub const KM_DIRECTION_E: i8 = 3;
pub const KM_DIRECTION_SE: i8 = 4;
pub const KM_DIRECTION_S: i8 = 5;
pub const KM_DIRECTION_SW: i8 = 6;
pub const KM_DIRECTION_W: i8 = 7;
pub const KM_DIRECTION_NW: i8 = 8;

/// `ISTIMER`.
#[must_use]
pub fn is_timer(t: EventType) -> bool {
    (TIMER..=_TIMER_MAX).contains(&t)
}

/// `ISKEYBOARD`.
#[must_use]
pub fn is_keyboard(t: EventType) -> bool {
    (_EVT_KEYBOARD_MIN..=_EVT_KEYBOARD_MAX).contains(&t) || (EVT_F1KEY..=EVT_F24KEY).contains(&t)
}

/// `ISKEYMODIFIER`.
#[must_use]
pub fn is_key_modifier(t: EventType) -> bool {
    (EVT_LEFTCTRLKEY..=EVT_LEFTSHIFTKEY).contains(&t) || t == EVT_OSKEY || t == EVT_HYPER
}

/// `ISMOUSE`.
#[must_use]
pub fn is_mouse(t: EventType) -> bool {
    (_EVT_MOUSE_MIN..=_EVT_MOUSE_MAX).contains(&t)
}

/// `ISMOUSE_MOTION`.
#[must_use]
pub fn is_mouse_motion(t: EventType) -> bool {
    t == MOUSEMOVE || t == INBETWEEN_MOUSEMOVE
}

/// `ISMOUSE_BUTTON`.
#[must_use]
pub fn is_mouse_button(t: EventType) -> bool {
    [LEFTMOUSE, MIDDLEMOUSE, RIGHTMOUSE, BUTTON4MOUSE, BUTTON5MOUSE, BUTTON6MOUSE, BUTTON7MOUSE].contains(&t)
}

/// `ISMOUSE_WHEEL`.
#[must_use]
pub fn is_mouse_wheel(t: EventType) -> bool {
    (WHEELUPMOUSE..=WHEELOUTMOUSE).contains(&t) || t == WHEELLEFTMOUSE || t == WHEELRIGHTMOUSE
}

/// `ISMOUSE_GESTURE`.
#[must_use]
pub fn is_mouse_gesture(t: EventType) -> bool {
    (MOUSEPAN..=MOUSESMARTZOOM).contains(&t)
}

/// `ISNDOF_BUTTON`.
#[must_use]
pub fn is_ndof_button(t: EventType) -> bool {
    (_NDOF_BUTTON_MIN..=_NDOF_BUTTON_MAX).contains(&t)
}

/// `ISKEYBOARD_OR_BUTTON`.
#[must_use]
pub fn is_keyboard_or_button(t: EventType) -> bool {
    is_mouse_button(t) || is_keyboard(t) || is_ndof_button(t)
}

/// `ISHOTKEY`.
#[must_use]
pub fn is_hotkey(t: EventType) -> bool {
    (is_keyboard(t) || is_mouse_button(t) || is_mouse_wheel(t) || is_ndof_button(t)) && !is_key_modifier(t)
}

/// `IS_EVENT_ACTIONZONE`.
#[must_use]
pub fn is_actionzone(t: EventType) -> bool {
    [EVT_ACTIONZONE_AREA, EVT_ACTIONZONE_REGION, EVT_ACTIONZONE_REGION_QUAD, EVT_ACTIONZONE_FULLSCREEN].contains(&t)
}
