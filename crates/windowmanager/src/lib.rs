// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Windows, workspaces, screens, areas and regions: the interface's data, after
//! `source/blender/windowmanager` and the screen part of `source/blender/blenkernel`.
//!
//! The layout itself (where areas and regions go) is in the `editors` crate, which builds on this
//! one; nothing here knows the desktop: the app hands in window sizes, DPI and pointer events.

pub mod context;
pub mod draw_tag;
pub mod event;
pub mod event_types;
pub mod handlers;
pub mod keymap;
pub mod list;
pub mod message_bus;
pub mod notifier;
pub mod operator;
pub mod rct;
pub mod read;
pub mod screen;
pub mod space;
pub mod timer;
pub mod userdef;

pub use context::{Context, Window, WindowId, WorkSpace};
pub use list::{Id, IdList};
pub use screen::{ARegion, AreaRef, RegionId, ScrArea, Screen};
