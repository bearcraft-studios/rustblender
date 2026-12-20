// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing the 3D view (the original's `source/blender/draw`) on the `gpu` crate: the draw manager
//! in [`intern`], the engines in [`engines`] (the solid mode's workbench, and stand-ins for the
//! overlays), and in [`engine`] what the program calls. Works on a window surface or headless
//! (rendering into a texture and reading it back).

pub mod engine;
pub mod engines;
pub mod intern;
pub mod studiolight;
pub mod theme;
pub mod until_imbuf;

pub use engine::{FrameSettings, Gpu, GpuScene, GpuStart, Renderer};
