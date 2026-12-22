// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Blender's Python interface (`bpy`) for the scripts the interface is made of, run by the crate
//! `python` (port of source/blender/python as far as they need it).
//!
//! - [`Scripts`]: starts the interpreter with the modules, loads `bl_ui`, and asks a region's
//!   header or panels what they show.
//! - [`layout::Step`]: what a script asked of a layout; [`layout::replay`] puts it into one.

pub mod bundled;
mod functions;
pub mod keymaps;
pub mod layout;
mod modules;
mod msgbus;
pub mod object;
pub mod operators;
pub mod session;

pub use session::{PanelSteps, PanelsOf, Scripts, Session, Shared, replay_popover};
