// SPDX-FileCopyrightText: 2023 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_290.cc (v5.3.1).

use super::anim::{all_fcurves, escape, remove_fcurve, shift_socket_paths};
use super::common::*;
use super::enums as e;
use super::idprop;
use super::nodes::{InOut, all_trees, trees_of};
use super::strips::{each_strip, modify_head};
use crate::bmain::{ListAt, Main};
use InOut::{In, Out};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::{DnaStruct, Ptr, bNode, bNodeSocket};

/// Every object's data of one kind that a modifier points at (`FluidModifierData::domain`).
fn each_fluid_domain(main: &mut Main<'_>, f: impl Fn(&mut dna::FluidDomainSettings)) {
    for ob in main.ids(*b"OB") {
        for md in modifiers(main, ob) {
            let domain = main.get::<dna::FluidModifierData>(md, 0).and_then(|m| main.resolve(ob, m.domain));
            if let Some(b) = domain {
                main.modify::<dna::FluidDomainSettings>(b, 0, &f);
            }
        }
    }
}

/// Runs `f` on the first struct of the blocks in a list of every object (modifiers, constraints,
/// effects: kinds that start with the same struct).
fn each_head<T: DnaStruct>(main: &mut Main<'_>, list: impl Fn(&dna::Object) -> Ptr, f: impl Fn(&mut T)) {
    for ob in main.ids(*b"OB") {
        let Some(first) = main.get::<dna::Object>(ob, 0).map(|o| list(&o)) else { continue };
        for b in main.list(ob, first) {
            modify_head::<T>(main, b, &f);
        }
    }
}

/// Runs `f` on the storage of every node of a type in the trees of a kind.
fn each_storage<T: DnaStruct>(main: &mut Main<'_>, kind: i32, node_type: i32, f: impl Fn(&mut T)) {
    for tree in trees_of(main, kind) {
        for node in tree.nodes_of(main, node_type) {
            tree.with_storage::<T>(main, node, &f);
        }
    }
}

/// Runs `f` on every view layer.
fn each_view_layer(main: &mut Main<'_>, f: impl Fn(&mut dna::ViewLayer)) {
    for sc in main.ids(*b"SC") {
        let Some(s) = main.get::<dna::Scene>(sc, 0) else { continue };
        for l in main.list(sc, s.view_layers.first_) {
            main.modify::<dna::ViewLayer>(l, 0, &f);
        }
    }
}

/// Gives geometry nodes another name.
fn rename_nodes(main: &mut Main<'_>, names: &[(&str, &str)]) {
    for tree in all_trees(main) {
        for node in tree.nodes(main) {
            main.modify::<bNode>(node, 0, |n| {
                let new = names.iter().find(|(old, _)| dna::str_of(&n.idname) == *old).map(|(_, new)| *new);
                if let Some(new) = new {
                    dna::set_str(&mut n.idname, new);
                }
            });
        }
    }
}

/// `blo_do_versions_290`. Not ported: the warning about faces of two corners that 2.90's extrusion
/// could make, matte ids of the old Cryptomatte node as entries (2.92.7).
pub(super) fn do_versions_290(main: &mut Main<'_>) {
    do_versions_290_291(main);
    do_versions_292_293(main);
}

