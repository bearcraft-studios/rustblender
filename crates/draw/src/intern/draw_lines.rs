// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Lines that are a pixel wide: as quads that cover the pixels the original's lines do
//! (shaders/draw_line_lib.wgsl), or as the GPU's own, which are cheaper and cover others.

/// Lines a view may have of one kind (hair, or wires) for them to be drawn as quads. In a picture
/// with more, which of two pixels a line takes does not show. What both cost is in PLAN.md (§7).
pub const QUAD_LINES_MAX: u32 = 1 << 21;
