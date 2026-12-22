// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the `UniformBuffer` wrapper of source/blender/draw/intern/DRW_gpu_wrapper.hh
// (v5.3.1): a value with a copy on the GPU.

use bytemuck::Pod;
use std::ops::{Deref, DerefMut};

/// A value of type `T` and its uniform buffer. Change it through `DerefMut`, then call
/// [`push_update`](Self::push_update). An update takes effect for everything in the context's
/// current submission, so a value that changes between two passes needs a flush between them.
#[derive(Debug)]
pub struct UniformBuffer<T: Pod> {
    data: Box<T>,
    buffer: wgpu::Buffer,
}

impl<T: Pod> UniformBuffer<T> {
    #[must_use]
    pub fn new(device: &wgpu::Device, label: &str) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: (size_of::<T>() as u64).next_multiple_of(16),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Self { data: bytemuck::zeroed_box(), buffer }
    }

    pub fn push_update(&self, queue: &wgpu::Queue) {
        self.push_first(queue, size_of::<T>());
    }

    /// Uploads only the first `len` bytes, a multiple of 4.
    pub fn push_first(&self, queue: &wgpu::Queue, len: usize) {
        let Some(bytes) = bytemuck::bytes_of(&*self.data).get(..len) else { return };
        crate::uploads::add(len);
        queue.write_buffer(&self.buffer, 0, bytes);
    }

    #[must_use]
    pub fn buffer(&self) -> &wgpu::Buffer {
        &self.buffer
    }
}

impl<T: Pod> Deref for UniformBuffer<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.data
    }
}

impl<T: Pod> DerefMut for UniformBuffer<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.data
    }
}
