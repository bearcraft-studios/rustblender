// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_400.cc (v5.3.1).

use super::anim::{add_pointer_array, animdata, escape, fix_paths, is_local, paths_removed, set_string, tree_id};
use super::attributes::unique_name_with;
use super::common::*;
use super::enums as e;
use super::idprop;
use super::mesh;
use super::nodes::{InOut, Tree, all_trees, interface_items, interface_sockets, trees_of};
use super::strips::each_strip;
use crate::bmain::{ListAt, Main};
use InOut::{In, Out};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{Ptr, bNode, bNodeSocket, bNodeTree};

/// `blo_do_versions_400`.
pub(super) fn do_versions_400(main: &mut Main<'_>) {
    if !main.version_file_atleast(400, 1) {
        for me in main.ids(*b"ME") {
            mesh::legacy_to_struct_of_arrays(main, me);
        }
        movie_clip_cameras(main);
    }
    if !main.version_file_atleast(400, 2) {
        for me in main.ids(*b"ME") {
            mesh::bevel_weight_to_generic(main, me);
        }
    }
    if !main.version_file_atleast(400, 5) {
        each_tool_settings(main, |ts| {
            if ts.snap_mode_tools != 0 {
                ts.snap_mode_tools = SCE_SNAP_TO_GEOM;
            }
            // Projecting snapped each element to faces: a mode of its own (here by the bits of
            // then, which 4.0.30 turns into today's).
            if ts.snap_flag & (1 << 3) != 0 {
                ts.snap_mode &= !(1 << 2);
                ts.snap_mode |= 1 << 8;
            }
        });
    }
    if !main.version_file_atleast(400, 6) {
        for tree in all_trees(main) {
            sharp_microfacets(main, tree);
        }
    }
    if !main.version_file_atleast(400, 7) {
        crease(main);
    }
    if !main.version_file_atleast(400, 8) {
        for ac in main.ids(*b"AC") {
            main.modify::<dna::bAction>(ac, 0, |a| {
                a.frame_start = a.frame_start.max(e::MINAFRAME as f32);
                a.frame_end = a.frame_end.min(e::MAXFRAME as f32);
            });
        }
    }
    if !main.version_file_atleast(400, 9) {
        for la in main.ids(*b"LA") {
            let light = main.get::<dna::Light>(la, 0).filter(|l| i32::from(l.r#type) == e::LA_SPOT);
            if let Some(block) = light.and_then(|l| main.resolve(la, l.nodetree)) {
                spot_normals(main, Tree { owner: la, block });
            }
        }
    }
    if !main.version_file_atleast(400, 10) {
        each_space::<dna::SpaceNode>(main, |s| s.overlay.flag |= e::SN_OVERLAY_SHOW_PREVIEWS);
    }
    if !main.version_file_atleast(400, 11) {
        // The thresholds of vertex weights were exclusive: the next number keeps them so.
        for ob in main.ids(*b"OB") {
            if main.get::<dna::Object>(ob, 0).is_none_or(|o| i32::from(o.r#type) != e::OB_MESH) {
                continue;
            }
            for md in modifiers(main, ob) {
                main.modify::<dna::WeightVGEditModifierData>(md, 0, |m| {
                    if m.add_threshold < 2.0 {
                        m.add_threshold = m.add_threshold.next_up();
                    }
                    if m.rem_threshold > -1.0 {
                        m.rem_threshold = m.rem_threshold.next_down();
                    }
                });
            }
        }
    }
    if !main.version_file_atleast(400, 12) {
        probes_and_sheen(main);
    }
    if !main.version_file_atleast(400, 13) {
        each_scene(main, |s| {
            // `BKE_scene_disable_color_management`: without it, the display device was "None".
            if dna::str_of(&s.display_settings.display_device) == "None" {
                dna::set_str(&mut s.display_settings.display_device, "sRGB");
                dna::set_str(&mut s.view_settings.view_transform, "Standard");
            }
        });
    }
    if !main.version_file_atleast(400, 14) {
        // `RAYTRACE_EEVEE_METHOD_SCREEN`.
        each_scene(main, |s| s.eevee.ray_tracing_method = 1);
        // 3D views get an asset shelf with its header (files that had shelves have the regions).
        each_space_regions::<dna::View3D>(main, |main, sr, list| {
            add_asset_shelf(main, sr, list, 0, RGN_ALIGN_BOTTOM | RGN_SPLIT_PREV);
        });
    }
    if !main.version_file_atleast(400, 16) {
        for tree in all_trees(main) {
            if tree.kind(main) == e::NTREE_CUSTOM {
                continue;
            }
            for node in tree.nodes_of(main, e::SH_NODE_TEX_NOISE) {
                if tree.storage_block(main, node).is_none() {
                    let mut t = dna::NodeTexNoise::zeroed();
                    t.base = default_texture_base();
                    t.dimensions = 3;
                    t.r#type = e::SHD_NOISE_FBM as _;
                    tree.set_storage(main, node, &t);
                }
                tree.with_storage::<dna::NodeTexNoise>(main, node, |t| t.normalize = 1);
            }
        }
    }
    if !main.version_file_atleast(400, 17) {
        hair_and_panoramas(main);
    }
    if main.version_file_atleast(400, 20) {
        // The interface's sockets are still written the old way too, for older versions.
        for tree in all_trees(main) {
            for s in legacy_interface(main, tree) {
                main.remove_deep(s, &[]);
            }
            clear_legacy_interface(main, tree);
        }
    } else {
        for tree in all_trees(main) {
            sockets_to_interface(main, tree);
        }
    }
    if !main.version_file_atleast(400, 22) {
        for tree in all_trees(main) {
            main.modify::<dna::bNodeTree>(tree.block, 0, |t| {
                t.tree_interface.root_panel.flag |= e::NODE_INTERFACE_PANEL_ALLOW_CHILD_PANELS_LEGACY;
            });
        }
    }
    if !main.version_file_atleast(400, 23) {
        for tree in trees_of(main, e::NTREE_GEOMETRY) {
            for node in tree.nodes_of(main, e::GEO_NODE_SET_SHADE_SMOOTH) {
                // `AttrDomain::Face`.
                main.modify::<bNode>(node, 0, |n| n.custom1 = 2);
            }
        }
    }
    if !main.version_file_atleast(400, 24) {
        for tree in trees_of(main, e::NTREE_SHADER) {
            principled_coat(main, tree);
            principled_subsurface(main, tree);
            principled_emission(main, tree);
        }
        for tree in all_trees(main) {
            split_interface_sockets(main, tree);
        }
    }
    if !main.version_file_atleast(400, 25) {
        for tree in trees_of(main, e::NTREE_SHADER) {
            principled_specular_tint(main, tree);
            tree.rename_sockets(
                main,
                e::SH_NODE_BSDF_PRINCIPLED,
                &[In],
                &[
                    ("Emission", "Emission Color"),
                    ("Specular", "Specular IOR Level"),
                    ("Subsurface", "Subsurface Weight"),
                    ("Transmission", "Transmission Weight"),
                    ("Coat", "Coat Weight"),
                    ("Sheen", "Sheen Weight"),
                ],
            );
        }
    }
    if !main.version_file_atleast(400, 26) {
        geometry_modifiers(main);
        each_scene(main, |s| (s.simulation_frame_start, s.simulation_frame_end) = (s.r.sfra, s.r.efra));
    }
    if !main.version_file_atleast(400, 27) {
        each_space::<dna::SpaceSeq>(main, |s| s.timeline_overlay.flag |= e::SEQ_TIMELINE_SHOW_STRIP_RETIMING);
        if !main.file_has("SceneEEVEE", "shadow_step_count") {
            each_scene(main, |s| (s.eevee.shadow_ray_count, s.eevee.shadow_step_count) = (1, 6));
        }
    }
    if !main.version_file_atleast(400, 28) {
        // Shelves start hidden, showing every library.
        for sr in main.ids(*b"SN") {
            for b in main.scope(sr) {
                main.modify::<dna::AssetShelf>(b, 0, |s| {
                    s.settings.asset_library_reference.custom_library_index = -1;
                    s.settings.asset_library_reference.r#type = e::ASSET_LIBRARY_ALL as _;
                    if s.preferred_row_count == 0 {
                        s.preferred_row_count = 1;
                    }
                });
            }
        }
        each_region(main, |r| {
            if r.regiontype == RGN_TYPE_ASSET_SHELF {
                r.flag |= RGN_FLAG_HIDDEN;
            }
        });
    }
    if !main.version_file_atleast(400, 29) {
        for tree in all_trees(main) {
            for node in tree.nodes_of(main, e::NODE_REROUTE) {
                for io in [In, Out] {
                    let first = tree.sockets(main, node, io).first().copied();
                    if let Some(s) = first {
                        main.modify::<bNodeSocket>(s, 0, |s| s.flag &= !(e::SOCK_HIDDEN as i16));
                    }
                }
            }
        }
    }
    if !main.version_file_atleast(400, 30) {
        each_tool_settings(main, |ts| {
            ts.snap_mode = snap_to(ts.snap_mode as i32, Snap::Objects) as _;
            ts.snap_uv_mode = snap_to(ts.snap_uv_mode as i32, Snap::Uv) as _;
            ts.snap_node_mode = snap_to(ts.snap_node_mode as i32, Snap::Nodes) as _;
            ts.snap_anim_mode = snap_to(ts.snap_anim_mode as i32, Snap::Animation) as _;
        });
    }
    if !main.version_file_atleast(400, 31) {
        // Materials of characters count from 0.
        for cu in main.ids(*b"CU") {
            let Some(c) = main.get::<dna::Curve>(cu, 0) else { continue };
            if let Some(b) = main.resolve(cu, c.strinfo) {
                for k in 0..usize::try_from(c.len_char32).unwrap_or(0) {
                    main.modify::<dna::CharInfo>(b, k, |i| i.mat_nr -= i16::from(i.mat_nr > 0));
                }
            }
        }
    }
    if !main.version_file_atleast(400, 33) {
        for nt in main.ids(*b"NT") {
            sort_interface(main, Tree { owner: nt, block: nt });
        }
    }
}

/// `version_movieclips_legacy_camera_object` (4.0.1): the camera of a movie clip is an object like
/// the others, with its own tracks.
fn movie_clip_cameras(main: &mut Main<'_>) {
    for mc in main.ids(*b"MC") {
        let Some(clip) = main.get::<dna::MovieClip>(mc, 0) else { continue };
        let t = clip.tracking;
        let objects: Vec<(usize, dna::MovieTrackingObject)> = main
            .list(mc, t.objects.first_)
            .into_iter()
            .filter_map(|b| main.get::<dna::MovieTrackingObject>(b, 0).map(|o| (b, o)))
            .collect();
        let camera = objects.iter().find(|(_, o)| o.flag & e::TRACKING_OBJECT_CAMERA != 0).copied();
        let active = usize::try_from(t.objectnr).ok().and_then(|k| objects.get(k)).copied();
        let Some((camera, o)) = camera else { continue };
        let (no_tracks, no_planes) = (o.tracks.first_.is_null(), o.plane_tracks.first_.is_null());
        main.modify::<dna::MovieTrackingObject>(camera, 0, |o| {
            if no_tracks {
                o.tracks = t.tracks_legacy;
            }
            if no_planes {
                o.plane_tracks = t.plane_tracks_legacy;
            }
            if o.reconstruction.cameras.is_null() {
                o.reconstruction = t.reconstruction_legacy;
            }
        });
        if let Some((active, _)) = active {
            main.modify::<dna::MovieTrackingObject>(active, 0, |o| {
                if no_tracks {
                    o.active_track = t.act_track_legacy;
                }
                if no_planes {
                    o.active_plane_track = t.act_plane_track_legacy;
                }
            });
        }
        main.modify::<dna::MovieClip>(mc, 0, |c| {
            let none = dna::ListBase { first_: Ptr::NULL, last_: Ptr::NULL };
            (c.tracking.tracks_legacy, c.tracking.plane_tracks_legacy) = (none, none);
            (c.tracking.act_track_legacy, c.tracking.act_plane_track_legacy) = (Ptr::NULL, Ptr::NULL);
            c.tracking.reconstruction_legacy = Zeroable::zeroed();
        });
    }
}

/// `versioning_replace_legacy_glossy_node` and `versioning_remove_microfacet_sharp_distribution`
/// (4.0.6): the Glossy node is the Anisotropic one, and the Sharp distribution is a roughness of 0.
fn sharp_microfacets(main: &mut Main<'_>, tree: Tree) {
    for node in tree.nodes_of(main, e::SH_NODE_BSDF_GLOSSY_LEGACY) {
        tree.set_node_type(main, node, e::SH_NODE_BSDF_GLOSSY, "ShaderNodeBsdfAnisotropic");
    }
    for node in tree.nodes(main) {
        let Some(n) = tree.node(main, node) else { continue };
        if !matches!(
            i32::from(n.type_legacy),
            e::SH_NODE_BSDF_GLOSSY | e::SH_NODE_BSDF_GLASS | e::SH_NODE_BSDF_REFRACTION
        ) || i32::from(n.custom1) != e::SHD_GLOSSY_SHARP_DEPRECATED
        {
            continue;
        }
        main.modify::<bNode>(node, 0, |n| n.custom1 = e::SHD_GLOSSY_GGX as i16);
        if let Some(s) = tree.input(main, node, "Roughness") {
            if let Some(l) = tree.socket_link(main, s) {
                tree.remove_link(main, l);
            }
            tree.set_float(main, s, 0.0);
        }
    }
}

/// `version_mesh_crease_generic` (4.0.7): the crease of edges is the attribute "crease_edge".
fn crease(main: &mut Main<'_>) {
    for me in main.ids(*b"ME") {
        mesh::crease_to_generic(main, me);
    }
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let idname = dna::str_of(&n.idname);
            if !matches!(&*idname, "GeometryNodeStoreNamedAttribute" | "GeometryNodeInputNamedAttribute") {
                continue;
            }
            if let Some(s) = tree.input(main, node, "Name") {
                tree.with_value::<dna::bNodeSocketValueString>(main, s, |v| {
                    if dna::str_of(&v.value) == "crease" {
                        dna::set_str(&mut v.value, "crease_edge");
                    }
                });
            }
        }
    }
    for ob in main.ids(*b"OB") {
        for md in modifiers(main, ob) {
            let group =
                main.get::<dna::NodesModifierData>(md, 0).and_then(|m| main.resolve(ob, m.settings_legacy.properties));
            for p in group.map(|g| idprop::items(main, g)).unwrap_or_default() {
                let Some(prop) = main.get::<dna::IDProperty>(p, 0) else { continue };
                let named = dna::str_of(&prop.name).ends_with("_attribute_name");
                if named && idprop::string(main, p).as_deref() == Some("crease") {
                    if let Some(b) = main.resolve(ob, prop.data.pointer) {
                        set_string(main, b, "crease_edge");
                    }
                    main.modify::<dna::IDProperty>(p, 0, |p| (p.len, p.totallen) = (12, 12));
                }
            }
        }
    }
}

/// `version_replace_texcoord_normal_socket` (4.0.9): the normal of spot lights' texture
/// coordinates is the incoming direction, in object space.
fn spot_normals(main: &mut Main<'_>, tree: Tree) {
    let mut source = None;
    for link in tree.links(main) {
        let (Some(from), Some(to)) = (tree.link_from(main, link), tree.link_to(main, link)) else { continue };
        let normal = main.get::<bNodeSocket>(from.1, 0).is_some_and(|s| dna::str_of(&s.identifier) == "Normal");
        if tree.node_type(main, from.0) != e::SH_NODE_TEX_COORD || !normal {
            continue;
        }
        if source.is_none() {
            let geometry = tree.add_node(main, "ShaderNodeNewGeometry");
            let transform = tree.add_node(main, "ShaderNodeVectorTransform");
            tree.with_storage::<dna::NodeShaderVectTransform>(main, transform, |s| {
                s.r#type = e::SHD_VECT_TRANSFORM_TYPE_NORMAL as _;
            });
            let (Some(incoming), Some(vector), Some(out)) = (
                tree.output(main, geometry, "Incoming"),
                tree.input(main, transform, "Vector"),
                tree.output(main, transform, "Vector"),
            ) else {
                return;
            };
            tree.add_link(main, (geometry, incoming), (transform, vector));
            source = Some((transform, out));
        }
        if let Some(source) = source {
            tree.add_link(main, source, to);
            tree.remove_link(main, link);
        }
    }
}

/// 4.0.12: what light probes, worlds and layers got then, and sheen of the Principled BSDF.
fn probes_and_sheen(main: &mut Main<'_>) {
    let new_grid = !main.file_has("LightProbe", "grid_bake_samples");
    let new_bias = !main.file_has("LightProbe", "grid_surface_bias");
    for lp in main.ids(*b"LP") {
        main.modify::<dna::LightProbe>(lp, 0, |l| {
            if new_grid {
                l.grid_bake_samples = 2048;
                (l.grid_normal_bias, l.grid_view_bias, l.grid_facing_bias) = (0.3, 0.0, 0.5);
                (l.grid_dilation_threshold, l.grid_dilation_radius) = (0.5, 1.0);
            }
            if new_bias {
                (l.grid_surface_bias, l.grid_escape_bias) = (0.05, 0.1);
            }
        });
    }
    if !main.file_has("World", "probe_resolution") {
        for wo in main.ids(*b"WO") {
            main.modify::<dna::World>(wo, 0, |w| w.probe_resolution = e::LIGHT_PROBE_RESOLUTION_1024 as _);
        }
    }
    // `R_IMF_FLAG_ZBUF_LEGACY`.
    each_scene(main, |s| s.r.im_format.flag &= !1);
    for gp in main.ids(*b"GP") {
        for l in super::grease_pencil::layers(main, gp) {
            main.modify::<dna::GreasePencilLayer>(l, 0, |l| l.opacity = 1.0);
        }
    }
    for tree in trees_of(main, e::NTREE_SHADER) {
        for node in tree.nodes_of(main, e::SH_NODE_BSDF_PRINCIPLED) {
            if let Some(s) = tree.input(main, node, "Transmission Roughness") {
                tree.remove_socket(main, node, In, s);
            }
        }
        for node in tree.nodes_of(main, e::SH_NODE_BSDF_SHEEN) {
            main.modify::<bNode>(node, 0, |n| dna::set_str(&mut n.idname, "ShaderNodeBsdfSheen"));
            if let Some(s) = tree.input(main, node, "Sigma") {
                main.modify::<bNode>(node, 0, |n| n.custom1 = e::SHD_SHEEN_ASHIKHMIN as i16);
                tree.rename_socket(main, Some(s), "Roughness", "Roughness");
            }
        }
        for node in tree.nodes_of(main, e::SH_NODE_BSDF_PRINCIPLED) {
            if tree.input(main, node, "Sheen Roughness").is_some() {
                continue;
            }
            let Some(tint) = tree.input(main, node, "Sheen Tint") else { continue };
            // A link to the tint goes: it works too differently now to convert.
            if let Some(l) = tree.socket_link(main, tint) {
                tree.remove_link(main, l);
            }
            tree.set_socket_type(main, tint, "NodeSocketColor");
            let sheen = tree.input(main, node, "Sheen").filter(|&s| tree.socket_link(main, s).is_none());
            if let Some(s) = sheen {
                let v = tree.float(main, s) * 0.2;
                tree.set_float(main, s, v);
                tree.set_rgba(main, tint, [1.0; 4]);
            } else {
                tree.set_rgba(main, tint, [0.2, 0.2, 0.2, 1.0]);
            }
        }
    }
    each_region(main, |r| {
        if i32::from(r.flag) & e::RGN_FLAG_DYNAMIC_SIZE != 0 {
            r.flag |= e::RGN_FLAG_NO_USER_RESIZE as i16;
        }
    });
}

/// `BKE_texture_mapping_default` (a point) and `BKE_texture_colormapping_default`.
pub(super) fn default_texture_base() -> dna::NodeTexBase {
    let mut b = dna::NodeTexBase::zeroed();
    let t = &mut b.tex_mapping;
    t.size = [1.0; 3];
    t.max = [1.0; 3];
    for (k, row) in t.mat.iter_mut().enumerate() {
        if let Some(v) = row.get_mut(k) {
            *v = 1.0;
        }
    }
    (t.projx, t.projy, t.projz) = (e::PROJ_X as _, e::PROJ_Y as _, e::PROJ_Z as _);
    t.mapping = e::MTEX_FLAT as _;
    t.r#type = e::TEXMAP_TYPE_POINT;
    let c = &mut b.color_mapping;
    (c.bright, c.contrast, c.saturation) = (1.0, 1.0, 1.0);
    c.blend_color = [0.8; 3];
    b
}

/// 4.0.17: the Principled Hair node's model, Cycles' panoramas as settings of cameras.
fn hair_and_panoramas(main: &mut Main<'_>) {
    if !main.file_has_struct("NodeShaderHairPrincipled") {
        for tree in trees_of(main, e::NTREE_SHADER) {
            for node in tree.nodes_of(main, e::SH_NODE_BSDF_HAIR_PRINCIPLED) {
                let custom1 = tree.node(main, node).map_or(0, |n| n.custom1);
                let mut s = dna::NodeShaderHairPrincipled::zeroed();
                s.model = e::SHD_PRINCIPLED_HAIR_CHIANG as _;
                s.parametrization = custom1 as _;
                tree.set_storage(main, node, &s);
            }
        }
    }
    if !main.file_has("Camera", "fisheye_fov") {
        for ca in main.ids(*b"CA") {
            let g = idprop::cycles(main, ca);
            let float = |name: &str, default: f32| g.map_or(default, |g| idprop::float_or(main, g, name, default));
            let pi = std::f32::consts::PI;
            let default = e::CAM_PANORAMA_FISHEYE_EQUISOLID;
            let kind = g.map_or(default, |g| idprop::int_or(main, g, "panorama_type", default));
            let (fov, lens) = (float("fisheye_fov", pi), float("fisheye_lens", 10.5));
            let latitude = (float("latitude_min", -0.5 * pi), float("latitude_max", 0.5 * pi));
            let longitude = (float("longitude_min", -pi), float("longitude_max", pi));
            let k = [
                float("fisheye_polynomial_k0", -1.173_514_4e-5),
                float("fisheye_polynomial_k1", -0.019_988_737),
                float("fisheye_polynomial_k2", -3.352_532_3e-6),
                float("fisheye_polynomial_k3", 3.099_275_3e-6),
                float("fisheye_polynomial_k4", -2.606_464_6e-8),
            ];
            main.modify::<dna::Camera>(ca, 0, |c| {
                c.panorama_type = kind as _;
                (c.fisheye_fov, c.fisheye_lens) = (fov, lens);
                (c.latitude_min, c.latitude_max) = latitude;
                (c.longitude_min, c.longitude_max) = longitude;
                [
                    c.fisheye_polynomial_k0,
                    c.fisheye_polynomial_k1,
                    c.fisheye_polynomial_k2,
                    c.fisheye_polynomial_k3,
                    c.fisheye_polynomial_k4,
                ] = k;
            });
        }
    }
    if !main.file_has("LightProbe", "grid_flag") {
        for lp in main.ids(*b"LP") {
            main.modify::<dna::LightProbe>(lp, 0, |l| {
                l.grid_flag = (e::LIGHTPROBE_GRID_CAPTURE_WORLD
                    | e::LIGHTPROBE_GRID_CAPTURE_INDIRECT
                    | e::LIGHTPROBE_GRID_CAPTURE_EMISSION) as _;
            });
        }
    }
    if !main.file_has("SceneEEVEE", "gi_irradiance_pool_size") {
        each_scene(main, |s| s.eevee.gi_irradiance_pool_size = 16);
    }
    each_tool_settings(main, |ts| {
        ts.snap_flag_anim |= e::SCE_SNAP as i16;
        // The frame, by the bits of then (4.0.30).
        ts.snap_anim_mode |= 1 << 10;
    });
}

/// The sockets of a tree's interface as files before 4.0 have them: the outputs, then the inputs.
fn legacy_interface(main: &Main<'_>, tree: Tree) -> Vec<usize> {
    let Some(t) = tree.get(main) else { return Vec::new() };
    let mut out = main.list(tree.owner, t.outputs_legacy.first_);
    out.extend(main.list(tree.owner, t.inputs_legacy.first_));
    out
}

fn clear_legacy_interface(main: &mut Main<'_>, tree: Tree) {
    main.modify::<bNodeTree>(tree.block, 0, |t| {
        let none = dna::ListBase { first_: Ptr::NULL, last_: Ptr::NULL };
        (t.inputs_legacy, t.outputs_legacy) = (none, none);
    });
}

/// `versioning_convert_node_tree_socket_lists_to_interface` (4.0.20): the inputs and outputs of a
/// node group become items of its interface.
fn sockets_to_interface(main: &mut Main<'_>, tree: Tree) {
    let Some(t) = tree.get(main) else { return };
    let outputs = main.list(tree.owner, t.outputs_legacy.first_);
    let inputs = main.list(tree.owner, t.inputs_legacy.first_);
    let mut items = Vec::new();
    for (list, flag) in [(&outputs, e::NODE_INTERFACE_SOCKET_OUTPUT), (&inputs, e::NODE_INTERFACE_SOCKET_INPUT)] {
        for &sock in list {
            let Some(s) = main.get::<bNodeSocket>(sock, 0) else { continue };
            let mut new = dna::bNodeTreeInterfaceSocket::zeroed();
            new.item.item_type = 1;
            new.name_ = main.add_str(tree.owner, &dna::str_of(&s.name));
            new.identifier = main.add_str(tree.owner, &dna::str_of(&s.identifier));
            new.description_ = main.add_str(tree.owner, &dna::str_of(&s.description));
            let idname = dna::str_of(&s.idname).into_owned();
            new.socket_type = main.add_str(tree.owner, super::v401::base_socket_idname(&idname));
            new.flag = flag;
            for (old, set) in [
                (e::SOCK_HIDE_VALUE, e::NODE_INTERFACE_SOCKET_HIDE_VALUE),
                (e::SOCK_HIDE_IN_MODIFIER, e::NODE_INTERFACE_SOCKET_HIDE_IN_MODIFIER),
            ] {
                if i32::from(s.flag) & old != 0 {
                    new.flag |= set;
                }
            }
            new.attribute_domain = s.attribute_domain.cast_unsigned().into();
            new.default_attribute_name = s.default_attribute_name;
            new.socket_data = s.default_value;
            new.properties = s.prop;
            items.push(main.add_struct(tree.owner, &new));
        }
    }
    let array = add_pointer_array(main, tree.owner, &items);
    main.modify::<bNodeTree>(tree.block, 0, |t| {
        t.tree_interface.root_panel.items_array = array;
        t.tree_interface.root_panel.items_num = items.len() as i32;
    });
    for s in outputs.into_iter().chain(inputs) {
        main.remove(s);
    }
    clear_legacy_interface(main, tree);
}

/// `version_principled_bsdf_coat` (4.0.24).
fn principled_coat(main: &mut Main<'_>, tree: Tree) {
    for node in tree.nodes_of(main, e::SH_NODE_BSDF_PRINCIPLED) {
        if tree.input(main, node, "Coat IOR").is_some() {
            continue;
        }
        let Some(coat) = tree.input(main, node, "Clearcoat") else { continue };
        let ior = tree.add_static_socket(main, node, In, "NodeSocketFloat", "Coat IOR");
        let v = tree.float(main, coat) * 0.25;
        tree.set_float(main, coat, v);
        let linked = tree.socket_link(main, coat).is_some();
        tree.set_float(main, ior, if linked { 1.2 } else { 1.5 });
    }
    tree.rename_sockets(
        main,
        e::SH_NODE_BSDF_PRINCIPLED,
        &[In],
        &[("Clearcoat", "Coat"), ("Clearcoat Roughness", "Coat Roughness"), ("Clearcoat Normal", "Coat Normal")],
    );
}

/// A Mix node for colours near a node, its factor set: the inputs A and B, the factor, the result.
fn color_mix(main: &mut Main<'_>, tree: Tree, n: &bNode, x: f32) -> Option<(usize, [usize; 4])> {
    let mix = tree.add_node(main, "ShaderNodeMix");
    tree.with_storage::<dna::NodeShaderMix>(main, mix, |s| s.data_type = e::SOCK_RGBA as _);
    main.modify::<bNode>(mix, 0, |m| (m.locx_legacy, m.locy_legacy) = (n.locx_legacy + x, n.locy_legacy - 120.0));
    Some((
        mix,
        [
            tree.input(main, mix, "A_Color")?,
            tree.input(main, mix, "B_Color")?,
            tree.input(main, mix, "Factor_Float")?,
            tree.output(main, mix, "Result_Color")?,
        ],
    ))
}

/// `interp_v4_v4v4`.
fn blend(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let s = 1.0 - t;
    [s * a[0] + t * b[0], s * a[1] + t * b[1], s * a[2] + t * b[2], s * a[3] + t * b[3]]
}

/// `version_principled_bsdf_subsurface` (4.0.24): subsurface is all or nothing with a scale, its
/// colour mixed into the base colour.
fn principled_subsurface(main: &mut Main<'_>, tree: Tree) {
    for node in tree.nodes_of(main, e::SH_NODE_BSDF_PRINCIPLED) {
        if tree.input(main, node, "Subsurface Scale").is_some() {
            continue;
        }
        let Some(subsurface) = tree.input(main, node, "Subsurface") else { continue };
        let scale = tree.add_static_socket(main, node, In, "NodeSocketFloatDistance", "Subsurface Scale");
        let value = tree.float(main, subsurface);
        let subsurface_link = tree.socket_link(main, subsurface);
        let unused = subsurface_link.is_none() && value == 0.0;
        tree.set_float(main, scale, if unused { 0.05 } else { value });
        if unused {
            continue;
        }
        let (Some(n), Some(base), Some(color)) =
            (tree.node(main, node), tree.input(main, node, "Base Color"), tree.input(main, node, "Subsurface Color"))
        else {
            continue;
        };
        let (base_value, color_value) = (tree.rgba(main, base), tree.rgba(main, color));
        let (base_link, color_link) = (tree.socket_link(main, base), tree.socket_link(main, color));
        if (subsurface_link.is_some() || color_link.is_some() || base_link.is_some())
            && let Some((mix, [a, b, factor, result])) = color_mix(main, tree, &n, -170.0)
        {
            tree.set_rgba(main, a, base_value);
            tree.set_rgba(main, b, color_value);
            tree.set_float(main, factor, value);
            for (link, into) in [(base_link, a), (color_link, b)] {
                if let Some(l) = link {
                    if let Some(from) = tree.link_from(main, l) {
                        tree.add_link(main, from, (mix, into));
                    }
                    tree.remove_link(main, l);
                }
            }
            if let Some(l) = subsurface_link {
                if let Some(from) = tree.link_from(main, l) {
                    tree.add_link(main, from, (mix, factor));
                    tree.add_link(main, from, (node, scale));
                }
                tree.remove_link(main, l);
            }
            tree.add_link(main, (mix, result), (node, base));
        }
        tree.set_rgba(main, base, blend(base_value, color_value, value));
        tree.set_float(main, subsurface, 1.0);
        tree.remove_socket(main, node, In, color);
    }
}

/// `version_principled_bsdf_emission` (4.0.24).
fn principled_emission(main: &mut Main<'_>, tree: Tree) {
    for node in tree.nodes_of(main, e::SH_NODE_BSDF_PRINCIPLED) {
        if tree.input(main, node, "Emission").is_none() || tree.input(main, node, "Emission Strength").is_some() {
            continue;
        }
        let s = tree.add_static_socket(main, node, In, "NodeSocketFloat", "Emission Strength");
        tree.set_float(main, s, 1.0);
    }
}

/// `version_principled_bsdf_specular_tint` (4.0.25): the tint is a colour, worked out from what it
/// was a factor of.
fn principled_specular_tint(main: &mut Main<'_>, tree: Tree) {
    const ONE: [f32; 4] = [1.0; 4];
    for node in tree.nodes_of(main, e::SH_NODE_BSDF_PRINCIPLED) {
        let (Some(n), Some(tint), Some(base), Some(metallic)) = (
            tree.node(main, node),
            tree.input(main, node, "Specular Tint"),
            tree.input(main, node, "Base Color"),
            tree.input(main, node, "Metallic"),
        ) else {
            continue;
        };
        if main.get::<bNodeSocket>(tint, 0).is_some_and(|s| i32::from(s.r#type) == e::SOCK_RGBA) {
            continue;
        }
        let old = tree.float(main, tint);
        let (base_color, metal) = (tree.rgba(main, base), tree.float(main, metallic));
        tree.set_socket_type(main, tint, "NodeSocketColor");
        let metallic_mix = blend(base_color, ONE, metal);
        tree.set_rgba(main, tint, blend(ONE, metallic_mix, old));
        let tint_link = tree.socket_link(main, tint);
        if tint_link.is_none() && old <= 0.0 {
            continue;
        }
        let from = |main: &Main<'_>, s: usize| tree.socket_link(main, s).and_then(|l| tree.link_from(main, l));
        let (base_from, metallic_from) = (from(main, base), from(main, metallic));
        // The base colour, towards white by the metallic value.
        let mut source = None;
        if metallic_from.is_some() || (base_from.is_some() && metal > 0.0) {
            if let Some((mix, [a, b, factor, result])) = color_mix(main, tree, &n, -270.0) {
                tree.set_rgba(main, a, base_color);
                if let Some(f) = base_from {
                    tree.add_link(main, f, (mix, a));
                }
                tree.set_rgba(main, b, ONE);
                tree.set_float(main, factor, metal);
                if let Some(f) = metallic_from {
                    tree.add_link(main, f, (mix, factor));
                }
                source = Some((mix, result));
            }
        } else if base_from.is_some() {
            source = base_from;
        }
        if tint_link.is_none() && (source.is_none() || old <= 0.0) {
            continue;
        }
        let Some((mix, [a, b, factor, result])) = color_mix(main, tree, &n, -170.0) else { continue };
        tree.set_rgba(main, a, ONE);
        tree.set_rgba(main, b, metallic_mix);
        if let Some(s) = source {
            tree.add_link(main, s, (mix, b));
        }
        tree.set_float(main, factor, old);
        if let Some(l) = tint_link {
            if let Some(f) = tree.link_from(main, l) {
                tree.add_link(main, f, (mix, factor));
            }
            tree.remove_link(main, l);
        }
        tree.add_link(main, (mix, result), (node, tint));
    }
}

/// 4.0.24: an interface socket that was both input and output becomes two
/// (`version_node_group_split_socket`).
fn split_interface_sockets(main: &mut Main<'_>, tree: Tree) {
    let both = e::NODE_INTERFACE_SOCKET_INPUT | e::NODE_INTERFACE_SOCKET_OUTPUT;
    let Some(t) = tree.get(main) else { return };
    let root = t.tree_interface.root_panel;
    let mut items = pointer_array(main, tree.owner, root.items_array, root.items_num);
    let mut k = 0;
    let mut changed = false;
    while let Some(&item) = items.get(k) {
        k += 1;
        let Some(s) = main.get::<dna::bNodeTreeInterfaceSocket>(item, 0).filter(|s| s.flag & both == both) else {
            continue;
        };
        let mut new = s;
        let copy = |main: &mut Main<'_>, p: Ptr| match main.string(tree.owner, p) {
            Some(text) => main.add_str(tree.owner, &text),
            None => Ptr::NULL,
        };
        new.name_ = copy(main, s.name_);
        new.description_ = copy(main, s.description_);
        new.socket_type = copy(main, s.socket_type);
        new.default_attribute_name = copy(main, s.default_attribute_name);
        let mut uid = 0;
        main.modify::<bNodeTree>(tree.block, 0, |t| {
            uid = t.tree_interface.next_uid;
            t.tree_interface.next_uid += 1;
        });
        new.identifier = main.add_str(tree.owner, &format!("Socket_{uid}"));
        for p in [&mut new.properties, &mut new.socket_data] {
            if let Some(b) = main.resolve(tree.owner, *p) {
                let c = main.copy_deep(b, tree.owner);
                *p = main.address(c);
            }
        }
        new.flag &= !e::NODE_INTERFACE_SOCKET_OUTPUT;
        let b = main.add_struct(tree.owner, &new);
        main.modify::<dna::bNodeTreeInterfaceSocket>(item, 0, |s| s.flag &= !e::NODE_INTERFACE_SOCKET_INPUT);
        items.insert(k, b);
        k += 1;
        changed = true;
    }
    if changed {
        let array = add_pointer_array(main, tree.owner, &items);
        main.modify::<bNodeTree>(tree.block, 0, |t| {
            t.tree_interface.root_panel.items_array = array;
            t.tree_interface.root_panel.items_num = items.len() as i32;
        });
    }
}

/// `enable_geometry_nodes_is_modifier` (4.0.26): groups that put out geometry can be modifiers.
fn geometry_modifiers(main: &mut Main<'_>) {
    for nt in main.ids(*b"NT") {
        let tree = Tree { owner: nt, block: nt };
        if tree.kind(main) != e::NTREE_GEOMETRY {
            continue;
        }
        let makes_geometry = interface_sockets(main, tree).iter().any(|(_, s)| {
            s.flag & e::NODE_INTERFACE_SOCKET_OUTPUT != 0
                && main.string(nt, s.socket_type).as_deref() == Some("NodeSocketGeometry")
        });
        if !makes_geometry {
            continue;
        }
        let traits = tree.get(main).and_then(|t| main.resolve(nt, t.geometry_node_asset_traits));
        let traits = match traits {
            Some(b) => b,
            None => {
                let b = main.add_struct(nt, &dna::GeometryNodeAssetTraits::zeroed());
                let ptr = main.address(b);
                main.modify::<bNodeTree>(nt, 0, |t| t.geometry_node_asset_traits = ptr);
                b
            }
        };
        main.modify::<dna::GeometryNodeAssetTraits>(traits, 0, |t| t.flag |= e::GEO_NODE_ASSET_MODIFIER);
    }
}

/// What a snapping mode is for.
#[derive(Clone, Copy, PartialEq)]
enum Snap {
    Objects,
    Uv,
    Nodes,
    Animation,
}

/// `versioning_snap_to` (4.0.30): the bits of the snapping modes, told apart by editor before.
fn snap_to(old: i32, kind: Snap) -> i32 {
    use Snap::{Animation, Nodes, Objects, Uv};
    let table: [(i32, &[Snap], i32); 17] = [
        (0, &[Objects, Uv], e::SCE_SNAP_TO_VERTEX),
        (0, &[Animation], e::SCE_SNAP_TO_FRAME),
        (1, &[Objects, Uv], e::SCE_SNAP_TO_EDGE),
        (1, &[Animation], e::SCE_SNAP_TO_SECOND),
        (2, &[Objects], e::SCE_SNAP_TO_FACE),
        (2, &[Animation], e::SCE_SNAP_TO_MARKERS),
        (3, &[Objects], e::SCE_SNAP_TO_VOLUME),
        (4, &[Objects], e::SCE_SNAP_TO_EDGE_MIDPOINT),
        (5, &[Objects], e::SCE_SNAP_TO_EDGE_PERPENDICULAR),
        (6, &[Objects, Uv, Nodes], e::SCE_SNAP_TO_INCREMENT),
        (7, &[Objects, Uv, Nodes], e::SCE_SNAP_TO_GRID),
        (8, &[Objects], e::SCE_SNAP_INDIVIDUAL_NEAREST),
        (9, &[Objects], e::SCE_SNAP_INDIVIDUAL_PROJECT),
        (10, &[Objects, Uv, Nodes, Animation], e::SCE_SNAP_TO_FRAME),
        (11, &[Objects, Uv, Nodes, Animation], e::SCE_SNAP_TO_SECOND),
        (12, &[Objects, Uv, Nodes, Animation], e::SCE_SNAP_TO_MARKERS),
        (13, &[], 0),
    ];
    let new = table
        .iter()
        .filter(|(bit, kinds, _)| old & (1 << bit) != 0 && kinds.contains(&kind))
        .fold(0, |all, (_, _, value)| all | value);
    if new == 0 { 1 } else { new }
}

/// `versioning_node_group_sort_sockets_recursive` (4.0.33): in every panel sockets come before
/// panels, outputs before inputs.
fn sort_interface(main: &mut Main<'_>, tree: Tree) {
    let Some(t) = tree.get(main) else { return };
    let mut arrays = vec![(t.tree_interface.root_panel.items_array, t.tree_interface.root_panel.items_num)];
    for (b, is_panel) in interface_items(main, tree) {
        if let Some(p) = main.get::<dna::bNodeTreeInterfacePanel>(b, 0).filter(|_| is_panel) {
            arrays.push((p.items_array, p.items_num));
        }
    }
    for (array, num) in arrays {
        let Some(block) = main.resolve(tree.owner, array) else { continue };
        let mut items = pointer_array(main, tree.owner, array, num);
        items.sort_by_key(|&b| match main.get::<dna::bNodeTreeInterfaceSocket>(b, 0) {
            Some(s) if s.flag & e::NODE_INTERFACE_SOCKET_OUTPUT != 0 => 0,
            Some(_) => 1,
            None => 2,
        });
        let bytes = items.iter().flat_map(|&i| main.address(i).0.to_le_bytes()).collect();
        main.set_raw(block, 0, bytes);
    }
}

/// `do_versions_after_linking_400`.
pub(super) fn do_versions_after_linking_400(main: &mut Main<'_>) {
    if !main.version_file_atleast(400, 9) {
        for la in main.ids(*b"LA") {
            main.modify::<dna::Light>(la, 0, |l| {
                l.energy = l.energy_deprecated;
                if i32::from(l.r#type) == e::LA_AREA {
                    l.energy *= std::f32::consts::FRAC_PI_4;
                }
            });
        }
        // Compositor nodes that read the render name their scene.
        for sc in main.ids(*b"SC") {
            let tree = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.nodetree));
            let Some(tree) = tree.map(|block| Tree { owner: sc, block }) else { continue };
            let scene = main.address(sc);
            for node in tree.nodes(main) {
                main.modify::<bNode>(node, 0, |n| {
                    let ty = i32::from(n.type_legacy);
                    let render =
                        ty == e::CMP_NODE_CRYPTOMATTE && i32::from(n.custom1) == e::CMP_NODE_CRYPTOMATTE_SOURCE_RENDER;
                    if n.id.is_null() && (ty == e::CMP_NODE_R_LAYERS || render) {
                        n.id = scene;
                    }
                });
            }
        }
        for pa in main.ids(*b"PA") {
            let Some(p) = main.get::<dna::ParticleSettings>(pa, 0) else { continue };
            if main.resolve(pa, p.effector_weights).is_none() {
                let mut w = dna::EffectorWeights::zeroed();
                w.weight = [1.0; 14];
                w.global_gravity = 1.0;
                w.group = p.force_group;
                let ptr = main.add_data(pa, &[w]);
                main.modify::<dna::ParticleSettings>(pa, 0, |p| p.effector_weights = ptr);
            }
        }
        for ob in main.ids(*b"OB") {
            // A proxy of an object in this file is none.
            let proxy = main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.proxy));
            if let Some(p) = proxy.filter(|&p| main.get::<dna::Object>(p, 0).is_some() && is_local(main, p)) {
                main.modify::<dna::Object>(p, 0, |o| o.proxy_from = Ptr::NULL);
                main.modify::<dna::Object>(ob, 0, |o| o.proxy = Ptr::NULL);
            }
        }
    }
    if !main.version_file_atleast(400, 21) {
        if !main.file_has("bPoseChannel", "color") {
            bone_group_colors(main);
        }
        if !main.file_has("bArmature", "collections") {
            bone_layers(main);
            bone_groups(main);
        }
    }
    if !main.version_file_atleast(400, 24) {
        principled_animation(main);
    }
    if !main.version_file_atleast(400, 27) {
        strip_speed(main);
    }
    if !main.version_file_atleast(400, 34) {
        mesh::face_maps_to_generic(main);
    }
}

