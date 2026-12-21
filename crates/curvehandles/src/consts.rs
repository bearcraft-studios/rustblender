// SPDX-FileCopyrightText: 2009 Blender Authors, Joshua Leung. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/DNA_anim_enums.h and DNA_curve_enums.h (v5.3.1): the values
// the handle calculation needs, under their own names. blenkernel's `anim_enums` re-exports them.

//! The numbers the Bezier handle calculation reads: handle types, selection flags, extrapolation
//! and smoothing modes of F-Curves.

// `eFCurve_Extend`.
/// Just extend min/max keyframe value.
pub const FCURVE_EXTRAPOLATE_CONSTANT: i16 = 0;

// `eFCurve_Smoothing`.
/// legacy mode: auto handles only consider adjacent points
pub const FCURVE_SMOOTH_NONE: u8 = 0;

// `eBezTriple_Flag`.
pub const BEZT_FLAG_SELECT: u8 = 1 << 0;

// `eBezTriple_Handle`.
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_VECT: u8 = 2;
pub const HD_ALIGN: u8 = 3;
/// auto-clamped handles for animation
pub const HD_AUTO_ANIM: u8 = 4;
/// align handles, displayed both of them. used for masks
pub const HD_ALIGN_DOUBLESIDE: u8 = 5;

// `eBezTriple_Auto_Type`.
pub const HD_AUTOTYPE_NORMAL: u8 = 0;
pub const HD_AUTOTYPE_LOCKED_FINAL: u8 = 1;