fn do_versions_290_291(main: &mut Main<'_>) {
    if !main.version_file_atleast(290, 2) {
        for code in [*b"BR", *b"PA"] {
            // Palettes have the code "PL"; brushes and palettes could have the same name twice.
            super::v300::unique_names(main, if code == *b"PA" { *b"PL" } else { code });
        }
        if !main.file_has("SpaceImage", "uv_opacity") {
            each_space::<dna::SpaceImage>(main, |s| s.uv_opacity = 1.0);
        }
        if !main.file_has("BrushGpencilSettings", "random_hue") {
            for br in brushes_with_gpencil_settings(main) {
                let b = main.get::<dna::Brush>(br, 0).and_then(|b| main.resolve(br, b.gpencil_settings));
                let Some(b) = b else { continue };
                if main.get::<dna::BrushGpencilSettings>(b, 0).is_some_and(|s| !s.curve_rand_pressure.is_null()) {
                    continue;
                }
                let curves: [Ptr; 6] = core::array::from_fn(|_| line_curve(main, br, true, |_| {}));
                main.modify::<dna::BrushGpencilSettings>(b, 0, |s| {
                    [
                        s.curve_rand_pressure,
                        s.curve_rand_strength,
                        s.curve_rand_uv,
                        s.curve_rand_hue,
                        s.curve_rand_saturation,
                        s.curve_rand_value,
                    ] = curves;
                });
            }
        }
    }
    if !main.version_file_atleast(290, 4) {
        each_object_modifier::<dna::WeightVGEditModifierData>(main, |m| {
            m.edit_flags &= !(e::MOD_WVG_EDIT_WEIGHTS_NORMALIZE as i16);
        });
        if !main.file_has("NodeTexSky", "sun_size") {
            each_storage::<dna::NodeTexSky>(main, e::NTREE_SHADER, e::SH_NODE_TEX_SKY, |t| {
                t.sun_disc = 1;
                t.sun_size = 0.545f32.to_radians();
                (t.sun_elevation, t.sun_rotation) = (std::f32::consts::FRAC_PI_2, 0.0);
                (t.altitude, t.air_density, t.aerosol_density, t.ozone_density) = (0.0, 1.0, 1.0, 1.0);
            });
        }
    }
    if !main.version_file_atleast(290, 5) {
        for sc in main.ids(*b"SC") {
            cycles_denoising(main, sc);
        }
    }
    if !main.version_file_atleast(290, 6) {
        if !main.file_has("ModifierData", "ui_expand_flag") {
            each_head::<dna::ModifierData>(
                main,
                |o| o.modifiers.first_,
                |m| {
                    m.ui_expand_flag = i16::from(m.mode & e::eModifierMode_Expanded_DEPRECATED as u32 != 0);
                },
            );
        }
        if !main.file_has("SceneEEVEE", "motion_blur_depth_scale") {
            each_scene(main, |s| (s.eevee.motion_blur_depth_scale, s.eevee.motion_blur_max) = (100.0, 32));
        }
        if !main.file_has("SceneEEVEE", "motion_blur_steps") {
            each_scene(main, |s| s.eevee.motion_blur_steps = 1);
        }
        if !main.file_has("bConstraint", "ui_expand_flag") {
            each_head::<dna::bConstraint>(
                main,
                |o| o.constraints.first_,
                |c| {
                    c.ui_expand_flag = i16::from(i32::from(c.flag) & e::CONSTRAINT_EXPAND_DEPRECATED != 0);
                },
            );
        }
        if !main.file_has("GpencilModifierData", "ui_expand_flag") {
            each_head::<dna::GpencilModifierData>(
                main,
                |o| o.greasepencil_modifiers.first_,
                |m| {
                    m.ui_expand_flag = i16::from(m.mode & e::eGpencilModifierMode_Expanded_DEPRECATED != 0);
                },
            );
        }
        if !main.file_has("ShaderFxData", "ui_expand_flag") {
            each_head::<dna::ShaderFxData>(
                main,
                |o| o.shader_fx.first_,
                |x| {
                    x.ui_expand_flag = i16::from(x.mode & e::eShaderFxMode_Expanded_DEPRECATED != 0);
                },
            );
        }
        if !main.file_has("BevelModifierData", "profile_type") {
            each_object_modifier::<dna::BevelModifierData>(main, |m| {
                let custom = i32::from(m.flags) & e::MOD_BEVEL_CUSTOM_PROFILE_DEPRECATED != 0;
                let kind = if custom { e::MOD_BEVEL_PROFILE_CUSTOM } else { e::MOD_BEVEL_PROFILE_SUPERELLIPSE };
                m.profile_type = kind as _;
            });
        }
        each_object_modifier::<dna::OceanModifierData>(main, |m| {
            m.wave_alignment *= 0.1;
            m.sharpen_peak_jonswap *= 0.1;
        });
    }
    if !main.version_file_atleast(291, 1) {
        if !main.file_has("NodeTexSky", "sun_intensity") {
            each_storage::<dna::NodeTexSky>(main, e::NTREE_SHADER, e::SH_NODE_TEX_SKY, |t| {
                t.sun_intensity = 1.0;
                t.altitude *= 0.001;
            });
        }
        if !main.file_has("BevelModifierData", "affect_type") {
            each_object_modifier::<dna::BevelModifierData>(main, |m| {
                let vertices = i32::from(m.flags) & e::MOD_BEVEL_VERT_DEPRECATED != 0;
                m.affect_type = if vertices { e::MOD_BEVEL_AFFECT_VERTICES } else { e::MOD_BEVEL_AFFECT_EDGES } as _;
            });
        }
        if !main.file_has("MeshSeqCacheModifierData", "velocity_scale") {
            each_object_modifier::<dna::MeshSeqCacheModifierData>(main, |m| m.velocity_scale = 1.0);
        }
        if !main.file_has("CacheFile", "velocity_unit") {
            for cf in main.ids(*b"CF") {
                main.modify::<dna::CacheFile>(cf, 0, |c| {
                    dna::set_str(&mut c.velocity_name, ".velocities");
                    c.velocity_unit = e::CACHEFILE_VELOCITY_UNIT_SECOND as _;
                });
            }
        }
        if !main.file_has("OceanModifierData", "viewport_resolution") {
            each_object_modifier::<dna::OceanModifierData>(main, |m| m.viewport_resolution = m.resolution);
        }
        close_panels(main);
    }
    if !main.version_file_atleast(291, 2) {
        for sc in main.ids(*b"SC") {
            let Some(s) = main.get::<dna::Scene>(sc, 0) else { continue };
            let fps = f32::from(s.r.frs_sec) / s.r.frs_sec_base;
            if let Some(b) = main.resolve(sc, s.rigidbody_world) {
                // Substeps were counted by second.
                main.modify::<dna::RigidBodyWorld>(b, 0, |w| {
                    w.substeps_per_frame = ((f32::from(w.substeps_per_frame) / fps) as i16).max(1);
                });
            }
        }
        // `CD_LOCATION` and `CD_RADIUS`.
        point_layers(main, |l| {
            let (kind, name) = match l.r#type {
                43 => (e::CD_PROP_FLOAT3, "Position"),
                44 => (e::CD_PROP_FLOAT, "Radius"),
                _ => return,
            };
            l.r#type = kind;
            dna::set_str(&mut l.name, name);
        });
        each_space::<dna::SpaceOutliner>(main, |s| s.flag |= e::SO_MODE_COLUMN as i16);
        each_object_modifier::<dna::BooleanModifierData>(main, |m| {
            m.solver = e::eBooleanModifierSolver_Float as _;
            m.flag = e::eBooleanModifierFlag_Object as _;
        });
    }
    if !main.version_file_atleast(291, 5) {
        for ac in main.ids(*b"AC") {
            for f in all_fcurves(main, ac) {
                limit_handles(main, ac, f);
            }
        }
        for gr in main.ids(*b"GR") {
            main.modify::<dna::Collection>(gr, 0, |c| c.color_tag = e::COLLECTION_COLOR_NONE as _);
        }
        for sc in main.ids(*b"SC") {
            let collection = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.master_collection));
            if let Some(b) = collection {
                main.modify::<dna::Collection>(b, 0, |c| c.color_tag = e::COLLECTION_COLOR_NONE as _);
            }
        }
        if !main.file_has("Curve", "bevel_mode") {
            for cu in main.ids(*b"CU") {
                main.modify::<dna::Curve>(cu, 0, |c| {
                    let round = c.bevobj.is_null();
                    c.bevel_mode = if round { e::CU_BEV_MODE_ROUND } else { e::CU_BEV_MODE_OBJECT } as _;
                });
            }
        }
        each_fluid_domain(main, |d| {
            if d.coba_field == 0 && i32::from(d.r#type) == e::FLUID_DOMAIN_TYPE_LIQUID {
                d.coba_field = e::FLUID_DOMAIN_FIELD_PHI as _;
            }
            (d.grid_scale, d.gridlines_upper_bound) = (1.0, 1.0);
            d.vector_scale_with_magnitude = 1;
            d.gridlines_range_color = [1.0, 0.0, 0.0, 1.0];
        });
    }
    if !main.version_file_atleast(291, 6) {
        if !main.file_has("View3DOverlay", "fade_alpha") {
            each_space::<dna::View3D>(main, |v| {
                v.overlay.fade_alpha = 0.4;
                v.overlay.flag |= e::V3D_OVERLAY_FADE_INACTIVE;
            });
        }
        if !main.file_has("Mesh", "symmetry") {
            let axes = (e::ME_SYMMETRY_X | e::ME_SYMMETRY_Y | e::ME_SYMMETRY_Z) as i8;
            for me in main.ids(*b"ME") {
                main.modify::<dna::Mesh>(me, 0, |m| m.symmetry = m.editflag & axes);
            }
        }
        each_object_modifier::<dna::MeshSeqCacheModifierData>(main, |m| {
            m.read_flag |= e::MOD_MESHSEQ_INTERPOLATE_VERTICES as i8;
        });
    }
    if !main.version_file_atleast(291, 7) {
        each_scene(main, |s| s.r.simplify_volumes = 1.0);
    }
    if !main.version_file_atleast(291, 8) {
        // Workspace layouts find their window by its id instead of the address of its hook; a
        // relation left without one is dropped on reading, and its window with no layout.
        let mut hooks = Vec::new();
        for wm in main.ids(*b"WM") {
            let Some(w) = main.get::<dna::wmWindowManager>(wm, 0) else { continue };
            for win in main.list(wm, w.windows.first_) {
                if let Some(win) = main.get::<dna::wmWindow>(win, 0).filter(|w| !w.workspace_hook.is_null()) {
                    hooks.push((win.workspace_hook, win.winid));
                }
            }
        }
        for ws in main.ids(*b"WS") {
            let Some(w) = main.get::<dna::WorkSpace>(ws, 0) else { continue };
            for rel in main.list(ws, w.hook_layout_relations.first_) {
                main.modify::<dna::WorkSpaceDataRelation>(rel, 0, |r| {
                    if r.parentid == 0
                        && !r.parent.is_null()
                        && let Some(&(_, winid)) = hooks.iter().find(|(hook, _)| *hook == r.parent)
                    {
                        r.parentid = winid;
                    }
                });
            }
        }
        if !main.file_has_struct("SpaceImageOverlay") {
            each_space::<dna::SpaceImage>(main, |s| s.overlay.flag = e::SI_OVERLAY_SHOW_OVERLAYS);
        }
        for pa in main.ids(*b"PA") {
            main.modify::<dna::ParticleSettings>(pa, 0, |p| {
                if matches!(
                    i32::from(p.r#type),
                    e::PART_FLUID_FLIP | e::PART_FLUID_SPRAY | e::PART_FLUID_BUBBLE | e::PART_FLUID_FOAM
                ) {
                    p.phystype = e::PART_PHYS_NO as _;
                }
            });
        }
    }
    if !main.version_file_atleast(291, 9) {
        each_space::<dna::SpaceImage>(main, |s| s.flag &= !e::SI_FLAG_UNUSED_20);
        // `FluidModifierData` has no such member, so this is for every file before it, as in the
        // original.
        each_fluid_domain(main, |d| d.fractions_distance = 0.5);
    }
}

