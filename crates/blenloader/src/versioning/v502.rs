// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_502.cc (v5.3.1).

use super::anim::{all_nla_tracks, escape, fix_paths, is_local, shift_socket_paths};
use super::attributes::{rename_attribute, unique_name_with};
use super::common::*;
use super::enums as e;
use super::idprop;
use super::mesh;
use super::nodes::{InOut, Tree, interface_sockets, trees_of};
use super::strips::{each_effect, each_modifier, each_strip, modify_head};
use crate::bmain::Main;
use InOut::{In, Out};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{Ptr, bNodeSocket};

/// `blo_do_versions_502`.
pub(super) fn do_versions_502(main: &mut Main<'_>) {
    if !main.version_file_atleast(502, 1) {
        each_scene(main, |s| s.r.mode |= R_SAVE_OUTPUT);
    }
    if !main.version_file_atleast(502, 4) {
        for br in brushes_with_gpencil_settings(main) {
            main.modify::<dna::Brush>(br, 0, |b| b.blend = 0);
        }
    }
    if !main.version_file_atleast(502, 5) {
        each_node(main, None, |main, owner, node| {
            let Some(n) = main.get::<dna::bNode>(node, 0) else { return };
            if n.type_legacy != FN_NODE_INPUT_VECTOR {
                return;
            }
            if let Some(storage) = main.resolve(owner, n.storage) {
                main.modify::<dna::NodeInputVector>(storage, 0, |d| {
                    d.vector[3] = 0.0;
                    d.dimensions = 3;
                });
            }
        });
    }
    if !main.version_file_atleast(502, 6) {
        each_sequencer_tool_settings(main, |t| t.snap_flag |= SEQ_SNAP_TO_ALL_CHANNEL_STRIPS);
    }
    if !main.version_file_atleast(502, 7) {
        each_scene(main, |s| s.r.anisotropic_filter = 2);
    }
    if !main.version_file_atleast(502, 9) {
        for me in main.ids(*b"ME") {
            mesh::freestyle_marks_to_generic(main, me);
        }
    }
    if !main.version_file_atleast(502, 10) {
        each_scene(main, |s| {
            if s.r.ffcodecdata.codec == 28 {
                s.r.ffcodecdata.codec = 27;
            }
        });
    }
    if !main.version_file_atleast(502, 11) {
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts) = main.resolve(sc, scene.toolsettings).and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            else {
                continue;
            };
            if let Some(gp) = main.resolve(sc, ts.gp_paint) {
                main.modify::<dna::GpPaint>(gp, 0, |g| {
                    g.paint.unified_paint_settings.flag &= !UNIFIED_PAINT_DEPRECATED
                });
            }
        }
    }
    if !main.version_file_atleast(502, 12) {
        each_space::<dna::SpaceNode>(main, |s| {
            s.overlay.flag |= SN_OVERLAY_SHOW_RENDER_REGION;
            s.overlay.passepartout_alpha = 0.5;
        });
    }
    if !main.version_file_atleast(502, 13) {
        // Linear modifiers are no option any more.
        each_strip(main, |main, _, s, _| {
            main.modify::<dna::Strip>(s, 0, |s| s.flag &= !(1 << 23));
        });
    }
    if !main.version_file_atleast(502, 14) {
        // `fix_single_point_curves_custom_knots`.
        for cu in main.ids(*b"CU") {
            let Some(curve) = main.get::<dna::Curve>(cu, 0) else { continue };
            for nu in main.list(cu, curve.nurb.first_) {
                let Some(n) = main.get::<dna::Nurb>(nu, 0) else { continue };
                let keep = (e::CU_NURB_CYCLIC | e::CU_NURB_BEZIER | e::CU_NURB_ENDPOINT) as i16;
                let custom = e::CU_NURB_CUSTOM as i16;
                let (u, v) = (main.resolve(cu, n.knotsu).is_none(), main.resolve(cu, n.knotsv).is_none());
                main.modify::<dna::Nurb>(nu, 0, |n| {
                    if u && n.flagu & custom != 0 {
                        n.flagu &= keep;
                    }
                    if v && n.flagv & custom != 0 {
                        n.flagv &= keep;
                    }
                });
            }
        }
    }
    if !main.version_file_atleast(502, 15) {
        each_scene(main, |s| s.r.scemode |= R_USE_TEXTURE_CACHE);
    }
    if !main.version_file_atleast(502, 16) {
        for br in brushes_with_gpencil_settings(main) {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if let Some(gs) = main.resolve(br, brush.gpencil_settings) {
                main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                    g.curve_type = CURVE_TYPE_POLY;
                    g.conversion_threshold = 0.001;
                });
            }
        }
    }
    if !main.version_file_atleast(502, 17) {
        each_gp_style(main, |g| {
            g.placement_mode = GP_MATERIAL_PLACEMENT_COUNT;
            g.placement_count = 1;
            g.placement_density = 10.0;
            g.placement_radius_spacing = 100.0;
        });
    }
    if !main.version_file_atleast(502, 18) {
        // The sculpt mode's automasking settings move into their own struct on its paint
        // settings, the cavity curves copied (`BKE_curvemapping_copy`).
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts) = main.resolve(sc, scene.toolsettings).and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            else {
                continue;
            };
            let Some(sculpt_block) = main.resolve(sc, ts.sculpt) else { continue };
            let Some(sculpt) = main.get::<dna::Sculpt>(sculpt_block, 0) else { continue };
            let mut settings: dna::MeshAutomaskingSettings = bytemuck::Zeroable::zeroed();
            settings.flags = sculpt.automasking_flags;
            settings.boundary_edges_propagation_steps = sculpt.automasking_boundary_edges_propagation_steps;
            settings.cavity_blur_steps = sculpt.automasking_cavity_blur_steps;
            settings.cavity_factor = sculpt.automasking_cavity_factor;
            settings.start_normal_limit = sculpt.automasking_start_normal_limit;
            settings.start_normal_falloff = sculpt.automasking_start_normal_falloff;
            settings.view_normal_limit = sculpt.automasking_view_normal_limit;
            settings.view_normal_falloff = sculpt.automasking_view_normal_falloff;
            settings.cavity_curve = copy_curve_mapping(main, sc, sculpt.automasking_cavity_curve);
            settings.cavity_curve_op = copy_curve_mapping(main, sc, sculpt.automasking_cavity_curve_op);
            let ptr = main.add_data(sc, &[settings]);
            main.modify::<dna::Sculpt>(sculpt_block, 0, |sd| sd.paint.mesh_automasking_settings = ptr);
        }
    }
    if !main.version_file_atleast(502, 19) {
        interface_identifiers(main);
    }
    if !main.version_file_atleast(502, 20) {
        // The same for sculpt brushes, without the second cavity curve.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if brush.ob_mode != OB_MODE_SCULPT {
                continue;
            }
            let mut settings: dna::MeshAutomaskingSettings = bytemuck::Zeroable::zeroed();
            settings.flags = brush.automasking_flags;
            settings.boundary_edges_propagation_steps = brush.automasking_boundary_edges_propagation_steps;
            settings.cavity_blur_steps = brush.automasking_cavity_blur_steps;
            settings.cavity_factor = brush.automasking_cavity_factor;
            settings.start_normal_falloff = brush.automasking_start_normal_falloff;
            settings.start_normal_limit = brush.automasking_start_normal_limit;
            settings.view_normal_falloff = brush.automasking_view_normal_falloff;
            settings.view_normal_limit = brush.automasking_view_normal_limit;
            settings.cavity_curve = copy_curve_mapping(main, br, brush.automasking_cavity_curve);
            settings.cavity_curve_op = Ptr::NULL;
            let ptr = main.add_data(br, &[settings]);
            main.modify::<dna::Brush>(br, 0, |b| b.mesh_automasking_settings = ptr);
        }
    }
    if !main.version_file_atleast(502, 21) {
        each_gp_style(main, |g| {
            g.random_size_factor = 0.0;
            g.random_strength_factor = 0.0;
            g.random_rotation_factor = 0.0;
            g.random_hue_factor = 0.0;
            g.random_saturation_factor = 0.0;
            g.random_value_factor = 0.0;
            g.random_noise_scale = 1.0;
        });
    }
    if !main.version_file_atleast(502, 22) {
        each_modifier(main, |m| {
            if m.flag & e::STRIP_MODIFIER_FLAG_MUTE as u32 == 0 {
                m.flag |= e::STRIP_MODIFIER_FLAG_SHOW_PREVIEW as u32;
            }
        });
    }
    if !main.version_file_atleast(502, 23) {
        // The Viewer node's ID is no longer set to the Viewer image.
        each_node(main, Some(NTREE_COMPOSIT), |main, _, node| {
            main.modify::<dna::bNode>(node, 0, |n| {
                if n.type_legacy == CMP_NODE_VIEWER {
                    n.id = Ptr::NULL;
                }
            });
        });
    }
    if !main.version_file_atleast(502, 24) {
        each_node(main, Some(NTREE_SHADER), |main, owner, node| {
            let Some(n) = main.get::<dna::bNode>(node, 0) else { return };
            if n.type_legacy == SH_NODE_RAYCAST && main.resolve(owner, n.storage).is_none() {
                let ptr = main.add_data(owner, &[<dna::NodeShaderRaycast as bytemuck::Zeroable>::zeroed()]);
                main.modify::<dna::bNode>(node, 0, |n| n.storage = ptr);
            }
        });
    }
    if !main.version_file_atleast(502, 25) {
        each_space::<dna::SpaceOutliner>(main, |s| s.flag |= SO_SCROLL_TO_ACTIVE);
    }
    if !main.version_file_atleast(502, 26) {
        for tree in trees_of(main, e::NTREE_GEOMETRY) {
            for node in tree.nodes(main) {
                if matches!(tree.node_type(main, node), e::FN_NODE_COMPARE | e::FN_NODE_RANDOM_VALUE) {
                    dynamic_socket_suffixes(main, tree, node, In, "_", None);
                    dynamic_socket_suffixes(main, tree, node, Out, "_", None);
                }
            }
        }
    }
    if !main.version_file_atleast(502, 28) {
        each_effect::<dna::TextVars>(main, e::STRIP_TYPE_TEXT, |_, v| v.space_line = 1.0);
        // Compositor effects that an older version saved without their data.
        each_strip(main, |main, sc, s, strip| {
            if strip.r#type as i32 == e::STRIP_TYPE_COMPOSITOR && main.resolve(sc, strip.effectdata).is_none() {
                let data = main.add_data(sc, &[dna::CompositorEffectVars::zeroed()]);
                main.modify::<dna::Strip>(s, 0, |s| s.effectdata = data);
            }
        });
    }
    if !main.version_file_atleast(502, 29) {
        // Sequencers get a scrubbing region under their footer.
        each_space_regions::<dna::SpaceSeq>(main, |main, sr, holder| {
            if let Some(r) = add_region_if_not_found(main, sr, holder, RGN_TYPE_SCRUBBING, RGN_TYPE_FOOTER) {
                main.modify::<dna::ARegion>(r, 0, |r| {
                    r.alignment = RGN_ALIGN_BOTTOM | RGN_STACK_ON_PREV | RGN_ALIGN_HIDE_WITH_PREV;
                });
            }
        });
    }
    if !main.version_file_atleast(502, 30) {
        strip_modifier_groups(main);
    }
    if !main.version_file_atleast(502, 31) {
        // The UV seam attribute is no longer hidden.
        for me in main.ids(*b"ME") {
            let Some(mesh) = main.get::<dna::Mesh>(me, 0) else { continue };
            rename_attribute(main, me, &mesh.attribute_storage, ".uv_seam", "uv_seam");
        }
    }
    if !main.version_file_atleast(502, 34) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            tree.rename_sockets(main, e::CMP_NODE_SWITCH, &[In], &[("On", "True"), ("Off", "False")]);
            tree.rename_sockets(main, e::CMP_NODE_SWITCH, &[Out], &[("Image", "Output")]);
            for node in tree.nodes_of(main, e::CMP_NODE_SWITCH) {
                tree.set_node_type(main, node, e::GEO_NODE_SWITCH, "GeometryNodeSwitch");
                let mut s = dna::NodeSwitch::zeroed();
                s.input_type = e::SOCK_RGBA as _;
                tree.set_storage(main, node, &s);
            }
        }
    }
    if !main.version_file_atleast(502, 35) {
        for ob in main.ids(*b"OB") {
            main.modify::<dna::Object>(ob, 0, |o| o.parent_bone_head_tail_factor = 1.0);
        }
    }
    if !main.version_file_atleast(502, 37) {
        each_effect::<dna::TextVars>(main, e::STRIP_TYPE_TEXT, |_, v| {
            v.abs_space_line = 60.0;
            v.flag &= !(e::SEQ_TEXT_USE_ABSOLUTE_LINE_SPACING as u8);
        });
    }
    if !main.version_file_atleast(502, 38) {
        for br in brushes_with_gpencil_settings(main) {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if let Some(gs) = main.resolve(br, brush.gpencil_settings) {
                main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                    g.fill_gap_factor = 0.4;
                    g.flag |= GP_BRUSH_FILL_INTERNAL_GAPS;
                });
            }
        }
    }
    if !main.version_file_atleast(502, 39) {
        each_space::<dna::SpaceSeq>(main, |s| {
            s.preview_overlay.flag |= SEQ_PREVIEW_SHOW_COMPOSITION_GUIDES;
            s.preview_overlay.composition_guide_color = [0.5, 0.5, 0.5, 1.0];
        });
    }
    if !main.version_file_atleast(502, 40) {
        for wm in main.ids(*b"WM") {
            main.modify::<dna::wmWindowManager>(wm, 0, |w| {
                let x = &mut w.xr.session_settings;
                x.viewfinder_enabled = 0;
                x.viewfinder_crosshair_enabled = 1;
                x.viewfinder_hand = XR_VIEWFINDER_HAND_RIGHT;
                x.viewfinder_scale = 1.0;
                x.viewfinder_passepartout_overscan = 0.5;
                x.viewfinder_passepartout_opacity = 0.5;
            });
        }
    }
    if !main.version_file_atleast(502, 41) {
        each_effect::<dna::SolidColorVars>(main, e::STRIP_TYPE_COLOR, |scene, v| {
            (v.width, v.height) = (scene.r.xsch, scene.r.ysch);
        });
    }
    if !main.version_file_atleast(502, 43) {
        local_subdata(main);
    }
}

