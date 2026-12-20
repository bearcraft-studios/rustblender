// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! **Until imbuf is ported**: the image files the draw engines need, read without it. Matcaps are
//! OpenEXR files with lossy DCT compression, packed textures are PNGs.

pub mod half;
pub mod openexr;
pub mod png_image;