fn do_versions_292_293(main: &mut Main<'_>) {
    if !main.version_file_atleast(292, 1) {
        for mc in main.ids(*b"MC") {
            main.modify::<dna::MovieClip>(mc, 0, |c| {
                let s = &mut c.tracking.settings;
                let old = s.refine_camera_intrinsics;
                s.refine_camera_intrinsics = old & (e::REFINE_FOCAL_LENGTH | e::REFINE_PRINCIPAL_POINT);
                // `REFINE_RADIAL_DISTORTION_K1`: both coefficients now.
                if old & (1 << 2) != 0 {
                    s.refine_camera_intrinsics |= e::REFINE_RADIAL_DISTORTION;
                }
            });
        }
    }
    if !main.version_file_atleast(292, 5) {
        if !main.file_has("View3DOverlay", "wireframe_opacity") {
            each_space::<dna::View3D>(main, |v| v.overlay.wireframe_opacity = 1.0);
        }
        each_space::<dna::SpaceOutliner>(main, |s| {
            if i32::from(s.filter_state) == e::SO_FILTER_OB_HIDDEN {
                s.filter_state = e::SO_FILTER_OB_VISIBLE as _;
                s.filter |= e::SO_FILTER_OB_STATE_INVERSE;
            }
        });
        for ob in main.ids(*b"OB") {
            for md in modifiers(main, ob) {
                let modifier = main.get::<dna::WeightVGProximityModifierData>(md, 0);
                if modifier.is_some_and(|m| m.cmap_curve.is_null()) {
                    let curve = line_curve(main, ob, true, |_| {});
                    main.modify::<dna::WeightVGProximityModifierData>(md, 0, |m| m.cmap_curve = curve);
                }
            }
        }
        point_layers(main, |l| {
            for (kind, old, new) in
                [(e::CD_PROP_FLOAT3, "Position", "position"), (e::CD_PROP_FLOAT, "Radius", "radius")]
            {
                if l.r#type == kind && dna::str_of(&l.name) == old {
                    dna::set_str(&mut l.name, new);
                }
            }
        });
        if !main.file_has("ViewLayer", "cryptomatte_levels") {
            each_view_layer(main, |l| {
                l.cryptomatte_levels = 6;
                l.cryptomatte_flag = e::VIEW_LAYER_CRYPTOMATTE_ACCURATE as _;
            });
        }
    }
    if !main.version_file_atleast(292, 7) {
        for ob in main.ids(*b"OB") {
            for md in modifiers(main, ob) {
                let Some(m) = main.get::<dna::NodesModifierData>(md, 0) else { continue };
                let group = main.resolve(ob, m.settings_legacy.properties);
                for p in group.map(|g| idprop::items(main, g)).unwrap_or_default() {
                    main.modify::<dna::IDProperty>(p, 0, |p| p.flag |= e::IDP_FLAG_OVERRIDABLE_LIBRARY as i16);
                }
            }
        }
        each_view_layer(main, |l| l.eevee.render_passes &= !e::EEVEE_RENDER_PASS_UNUSED_8);
        let cryptomatte_entries = main.file_has_struct("CryptomatteEntry");
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            if main.get::<dna::Scene>(tree.owner, 0).is_none() {
                continue;
            }
            for node in tree.nodes_of(main, e::CMP_NODE_R_LAYERS) {
                for s in tree.sockets(main, node, Out) {
                    main.modify::<bNodeSocket>(s, 0, |s| {
                        if dna::str_of(&s.name) == "VolumeScatterCol" {
                            dna::set_str(&mut s.name, "Volume Direct");
                        }
                    });
                }
            }
            for node in tree.nodes_of(main, e::CMP_NODE_CRYPTOMATTE_LEGACY) {
                let storage = tree.storage::<dna::NodeCryptomatte>(main, node);
                let named = storage.and_then(|s| main.string(tree.owner, s.matte_id)).is_some_and(|m| !m.is_empty());
                if named && !cryptomatte_entries {
                    main.miss("2.92.7 matte ids of the old Cryptomatte node");
                }
            }
        }
        each_space::<dna::SpaceSeq>(main, |s| {
            s.flag |= e::SEQ_SHOW_OVERLAY;
            s.timeline_overlay.flag |= e::SEQ_TIMELINE_SHOW_STRIP_NAME
                | e::SEQ_TIMELINE_SHOW_STRIP_SOURCE
                | e::SEQ_TIMELINE_SHOW_STRIP_DURATION;
        });
    }
    if !main.version_file_atleast(292, 8) {
        rename_nodes(main, &[("GeometryNodeRandomAttribute", "GeometryLegacyNodeAttributeRandomize")]);
        each_sequencer_tool_settings(main, |_| {});
    }
    if !main.version_file_atleast(292, 9) {
        each_space::<dna::SpaceProperties>(main, |s| s.outliner_sync = e::PROPERTIES_SYNC_AUTO as _);
        // As 2.91.9: in the original's test, not a member of the modifier.
        each_fluid_domain(main, |d| d.viscosity_value = 0.05);
    }
    if !main.version_file_atleast(292, 10) {
        if !main.file_has_struct("NodeSetAlpha") {
            for tree in trees_of(main, e::NTREE_COMPOSIT) {
                for node in tree.nodes_of(main, e::CMP_NODE_SETALPHA) {
                    let mut s = dna::NodeSetAlpha::zeroed();
                    s.mode = e::CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA as i8;
                    tree.set_storage(main, node, &s);
                }
            }
        }
        for sc in main.ids(*b"SC") {
            if let Some(ed) = super::strips::editing(main, sc) {
                main.modify::<dna::Editing>(ed, 0, |ed| {
                    ed.cache_flag = (e::SEQ_CACHE_STORE_RAW | e::SEQ_CACHE_STORE_FINAL_OUT) as u32;
                });
            }
        }
    }
    if !main.version_file_atleast(292, 11) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_OUTPUT_FILE) {
                for s in tree.sockets(main, node, In) {
                    let storage = main.get::<bNodeSocket>(s, 0).and_then(|s| main.resolve(tree.owner, s.storage));
                    if let Some(b) = storage {
                        main.modify::<dna::NodeImageMultiFileSocket>(b, 0, |f| f.save_as_render = 1);
                    }
                }
            }
        }
    }
    if !main.version_file_atleast(292, 14) || (main.versionfile == 293 && !main.version_file_atleast(293, 1)) {
        for tree in trees_of(main, e::NTREE_GEOMETRY) {
            for node in tree.nodes_of(main, e::GEO_NODE_OBJECT_INFO) {
                if tree.storage_block(main, node).is_none() {
                    let mut s = dna::NodeGeometryObjectInfo::zeroed();
                    s.transform_space = e::GEO_NODE_TRANSFORM_SPACE_RELATIVE as _;
                    tree.set_storage(main, node, &s);
                }
            }
        }
    }
    if !main.version_file_atleast(293, 1) {
        for (old, new) in [("Geometry A", "Geometry 1"), ("Geometry B", "Geometry 2")] {
            super::v300_nodes::rename(main, e::GEO_NODE_MESH_BOOLEAN, old, new);
        }
        let new_resolution = !main.file_has("bGPdata", "curve_edit_resolution");
        let new_threshold = !main.file_has("bGPdata", "curve_edit_threshold");

        for gd in main.ids(*b"GD") {
            main.modify::<dna::bGPdata>(gd, 0, |g| {
                if new_resolution {
                    g.curve_edit_resolution = e::GP_DEFAULT_CURVE_RESOLUTION;
                    g.flag |= e::GP_DATA_CURVE_ADAPTIVE_RESOLUTION;
                }
                if new_threshold {
                    (g.curve_edit_threshold, g.curve_edit_corner_angle) = (0.1, std::f32::consts::FRAC_PI_2);
                }
            });
            let Some(g) = main.get::<dna::bGPdata>(gd, 0) else { continue };
            for l in main.list(gd, g.layers.first_) {
                main.modify::<dna::bGPDlayer>(l, 0, |l| {
                    (l.location, l.rotation, l.scale) = ([0.0; 3], [0.0; 3], [1.0; 3]);
                    let mut unit = [[0.0f32; 4]; 4];
                    for (k, row) in unit.iter_mut().enumerate() {
                        if let Some(v) = row.get_mut(k) {
                            *v = 1.0;
                        }
                    }
                    (l.layer_mat, l.layer_invmat) = (unit, unit);
                });
            }
        }
        each_gpencil_settings(main, |s| {
            if s.fill_factor == 0.0 {
                s.fill_factor = 1.0;
            }
        });
    }
    if !main.version_file_atleast(293, 5) {
        each_storage::<dna::NodeTexSky>(main, e::NTREE_SHADER, e::SH_NODE_TEX_SKY, |t| t.altitude *= 1000.0);
    }
    if !main.version_file_atleast(293, 6) {
        each_space::<dna::SpaceOutliner>(main, |s| s.show_restrict_flags |= e::SO_RESTRICT_RENDER as i8);
    }
    if !main.version_file_atleast(293, 7) {
        join_geometry(main);
    }
    if !main.version_file_atleast(293, 9) {
        if !main.file_has("SceneEEVEE", "bokeh_overblur") {
            each_scene(main, |s| (s.eevee.bokeh_neighbor_max, s.eevee.bokeh_overblur) = (10.0, 5.0));
        }
        if !main.file_has("FModifier", "ui_expand_flag") {
            for ac in main.ids(*b"AC") {
                for f in all_fcurves(main, ac) {
                    let Some(curve) = main.get::<dna::FCurve>(f, 0) else { continue };
                    for m in main.list(ac, curve.modifiers.first_) {
                        main.modify::<dna::FModifier>(m, 0, |m| {
                            m.ui_expand_flag &= !1;
                            m.ui_expand_flag |= i16::from(i32::from(m.flag) & e::FMODIFIER_FLAG_EXPANDED != 0);
                        });
                    }
                }
            }
        }
    }
    if !main.version_file_atleast(293, 10) {
        each_scene(main, |s| s.eevee.volumetric_shadow_samples = s.eevee.volumetric_shadow_samples.min(32));
    }
    if !main.version_file_atleast(293, 11) {
        rename_nodes(
            main,
            &[
                ("GeometryNodeSubdivisionSurfaceSimple", "GeometryNodeSubdivide"),
                ("GeometryNodeSubdivisionSurface", "GeometryNodeSubdivideSmooth"),
            ],
        );
    }
    if !main.version_file_atleast(293, 12) {
        each_space::<dna::SpaceSeq>(main, |s| {
            let size = i32::from(s.render_size);
            if matches!(
                size,
                e::SEQ_RENDER_SIZE_PROXY_100
                    | e::SEQ_RENDER_SIZE_PROXY_75
                    | e::SEQ_RENDER_SIZE_PROXY_50
                    | e::SEQ_RENDER_SIZE_PROXY_25
            ) {
                s.flag |= e::SEQ_USE_PROXIES;
            }
            if size == e::SEQ_RENDER_SIZE_FULL_DEPRECATED {
                s.render_size = e::SEQ_RENDER_SIZE_PROXY_100 as _;
            }
        });
        each_space_regions::<dna::SpaceSpreadsheet>(main, |main, sr, list| {
            let [footer, header] = [e::RGN_TYPE_FOOTER, e::RGN_TYPE_HEADER].map(|t| t as i16);
            if let Some(r) = add_region_if_not_found(main, sr, list, footer, header) {
                main.modify::<dna::ARegion>(r, 0, |r| r.alignment = e::RGN_ALIGN_BOTTOM as i16);
            }
        });
    }
    if !main.version_file_atleast(293, 13) {
        rename_nodes(main, &[("GeometryNodeSubdivideSmooth", "GeometryNodeSubdivisionSurface")]);
    }
    if !main.version_file_atleast(293, 14) && !main.file_has("Light", "diff_fac") {
        for la in main.ids(*b"LA") {
            main.modify::<dna::Light>(la, 0, |l| (l.diff_fac, l.volume_fac) = (1.0, 1.0));
        }
    }
    if !main.version_file_atleast(293, 15) {
        rename_nodes(main, &[("GeometryNodeMeshPlane", "GeometryNodeMeshGrid")]);
    }
    if !main.version_file_atleast(293, 16) {
        super::v300_nodes::rename(main, e::GEO_NODE_MESH_PRIMITIVE_GRID, "Size", "Size X");
        for cu in main.ids(*b"CU") {
            let Some(c) = main.get::<dna::Curve>(cu, 0) else { continue };
            // Curves whose splines were not all flat are 3D.
            const CU_2D: i16 = 1 << 3;
            let mut flat = true;
            for n in main.list(cu, c.nurb.first_) {
                main.modify::<dna::Nurb>(n, 0, |n| {
                    flat &= n.flag & CU_2D != 0;
                    n.flag &= !CU_2D;
                });
            }
            if !flat {
                main.modify::<dna::Curve>(cu, 0, |c| c.flag |= e::CU_3D);
            }
        }
    }
    if !main.version_file_atleast(293, 18) {
        if !main.file_has("bArmature", "axes_position") {
            for ar in main.ids(*b"AR") {
                main.modify::<dna::bArmature>(ar, 0, |a| a.axes_position = 1.0);
            }
        }
        if !main.file_has("Light", "area_spread") {
            for la in main.ids(*b"LA") {
                main.modify::<dna::Light>(la, 0, |l| l.area_spread = std::f32::consts::PI);
            }
        }
        for sr in main.ids(*b"SN") {
            for s in spaces::<dna::SpaceNode>(main, sr) {
                let Some(space) = main.get::<dna::SpaceNode>(s, 0) else { continue };
                for p in main.list(sr, space.treepath.first_) {
                    main.modify::<dna::bNodeTreePath>(p, 0, |p| p.display_name = p.node_name);
                }
            }
        }
    }
    if !main.version_file_atleast(293, 19) {
        each_object_modifier::<dna::MirrorModifierData>(main, |m| m.bisect_threshold = 0.001);
        for cu in main.ids(*b"CU") {
            main.modify::<dna::Curve>(cu, 0, |c| c.flag |= e::CU_PATH_CLAMP);
        }
    }
}