/// `do_versions_after_linking_502`.
pub(super) fn do_versions_after_linking_502(main: &mut Main<'_>) {
    if !main.version_file_atleast(502, 2) {
        // File Output nodes keep whether file names get an extension, from the scene whose
        // compositing uses them.
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            if let Some(tree) = super::v500::scene_compositor(main, sc) {
                file_extension(main, tree, scene.r.scemode & e::R_EXTENSION != 0, 0);
            }
        }
    }
    if !main.version_file_atleast(502, 16) {
        for ob in main.ids(*b"OB") {
            for md in modifiers(main, ob) {
                geometry_nodes_properties(main, ob, md);
            }
        }
    }
    if !main.version_file_atleast(502, 27) {
        // Scene strips keep the name of the view layer they show.
        each_strip(main, |main, sc, s, strip| {
            let shown = main.resolve(sc, strip.scene).filter(|_| strip.r#type as i32 == e::STRIP_TYPE_SCENE);
            let Some((shown, scene)) = shown.and_then(|b| main.get::<dna::Scene>(b, 0).map(|s| (b, s))) else { return };
            // `BKE_view_layer_default_render`: the first used for rendering, else the first.
            let layers: Vec<dna::ViewLayer> = main
                .list(shown, scene.view_layers.first_)
                .into_iter()
                .filter_map(|b| main.get::<dna::ViewLayer>(b, 0))
                .collect();
            let render = layers.iter().find(|l| i32::from(l.flag) & e::VIEW_LAYER_RENDER != 0).or(layers.first());
            let Some(name) = render.map(|l| dna::str_of(&l.name).into_owned()) else { return };
            let ptr = main.add_str(sc, &name);
            main.modify::<dna::Strip>(s, 0, |s| s.scene_view_layer_name = ptr);
        });
    }
    if !main.version_file_atleast(502, 36) {
        let principled = |n: &dna::bNode| i32::from(n.type_legacy) == e::SH_NODE_BSDF_PRINCIPLED;
        shift_socket_paths(main, e::NTREE_SHADER, principled, 5, 1, 31);
    }
    if !main.version_file_atleast(502, 44) {
        camera_space_motion_paths(main);
    }
}