/// The armature objects with a pose, and their armature.
fn posed(main: &Main<'_>) -> Vec<(usize, usize)> {
    main.ids(*b"OB")
        .into_iter()
        .filter_map(|ob| {
            let o = main.get::<dna::Object>(ob, 0).filter(|o| i32::from(o.r#type) == e::OB_ARMATURE)?;
            main.resolve(ob, o.pose)?;
            let ar = main.resolve(ob, o.data).filter(|&a| main.get::<dna::bArmature>(a, 0).is_some())?;
            Some((ob, ar))
        })
        .collect()
}

/// The bone group of each bone of a pose that is in one: the bone, its name, the group.
fn grouped_bones(main: &Main<'_>, ob: usize) -> Vec<(usize, String, usize)> {
    let pose = main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.pose));
    let Some(pose) = pose.and_then(|b| main.get::<dna::bPose>(b, 0)) else { return Vec::new() };
    let groups = main.list(ob, pose.agroups.first_);
    pose_channels(main, ob)
        .into_iter()
        .filter_map(|p| {
            let pchan = main.get::<dna::bPoseChannel>(p, 0)?;
            let group = usize::try_from(i32::from(pchan.agrp_index) - 1).ok().and_then(|k| groups.get(k))?;
            Some((p, dna::str_of(&pchan.name).into_owned(), *group))
        })
        .collect()
}