/// 2.90.5: denoising is a setting of the scene too, and the denoiser one of the scene only.
fn cycles_denoising(main: &mut Main<'_>, sc: usize) {
    let Some(scene) = main.get::<dna::Scene>(sc, 0) else { return };
    let mut layers = Vec::new();
    for l in main.list(sc, scene.view_layers.first_) {
        let settings = main.get::<dna::ViewLayer>(l, 0).map_or(Ptr::NULL, |l| l.system_properties);
        layers.extend(idprop::engine_group(main, sc, settings, "cycles"));
    }
    for l in main.list(sc, scene.r.layers.first_) {
        let settings = main.get::<dna::SceneRenderLayer>(l, 0).map_or(Ptr::NULL, |l| l.prop);
        layers.extend(idprop::engine_group(main, sc, settings, "cycles"));
    }
    let any = |name: &str| layers.iter().any(|&g| idprop::bool_or(main, g, name, false));
    let (denoise, optix) = (any("use_denoising"), any("use_optix_denoising"));
    if let Some(g) = idprop::cycles(main, sc) {
        idprop::set_int(main, g, "denoiser", if optix { 2 } else { 1 });
        idprop::set_int(main, g, "use_denoising", i32::from(denoise));
        if idprop::int_or(main, g, "preview_denoising", 0) != 0 {
            idprop::set_int(main, g, "use_preview_denoising", 1);
            idprop::set_int(main, g, "preview_denoiser", 0);
        }
    }
    if !denoise {
        for g in layers {
            idprop::set_int(main, g, "use_denoising", 1);
        }
    }
}

