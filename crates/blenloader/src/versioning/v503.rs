// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_503.cc (v5.3.1),
// with the camera framing of blenkernel/intern/{camera,screen}.cc and `BKE_colorband_add`.

use super::anim::shift_socket_paths;
use super::attributes::{attribute_names, unique_name_with};
use super::common::*;
use super::enums as e;
use super::idprop;
use super::mesh;
use super::nodes::{Tree, all_trees, interface_sockets, trees_of};
use super::strips::each_strip;
use crate::bmain::{ListAt, Main};
use bytemuck::Zeroable;
use core::mem::offset_of;
use dna::Ptr;

/// `blo_do_versions_503`.
pub(super) fn do_versions_503(main: &mut Main<'_>) {
    if !main.version_file_atleast(503, 3) {
        // Compositor groups have no position field to take as a default input.
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for (b, _) in interface_sockets(main, tree) {
                main.modify::<dna::bNodeTreeInterfaceSocket>(b, 0, |s| {
                    let input = s.flag & e::NODE_INTERFACE_SOCKET_INPUT != 0;
                    if input && i32::from(s.default_input) == e::NODE_DEFAULT_INPUT_POSITION_FIELD {
                        s.default_input = e::NODE_DEFAULT_INPUT_VALUE as i16;
                    }
                });
            }
        }
    }
    if !main.version_file_atleast(503, 4) {
        each_space::<dna::SpaceAction>(main, |s| s.cache_display |= TIME_CACHE_COMPOSITOR);
    }
    if !main.version_file_atleast(503, 6) {
        // Weight and vertex paint brushes and modes get automasking settings.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if brush.ob_mode & (OB_MODE_WEIGHT_PAINT | OB_MODE_VERTEX_PAINT) == 0
                || main.resolve(br, brush.mesh_automasking_settings).is_some()
            {
                continue;
            }
            let mut settings = mesh_automasking_defaults();
            settings.cavity_curve = sculpt_default_cavity_curve(main, br);
            let ptr = main.add_data(br, &[settings]);
            main.modify::<dna::Brush>(br, 0, |b| b.mesh_automasking_settings = ptr);
        }
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts) = main.resolve(sc, scene.toolsettings).and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            else {
                continue;
            };
            for paint in [ts.vpaint, ts.wpaint] {
                let Some(vp) = main.resolve(sc, paint) else { continue };
                let Some(v) = main.get::<dna::VPaint>(vp, 0) else { continue };
                if main.resolve(sc, v.paint.mesh_automasking_settings).is_some() {
                    continue;
                }
                let mut settings = mesh_automasking_defaults();
                settings.cavity_curve = sculpt_default_cavity_curve(main, sc);
                settings.cavity_curve_op = sculpt_default_cavity_curve(main, sc);
                let ptr = main.add_data(sc, &[settings]);
                main.modify::<dna::VPaint>(vp, 0, |v| v.paint.mesh_automasking_settings = ptr);
            }
        }
    }
    if !main.version_file_atleast(503, 7) {
        view_layers_denoising(main);
    }
    if !main.version_file_atleast(503, 8) {
        for tree in all_trees(main) {
            for node in tree.nodes(main) {
                let Some(n) = tree.node(main, node) else { continue };
                match &*dna::str_of(&n.idname) {
                    "GeometryNodeSetGreasePencilColor" => {
                        tree.option_to_menu(main, node, "Mode", i32::from(n.custom1));
                    }
                    "GeometryNodeSetGreasePencilDepth" => {
                        tree.option_to_menu(main, node, "Depth Order", i32::from(n.custom1));
                    }
                    "GeometryNodeMergeLayers" if tree.ensure_storage(main, node) => {
                        let mode = tree.storage::<dna::NodeGeometryMergeLayers>(main, node).map_or(0, |s| s.mode);
                        tree.option_to_menu(main, node, "Mode", i32::from(mode));
                    }
                    _ => {}
                }
            }
        }
    }
    if !main.version_file_atleast(503, 9) {
        // Brushes get their hardness, auto-smooth and spacing curves.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            let hardness = match main.resolve(br, brush.curve_hardness) {
                Some(_) => brush.curve_hardness,
                None => line_curve(main, br, brush.paint_flags & BRUSH_PAINT_UNUSED_2 == 0, |_| {}),
            };
            let auto_smooth = match main.resolve(br, brush.curve_auto_smooth) {
                Some(_) => brush.curve_auto_smooth,
                None => line_curve(main, br, false, |_| {}),
            };
            let spacing = match main.resolve(br, brush.curve_spacing) {
                Some(_) => brush.curve_spacing,
                None => line_curve(main, br, true, |_| {}),
            };
            main.modify::<dna::Brush>(br, 0, |b| {
                b.curve_hardness = hardness;
                b.curve_auto_smooth = auto_smooth;
                b.curve_spacing = spacing;
            });
        }
    }
    if !main.version_file_atleast(503, 11) {
        // Zeroed sculpt settings take the struct's defaults (`const Sculpt defaults = {}`).
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            let Some(ts) = main.resolve(sc, scene.toolsettings).and_then(|b| main.get::<dna::ToolSettings>(b, 0))
            else {
                continue;
            };
            let Some(sculpt) = main.resolve(sc, ts.sculpt) else { continue };
            main.modify::<dna::Sculpt>(sculpt, 0, |sd| {
                if sd.detail_percent == 0.0 {
                    sd.detail_percent = 25.0;
                }
                if sd.constant_detail == 0.0 {
                    sd.constant_detail = 3.0;
                }
                if sd.detail_size == 0.0 {
                    sd.detail_size = 12.0;
                }
                for t in &mut sd.paint.tile_offset {
                    if *t == 0.0 {
                        *t = 1.0;
                    }
                }
            });
        }
    }
    if !main.version_file_atleast(503, 12) {
        // The weight and vertex paint front-face falloff becomes normal automasking.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if brush.ob_mode & (OB_MODE_WEIGHT_PAINT | OB_MODE_VERTEX_PAINT) == 0
                || brush.flag & BRUSH_UNUSED_7 == 0
                || brush.falloff_angle_legacy == 0.0
            {
                continue;
            }
            let Some(settings) = main.resolve(br, brush.mesh_automasking_settings) else { continue };
            main.modify::<dna::MeshAutomaskingSettings>(settings, 0, |m| match brush.falloff_shape {
                PAINT_FALLOFF_SHAPE_SPHERE => {
                    m.flags |= BRUSH_AUTOMASKING_BRUSH_NORMAL;
                    m.start_normal_falloff = 0.5;
                    m.start_normal_limit = brush.falloff_angle_legacy;
                }
                PAINT_FALLOFF_SHAPE_TUBE => {
                    m.flags |= BRUSH_AUTOMASKING_VIEW_NORMAL;
                    m.view_normal_falloff = 0.5;
                    m.view_normal_limit = brush.falloff_angle_legacy;
                }
                _ => {}
            });
        }
    }
    if !main.version_file_atleast(503, 13) {
        // An active attribute index must name an attribute that procedures may use.
        for me in main.ids(*b"ME") {
            let Some(m) = main.get::<dna::Mesh>(me, 0) else { continue };
            let index = valid_active_index(main, me, &m.attribute_storage, m.attributes_active_index);
            main.modify::<dna::Mesh>(me, 0, |m| m.attributes_active_index = index);
        }
        for cv in main.ids(*b"CV") {
            let Some(c) = main.get::<dna::Curves>(cv, 0) else { continue };
            let g = c.geometry;
            let index = valid_active_index(main, cv, &g.attribute_storage, g.attributes_active_index);
            main.modify::<dna::Curves>(cv, 0, |c| c.geometry.attributes_active_index = index);
        }
        for gp in main.ids(*b"GP") {
            let Some(g) = main.get::<dna::GreasePencil>(gp, 0) else { continue };
            let index = valid_active_index(main, gp, &g.attribute_storage, g.attributes_active_index);
            main.modify::<dna::GreasePencil>(gp, 0, |g| g.attributes_active_index = index);
            for drawing in pointer_array(main, gp, g.drawing_array, g.drawing_array_num) {
                let Some(d) = main.get::<dna::GreasePencilDrawing>(drawing, 0) else { continue };
                if d.base.r#type != GP_DRAWING {
                    continue;
                }
                let geo = d.geometry;
                let index = valid_active_index(main, gp, &geo.attribute_storage, geo.attributes_active_index);
                main.modify::<dna::GreasePencilDrawing>(drawing, 0, |d| d.geometry.attributes_active_index = index);
            }
        }
        for pt in main.ids(*b"PT") {
            let Some(p) = main.get::<dna::PointCloud>(pt, 0) else { continue };
            let index = valid_active_index(main, pt, &p.attribute_storage, p.attributes_active_index);
            main.modify::<dna::PointCloud>(pt, 0, |p| p.attributes_active_index = index);
        }
    }
    if !main.version_file_atleast(503, 14) {
        each_space::<dna::SpaceOutliner>(main, |s| s.flag |= SO_EXPAND_ON_FOCUS);
    }
    if !main.version_file_atleast(503, 16) {
        each_brush(main, |b| {
            if matches!(
                b.ob_mode,
                OB_MODE_SCULPT
                    | OB_MODE_VERTEX_PAINT
                    | OB_MODE_TEXTURE_PAINT
                    | OB_MODE_SCULPT_GREASE_PENCIL
                    | OB_MODE_VERTEX_GREASE_PENCIL
            ) {
                b.unified_paint_flags |= BRUSH_USE_UNIFIED_PAINT_SIZE | BRUSH_USE_UNIFIED_PAINT_COLOR;
            }
            if matches!(b.ob_mode, OB_MODE_SCULPT_CURVES | OB_MODE_WEIGHT_PAINT | OB_MODE_WEIGHT_GREASE_PENCIL) {
                b.unified_paint_flags |= BRUSH_USE_UNIFIED_PAINT_SIZE;
            }
        });
    }
    if !main.version_file_atleast(503, 17) {
        // Strips keep how many files they have.
        each_strip(main, |main, sc, _, strip| {
            let Some(b) = main.resolve(sc, strip.data) else { return };
            main.modify::<dna::StripData>(b, 0, |d| {
                d.stripdata_num = match strip.r#type as i32 {
                    e::STRIP_TYPE_IMAGE => strip.anim_startofs + strip.len + strip.anim_endofs,
                    e::STRIP_TYPE_MOVIE | e::STRIP_TYPE_SOUND => i32::from(!d.stripdata.is_null()),
                    _ => 0,
                };
            });
        });
    }
    if !main.version_file_atleast(503, 19) {
        each_space::<dna::SpaceSeq>(main, |s| {
            let f = &mut s.timeline_overlay.flag;
            let show = *f
                & (SEQ_TIMELINE_MIDDLE_THUMBNAILS
                    | SEQ_TIMELINE_STRIP_END_THUMBNAILS
                    | SEQ_TIMELINE_CONTINUOUS_THUMBNAILS)
                != 0;
            // `SET_FLAG_FROM_TEST`.
            if show {
                *f |= SEQ_TIMELINE_SHOW_THUMBNAILS;
            } else {
                *f &= !SEQ_TIMELINE_SHOW_THUMBNAILS;
            }
        });
    }
    if !main.version_file_atleast(503, 22) {
        each_brush(main, |b| {
            if b.paint_flags & BRUSH_PAINT_UNUSED_1 != 0 {
                b.paint_flags &= !BRUSH_PAINT_UNUSED_1;
                b.flag |= BRUSH_HARDNESS_PRESSURE;
            }
        });
    }
    if !main.version_file_atleast(503, 23) {
        // `clear_deprecated_brush_flags`.
        for br in main.ids(*b"BR") {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            if let Some(gs) = main.resolve(br, brush.gpencil_settings) {
                main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                    g.flag &= !GP_BRUSH_UNUSED_1;
                    g.flag2 &= !GP_BRUSH_UNUSED_2_TO_7;
                });
            }
            main.modify::<dna::Brush>(br, 0, |b| {
                b.paint_flags &= !BRUSH_PAINT_UNUSED_2;
                b.flag &= !(BRUSH_UNUSED_7 | BRUSH_UNUSED_8);
            });
        }
    }
    if !main.version_file_atleast(503, 24) {
        each_space::<dna::SpaceOutliner>(main, |s| s.flag &= !SO_EXPAND_ON_FOCUS);
    }
    if !main.version_file_atleast(503, 25) {
        // Gradient fills get a colour band from the fill and mix colours.
        for ma in main.ids(*b"MA") {
            let Some(material) = main.get::<dna::Material>(ma, 0) else { continue };
            let Some(gs) = main.resolve(ma, material.gp_style) else { continue };
            let Some(style) = main.get::<dna::MaterialGPencilStyle>(gs, 0) else { continue };
            if style.fill_style != GP_MATERIAL_FILL_STYLE_GRADIENT {
                continue;
            }
            let mut band = colorband_init(true);
            let (first, second) = if style.flag & GP_MATERIAL_FLIP_FILL != 0 {
                (style.mix_rgba, style.fill_rgba)
            } else {
                (style.fill_rgba, style.mix_rgba)
            };
            for (d, c) in band.data.iter_mut().zip([first, second]) {
                [d.r, d.g, d.b, d.a] = c;
            }
            let ptr = main.add_data(ma, &[band]);
            main.modify::<dna::MaterialGPencilStyle>(gs, 0, |g| {
                g.gradient = ptr;
                g.flag &= !GP_MATERIAL_FLIP_FILL;
            });
        }
    }
    if !main.version_file_atleast(503, 26) {
        each_sequencer_tool_settings(main, |t| {
            t.ripple_flag = SEQ_RIPPLE_ALL_CHANNELS | SEQ_RIPPLE_MARKERS | SEQ_RIPPLE_CLEAR_RANGES;
        });
    }
    if !main.version_file_atleast(503, 28) {
        // Some old files have node editors without a sidebar.
        each_space_regions::<dna::SpaceNode>(main, |main, sr, holder| {
            if let Some(r) = add_region_if_not_found(main, sr, holder, RGN_TYPE_UI, RGN_TYPE_HEADER) {
                main.modify::<dna::ARegion>(r, 0, |r| {
                    r.alignment = RGN_ALIGN_RIGHT;
                    r.flag |= RGN_FLAG_HIDDEN;
                });
            }
        });
    }
    // Runs for every version: the skin modifier's layer is still written for older ones.
    for me in main.ids(*b"ME") {
        mesh::skin_to_generic(main, me);
    }
}

