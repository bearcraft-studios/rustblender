// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The pipeline cache on disk: the driver's compiled pipelines from the last start, so the next
//! start skips compiling them (Vulkan; other backends have no application-managed cache and
//! keep their own). One file per adapter, named by wgpu's key for it.

#![allow(unsafe_code)]

use std::path::{Path, PathBuf};

/// A pipeline cache loaded from (and saved back to) one file.
pub struct DiskPipelineCache {
    pub cache: wgpu::PipelineCache,
    path: PathBuf,
    /// Size of the data the cache was loaded with (0 when there was none).
    loaded_len: usize,
}

impl DiskPipelineCache {
    /// Loads the cache for `adapter` from `dir`, or starts an empty one. `None` when the device
    /// has no pipeline cache (feature not enabled, or a backend without one).
    #[must_use]
    pub fn load(device: &wgpu::Device, adapter: &wgpu::AdapterInfo, dir: &Path) -> Option<DiskPipelineCache> {
        if !device.features().contains(wgpu::Features::PIPELINE_CACHE) {
            return None;
        }
        let path = dir.join(wgpu::util::pipeline_cache_key(adapter)?);
        let data = std::fs::read(&path).ok();
        // SAFETY: `data` is `None` or bytes this program wrote from `PipelineCache::get_data`
        // into a file named by `pipeline_cache_key` for this adapter. wgpu checks a header in the
        // data before handing it to the driver (magic, wgpu's cache ABI, backend, adapter key,
        // driver validation key, length and hash), and with `fallback: true` data that fails the
        // check (an old, foreign or damaged file) gives an empty cache instead of an error.
        let cache = unsafe {
            device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
                label: Some("pipelines"),
                data: data.as_deref(),
                fallback: true,
            })
        };
        Some(DiskPipelineCache { cache, path, loaded_len: data.map_or(0, |d| d.len()) })
    }

    /// Whether the cache started from data on disk.
    #[must_use]
    pub fn was_loaded(&self) -> bool {
        self.loaded_len > 0
    }

    /// Writes the cache back when it grew (new pipelines were compiled into it). Written to a
    /// temporary file first, then renamed over the old one, so a crash never leaves half a file.
    pub fn save(&self) -> std::io::Result<()> {
        let Some(data) = self.cache.get_data() else { return Ok(()) };
        if data.len() == self.loaded_len {
            return Ok(());
        }
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("tmp");
        std::fs::write(&tmp, &data)?;
        std::fs::rename(&tmp, &self.path)
    }
}
