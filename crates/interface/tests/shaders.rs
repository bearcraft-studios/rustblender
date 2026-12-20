// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every WGSL shader parses and validates, so a mistake fails the tests instead of a frame.

#![allow(clippy::unwrap_used, clippy::panic)]

#[test]
fn shaders_validate() {
    for src in [include_str!("../src/shaders/ui_frame.wgsl"), include_str!("../src/shaders/ui_list.wgsl")] {
        let module = naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
        naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
    }
}
