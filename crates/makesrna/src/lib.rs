// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The definitions of RNA: every struct, property, enum item and function of the original, with
//! its texts, limits, defaults and flags ([`define`]), and the callbacks ported so far
//! ([`runtime`]).
//!
//! [`blender_rna`] builds them once, when first asked.

#[rustfmt::skip]
pub mod consts;
pub mod define;
pub mod dump;
pub mod runtime;

use rna::BlenderRna;
use std::sync::LazyLock;

static BLENDER_RNA: LazyLock<BlenderRna> = LazyLock::new(build);

/// The definitions (`RNA_blender_rna_get`).
#[must_use]
pub fn blender_rna() -> &'static BlenderRna {
    &BLENDER_RNA
}

/// Runs every definition (`rna_preprocess`). [`blender_rna`] keeps the result; Python's own
/// classes are added to a copy made here.
#[must_use]
pub fn build() -> BlenderRna {
    let mut brna = BlenderRna::new();
    for (_, define) in define::PROCESS_ITEMS {
        define(&mut brna);
    }
    define::node_ui_text::register_node_ui_texts(&mut brna);
    define::node_define::register_node_rna(&mut brna);
    brna.finish(&runtime::registry());
    brna
}