/// `panels_remove_x_closed_flag_recursive` (2.91.1): panels could be closed sideways too.
fn close_panels(main: &mut Main<'_>) {
    fn walk(main: &mut Main<'_>, sr: usize, first: Ptr, depth: usize) {
        for p in main.list(sr, first) {
            main.modify::<dna::Panel>(p, 0, |p| {
                let closed = (e::PNL_UNUSED_1 | e::PNL_CLOSED) as i16;
                if p.flag & closed != 0 {
                    p.flag |= e::PNL_CLOSED as i16;
                }
                p.flag &= !(e::PNL_UNUSED_1 as i16);
            });
            let children = main.get::<dna::Panel>(p, 0).map_or(Ptr::NULL, |p| p.children.first_);
            if depth < 32 {
                walk(main, sr, children, depth + 1);
            }
        }
    }
    for sr in main.ids(*b"SN") {
        let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
        for area in main.list(sr, screen.areabase.first_) {
            let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
            for r in main.list(sr, a.regionbase.first_) {
                let panels = main.get::<dna::ARegion>(r, 0).map_or(Ptr::NULL, |r| r.panels.first_);
                walk(main, sr, panels, 0);
            }
        }
    }
}

/// Changes every layer of the points of point clouds, as files before 5.0 have them.
fn point_layers(main: &mut Main<'_>, f: impl Fn(&mut dna::CustomDataLayer)) {
    for pt in main.ids(*b"PT") {
        let Some(p) = main.get::<dna::PointCloud>(pt, 0) else { continue };
        let Some(b) = main.resolve(pt, p.pdata_legacy.layers) else { continue };
        for k in 0..usize::try_from(p.pdata_legacy.totlayer).unwrap_or(0) {
            main.modify::<dna::CustomDataLayer>(b, k, &f);
        }
    }
}

