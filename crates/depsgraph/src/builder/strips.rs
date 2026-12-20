// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// After `seq::foreach_strip` of source/blender/sequencer/intern/iterator.cc and the strip callbacks of
// source/blender/depsgraph/intern/builder/deg_builder_nodes.cc (v5.3.1).

//! The strips of a scene's sequencer.

use blenkernel::bmain::IdData;
use blenkernel::dna_enums::*;
use dna::{Editing, ListBase, Ptr, Scene, Strip, StripModifierData};

pub(super) fn has_editing(data: &IdData) -> bool {
    data.own::<Scene>().is_some_and(|s| !s.ed.is_null())
}

/// All strips, those in metastrips after their metastrip.
pub(super) fn all(data: &IdData) -> Vec<&Strip> {
    fn walk<'d>(data: &'d IdData, list: ListBase, out: &mut Vec<&'d Strip>, depth: usize) {
        if depth > 64 {
            return;
        }
        for (_, strip) in data.list::<Strip>(list) {
            out.push(strip);
            if strip.r#type as i32 == STRIP_TYPE_META {
                walk(data, strip.seqbase, out, depth + 1);
            }
        }
    }
    let mut out = Vec::new();
    if let Some(ed) = data.own::<Scene>().and_then(|s| data.one::<Editing>(s.ed)) {
        walk(data, ed.seqbase, &mut out, 0);
    }
    out
}

/// The node groups that a strip's effect and its modifiers run.
pub(super) fn node_groups(data: &IdData, strip: &Strip) -> Vec<Ptr> {
    let mut out = Vec::new();
    if strip.r#type as i32 == STRIP_TYPE_COMPOSITOR
        && let Some(vars) = data.one::<dna::CompositorEffectVars>(strip.effectdata)
    {
        out.push(vars.node_group);
    }
    for (at, md) in data.list::<StripModifierData>(strip.modifiers) {
        if md.r#type as i32 == eSeqModifierType_Compositor
            && let Some(md) = data.one::<dna::SequencerCompositorModifierData>(at)
        {
            out.push(md.node_group);
        }
    }
    out.retain(|p| !p.is_null());
    out
}
