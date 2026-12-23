// SPDX-FileCopyrightText: 2026 Clement Foucault
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: MIT
//
// Ported from source/blender/gpu/shader_tool/lexit/tables.hh (v5.3.1).

//! The character class of each ASCII character.

use super::CharClass;

/// Associates a class to each ASCII character.
#[rustfmt::skip]
pub const CHAR_CLASS_TABLE: [CharClass; 128] = {
    const NONE: CharClass = CharClass::None;
    const WHITE: CharClass = CharClass::WhiteSpace;
    const SEPAR: CharClass = CharClass::Separator;
    const MULTI: CharClass = CharClass::MultiTok;
    const ALPHA: CharClass = CharClass::Alpha;
    const NUMER: CharClass = CharClass::Numeric;
    [
        // 0x00: control characters
        NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE,
        // 0x08: tab, line feed, carriage return
        NONE, WHITE, SEPAR, NONE, NONE, SEPAR, NONE, NONE,
        // 0x10
        NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE,
        // 0x18
        NONE, NONE, NONE, NONE, NONE, NONE, NONE, NONE,
        // 0x20: space ! " # $ % & '
        WHITE, MULTI, SEPAR, SEPAR, SEPAR, MULTI, MULTI, SEPAR,
        // 0x28: ( ) * + , - . /
        SEPAR, SEPAR, MULTI, MULTI, SEPAR, MULTI, MULTI, MULTI,
        // 0x30: 0 to 7
        NUMER, NUMER, NUMER, NUMER, NUMER, NUMER, NUMER, NUMER,
        // 0x38: 8 9 : ; < = > ?
        NUMER, NUMER, SEPAR, SEPAR, MULTI, MULTI, MULTI, SEPAR,
        // 0x40: @ A to G
        SEPAR, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA,
        // 0x48: H to O
        ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA,
        // 0x50: P to W
        ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA,
        // 0x58: X Y Z [ \ ] ^ _
        ALPHA, ALPHA, ALPHA, SEPAR, SEPAR, SEPAR, MULTI, ALPHA,
        // 0x60: ` a to g
        SEPAR, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA,
        // 0x68: h to o
        ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA,
        // 0x70: p to w
        ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA, ALPHA,
        // 0x78: x y z { | } ~ Del
        ALPHA, ALPHA, ALPHA, SEPAR, MULTI, SEPAR, SEPAR, NONE,
    ]
};
