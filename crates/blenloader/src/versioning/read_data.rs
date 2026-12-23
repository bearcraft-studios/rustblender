// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2007 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from `direct_link_area` of source/blender/blenkernel/intern/screen.cc,
// `window_manager_blend_read_data` of source/blender/windowmanager/intern/wm.cc,
// `particle_settings_blend_read_data` and `particle_settings_blend_read_after_liblink` of
// source/blender/blenkernel/intern/particle.cc, and the reading part of `node_foreach_id` in
// source/blender/editors/space_node/space_node.cc (v5.3.1).

//! What reading changes in the data of a file of any version, before versioning: values only a
//! running program has are reset, and those that could harm it are limited.
//!
//! Only members that are stored; what the original keeps in `runtime` structs is not in a file.
//! Not ported: the user counts of IDs (`BKE_main_id_refcount_recompute`), which need
//! `BKE_library_foreach_ID_link` for every type.

use super::common::spaces;
use super::enums as e;
use crate::bmain::Main;
use dna::Ptr;

/// Whether there are boid rules of this type (`boid_rule_struct_size` is not 0).
fn is_boid_rule(rule: i32) -> bool {
    matches!(
        rule,
        e::eBoidRuleType_None
            | e::eBoidRuleType_Goal
            | e::eBoidRuleType_Avoid
            | e::eBoidRuleType_AvoidCollision
            | e::eBoidRuleType_Separate
            | e::eBoidRuleType_Flock
            | e::eBoidRuleType_FollowLeader
            | e::eBoidRuleType_AverageSpeed
            | e::eBoidRuleType_Fight
    )
}

/// `direct_link_area` for the areas of a list.
fn areas(main: &mut Main<'_>, owner: usize, first: Ptr) {
    for area in main.list(owner, first) {
        main.modify::<dna::ScrArea>(area, 0, |a| {
            // Always unset, so that the type of the area reads right. (The original keeps the type of
            // editors it doesn't have here for versioning; ours finds those in `spacetype`.)
            a.butspacetype = e::SPACE_EMPTY as u8;
            a.region_active_win = -1;
            a.flag &= !(e::AREA_FLAG_ACTIVE_TOOL_UPDATE as i16);
        });
    }
}

/// `window_manager_blend_read_data`.
fn window_managers(main: &mut Main<'_>) {
    for wm in main.ids(*b"WM") {
        let Some(m) = main.get::<dna::wmWindowManager>(wm, 0) else { continue };
        for win in main.list(wm, m.windows.first_) {
            let Some(w) = main.get::<dna::wmWindow>(win, 0) else { continue };
            areas(main, wm, w.global_areas.areabase.first_);
            main.modify::<dna::wmWindow>(win, 0, |w| {
                w.active = 0;
                (w.cursor, w.lastcursor, w.modalcursor, w.grabcursor) = (0, 0, 0, 0);
                w.addmousemove = 1;
                (w.event_queue_check_click, w.event_queue_check_drag) = (0, 0);
                w.event_queue_check_drag_handled = 0;
                w.event_queue_consecutive_gesture_type = 0;
                w.event_queue_consecutive_gesture_data = Ptr::NULL;
            });
            if let Some(format) = main.resolve(wm, w.stereo3d_format) {
                main.modify::<dna::Stereo3dFormat>(format, 0, |f| {
                    if i32::from(f.display_mode) == e::S3D_DISPLAY_PAGEFLIP {
                        f.display_mode = e::S3D_DISPLAY_ANAGLYPH as u8;
                    }
                });
            }
        }
        main.modify::<dna::wmWindowManager>(wm, 0, |m| {
            (m.init_flag, m.op_undo_depth) = (0, 0);
            (m.extensions_updates, m.extensions_blocked) = (e::WM_EXTENSIONS_UPDATE_UNSET, 0);
        });
    }
}

/// `particle_settings_blend_read_data` and `particle_settings_blend_read_after_liblink`.
fn particle_settings(main: &mut Main<'_>) {
    for part in main.ids(*b"PA") {
        let Some(p) = main.get::<dna::ParticleSettings>(part, 0) else { continue };
        let boids = main.resolve(part, p.boids).and_then(|b| main.get::<dna::BoidSettings>(b, 0));
        for state in boids.map_or(Vec::new(), |b| main.list(part, b.states.first_)) {
            let Some(s) = main.get::<dna::BoidState>(state, 0) else { continue };
            for rule in main.list(part, s.rules.first_) {
                main.modify::<dna::BoidRule>(rule, 0, |r| {
                    if !is_boid_rule(r.r#type) {
                        r.r#type = e::eBoidRuleType_None;
                    }
                });
            }
        }
        if p.instance_collection.is_null() {
            for weight in main.list(part, p.instance_weights.first_) {
                main.remove(weight);
            }
        }
        main.modify::<dna::ParticleSettings>(part, 0, |p| {
            p.trail_count = p.trail_count.clamp(1, 100_000);
            if p.instance_collection.is_null() {
                (p.instance_weights.first_, p.instance_weights.last_) = (Ptr::NULL, Ptr::NULL);
            }
        });
    }
}

/// What the types change in their data as it is read (`IDTypeInfo::blend_read_data`), where it is
/// stored: areas, windows, particle settings.
pub(super) fn blend_read_data(main: &mut Main<'_>) {
    for screen in main.ids(*b"SN") {
        if let Some(s) = main.get::<dna::bScreen>(screen, 0) {
            areas(main, screen, s.areabase.first_);
        }
    }
    window_managers(main);
    particle_settings(main);
}

/// The node tree of a data-block, of its own or itself (`node_tree_from_id`).
fn node_tree_from_id(main: &Main<'_>, id: Ptr) -> Ptr {
    let at = super::common::node_trees(main).into_iter().find(|&(owner, _)| main.address(owner) == id);
    at.map_or(Ptr::NULL, |(_, tree)| main.address(tree))
}

/// `node_foreach_id`: a node editor without a tree shows that of its data-block, which versioning
/// may just have made.
pub(super) fn node_editors(main: &mut Main<'_>) {
    for screen in main.ids(*b"SN") {
        for space in spaces::<dna::SpaceNode>(main, screen) {
            let Some(s) = main.get::<dna::SpaceNode>(space, 0) else { continue };
            // Of node trees only groups, IDs of their own, are found from here.
            if s.id.is_null() || main.resolve(screen, s.nodetree).is_some() {
                continue;
            }
            let tree = node_tree_from_id(main, s.id);
            main.modify::<dna::SpaceNode>(space, 0, |s| s.nodetree = tree);
            if let Some(path) = main.resolve(screen, s.treepath.first_) {
                main.modify::<dna::bNodeTreePath>(path, 0, |p| p.nodetree = tree);
            }
        }
    }
}
