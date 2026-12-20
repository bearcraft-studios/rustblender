// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Drawing the interface: regions' pictures, the frame they sit in, widgets, text and icons.
//!
//! [`list`] says what to draw as plain numbers and needs no GPU (the crate without its feature
//! `gpu`); [`ListPainter`] and [`WindowPainter`] draw it.
//!
//! Two seams keep this crate on its own:
//! - It takes the GPU as [`Target`], a device and a queue, so it does not depend on the crates
//!   that draw the 3D view (`draw`, `gpu`). Their picture of a 3D view goes into a region through
//!   [`window::Picture::linear`], the one thing they need from here.
//! - It knows no DNA. Shapes come as numbers from the `editors` crate; buttons and panels will
//!   read and set their values through RNA (`crates/rna`) when that is there, not by DNA field.

pub mod list;
#[cfg(feature = "gpu")]
mod painter;
#[cfg(feature = "gpu")]
pub mod window;

#[cfg(feature = "gpu")]
pub use painter::ListPainter;
#[cfg(feature = "gpu")]
pub use window::{Frame, Picture, Placed, Shape, WindowPainter};

/// The GPU to draw with.
#[cfg(feature = "gpu")]
#[derive(Clone, Copy)]
pub struct Target<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    /// Compiled pipelines kept between starts, when there are any.
    pub pipeline_cache: Option<&'a wgpu::PipelineCache>,
}