/// The bone of an armature by name (`bPoseChannel::bone_get`).
fn bone_named(main: &Main<'_>, ar: usize, name: &str) -> Option<usize> {
    bones(main, ar).into_iter().find(|&b| main.get::<dna::Bone>(b, 0).is_some_and(|b| dna::str_of(&b.name) == name))
}

/// `version_bonegroup_migrate_color` (4.0.21): the colours of bone groups become the bones', on the
/// armature when only one object uses it.
fn bone_group_colors(main: &mut Main<'_>) {
    let objects = posed(main);
    for &(ob, ar) in &objects {
        let alone = objects.iter().filter(|(_, a)| *a == ar).count() == 1;
        for (p, name, group) in grouped_bones(main, ob) {
            let Some(g) = main.get::<dna::bActionGroup>(group, 0) else { continue };
            let color = dna::BoneColor { palette_index: g.customCol as i8, _pad0: [0; 7], custom: g.cs };
            if !alone {
                main.modify::<dna::bPoseChannel>(p, 0, |p| p.color = color);
            } else if let Some(b) = bone_named(main, ar, &name) {
                main.modify::<dna::Bone>(b, 0, |b| b.color = color);
            }
        }
    }
}

/// `ANIM_armature_bonecoll_new`: a new bone collection at the end of an armature's.
fn new_bone_collection(main: &mut Main<'_>, ar: usize, name: &str, visible: bool) -> usize {
    let at = ListAt { block: ar, offset: offset_of!(dna::bArmature, collections_legacy) };
    let names: Vec<String> = main
        .list_at(at)
        .into_iter()
        .filter_map(|b| main.get::<dna::BoneCollection>(b, 0))
        .map(|c| dna::str_of(&c.name).into_owned())
        .collect();
    let mut c = dna::BoneCollection::zeroed();
    dna::set_str(&mut c.name, &unique_name_with('.', name, |n| names.iter().any(|t| t == n)));
    c.flags = (e::BONE_COLLECTION_SELECTABLE | e::BONE_COLLECTION_ANCESTORS_VISIBLE) as u8;
    if visible {
        c.flags |= e::BONE_COLLECTION_VISIBLE as u8;
    }
    let b = main.add_struct(ar, &c);
    main.addtail(at, b);
    main.modify::<dna::bArmature>(ar, 0, |a| {
        a.collection_array_num += 1;
        a.collection_root_count += 1;
    });
    b
}

