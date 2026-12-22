// SPDX-FileCopyrightText: 2020 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from the storage buffer wrappers of source/blender/draw/intern/DRW_gpu_wrapper.hh
// (v5.3.1): growable arrays with a copy on the GPU, and arrays that live only there.

use bytemuck::Pod;
use std::marker::PhantomData;
use std::ops::Range;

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
/// From the first value of `now` that `sent` hasn't in its place to behind the last one.
fn difference<T: Pod>(sent: &[T], now: &[T]) -> Range<usize> {
    let same = |(a, b): (&T, &T)| bytemuck::bytes_of(a) == bytemuck::bytes_of(b);
    let start = sent.iter().zip(now).take_while(|p| same(*p)).count();
    if start == now.len() {
        return start..start;
    }
    let end = if sent.len() < now.len() {
        now.len()
    } else {
        let after = sent.iter().take(now.len()).rev().zip(now.iter().rev());
        now.len() - after.take_while(|p| same(*p)).count()
    };
    start..end
}

#[derive(Debug)]
pub struct StorageVectorBuffer<T: Pod> {
    label: &'static str,
    data: Vec<T>,
    /// What the buffer was last given.
    sent: Vec<T>,
    buffer: Option<wgpu::Buffer>,
}

impl<T: Pod> StorageVectorBuffer<T> {
    #[must_use]
    pub fn new(label: &'static str) -> Self {
        Self { label, data: Vec::new(), sent: Vec::new(), buffer: None }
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
    ///
    /// **Not as the original**, which sends all of it for every redraw: only from the first value that
    /// isn't the one sent last time to the last such value.
    pub fn push_update(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let changed = self.changed(device);
        self.push_range(queue, changed);
    }

    /// Makes room for the array, and says which part of it the buffer doesn't have.
    pub fn changed(&mut self, device: &wgpu::Device) -> Range<usize> {
        let needed = (size_of_val(self.data.as_slice()) as u64).max(16);
        if self.buffer.as_ref().is_none_or(|b| b.size() < needed) {
            self.buffer = Some(create(device, self.label, needed.next_power_of_two()));
            self.sent.clear();
        }
        difference(&self.sent, &self.data)
    }

    /// Uploads a part of the array that holds all [`Self::changed`] gave.
    pub fn push_range(&mut self, queue: &wgpu::Queue, range: Range<usize>) {
        let Some(part) = self.data.get(range.clone()).filter(|p| !p.is_empty()) else { return };
        if let Some(b) = &self.buffer {
            let bytes: &[u8] = bytemuck::cast_slice(part);
            crate::uploads::add(bytes.len());
            queue.write_buffer(b, (range.start * size_of::<T>()) as u64, bytes);
        }
        // Values past the end stay in the buffer, but aren't looked at until they are sent again.
        self.sent.truncate(range.start);
        self.sent.extend_from_slice(self.data.get(range.start..).unwrap_or_default());
    }

    /// The whole array is sent again next time: the GPU has written to the buffer.
    pub fn forget_sent(&mut self) {
        self.sent.clear();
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
            let bytes: &[u8] = bytemuck::cast_slice(data);
            crate::uploads::add(bytes.len());
            queue.write_buffer(b, 0, bytes);
        }
    }

    #[must_use]
    pub fn buffer(&self) -> Option<&wgpu::Buffer> {
        self.buffer.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::difference;

    #[test]
    fn only_what_differs_is_sent() {
        assert_eq!(difference::<u32>(&[], &[1, 2]), 0..2);
        assert_eq!(difference::<u32>(&[1, 2], &[1, 2]), 2..2);
        assert_eq!(difference::<u32>(&[1, 2, 3], &[1, 2]), 2..2);
        assert_eq!(difference::<u32>(&[1, 2, 3, 4], &[1, 5, 3, 4]), 1..2);
        assert_eq!(difference::<u32>(&[1, 2, 3, 4], &[1, 5, 6]), 1..3);
        assert_eq!(difference::<u32>(&[1, 1], &[1, 1, 1]), 2..3);
        assert_eq!(difference::<u32>(&[3, 2, 1], &[0, 2, 0]), 0..3);
    }
}
