// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every ported modifier on the test meshes against Blender 5.3.1's, but those with an Armature modifier, which
//! need a rig posed by the dependency graph (`crates/depsgraph/tests/modifier_rigs.rs`). See `cases/mod.rs`.

mod cases;

#[test]
fn modifiers_as_blender() {
    cases::modifiers_as_blender(None);
}
