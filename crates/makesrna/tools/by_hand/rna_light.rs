// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/editors/object/object_add.cc (v5.3.1) by hand; tools/convert.py puts it in
// src/define/rna_light.rs.

/// The program has the list of object_add.cc, with icons, not the one of rna_light.cc that only its
/// build uses.
pub static rna_enum_light_type_items: &[EnumPropertyItem] = &[
    item(LA_LOCAL, "POINT", ICON_LIGHT_POINT, "Point", "Omnidirectional point light source"),
    item(LA_SUN, "SUN", ICON_LIGHT_SUN, "Sun", "Constant direction parallel ray light source"),
    item(LA_SPOT, "SPOT", ICON_LIGHT_SPOT, "Spot", "Directional cone light source"),
    item(LA_AREA, "AREA", ICON_LIGHT_AREA, "Area", "Directional area light source"),
];