/// `ANIM_armature_bonecoll_assign`.
fn assign_bone(main: &mut Main<'_>, collection: usize, bone: usize) {
    let mut m = dna::BoneCollectionMember::zeroed();
    m.bone = main.address(bone);
    let owner = main.owner(collection);
    let b = main.add_struct(owner, &m);
    main.addtail(ListAt { block: collection, offset: offset_of!(dna::BoneCollection, bones) }, b);
}

/// `version_bonelayers_to_bonecollections` (4.0.21): the 32 layers in use become collections, with
/// the names add-ons kept for them.
fn bone_layers(main: &mut Main<'_>) {
    for ar in main.ids(*b"AR") {
        let Some(arm) = main.get::<dna::bArmature>(ar, 0) else { continue };
        let properties = main.resolve(ar, arm.id.properties);
        let mut collections = Vec::new();
        for layer in 0..32 {
            let mask = 1u32 << layer;
            if arm.layer_used as u32 & mask == 0 {
                continue;
            }
            let named = properties
                .and_then(|g| idprop::find(main, g, &format!("layer_name_{layer}")))
                .and_then(|p| idprop::string(main, p))
                .filter(|n| !n.is_empty());
            let name = match named {
                Some(n) => format!("Layer {} - {n}", layer + 1),
                None => format!("Layer {}", layer + 1),
            };
            collections.push((mask, new_bone_collection(main, ar, &name, arm.layer as u32 & mask != 0)));
        }
        for b in bones(main, ar) {
            let layers = main.get::<dna::Bone>(b, 0).map_or(0, |b| b.layer as u32);
            for &(mask, c) in &collections {
                if layers & mask != 0 {
                    assign_bone(main, c, b);
                }
            }
        }
    }
}