/// `do_versions_291_fcurve_handles_limit`: handles longer than the time between two keyframes are
/// shortened in the file, not while evaluating.
fn limit_handles(main: &mut Main<'_>, ac: usize, f: usize) {
    let Some(curve) = main.get::<dna::FCurve>(f, 0) else { return };
    let Some(b) = main.resolve(ac, curve.bezt) else { return };
    let mut keys = main.get_all::<dna::BezTriple>(b);
    for k in 1..keys.len().min(usize::try_from(curve.totvert).unwrap_or(0)) {
        let [a, n] = keys.get_mut(k - 1..=k).unwrap_or_default() else { continue };
        if i32::from(a.ipo) != e::BEZT_IPO_BEZ {
            continue;
        }
        let point = |v: [f32; 3]| [v[0], v[1]];
        let [v1, v2, v3, v4] = [point(a.vec[1]), point(a.vec[2]), point(n.vec[0]), point(n.vec[1])];
        if v1[0] == v2[0] && v3[0] == v4[0] {
            continue;
        }
        let first = [v1[0] - v2[0], v1[1] - v2[1]];
        let second = [v4[0] - v3[0], v4[1] - v3[1]];
        let (time, total) = (v4[0] - v1[0], first[0].abs() + second[0].abs());
        if total <= time {
            continue;
        }
        let factor = time / total;
        (a.vec[2][0], a.vec[2][1]) = (v1[0] - factor * first[0], v1[1] - factor * first[1]);
        (n.vec[0][0], n.vec[0][1]) = (v4[0] - factor * second[0], v4[1] - factor * second[1]);
    }
    main.set_array(b, &keys);
}

/// `version_node_join_geometry_for_multi_input_socket` (2.93.7): the two inputs of Join Geometry are
/// one that takes many links.
fn join_geometry(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes_of(main, e::GEO_NODE_JOIN_GEOMETRY) {
            let inputs = tree.sockets(main, node, In);
            let Some((&first, others)) = inputs.split_first() else { continue };
            let is_multi =
                |s: usize| main.get::<bNodeSocket>(s, 0).is_some_and(|s| i32::from(s.flag) & e::SOCK_MULTI_INPUT != 0);
            let to = main.address(first);
            let moved: Vec<usize> = tree
                .links(main)
                .into_iter()
                .filter(|&l| tree.link_to(main, l).is_some_and(|(n, s)| n == node && !is_multi(s)))
                .collect();
            for l in moved {
                main.modify::<dna::bNodeLink>(l, 0, |l| l.tosock = to);
            }
            main.modify::<bNodeSocket>(first, 0, |s| {
                s.flag |= e::SOCK_MULTI_INPUT as i16;
                s.limit = 4095;
            });
            if let Some(&second) = others.first() {
                tree.remove_socket(main, node, In, second);
            }
        }
    }
}

/// `do_versions_after_linking_290`. Not ported: simple Multires modifiers to Catmull-Clark ones
/// (2.92.1, needs subdivision surfaces), the ranges of meta strips open for editing (2.93.16), and
/// what only matters to grease pencil of before 4.3 (2.90.1's first frames).
pub(super) fn do_versions_after_linking_290(main: &mut Main<'_>) {
    if !main.version_file_atleast(290, 1) {
        gpencil_modifier_materials(main);
    }
    if !main.version_file_atleast(291, 8) {
        let principled = |n: &bNode| i32::from(n.type_legacy) == e::SH_NODE_BSDF_PRINCIPLED;
        shift_socket_paths(main, e::NTREE_SHADER, principled, 18, 1, 22);
    }
    if !main.version_file_atleast(292, 1) {
        for ob in main.ids(*b"OB") {
            for md in modifiers(main, ob) {
                if main.get::<dna::MultiresModifierData>(md, 0).is_some_and(|m| m.simple != 0) {
                    main.miss("2.92.1 Multires modifiers with simple subdivision");
                }
            }
        }
    }
    if !main.version_file_atleast(292, 2) {
        let size = render_size(main);
        each_image_strip(main, |main, sc, s| transform_crop(main, sc, s, size));
    }
    if !main.version_file_atleast(292, 8) {
        each_brush(main, |b| {
            if i32::from(b.ob_mode) & e::OB_MODE_SCULPT != 0 && b.wet_paint_radius_factor == 0.0 {
                b.wet_paint_radius_factor = 1.0;
            }
        });
        let size = render_size(main);
        each_image_strip(main, |main, sc, s| scale_to_fit(main, sc, s, size));
    }
    if !main.version_file_atleast(293, 16) {
        for sc in main.ids(*b"SC") {
            let ed = super::strips::editing(main, sc).and_then(|b| main.get::<dna::Editing>(b, 0));
            if ed.is_some_and(|e| !e.metastack.first_.is_null()) {
                main.miss("2.93.16 the range of a meta strip open for editing");
            }
        }
        // `version_node_socket_duplicate`: the size of grids along both axes.
        for tree in trees_of(main, e::NTREE_GEOMETRY) {
            for node in tree.nodes_of(main, e::GEO_NODE_MESH_PRIMITIVE_GRID) {
                let (Some(x), Some(y)) = (tree.input(main, node, "Size X"), tree.input(main, node, "Size Y")) else {
                    continue;
                };
                if let Some(from) = tree.link_into(main, x).and_then(|l| tree.link_from(main, l)) {
                    tree.add_link(main, from, (node, y));
                }
                let v = tree.float(main, x);
                tree.set_float(main, y, v);
            }
        }
    }
    if !main.version_file_atleast(293, 20) {
        keep_unused_texts(main);
    }
}

