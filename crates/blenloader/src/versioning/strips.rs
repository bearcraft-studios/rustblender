// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/sequencer/intern/iterator.cc (`foreach_strip`), modifier.cc
// (`modifier_persistent_uid_init`), effects/ (the new effect data of `effect_ensure_initialized`)
// and strip_time/uniqueness helpers of the sequencer versioning steps use (v5.3.1).

//! The sequencer's strips in a file's blocks.

use super::enums as e;
use crate::bmain::{ListAt, Main};
use core::mem::offset_of;
use dna::{DnaStruct, Editing, Ptr, Scene, Strip, StripModifierData};

/// `seq::editing_get`: the block of a scene's sequencer data.
pub(super) fn editing(main: &Main<'_>, scene: usize) -> Option<usize> {
    let sc = main.get::<Scene>(scene, 0)?;
    main.resolve(scene, sc.ed).filter(|&b| main.get::<Editing>(b, 0).is_some())
}

/// The strips of a list and, in meta strips, theirs, each before what is in it
/// (`seq::foreach_strip`).
fn walk(main: &Main<'_>, scene: usize, first: Ptr, out: &mut Vec<usize>) {
    for s in main.list(scene, first) {
        let Some(strip) = main.get::<Strip>(s, 0) else { continue };
        out.push(s);
        if strip.r#type as i32 == e::STRIP_TYPE_META && out.len() < 1_000_000 {
            walk(main, scene, strip.seqbase.first_, out);
        }
    }
}

/// Every strip of a scene's sequencer.
pub(super) fn strips(main: &Main<'_>, scene: usize) -> Vec<usize> {
    let mut out = Vec::new();
    if let Some(ed) = editing(main, scene).and_then(|b| main.get::<Editing>(b, 0)) {
        walk(main, scene, ed.seqbase.first_, &mut out);
    }
    out
}

/// Runs `f` with every scene and every strip of its sequencer.
pub(super) fn each_strip(main: &mut Main<'_>, mut f: impl FnMut(&mut Main<'_>, usize, usize, Strip)) {
    for sc in main.ids(*b"SC") {
        for s in strips(main, sc) {
            if let Some(strip) = main.get::<Strip>(s, 0) {
                f(main, sc, s, strip);
            }
        }
    }
}

/// Changes the effect data of every strip of one type, when it is a `T`.
pub(super) fn each_effect<T: DnaStruct>(main: &mut Main<'_>, strip_type: i32, f: impl Fn(&Scene, &mut T)) {
    each_strip(main, |main, sc, _, strip| {
        if strip.r#type as i32 == strip_type
            && let Some(b) = main.resolve(sc, strip.effectdata)
            && let Some(scene) = main.get::<Scene>(sc, 0)
        {
            main.modify::<T>(b, 0, |v| f(&scene, v));
        }
    });
}

/// A strip's list of modifiers.
pub(super) fn modifiers_at(strip: usize) -> ListAt {
    ListAt { block: strip, offset: offset_of!(Strip, modifiers) }
}

/// Runs `f` on every strip modifier (every kind starts with a `StripModifierData`).
pub(super) fn each_modifier(main: &mut Main<'_>, f: impl Fn(&mut StripModifierData)) {
    each_strip(main, |main, _, s, _| {
        for md in main.list_at(modifiers_at(s)) {
            modify_head::<StripModifierData>(main, md, &f);
        }
    });
}

/// Changes the struct every kind of a family starts with (`ModifierData`, `StripModifierData`...).
pub(super) fn modify_head<T: DnaStruct>(main: &mut Main<'_>, block: usize, f: impl FnOnce(&mut T)) {
    let Some(mut head) = head::<T>(main, block) else { return };
    f(&mut head);
    main.set_bytes(block, 0, bytemuck::bytes_of(&head));
}

/// Runs `f` on every strip modifier of type `T`.
pub(super) fn each_modifier_of<T: DnaStruct>(main: &mut Main<'_>, f: impl Fn(&mut T)) {
    each_strip(main, |main, _, s, _| {
        for md in main.list_at(modifiers_at(s)) {
            main.modify::<T>(md, 0, &f);
        }
    });
}

/// The struct a block of any kind of a family starts with.
pub(super) fn head<T: DnaStruct>(main: &Main<'_>, block: usize) -> Option<T> {
    main.data(block).get(..size_of::<T>()).map(bytemuck::pod_read_unaligned)
}