/// `do_version_file_output_use_file_extension_recursive`.
fn file_extension(main: &mut Main<'_>, tree: Tree, on: bool, depth: usize) {
    for node in tree.nodes(main) {
        match tree.node_type(main, node) {
            e::CMP_NODE_OUTPUT_FILE => {
                tree.with_storage::<dna::NodeCompositorFileOutput>(main, node, |s| s.use_file_extension = i8::from(on));
            }
            e::NODE_GROUP => {
                let group = tree.node(main, node).and_then(|n| main.resolve(tree.owner, n.id));
                if let Some(g) = group.filter(|&g| depth < 64 && main.get::<dna::bNodeTree>(g, 0).is_some()) {
                    file_extension(main, Tree { owner: g, block: g }, on, depth + 1);
                }
            }
            _ => {}
        }
    }
}

/// `version_geometry_nodes_properties` (5.2.16): the modifier's input values move from one flat
/// group of custom properties to a group per input in its system properties.
fn geometry_nodes_properties(main: &mut Main<'_>, ob: usize, md: usize) {
    let Some(nmd) = main.get::<dna::NodesModifierData>(md, 0) else { return };
    let Some(old) = main.resolve(ob, nmd.settings_legacy.properties) else { return };
    // A missing or linked node group: the original loses the settings when it is missing, and
    // reads the interface of a linked one from its library, which we do not open here.
    let group = main.resolve(ob, nmd.node_group);
    let Some(group) = group.filter(|&g| main.get::<dna::bNodeTree>(g, 0).is_some()) else {
        if group.is_some() {
            main.miss("5.2.16 settings of Geometry Nodes modifiers whose node group is in a library");
        } else {
            main.modify::<dna::NodesModifierData>(md, 0, |m| m.settings_legacy.properties = Ptr::NULL);
            idprop::free(main, old);
        }
        return;
    };
    let tree = Tree { owner: group, block: group };
    let system = idprop::new_group(main, ob, "NodesModifierProperties");
    let inputs = idprop::new_group(main, ob, "inputs");
    idprop::add(main, system, inputs);
    let prefix = format!("modifiers[\"{}\"]", escape(&dna::str_of(&nmd.modifier.name)));
    let sockets = interface_sockets(main, tree);
    let mut renames = Vec::new();
    for (_, s) in sockets.iter().filter(|(_, s)| s.flag & e::NODE_INTERFACE_SOCKET_INPUT != 0) {
        let Some(identifier) = main.string(group, s.identifier) else { continue };
        let Some(value) = idprop::find(main, old, &identifier) else { continue };
        let item = idprop::new_group(main, ob, &identifier);
        idprop::add(main, inputs, item);
        // `GeometryNodesInputType`: 1 a value, 2 an attribute, 3 a layer.
        if s.flag & e::NODE_INTERFACE_SOCKET_LAYER_SELECTION != 0 {
            let ty = idprop::new_int(main, ob, "type", 3);
            idprop::add(main, item, ty);
            let name = idprop::string(main, value).unwrap_or_default();
            let layer = idprop::new_string(main, ob, "layer_name", &name);
            idprop::add(main, item, layer);
            continue;
        }
        let copy = idprop::copy(main, value, ob);
        main.modify::<dna::IDProperty>(copy, 0, |p| dna::set_str(&mut p.name, "value"));
        idprop::add(main, item, copy);
        renames.push((prefix.clone(), format!("[\"{identifier}\"]"), format!(".properties.inputs.{identifier}.value")));
        let attribute = idprop::find(main, old, &format!("{identifier}_use_attribute"));
        let by_attribute = attribute.and_then(|p| idprop::int(main, p)).is_some_and(|v| v != 0);
        let ty = idprop::new_int(main, ob, "type", if by_attribute { 2 } else { 1 });
        idprop::add(main, item, ty);
        let name = idprop::find(main, old, &format!("{identifier}_attribute_name"));
        let name = name.and_then(|p| idprop::string(main, p)).unwrap_or_default();
        let name = idprop::new_string(main, ob, "attribute_name", &name);
        idprop::add(main, item, name);
    }
    let outputs = idprop::new_group(main, ob, "outputs");
    idprop::add(main, system, outputs);
    for (_, s) in sockets.iter().filter(|(_, s)| s.flag & e::NODE_INTERFACE_SOCKET_OUTPUT != 0) {
        let Some(identifier) = main.string(group, s.identifier) else { continue };
        let name = format!("{identifier}_attribute_name");
        let Some(name) = idprop::find_type(main, old, &name, e::IDP_STRING) else { continue };
        let item = idprop::new_group(main, ob, &identifier);
        idprop::add(main, outputs, item);
        let copy = idprop::copy(main, name, ob);
        main.modify::<dna::IDProperty>(copy, 0, |p| dna::set_str(&mut p.name, "attribute_name"));
        idprop::add(main, item, copy);
    }
    fix_paths(main, (ob, ob), &renames);
    override_paths(main, ob, &renames);
    if let Some(b) = main.resolve(ob, nmd.modifier.system_properties) {
        idprop::free(main, b);
    }
    let ptr = main.address(system);
    main.modify::<dna::NodesModifierData>(md, 0, |m| {
        m.modifier.system_properties = ptr;
        m.settings_legacy.properties = Ptr::NULL;
    });
    idprop::free(main, old);
}