/// `do_versions_after_linking_503`.
pub(super) fn do_versions_after_linking_503(main: &mut Main<'_>) {
    if !main.version_file_atleast(503, 15) {
        // The scene's compositing is an effect of the scene.
        for sc in main.ids(*b"SC") {
            let group = main.get::<dna::Scene>(sc, 0).and_then(|s| main.resolve(sc, s.compositing_node_group));
            if let Some(nt) = group.filter(|_| main.version_file_atleast(500, 4)) {
                compositing_group_to_effect(main, sc, nt);
            }
        }
    }
    if !main.version_file_atleast(503, 16) {
        let principled = |n: &dna::bNode| dna::str_of(&n.idname) == "ShaderNodeBsdfPrincipled";
        shift_socket_paths(main, e::NTREE_SHADER, principled, 20, 2, 33);
    }
    if !main.version_file_atleast(503, 19) {
        camera_view_zoom(main);
    }
    if !main.version_file_atleast(503, 20) {
        let glass = |n: &dna::bNode| dna::str_of(&n.idname) == "ShaderNodeBsdfGlass";
        shift_socket_paths(main, e::NTREE_SHADER, glass, 5, 3, 7);
        shift_socket_paths(main, e::NTREE_SHADER, glass, 2, 2, 4);
    }
    if !main.version_file_atleast(503, 23) {
        // Collections keep their children's and objects' order in sort indices; objects only
        // when an outliner skipped alphabetical sorting (the flag that sort methods replace).
        let mut outliners = Vec::new();
        for sr in main.ids(*b"SN") {
            let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
            for area in main.list(sr, screen.areabase.first_) {
                let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
                for space in main.list(sr, a.spacedata.first_) {
                    if let Some(so) = main.get::<dna::SpaceOutliner>(space, 0) {
                        outliners.push((space, so.flag));
                    }
                }
            }
        }
        let skip_alpha = outliners.iter().any(|&(_, flag)| flag & SO_FLAG_UNUSED_4 != 0);
        for gr in main.ids(*b"GR") {
            version_collection_sort_index(main, gr, gr, skip_alpha);
        }
        for sc in main.ids(*b"SC") {
            let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
            if let Some(master) = main.resolve(sc, scene.master_collection) {
                version_collection_sort_index(main, sc, master, skip_alpha);
            }
        }
        for (space, _) in outliners {
            main.modify::<dna::SpaceOutliner>(space, 0, |so| {
                so.sort_method =
                    if skip_alpha && so.flag & SO_FLAG_UNUSED_4 == 0 { SO_SORT_ALPHA } else { SO_SORT_CUSTOM };
                so.flag &= !SO_FLAG_UNUSED_4;
            });
        }
    }
    if !main.version_file_atleast(503, 30) {
        layer_selection_inputs(main);
    }
}

