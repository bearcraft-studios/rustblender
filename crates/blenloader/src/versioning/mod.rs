// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// The order of the steps is that of `do_versions`, `do_versions_after_linking`
// (source/blender/blenloader/intern/readfile.cc) and `do_versions_after_setup`
// (versioning_common.cc) (v5.3.1).

//! `do_versions`: changing an old file's values into what the current version expects, step by
//! step in the original's order. Each step runs for files older than its version and
//! subversion (`MAIN_VERSION_FILE_ATLEAST`).
//!
//! The steps of each version are in `v280` to `v503`, named after the original's files; what they
//! share is in `common` (walks and defaults), `nodes` (node trees), `anim` (animation and
//! actions), `idprop` (custom properties), `strips` (the sequencer), `attributes` and `mesh`
//! (geometry). A step of which a part is not ported says so where it stands, and tells the user
//! through [`Main::miss`] when a file has data for that part.

mod after_setup;
mod anim;
mod anim_convertor;
mod attributes;
mod auto_smooth;
mod common;
mod cycles;
mod enums;
mod grease_pencil;
mod grease_pencil_convert;
mod grease_pencil_modifiers;
mod idprop;
mod legacy_read;
mod mesh;
mod nodes;
mod strips;
mod system_properties;
#[cfg(test)]
mod tests;
mod v280;
mod v280_nodes;
mod v290;
mod v300;
mod v300_data;
mod v300_nodes;
mod v400;
mod v401;
mod v402;
mod v403;
mod v404;
mod v405;
mod v405_nodes;
mod v500;
mod v500_nodes;
mod v501;
mod v502;
mod v503;

use crate::bmain::Main;

/// What reading an old file does before versioning it.
pub fn read_legacy_data(main: &mut Main<'_>) {
    legacy_read::read_legacy_data(main);
}

/// Runs every ported step on a file just read: those of each version, then those the original
/// runs once libraries are linked (`do_versions_after_linking`), then those that need the whole
/// file in place (`do_versions_after_setup`).
pub fn do_versions(main: &mut Main<'_>) {
    system_properties::generate(main);
    v280::do_versions_280(main);
    v290::do_versions_290(main);
    v300::do_versions_300(main);
    v400::do_versions_400(main);
    v401::do_versions_401(main);
    v402::do_versions_402(main);
    v403::do_versions_403(main);
    v404::do_versions_404(main);
    v405::do_versions_405(main);
    v500::do_versions_500(main);
    v501::do_versions_501(main);
    v502::do_versions_502(main);
    v503::do_versions_503(main);

    nodes::verify_sockets(main);
    v280::do_versions_after_linking_280(main);
    v290::do_versions_after_linking_290(main);
    v300::do_versions_after_linking_300(main);
    v400::do_versions_after_linking_400(main);
    v401::do_versions_after_linking_401(main);
    v402::do_versions_after_linking_402(main);
    v403::do_versions_after_linking_403(main);
    v404::do_versions_after_linking_404(main);
    v405::do_versions_after_linking_405(main);
    v500::do_versions_after_linking_500(main);
    v501::do_versions_after_linking_501(main);
    v502::do_versions_after_linking_502(main);
    v503::do_versions_after_linking_503(main);

    after_setup::do_versions_after_setup(main);
    cycles::do_versions_cycles(main);
}
