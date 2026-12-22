// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Counts what goes to the GPU, so that tests can hold a change to what it has to send.
//!
//! Each thread counts its own: a program's drawing is done on one, and tests run beside each other.

use std::cell::Cell;
use wgpu::util::DeviceExt;

thread_local! {
    static BYTES: Cell<u64> = const { Cell::new(0) };
}

/// Says that `bytes` more were sent.
pub fn add(bytes: usize) {
    BYTES.with(|b| b.set(b.get() + bytes as u64));
}

/// The bytes this thread has sent to buffers and textures since it started.
#[must_use]
pub fn bytes() -> u64 {
    BYTES.with(Cell::get)
}

/// A new buffer with contents.
#[must_use]
pub fn buffer_init(device: &wgpu::Device, desc: &wgpu::util::BufferInitDescriptor<'_>) -> wgpu::Buffer {
    add(desc.contents.len());
    device.create_buffer_init(desc)
}
