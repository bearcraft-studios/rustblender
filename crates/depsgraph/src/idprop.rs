// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenkernel/intern/idprop.cc (v5.3.1): `IDP_foreach_property`.

//! Custom properties as the graph looks at them.

use blenkernel::bmain::IdData;
use blenkernel::dna_enums::*;
use dna::{IDProperty, Ptr};

/// The IDs that custom properties point to, in order.
pub(crate) fn idprop_ids(data: &IdData, root: Ptr, f: &mut impl FnMut(Ptr)) {
    if let Some(p) = data.one::<IDProperty>(root) {
        recurse(data, p, f, 0);
    }
}

fn recurse(data: &IdData, p: &IDProperty, f: &mut impl FnMut(Ptr), depth: usize) {
    if depth > 1024 {
        return;
    }
    match i32::from(p.r#type) {
        IDP_ID => f(p.data.pointer),
        IDP_GROUP => data.list::<IDProperty>(p.data.group).for_each(|(_, p)| recurse(data, p, f, depth + 1)),
        IDP_IDPARRAY => {
            data.structs::<IDProperty>(p.data.pointer, p.len).iter().for_each(|p| recurse(data, p, f, depth + 1));
        }
        _ => {}
    }
}