/// `version_bonegroups_to_bonecollections` (4.0.21): bone groups become hidden collections.
fn bone_groups(main: &mut Main<'_>) {
    for (ob, ar) in posed(main) {
        let pose = main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.pose));
        let Some(pose) = pose.and_then(|b| main.get::<dna::bPose>(b, 0)) else { continue };
        let mut collections = Vec::new();
        for g in main.list(ob, pose.agroups.first_) {
            if let Some(group) = main.get::<dna::bActionGroup>(g, 0) {
                collections.push((g, new_bone_collection(main, ar, &dna::str_of(&group.name), false)));
            }
        }
        for (_, name, group) in grouped_bones(main, ob) {
            let collection = collections.iter().find(|(g, _)| *g == group).map(|(_, c)| *c);
            if let (Some(c), Some(b)) = (collection, bone_named(main, ar, &name)) {
                assign_bone(main, c, b);
            }
        }
    }
}

/// `version_principled_bsdf_update_animdata` (4.0.24): the inputs of the Principled BSDF in their new
/// order, in animation.
fn principled_animation(main: &mut Main<'_>) {
    // In this order, so no path is renamed twice.
    const MOVES: [(i32, i32); 18] = [
        (20, 27),
        (19, 26),
        (16, 3),
        (15, 19),
        (14, 18),
        (13, 25),
        (12, 23),
        (11, 15),
        (10, 14),
        (8, 13),
        (2, 8),
        (9, 2),
        (7, 12),
        (1, 9),
        (6, 1),
        (5, 11),
        (4, 10),
        (21, 4),
    ];
    for tree in trees_of(main, e::NTREE_SHADER) {
        if animdata(main, tree_id(tree)).is_none() {
            continue;
        }
        let mut renames = Vec::new();
        for node in tree.nodes_of(main, e::SH_NODE_BSDF_PRINCIPLED) {
            let Some(n) = tree.node(main, node) else { continue };
            let prefix = format!("nodes[\"{}\"].inputs", escape(&dna::str_of(&n.name)));
            // The transmission roughness and the subsurface colour are gone.
            paths_removed(main, tree_id(tree), &format!("{prefix}[18]"));
            paths_removed(main, tree_id(tree), &format!("{prefix}[3]"));
            renames.extend(MOVES.map(|(a, b)| (prefix.clone(), format!("[{a}]"), format!("[{b}]"))));
        }
        fix_paths(main, tree_id(tree), &renames);
    }
}

