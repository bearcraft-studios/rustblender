// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `do_versions_after_setup` of
// source/blender/blenloader/intern/versioning_common.cc (v5.3.1).

//! The steps that need the whole file in place: those that add data-blocks.

use super::attributes::unique_name_with;
use super::common::*;
use super::enums as e;
use super::strips::head;
use crate::bmain::Main;
use dna::Ptr;

/// `do_versions_after_setup`. Not ported yet: proxies to library overrides (3.2.1), the roots of
/// overrides (3.2.3).
pub(super) fn do_versions_after_setup(main: &mut Main<'_>) {
    if !main.version_file_atleast(302, 1) {
        let proxied = |&ob: &usize| main.get::<dna::Object>(ob, 0).is_some_and(|o| !o.proxy.is_null());
        if main.ids(*b"OB").iter().any(proxied) {
            main.miss("3.2.1 proxies of linked objects, which are library overrides now");
        }
    }
    if !main.version_file_atleast(302, 3) {
        let rootless = |&id: &usize| {
            let library = head::<dna::ID>(main, id).and_then(|i| main.resolve(id, i.override_library));
            let library = library.and_then(|b| main.get::<dna::IDOverrideLibrary>(b, 0));
            library.is_some_and(|o| !o.reference.is_null() && o.hierarchy_root.is_null())
        };
        if main.all_ids().iter().any(rootless) {
            main.miss("3.2.3 which library overrides belong together");
        }
    }
    if !main.version_file_atleast(404, 2) {
        super::anim::convert_legacy_action_assignments(main);
    }
    // Started at 4.1.2, with a flag that could stay set until then.
    if !main.version_file_atleast(402, 22) {
        super::auto_smooth::convert(main);
    }
    if !main.version_file_atleast(403, 3) && has_legacy_drawings(main) {
        main.miss("4.3.3 grease pencil objects of before 4.3 (the original can crash on the file they stay in)");
    }
    if !main.version_file_atleast(500, 4) {
        scene_trees_to_groups(main);
    }
    if !main.version_file_atleast(501, 29) {
        // Modifiers whose node group is of no known type.
        for ob in main.ids(*b"OB") {
            for md in modifiers(main, ob) {
                let Some(nmd) = main.get::<dna::NodesModifierData>(md, 0) else { continue };
                let group = main.resolve(ob, nmd.node_group).and_then(|g| main.get::<dna::bNodeTree>(g, 0));
                if group.is_some_and(|g| dna::str_of(&g.idname) != "GeometryNodeTree") {
                    main.modify::<dna::NodesModifierData>(md, 0, |m| m.node_group = Ptr::NULL);
                }
            }
        }
    }
}

/// 5.0.4: the compositing nodes of a scene become a node group of their own, used by an effect of
/// the scene.
fn scene_trees_to_groups(main: &mut Main<'_>) {
    for sc in main.ids(*b"SC") {
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        let Some(tree) = main.resolve(sc, scene.nodetree) else { continue };
        let names: Vec<String> = main
            .ids(*b"NT")
            .into_iter()
            .filter_map(|nt| main.get::<dna::bNodeTree>(nt, 0))
            .map(|t| dna::str_of(&t.id.name).get(2..).unwrap_or_default().to_owned())
            .collect();
        main.modify::<dna::bNodeTree>(tree, 0, |t| {
            t.id.flag &= !(e::ID_FLAG_EMBEDDED_DATA as i16);
            t.owner_id = Ptr::NULL;
            let name = dna::str_of(&t.id.name).get(2..).unwrap_or_default().to_owned();
            let name = unique_name_with('.', &name, |n| names.iter().any(|t| t == n));
            dna::set_str(&mut t.id.name, &format!("NT{name}"));
        });
        main.split_off_id(tree, *b"NT");
        main.modify::<dna::Scene>(sc, 0, |s| s.nodetree = Ptr::NULL);
        super::v503::compositing_group_to_effect(main, sc, tree);
    }
}

/// Whether there is grease pencil of before 4.3 that is a drawing: the data of an object, or not
/// marked as annotations (`legacy_main` of grease_pencil_convert_legacy.cc).
fn has_legacy_drawings(main: &Main<'_>) -> bool {
    let object =
        |ob: usize| main.get::<dna::Object>(ob, 0).is_some_and(|o| i32::from(o.r#type) == e::OB_GPENCIL_LEGACY);
    let drawing = |gd: usize| main.get::<dna::bGPdata>(gd, 0).is_some_and(|g| g.flag & e::GP_DATA_ANNOTATIONS == 0);
    main.ids(*b"OB").into_iter().any(object) || main.ids(*b"GD").into_iter().any(drawing)
}