/// The same paths in what an override of the object changes.
fn override_paths(main: &mut Main<'_>, ob: usize, renames: &[(String, String, String)]) {
    let library = main.resolve(ob, main.pointer_at(ob, offset_of!(dna::ID, override_library)));
    let Some(o) = library.and_then(|b| main.get::<dna::IDOverrideLibrary>(b, 0)) else { return };
    for p in main.list(ob, o.properties.first_) {
        let Some(path) = main.get::<dna::IDOverrideLibraryProperty>(p, 0).and_then(|p| main.resolve(ob, p.rna_path))
        else {
            continue;
        };
        let text = dna::str_of(main.data(path)).into_owned();
        if let Some((prefix, _, new)) = renames.iter().find(|(prefix, old, _)| text == format!("{prefix}{old}")) {
            super::anim::set_string(main, path, &format!("{prefix}{new}"));
        }
    }
}

/// `sanitize_node_tree_interface_socket_identifiers` (5.2.19): identifiers of interface sockets are
/// unique and valid names for properties.
fn interface_identifiers(main: &mut Main<'_>) {
    for nt in main.ids(*b"NT") {
        let tree = Tree { owner: nt, block: nt };
        let mut all: Vec<String> = Vec::new();
        let mut renamed: Vec<(String, String)> = Vec::new();
        for (_, s) in interface_sockets(main, tree) {
            let Some(block) = main.resolve(nt, s.identifier) else { continue };
            let old = dna::str_of(main.data(block)).into_owned();
            let mut new = valid_identifier(&old);
            if new != old {
                if all.contains(&new) {
                    new = unique_name_with('_', &new, |n| all.iter().any(|a| a == n));
                }
                super::anim::set_string(main, block, &new);
                if !renamed.iter().any(|(o, _)| *o == old) {
                    renamed.push((old, new.clone()));
                }
            }
            all.push(new);
        }
        if renamed.is_empty() {
            continue;
        }
        for (ty, io) in [(e::NODE_GROUP_INPUT, Out), (e::NODE_GROUP_OUTPUT, In)] {
            for node in tree.nodes_of(main, ty) {
                for s in tree.sockets(main, node, io) {
                    main.modify::<bNodeSocket>(s, 0, |s| {
                        let id = dna::str_of(&s.identifier).into_owned();
                        if let Some((_, new)) = renamed.iter().find(|(old, _)| *old == id) {
                            dna::set_str(&mut s.identifier, new);
                        }
                    });
                }
            }
        }
    }
}

