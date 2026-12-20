// SPDX-FileCopyrightText: 2022 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/draw/intern/draw_handle.hh (v5.3.1): the numbers by which draw calls
// refer to an object's matrices, bounds and colours in the draw manager's buffers.

/// Index of a resource, with the handedness of its matrix in the highest bit: mirrored objects
/// sort last, and their triangles wind the other way. 0 is the identity transform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct ResourceId {
    pub raw: u32,
}

impl ResourceId {
    #[must_use]
    pub fn new(index: u32, inverted_handedness: bool) -> Self {
        Self { raw: index | if inverted_handedness { 0x8000_0000 } else { 0 } }
    }

    #[must_use]
    pub fn has_inverted_handedness(self) -> bool {
        self.raw & 0x8000_0000 != 0
    }

    #[must_use]
    pub fn index(self) -> u32 {
        self.raw & 0x7FFF_FFFF
    }
}

/// Resources next to each other: the instances of one object (`ResourceHandleRange`). They share
/// their handedness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceHandle {
    pub first: ResourceId,
    pub count: u32,
}

impl Default for ResourceHandle {
    fn default() -> Self {
        Self { first: ResourceId::default(), count: 1 }
    }
}

impl ResourceHandle {
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.first.raw != 0
    }

    pub fn ids(&self) -> impl Iterator<Item = u32> + use<> {
        let raw = self.first.raw;
        (0..self.count).map(move |i| raw + i)
    }
}