/// `versioning_convert_strip_speed_factor` (4.0.27): the speed of strips becomes retiming.
fn strip_speed(main: &mut Main<'_>) {
    each_strip(main, |main, sc, s, strip| {
        let retimes = matches!(
            strip.r#type as i32,
            e::STRIP_TYPE_SOUND
                | e::STRIP_TYPE_IMAGE
                | e::STRIP_TYPE_META
                | e::STRIP_TYPE_SCENE
                | e::STRIP_TYPE_MOVIE
                | e::STRIP_TYPE_MOVIECLIP
                | e::STRIP_TYPE_MASK
        );
        if strip.speed_factor == 1.0 || !retimes || strip.len <= 1 || strip.retiming_keys_num > 0 {
            return;
        }
        let mut last = dna::SeqRetimingKey::zeroed();
        last.strip_frame_index = f64::from(strip.len as f32 / strip.speed_factor);
        last.retiming_factor = 1.0;
        let keys = main.add_data(sc, &[dna::SeqRetimingKey::zeroed(), last]);
        main.modify::<dna::Strip>(s, 0, |s| {
            s.retiming_keys = keys;
            s.retiming_keys_num = 2;
            if s.r#type as i32 == e::STRIP_TYPE_SOUND {
                // Sounds keep the part that played (`Strip::right_handle_set`).
                let playing = (s.len as f32 - s.startofs - s.endofs) as i32;
                let right = (s.start + s.startofs) as i32 + playing.max(1);
                let end = (s.start + last.strip_frame_index as f32).round();
                s.endofs = end - right as f32;
                s.enddisp = right;
            }
        });
    });
}