/// 2.90.1: modifiers of old grease pencil objects name their material by a pointer.
fn gpencil_modifier_materials(main: &mut Main<'_>) {
    let materials: Vec<(String, Ptr)> = main
        .ids(*b"MA")
        .into_iter()
        .filter_map(|m| main.get::<dna::Material>(m, 0).map(|v| (m, v)))
        .map(|(m, v)| (dna::str_of(&v.id.name).get(2..).unwrap_or_default().to_owned(), main.address(m)))
        .collect();
    macro_rules! each {
        ($main:ident, $md:ident, $($t:ident)*) => {
            $($main.modify::<dna::$t>($md, 0, |m| {
                let name = dna::str_of(&m.materialname).into_owned();
                if !name.is_empty() {
                    m.material = materials.iter().find(|(n, _)| *n == name).map_or(Ptr::NULL, |(_, p)| *p);
                    m.materialname[0] = 0;
                }
            });)*
        };
    }
    for ob in main.ids(*b"OB") {
        let Some(o) = main.get::<dna::Object>(ob, 0) else { continue };
        for md in main.list(ob, o.greasepencil_modifiers.first_) {
            each!(main, md, ArrayGpencilModifierData ColorGpencilModifierData HookGpencilModifierData
                LatticeGpencilModifierData MirrorGpencilModifierData MultiplyGpencilModifierData
                NoiseGpencilModifierData OffsetGpencilModifierData OpacityGpencilModifierData
                SimplifyGpencilModifierData SmoothGpencilModifierData SubdivGpencilModifierData
                TextureGpencilModifierData ThickGpencilModifierData);
        }
    }
}

/// `get_sequencer_render_size`.
fn render_size(main: &Main<'_>) -> i32 {
    let mut size = 100;
    for sr in main.ids(*b"SN") {
        for s in spaces::<dna::SpaceSeq>(main, sr) {
            if let Some(s) = main.get::<dna::SpaceSeq>(s, 0)
                && i32::from(s.mainb) == e::SEQ_DRAW_IMG_IMBUF
            {
                size = i32::from(s.render_size);
            }
        }
    }
    size
}

/// Runs `f` on every strip with a picture, with its scene and its block.
fn each_image_strip(main: &mut Main<'_>, f: impl Fn(&mut Main<'_>, usize, usize)) {
    each_strip(main, |main, sc, s, strip| {
        if !matches!(strip.r#type as i32, e::STRIP_TYPE_SOUND | e::STRIP_TYPE_SOUND_HD) {
            f(main, sc, s);
        }
    });
}

/// The size of a strip's first picture, or of its proxy when the sequencer shows that.
fn picture_size(main: &Main<'_>, sc: usize, strip: &dna::Strip, data: &dna::StripData, size: i32) -> Option<[i32; 2]> {
    let element = main.resolve(sc, data.stripdata).and_then(|b| main.get::<dna::StripElem>(b, 0))?;
    let mut out = [element.orig_width, element.orig_height];
    // `rendersize_to_proxysize` (`IMB_Proxy_Size`) and `rendersize_to_scale_factor`.
    let (proxy, factor) = match size {
        e::SEQ_RENDER_SIZE_PROXY_25 => (1, 0.25),
        e::SEQ_RENDER_SIZE_PROXY_50 => (2, 0.5),
        e::SEQ_RENDER_SIZE_PROXY_75 => (4, 0.75),
        e::SEQ_RENDER_SIZE_PROXY_100 => (8, 1.0),
        _ => (0, 1.0),
    };
    let sizes = main.resolve(sc, data.proxy).and_then(|b| main.get::<dna::StripProxy>(b, 0));
    let built = sizes.is_some_and(|p| i32::from(p.build_size_flags) & proxy != 0);
    if built && strip.flag & e::SEQ_USE_PROXY as u32 != 0 {
        out = out.map(|v| (v as f32 / factor) as i32);
    }
    Some(out)
}

/// The F-curve of a scene's action on a path.
fn action_curve(main: &Main<'_>, sc: usize, path: &str) -> Option<(usize, usize)> {
    let adt = super::anim::animdata(main, (sc, sc)).and_then(|b| main.get::<dna::AnimData>(b, 0))?;
    let ac = main.resolve(sc, adt.action)?;
    let f = all_fcurves(main, ac).into_iter().find(|&f| {
        let curve = main.get::<dna::FCurve>(f, 0).filter(|f| f.array_index == 0);
        curve.and_then(|c| main.string(ac, c.rna_path_ptr)).as_deref() == Some(path)
    })?;
    Some((ac, f))
}

/// Changes the values of an F-curve and its handles.
fn change_values(main: &mut Main<'_>, ac: usize, f: usize, change: impl Fn(f32) -> f32) {
    let Some(b) = main.get::<dna::FCurve>(f, 0).and_then(|c| main.resolve(ac, c.bezt)) else { return };
    let mut keys = main.get_all::<dna::BezTriple>(b);
    for p in keys.iter_mut().flat_map(|k| &mut k.vec) {
        p[1] = change(p[1]);
    }
    main.set_array(b, &keys);
}

