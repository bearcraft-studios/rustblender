// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The editors and the frame around them, after `source/blender/editors`.
//!
//! Nothing here draws by itself: regions and the frame are described as shapes in window pixels
//! ([`screen::draw`]), which the `draw` crate puts on the GPU.

pub mod armature;
pub mod asset_shelf;
pub mod context;
pub mod interface;
pub mod modal_keymaps;
pub mod outliner;
pub mod regions;
pub mod screen;
pub mod space_api;
pub mod space_buttons;
pub mod space_view3d;

use windowmanager::Context;

/// A context with Blender's editors registered and its default theme and preferences.
#[must_use]
pub fn new_context() -> Context {
    Context::new(space_api::space_types(), interface::theme_default::theme_default())
}
