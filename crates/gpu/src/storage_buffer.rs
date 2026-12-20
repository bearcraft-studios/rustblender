// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the storage buffer wrappers of source/blender/draw/intern/DRW_gpu_wrapper.hh
// (v5.3.1): growable arrays with a copy on the GPU, and arrays that live only there.

use bytemuck::Pod;
use std::marker::PhantomData;

const USAGE: wgpu::BufferUsages = wgpu::BufferUsages::STORAGE
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::COPY_SRC)
    .union(wgpu::BufferUsages::INDIRECT);

fn create(device: &wgpu::Device, label: &str, bytes: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes,
        usage: USAGE,
        mapped_at_creation: false,
    })
}

/// An array filled on the CPU and uploaded (`StorageVectorBuffer`).
#[derive(Debug)]
pub struct StorageVectorBuffer<T: Pod> {
    label: &'static str,
    data: Vec<T>,
    buffer: Option<wgpu::Buffer>,
}

impl<T: Pod> StorageVectorBuffer<T> {
    #[must_use]
    pub fn new(label: &'static str) -> Self {
        Self { label, data: Vec::new(), buffer: None }
    }

    pub fn clear(&mut self) {
        self.data.clear();
    }

    /// Adds a value and gives its index.
    pub fn append(&mut self, v: T) -> u32 {
        self.data.push(v);
        (self.data.len() - 1) as u32
    }

    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.data
    }

    pub fn as_mut_vec(&mut self) -> &mut Vec<T> {
        &mut self.data
    }

    /// Uploads the array, growing the buffer to the next power of two where needed.
    pub fn push_update(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let bytes: &[u8] = bytemuck::cast_slice(&self.data);
        let needed = (bytes.len() as u64).max(16);
        if self.buffer.as_ref().is_none_or(|b| b.size() < needed) {
            self.buffer = Some(create(device, self.label, needed.next_power_of_two()));
        }
        if let Some(b) = &self.buffer
            && !bytes.is_empty()
        {
            queue.write_buffer(b, 0, bytes);
        }
    }

    /// The buffer, once uploaded.
    #[must_use]
    pub fn buffer(&self) -> Option<&wgpu::Buffer> {
        self.buffer.as_ref()
    }
}

/// An array only the GPU writes (`StorageArrayBuffer` with `device_only`).
#[derive(Debug)]
pub struct StorageArrayBuffer<T: Pod> {
    label: &'static str,
    buffer: Option<wgpu::Buffer>,
    marker: PhantomData<T>,
}

impl<T: Pod> StorageArrayBuffer<T> {
    #[must_use]
    pub fn new(label: &'static str) -> Self {
        Self { label, buffer: None, marker: PhantomData }
    }

    /// Makes room for `len` values; contents are lost when it grows.
    pub fn ensure_size(&mut self, device: &wgpu::Device, len: usize) {
        let needed = ((len * size_of::<T>()) as u64).max(16);
        if self.buffer.as_ref().is_none_or(|b| b.size() < needed) {
            self.buffer = Some(create(device, self.label, needed.next_power_of_two()));
        }
    }

    /// Writes the start of the array from the CPU.
    pub fn write(&self, queue: &wgpu::Queue, data: &[T]) {
        if let Some(b) = &self.buffer
            && !data.is_empty()
        {
            queue.write_buffer(b, 0, bytemuck::cast_slice(data));
        }
    }

    #[must_use]
    pub fn buffer(&self) -> Option<&wgpu::Buffer> {
        self.buffer.as_ref()
    }
}