/// `RNA_identifier_sanitize` (for property names; unchanged when `RNA_validate_identifier` accepts
/// them).
fn valid_identifier(name: &str) -> String {
    const RESERVED: [&str; 36] = [
        "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except",
        "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass",
        "raise", "return", "try", "while", "with", "yield", "keys", "values", "items", "get",
    ];
    let mut bytes = name.as_bytes().to_vec();
    if let Some(first) = bytes.first_mut()
        && !first.is_ascii_alphabetic()
    {
        *first = b'_';
    }
    for c in &mut bytes {
        if !c.is_ascii_alphanumeric() {
            *c = b'_';
        }
    }
    if RESERVED.iter().any(|r| r.as_bytes() == bytes)
        && let Some(last) = bytes.last_mut()
    {
        *last = b'_';
    }
    String::from_utf8(bytes).unwrap_or_default()
}

/// `version_socket_identifier_suffixes_for_dynamic_types`: the sockets in use lose the suffix that
/// told their type (`total` of them at most), those not available a name that is in the way.
pub(super) fn dynamic_socket_suffixes(
    main: &mut Main<'_>,
    tree: Tree,
    node: usize,
    io: InOut,
    separator: &str,
    total: Option<usize>,
) {
    let mut index = 0;
    for s in tree.sockets(main, node, io) {
        let mut done = false;
        main.modify::<bNodeSocket>(s, 0, |s| {
            let id = dna::str_of(&s.identifier).into_owned();
            if i32::from(s.flag) & e::SOCK_UNAVAIL != 0 {
                dna::set_str(&mut s.identifier, &format!("{id}_deprecated"));
            } else if let Some((head, _)) = id.split_once(separator) {
                dna::set_str(&mut s.identifier, head);
                index += 1;
                done = total == Some(index);
            }
        });
        if done {
            return;
        }
    }
}