/// `BKE_camera_sensor_fit`.
pub(super) fn camera_sensor_fit(sensor_fit: i32, sizex: f32, sizey: f32) -> i32 {
    if sensor_fit == CAMERA_SENSOR_FIT_AUTO {
        if sizex >= sizey { CAMERA_SENSOR_FIT_HOR } else { CAMERA_SENSOR_FIT_VERT }
    } else {
        sensor_fit
    }
}

/// `version_503_camera_view_viewfac` with `BKE_camera_frame_size`.
pub(super) fn camera_view_viewfac(sensor_fit: i32, winx: f32, winy: f32, frame_aspect: f32) -> f32 {
    let frame_x = winx.min(winy / frame_aspect);
    if camera_sensor_fit(sensor_fit, 1.0, frame_aspect) == CAMERA_SENSOR_FIT_HOR {
        frame_x
    } else {
        frame_x * frame_aspect
    }
}

/// `BKE_screen_view3d_zoom_to_fac`.
pub(super) fn view3d_zoom_to_fac(camzoom: f32) -> f32 {
    (std::f32::consts::SQRT_2 + camzoom / 50.0).powf(2.0) / 4.0
}

/// `BKE_screen_view3d_zoom_from_fac`.
pub(super) fn view3d_zoom_from_fac(zoomfac: f32) -> f32 {
    ((4.0 * zoomfac).sqrt() - std::f32::consts::SQRT_2) * 50.0
}

