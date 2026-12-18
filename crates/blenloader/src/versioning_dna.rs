// SPDX-FileCopyrightText: 2018 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_dna.cc (v5.3.1).

//! `blo_do_versions_dna`: renames in an old file's SDNA, applied before its structs are compared
//! with the current ones, so renamed structs and members still match by name.

use makesdna::Sdna;

/// `blo_do_versions_dna`.
pub fn do_versions_dna(sdna: &mut Sdna, versionfile: u32, subversionfile: i32) {
    let atleast = |ver: u32, subver: i32| versionfile > ver || (versionfile == ver && subversionfile >= subver);
    if !atleast(280, 2) {
        // Files created in the 'blender2.8' branch between October 2016 and November 2017
        // (>= 280.0 and < 280.2).
        if versionfile >= 280 {
            sdna.patch_struct_name("SceneLayer", "ViewLayer");
            sdna.patch_struct_member_name("FileGlobal", "cur_render_layer", "cur_view_layer");
            sdna.patch_struct_member_name("ParticleEditSettings", "scene_layer", "view_layer");
            sdna.patch_struct_member_name("Scene", "active_layer", "active_view_layer");
            sdna.patch_struct_member_name("Scene", "render_layers", "view_layers");
            sdna.patch_struct_member_name("WorkSpace", "render_layer", "view_layer");
        }
    }
    if !atleast(500, 51) {
        // Old names of an experimental feature, renamed before it became official. Lets old
        // files be read; gives no forward compatibility.
        for (old, new) in [
            ("NodeGeometryClosureInput", "NodeClosureInput"),
            ("NodeGeometryClosureInputItem", "NodeClosureInputItem"),
            ("NodeGeometryClosureOutputItem", "NodeClosureOutputItem"),
            ("NodeGeometryClosureInputItems", "NodeClosureInputItems"),
            ("NodeGeometryClosureOutputItems", "NodeClosureOutputItems"),
            ("NodeGeometryClosureOutput", "NodeClosureOutput"),
            ("NodeGeometryEvaluateClosureInputItem", "NodeEvaluateClosureInputItem"),
            ("NodeGeometryEvaluateClosureOutputItem", "NodeEvaluateClosureOutputItem"),
            ("NodeGeometryEvaluateClosureInputItems", "NodeEvaluateClosureInputItems"),
            ("NodeGeometryEvaluateClosureOutputItems", "NodeEvaluateClosureOutputItems"),
            ("NodeGeometryEvaluateClosure", "NodeEvaluateClosure"),
            ("NodeGeometryCombineBundleItem", "NodeCombineBundleItem"),
            ("NodeGeometryCombineBundle", "NodeCombineBundle"),
            ("NodeGeometrySeparateBundleItem", "NodeSeparateBundleItem"),
            ("NodeGeometrySeparateBundle", "NodeSeparateBundle"),
        ] {
            sdna.patch_struct_name(old, new);
        }
    }
}