/// `strip_convert_transform_crop` (2.92.2): the place and the crop of a strip are always in use, and
/// measured from the middle.
fn transform_crop(main: &mut Main<'_>, sc: usize, s: usize, size: i32) {
    const USE_TRANSFORM: u32 = 1 << 16;
    const USE_CROP: u32 = 1 << 17;
    let (Some(scene), Some(strip)) = (main.get::<dna::Scene>(sc, 0), main.get::<dna::Strip>(s, 0)) else { return };
    let Some(data_block) = main.resolve(sc, strip.data) else { return };
    let Some(mut data) = main.get::<dna::StripData>(data_block, 0) else { return };
    if main.resolve(sc, data.transform).is_none() {
        let mut t = dna::StripTransform::zeroed();
        t.filter = e::SEQ_TRANSFORM_FILTER_AUTO;
        data.transform = main.add_data(sc, &[t]);
    }
    if main.resolve(sc, data.crop).is_none() {
        data.crop = main.add_data(sc, &[dna::StripCrop::zeroed()]);
    }
    main.modify::<dna::StripData>(data_block, 0, |d| *d = data);
    let (Some(tb), Some(cb)) = (main.resolve(sc, data.transform), main.resolve(sc, data.crop)) else { return };
    let (Some(mut t), Some(mut c)) = (main.get::<dna::StripTransform>(tb, 0), main.get::<dna::StripCrop>(cb, 0)) else {
        return;
    };
    let (moved, cropped) = (strip.flag & USE_TRANSFORM != 0, strip.flag & USE_CROP != 0);
    let [w, h] = [scene.r.xsch, scene.r.ysch];
    let mut center = [w / 2, h / 2];
    let image = picture_size(main, sc, &strip, &data, size).unwrap_or([w, h]);
    let [iw, ih] = image;
    let ratio = |a: i32, b: i32| a as f32 / b as f32;
    // These divisions were of whole numbers.
    let whole = |a: i32, b: i32| a.checked_div(b).unwrap_or(0) as f32;
    if t.scale_x == 0.0 && t.scale_y == 0.0 {
        (t.scale_x, t.scale_y) = (1.0, 1.0);
    }
    if !cropped {
        c = dna::StripCrop::zeroed();
    }
    if !moved {
        (t.xofs, t.yofs) = (0.0, 0.0);
        let (project, picture) = (ratio(w, h), ratio(iw, ih));
        if project > picture {
            t.scale_x = project / picture;
        } else {
            t.scale_y = picture / project;
        }
    }
    if cropped && !moved {
        let (sx, sy) = (whole(w, iw), whole(h, ih));
        center[0] = (center[0] as f32 + (c.right as f32 * sx - c.left as f32 * sx)) as i32;
        center[1] = (center[1] as f32 + (c.top as f32 * sy - c.bottom as f32 * sy)) as i32;
        t.scale_x *= ratio(iw, iw - c.right - c.left);
        t.scale_y *= ratio(ih, ih - c.top - c.bottom);
        c = dna::StripCrop::zeroed();
    }
    if moved {
        center[0] = ((iw / 2 - c.left) as f32 + t.xofs) as i32;
        center[1] = ((ih / 2 - c.bottom) as f32 + t.yofs) as i32;
        t.scale_x = ratio(iw, w).max(ratio(ih, h));
        t.scale_y = t.scale_x;
        if cropped {
            for side in [&mut c.top, &mut c.bottom, &mut c.left, &mut c.right] {
                *side = (*side as f32 / t.scale_x) as i32;
            }
        }
    }
    (t.xofs, t.yofs) = ((center[0] - w / 2) as f32, (center[1] - h / 2) as f32);
    main.modify::<dna::StripTransform>(tb, 0, |v| *v = t);
    main.modify::<dna::StripCrop>(cb, 0, |v| *v = c);
    for (property, picture, project) in [("transform.offset_x", iw, w), ("transform.offset_y", ih, h)] {
        let Some((ac, f)) = action_curve(main, sc, &strip_path(&strip, property)) else { continue };
        if moved && !cropped {
            change_values(main, ac, f, |v| ((picture - project) / 2) as f32 + v);
        } else {
            remove_fcurve(main, ListAt { block: ac, offset: offset_of!(dna::bAction, curves) }, f);
        }
    }
    main.modify::<dna::Strip>(s, 0, |s| s.flag &= !(USE_TRANSFORM | USE_CROP));
}

fn strip_path(strip: &dna::Strip, property: &str) -> String {
    let name = dna::str_of(&strip.name).get(2..).unwrap_or_default().to_owned();
    format!("sequence_editor.sequences_all[\"{}\"].{property}", escape(&name))
}

/// `strip_convert_transform_crop_2` (2.92.8): a scale of 1 is the picture's own size, not the size
/// that fits the frame.
fn scale_to_fit(main: &mut Main<'_>, sc: usize, s: usize, size: i32) {
    let (Some(scene), Some(strip)) = (main.get::<dna::Scene>(sc, 0), main.get::<dna::Strip>(s, 0)) else { return };
    let Some(data) = main.resolve(sc, strip.data).and_then(|b| main.get::<dna::StripData>(b, 0)) else { return };
    let Some([w, h]) = picture_size(main, sc, &strip, &data, size) else { return };
    let fit = (scene.r.xsch as f32 / w as f32).min(scene.r.ysch as f32 / h as f32);
    if let Some(b) = main.resolve(sc, data.transform) {
        main.modify::<dna::StripTransform>(b, 0, |t| {
            t.scale_x *= fit;
            t.scale_y *= fit;
        });
    }
    if let Some(b) = main.resolve(sc, data.crop) {
        main.modify::<dna::StripCrop>(b, 0, |c| {
            for side in [&mut c.top, &mut c.bottom, &mut c.left, &mut c.right] {
                *side = (*side as f32 / fit) as i32;
            }
        });
    }
    // The original names `crop.max_x` twice, and leaves `crop.max_y`.
    for (property, factor) in [
        ("transform.scale_x", fit),
        ("transform.scale_y", fit),
        ("crop.min_x", 1.0 / fit),
        ("crop.max_x", 1.0 / fit),
        ("crop.min_y", 1.0 / fit),
        ("crop.max_x", 1.0 / fit),
    ] {
        if let Some((ac, f)) = action_curve(main, sc, &strip_path(&strip, property)) {
            change_values(main, ac, f, |v| v * factor);
        }
    }
}