/// `version_503_camera_view_fit`: the camera frame now fits the viewport by the render's aspect
/// ratio, so camera views keep their framing.
pub(super) fn camera_view_fit(rv3d: &mut dna::RegionView3D, sensor_fit: i32, winx: i16, winy: i16, render_aspect: f32) {
    if rv3d.persp != RV3D_CAMOB && rv3d.camzoom == 0.0 && rv3d.camdx == 0.0 && rv3d.camdy == 0.0 {
        return;
    }
    let (wx, wy) = (f32::from(winx), f32::from(winy));
    let viewfac_old = camera_view_viewfac(sensor_fit, wx, wy, wy / wx);
    let viewfac_new = camera_view_viewfac(sensor_fit, wx, wy, render_aspect);
    let zoomfac_old = view3d_zoom_to_fac(rv3d.camzoom);
    rv3d.camzoom =
        view3d_zoom_from_fac(zoomfac_old * viewfac_old / viewfac_new).clamp(RV3D_CAMZOOM_MIN, RV3D_CAMZOOM_MAX);
    let zoomfac_new = view3d_zoom_to_fac(rv3d.camzoom);
    rv3d.camdx = (rv3d.camdx * zoomfac_old / zoomfac_new).clamp(-1.0, 1.0);
    rv3d.camdy = (rv3d.camdy * zoomfac_old / zoomfac_new).clamp(-1.0, 1.0);
}