/// `enable_compositor_nodes_is_strip_modifier` (5.2.30).
fn strip_modifier_groups(main: &mut Main<'_>) {
    for nt in main.ids(*b"NT") {
        let tree = Tree { owner: nt, block: nt };
        if tree.kind(main) != e::NTREE_COMPOSIT {
            continue;
        }
        let (mut input, mut output) = (false, false);
        for (_, s) in interface_sockets(main, tree) {
            let color = main.string(nt, s.socket_type).as_deref() == Some("NodeSocketColor");
            if s.flag & e::NODE_INTERFACE_SOCKET_INPUT != 0 {
                input |= color;
            } else if s.flag & e::NODE_INTERFACE_SOCKET_OUTPUT != 0 {
                output |= color;
            } else {
                break;
            }
        }
        if input && output {
            add_compositor_trait(main, nt, e::COMPOSIT_NODE_ASSET_STRIP_MODIFIER);
        }
    }
}

/// Marks a node group as usable for something in the compositor, in its asset data too.
pub(super) fn add_compositor_trait(main: &mut Main<'_>, nt: usize, flag: i32) {
    let Some(t) = main.get::<dna::bNodeTree>(nt, 0) else { return };
    let traits = match main.resolve(nt, t.compositor_node_asset_traits) {
        Some(b) => b,
        None => {
            let b = main.add_struct(nt, &dna::CompositorNodeAssetTraits::zeroed());
            let ptr = main.address(b);
            main.modify::<dna::bNodeTree>(nt, 0, |t| t.compositor_node_asset_traits = ptr);
            b
        }
    };
    let mut flags = 0;
    main.modify::<dna::CompositorNodeAssetTraits>(traits, 0, |t| {
        t.flag |= flag;
        flags = t.flag;
    });
    set_asset_int(main, nt, "compositor_node_asset_traits_flag", flags);
}

