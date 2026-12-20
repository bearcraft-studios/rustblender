// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesrna/intern/rna_scene.cc (v5.3.1) by hand; tools/convert.py puts it in
// src/define/rna_scene.rs.

/// The last two snap elements, which snap each object on its own.
static rna_enum_snap_element_individual_items: &[EnumPropertyItem] =
    rna_enum_snap_element_items.split_at(rna_enum_snap_element_items.len() - 2).1;