/// `do_versioning_camera_view_zoom` (5.3.19): every 3D view's camera framing, by the scene of
/// the window showing the screen (else the first scene) and the camera's sensor fit.
pub(super) fn camera_view_zoom(main: &mut Main<'_>) {
    let scenes = main.ids(*b"SC");
    let mut windows = Vec::new();
    for wm in main.ids(*b"WM") {
        let Some(w) = main.get::<dna::wmWindowManager>(wm, 0) else { continue };
        for win in main.list(wm, w.windows.first_) {
            if let Some(win) = main.get::<dna::wmWindow>(win, 0) {
                windows.push((win.winid, main.resolve(wm, win.scene)));
            }
        }
    }
    for sr in main.ids(*b"SN") {
        let Some(screen) = main.get::<dna::bScreen>(sr, 0) else { continue };
        let mut scene_block = scenes.first().copied();
        for &(winid, scene) in &windows {
            if winid == i32::from(screen.winid) {
                scene_block = scene;
            }
        }
        let Some(sc) = scene_block else { continue };
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        let render_aspect = (scene.r.ysch as f32 * scene.r.yasp) / (scene.r.xsch as f32 * scene.r.xasp);
        for area in main.list(sr, screen.areabase.first_) {
            let Some(a) = main.get::<dna::ScrArea>(area, 0) else { continue };
            for (n, space) in main.list(sr, a.spacedata.first_).into_iter().enumerate() {
                let Some(v3d) = main.get::<dna::View3D>(space, 0) else { continue };
                let camera =
                    if v3d.camera.is_null() { main.resolve(sc, scene.camera) } else { main.resolve(sr, v3d.camera) };
                let sensor_fit = camera
                    .and_then(|ob| main.get::<dna::Object>(ob, 0).map(|o| (ob, o)))
                    .filter(|(_, o)| o.r#type == OB_CAMERA)
                    .and_then(|(ob, o)| main.resolve(ob, o.data))
                    .and_then(|ca| main.get::<dna::Camera>(ca, 0))
                    .map_or(CAMERA_SENSOR_FIT_AUTO, |c| i32::from(c.sensor_fit));
                let regions = if n == 0 { a.regionbase.first_ } else { v3d.regionbase.first_ };
                for region in main.list(sr, regions) {
                    let Some(r) = main.get::<dna::ARegion>(region, 0) else { continue };
                    if r.regiontype != RGN_TYPE_WINDOW || r.winx <= 1 || r.winy <= 1 {
                        continue;
                    }
                    let Some(rv3d_block) = main.resolve(sr, r.regiondata) else { continue };
                    let mut localvd = Ptr::NULL;
                    main.modify::<dna::RegionView3D>(rv3d_block, 0, |rv3d| {
                        camera_view_fit(rv3d, sensor_fit, r.winx, r.winy, render_aspect);
                        localvd = rv3d.localvd;
                    });
                    if let Some(local) = main.resolve(sr, localvd) {
                        main.modify::<dna::RegionView3D>(local, 0, |rv3d| {
                            camera_view_fit(rv3d, sensor_fit, r.winx, r.winy, render_aspect);
                        });
                    }
                }
            }
        }
    }
}

/// 5.3.23 for one collection (at block `collection`, in `owner`'s scope): children numbered in
/// order; objects numbered after them and, per parent, among their siblings when `skip_alpha`,
/// else -1.
pub(super) fn version_collection_sort_index(main: &mut Main<'_>, owner: usize, collection: usize, skip_alpha: bool) {
    let Some(c) = main.get::<dna::Collection>(collection, 0) else { return };
    let mut index = 0;
    for child in main.list(owner, c.children.first_) {
        main.modify::<dna::CollectionChild>(child, 0, |ch| ch.sort_index = index);
        index += 1;
    }
    let mut per_parent: Vec<(usize, i32)> = Vec::new();
    for cob_block in main.list(owner, c.gobject.first_) {
        let Some(cob) = main.get::<dna::CollectionObject>(cob_block, 0) else { continue };
        let sort_index = if skip_alpha {
            index += 1;
            index - 1
        } else {
            -1
        };
        // The object's parent, when both are there (after linking, a missing one is null).
        let parent = main
            .resolve(owner, cob.ob)
            .and_then(|ob| main.get::<dna::Object>(ob, 0).and_then(|o| main.resolve(ob, o.parent)));
        let parented_sort_index = match parent {
            Some(p) if skip_alpha => match per_parent.iter_mut().find(|(k, _)| *k == p) {
                Some((_, n)) => {
                    *n += 1;
                    *n - 1
                }
                None => {
                    per_parent.push((p, 1));
                    0
                }
            },
            _ => -1,
        };
        main.modify::<dna::CollectionObject>(cob_block, 0, |o| {
            o.sort_index = sort_index;
            o.parented_sort_index = parented_sort_index;
        });
    }
}

/// `bke::allow_procedural_attribute_access`.
pub(super) fn allow_procedural_attribute_access(name: &str) -> bool {
    const HIDDEN: [&str; 6] = [".corner", ".edge", ".select", ".sculpt", ".hide", ".uv"];
    !HIDDEN.iter().any(|p| name.starts_with(p)) && name != ".reference_index" && !name.starts_with(".pn.")
}

/// 5.3.13's `validate_active_index_fn`: `index` when it names an attribute procedures may use,
/// else -1.
pub(super) fn valid_active_index(main: &Main<'_>, owner: usize, storage: &dna::AttributeStorage, index: i32) -> i32 {
    let (_, names) = attribute_names(main, owner, storage);
    let ok =
        usize::try_from(index).ok().and_then(|i| names.get(i)).is_some_and(|n| allow_procedural_attribute_access(n));
    if ok { index } else { -1 }
}

/// `BKE_colorband_add`/`BKE_colorband_init`: black to white (transparent black first unless
/// `rangetype`), the unused stops grey at the middle.
pub(super) fn colorband_init(rangetype: bool) -> dna::ColorBand {
    let mut band: dna::ColorBand = bytemuck::Zeroable::zeroed();
    for (i, d) in band.data.iter_mut().enumerate() {
        (d.r, d.g, d.b, d.a, d.pos) = match i {
            0 => (0.0, 0.0, 0.0, if rangetype { 1.0 } else { 0.0 }, 0.0),
            1 => (1.0, 1.0, 1.0, 1.0, 1.0),
            _ => (0.5, 0.5, 0.5, 1.0, 0.5),
        };
    }
    band.tot = 2;
    band
}

/// 5.3.7: the view layers' EEVEE denoising passes.
pub(super) fn view_layers_denoising(main: &mut Main<'_>) {
    for sc in main.ids(*b"SC") {
        let Some(scene) = main.get::<dna::Scene>(sc, 0) else { continue };
        for vl in main.list(sc, scene.view_layers.first_) {
            main.modify::<dna::ViewLayer>(vl, 0, |v| {
                v.eevee.denoising_pass_flags = EEVEE_DENOISING_PASS_USE_ALBEDO_ROUGHNESS_WEIGHTING;
            });
        }
    }
}

/// `version_compositing_node_group_to_effect`: a node group as the scene's compositing effect.
pub(super) fn compositing_group_to_effect(main: &mut Main<'_>, sc: usize, nt: usize) {
    // `SceneCompositorEffectFlags`: for render and preview, active, showing the group selector.
    const FLAGS: u8 = 1 | 2 | 4 | 8;
    const ACTIVE: u8 = 4;
    let at = ListAt { block: sc, offset: offset_of!(dna::Scene, compositor_effects) };
    let mut names = Vec::new();
    for b in main.list_at(at) {
        main.modify::<dna::SceneCompositorEffect>(b, 0, |x| {
            names.push(dna::str_of(&x.name).into_owned());
            x.flags &= !ACTIVE;
        });
    }
    let mut effect = dna::SceneCompositorEffect::zeroed();
    dna::set_str(&mut effect.name, &unique_name_with('.', "Scene Effect", |n| names.iter().any(|t| t == n)));
    effect.node_group = main.address(nt);
    effect.flags = FLAGS as _;
    effect.ui_panel_data_expansion = e::UI_PANEL_DATA_EXPAND_ROOT as _;
    let b = main.add_struct(sc, &effect);
    main.addtail(at, b);
    super::v502::add_compositor_trait(main, nt, e::COMPOSIT_NODE_ASSET_SCENE_EFFECT);
}

/// `version_layer_selection_modifier_inputs` (5.3.30): inputs that pick a layer say so.
fn layer_selection_inputs(main: &mut Main<'_>) {
    for ob in main.ids(*b"OB") {
        for md in modifiers(main, ob) {
            let Some(nmd) = main.get::<dna::NodesModifierData>(md, 0) else { continue };
            let group = main.resolve(ob, nmd.node_group).filter(|&g| main.get::<dna::bNodeTree>(g, 0).is_some());
            let (Some(nt), Some(system)) = (group, main.resolve(ob, nmd.modifier.system_properties)) else { continue };
            let Some(inputs) = idprop::find_type(main, system, "inputs", e::IDP_GROUP) else { continue };
            for (_, s) in interface_sockets(main, Tree { owner: nt, block: nt }) {
                let selects = e::NODE_INTERFACE_SOCKET_LAYER_SELECTION;
                let is_bool = main.string(nt, s.socket_type).as_deref() == Some("NodeSocketBool");
                if s.flag & e::NODE_INTERFACE_SOCKET_INPUT == 0 || s.flag & selects == 0 || !is_bool {
                    continue;
                }
                let Some(identifier) = main.string(nt, s.identifier) else { continue };
                let Some(item) = idprop::find_type(main, inputs, &identifier, e::IDP_GROUP) else { continue };
                // From a value (1) to a layer (3).
                if let Some(ty) = idprop::find_type(main, item, "type", e::IDP_INT)
                    && idprop::int(main, ty) == Some(1)
                {
                    idprop::set_int(main, item, "type", 3);
                }
            }
        }
    }
}