/// 5.2.43 (`BKE_lib_override_flag_subdata_local`): what local IDs hold is flagged as their own.
fn local_subdata(main: &mut Main<'_>) {
    for id in main.all_ids() {
        let over = main.pointer_at(id, offset_of!(dna::ID, override_library));
        if !is_local(main, id) || main.resolve(id, over).is_some() {
            continue;
        }
        for t in all_nla_tracks(main, (id, id)) {
            main.modify::<dna::NlaTrack>(t, 0, |t| t.flag |= e::NLATRACK_OVERRIDELIBRARY_LOCAL);
        }
        if let Some(ob) = main.get::<dna::Object>(id, 0) {
            for md in modifiers(main, id) {
                modify_head::<dna::ModifierData>(main, md, |m| m.flag |= e::eModifierFlag_OverrideLibrary_Local as i16);
            }
            for c in constraints(main, id) {
                main.modify::<dna::bConstraint>(c, 0, |c| c.flag |= e::CONSTRAINT_OVERRIDE_LIBRARY_LOCAL as i16);
            }
            for fx in main.list(id, ob.shader_fx.first_) {
                modify_head::<dna::ShaderFxData>(main, fx, |f| f.flag |= e::eShaderFxFlag_OverrideLibrary_Local as i16);
            }
        } else if let Some(arm) = main.get::<dna::bArmature>(id, 0) {
            for c in main.list(id, arm.collections_legacy.first_) {
                main.modify::<dna::BoneCollection>(c, 0, |c| {
                    c.flags |= e::BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL as u8;
                });
            }
        } else if let Some(cam) = main.get::<dna::Camera>(id, 0) {
            for b in main.list(id, cam.bg_images.first_) {
                main.modify::<dna::CameraBGImage>(b, 0, |b| b.flag |= e::CAM_BGIMG_FLAG_OVERRIDE_LIBRARY_LOCAL as i16);
            }
        }
    }
}

/// 5.2.44: motion paths baked in camera space have to be baked again.
fn camera_space_motion_paths(main: &mut Main<'_>) {
    let free = |main: &mut Main<'_>, ob: usize, path: Ptr| {
        if let Some(b) = main.resolve(ob, path) {
            main.remove_deep(b, &[]);
        }
    };
    for ob in main.ids(*b"OB") {
        let Some(object) = main.get::<dna::Object>(ob, 0) else { continue };
        if !object.mpath.is_null() && i32::from(object.avs.path_bakeflag) & e::MOTIONPATH_BAKE_CAMERA_SPACE != 0 {
            free(main, ob, object.mpath);
            main.modify::<dna::Object>(ob, 0, |o| {
                o.mpath = Ptr::NULL;
                o.avs.path_bakeflag &= !e::MOTIONPATH_BAKE_HAS_PATHS as i16;
            });
        }
        let Some(pose) = main.resolve(ob, object.pose) else { continue };
        let Some(p) = main.get::<dna::bPose>(pose, 0) else { continue };
        if i32::from(p.avs.path_bakeflag) & e::MOTIONPATH_BAKE_CAMERA_SPACE == 0 {
            continue;
        }
        for pchan in pose_channels(main, ob) {
            if let Some(c) = main.get::<dna::bPoseChannel>(pchan, 0).filter(|c| !c.mpath.is_null()) {
                free(main, ob, c.mpath);
                main.modify::<dna::bPoseChannel>(pchan, 0, |c| c.mpath = Ptr::NULL);
            }
        }
        main.modify::<dna::bPose>(pose, 0, |p| p.avs.path_bakeflag &= !e::MOTIONPATH_BAKE_HAS_PATHS as i16);
    }
}
