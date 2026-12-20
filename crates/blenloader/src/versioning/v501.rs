// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_501.cc (v5.3.1).

use super::attributes::mesh_convert_customdata_to_storage;
use super::common::*;
use super::enums as e;
use super::nodes::{InOut, Tree, add_embedded_shader_tree, trees_of};
use super::strips::each_strip;
use crate::bmain::Main;
use InOut::{In, Out};
use bytemuck::Zeroable;
use dna::{Ptr, bNode, bNodeSocket};

/// `convert_brush_flags_to_type`: the stroke method, once one of these flags, as a value.
pub(super) fn brush_flags_to_stroke_method(b: &mut dna::Brush) {
    // In the original's order of testing, with `eBrushStrokeType`'s values (none set: dots, 0).
    let methods = [(1 << 0, 1), (1 << 8, 2), (1 << 10, 3), (1 << 23, 4), (1 << 29, 5), (1 << 31, 6)];
    b.stroke_method = 0;
    for (flag, method) in methods {
        if b.flag & flag != 0 {
            b.flag &= !flag;
            b.stroke_method = method;
            return;
        }
    }
}

/// `do_versions_after_linking_501`.
pub(super) fn do_versions_after_linking_501(main: &mut Main<'_>) {
    if !main.version_file_atleast(501, 0) {
        // A viewer a node editor has active that its tree no longer names.
        for sr in main.ids(*b"SN") {
            for space in spaces::<dna::SpaceNode>(main, sr) {
                let Some(s) = main.get::<dna::SpaceNode>(space, 0) else { continue };
                let path = main.list(sr, s.treepath.first_).last().and_then(|&b| main.get::<dna::bNodeTreePath>(b, 0));
                if let (Some(path), Some(tree)) = (path, main.resolve(sr, s.nodetree)) {
                    main.modify::<dna::bNodeTree>(tree, 0, |t| t.active_viewer_key = path.parent_key);
                }
            }
        }
        // `version_clear_unused_strip_flags`: overlap, frame locked, effect not loaded, delete,
        // ignore channel lock, show offsets.
        const UNUSED: u32 = 1 << 3 | 1 << 8 | 1 << 9 | 1 << 10 | 1 << 16 | 1 << 20;
        each_strip(main, |main, _, s, _| {
            main.modify::<dna::Strip>(s, 0, |s| s.flag &= !UNUSED);
        });
    }
    if !main.version_file_atleast(501, 24) {
        // Whether a grease pencil material shows strokes and fills becomes a choice of the stroke, of
        // the brush, and a transparent colour.
        super::grease_pencil::stroke_fill_toggles_to_attributes(main, None);
        const GP_MATERIAL_STROKE_SHOW: i16 = 1 << 8;
        const GP_MATERIAL_FILL_SHOW: i16 = 1 << 9;
        const GP_BRUSH_USE_STROKE: i32 = 1 << 12;
        const GP_BRUSH_USE_FILL: i32 = 1 << 13;
        for br in brushes_with_gpencil_settings(main) {
            let Some(brush) = main.get::<dna::Brush>(br, 0) else { continue };
            let Some(gs) = main.resolve(br, brush.gpencil_settings) else { continue };
            let Some(settings) = main.get::<dna::BrushGpencilSettings>(gs, 0) else { continue };
            let style = main.resolve(br, settings.material).and_then(|ma| {
                let material = main.get::<dna::Material>(ma, 0)?;
                main.get::<dna::MaterialGPencilStyle>(main.resolve(ma, material.gp_style)?, 0)
            });
            // Without a material: strokes only.
            let shown = style.map_or(GP_MATERIAL_STROKE_SHOW, |s| s.flag);
            main.modify::<dna::BrushGpencilSettings>(gs, 0, |g| {
                for (show, use_it) in
                    [(GP_MATERIAL_STROKE_SHOW, GP_BRUSH_USE_STROKE), (GP_MATERIAL_FILL_SHOW, GP_BRUSH_USE_FILL)]
                {
                    if shown & show != 0 {
                        g.flag2 |= use_it;
                    } else {
                        g.flag2 &= !use_it;
                    }
                }
            });
        }
        each_gp_style(main, |g| {
            if g.flag & GP_MATERIAL_STROKE_SHOW == 0 {
                g.stroke_rgba[3] = 0.0;
            }
            if g.flag & GP_MATERIAL_FILL_SHOW == 0 {
                g.fill_rgba[3] = 0.0;
            }
        });
    }
}

/// `blo_do_versions_501`.
pub(super) fn do_versions_501(main: &mut Main<'_>) {
    if !main.version_file_atleast(501, 1) {
        mix_node_alpha(main);
    }
    if !main.version_file_atleast(501, 5) {
        for nt in main.ids(*b"NT") {
            let tree = Tree { owner: nt, block: nt };
            if tree.kind(main) != e::NTREE_GEOMETRY {
                continue;
            }
            for node in tree.nodes_of(main, e::GEO_NODE_REALIZE_INSTANCES) {
                main.modify::<bNode>(node, 0, |n| n.custom1 |= e::GEO_NODE_REALIZE_TO_POINT_DOMAIN as i16);
            }
        }
    }
    if !main.version_file_atleast(501, 7) {
        version_mesh_uv_map_strings(main);
    }
    if !main.version_file_atleast(501, 8) {
        // Flags that were unused before: cleared to be safe.
        for ob in main.ids(*b"OB") {
            let Some(object) = main.get::<dna::Object>(ob, 0) else { continue };
            let Some(pose) = main.resolve(ob, object.pose).and_then(|b| main.get::<dna::bPose>(b, 0)) else {
                continue;
            };
            for pchan in main.list(ob, pose.chanbase.first_) {
                main.modify::<dna::bPoseChannel>(pchan, 0, |p| p.flag &= !(POSE_SELECTED_ROOT | POSE_SELECTED_TIP));
            }
        }
    }
    if !main.version_file_atleast(501, 9) {
        each_scene(main, |s| s.r.ffcodecdata.custom_constant_rate_factor = 23);
    }
    if !main.version_file_atleast(501, 9) {
        node_tool_idnames(main);
    }
    if !main.version_file_atleast(501, 10) {
        for wm in main.ids(*b"WM") {
            main.modify::<dna::wmWindowManager>(wm, 0, |w| w.xr.session_settings.view_scale = 1.0);
        }
    }
    if !main.version_file_atleast(501, 12) {
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            tree.rename_sockets(main, e::CMP_NODE_CRYPTOMATTE_LEGACY, &[In], &[("image", "Image")]);
        }
    }
    if !main.version_file_atleast(501, 13) {
        render_pass_names(main);
    }
    if !main.version_file_atleast(501, 14) {
        each_space::<dna::SpaceImage>(main, |s| s.uv_edge_opacity = s.uv_opacity);
    }
    if !main.version_file_atleast(501, 16) {
        each_tool_settings(main, |ts| {
            ts.anim_mirror_object = dna::Ptr::NULL;
            ts.anim_relative_object = dna::Ptr::NULL;
            if let Some(c) = ts.anim_mirror_bone.first_mut() {
                *c = 0;
            }
        });
    }
    // Runs for every version: what newer versions write there for older ones to read.
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            if !matches!(tree.node_type(main, node), e::CMP_NODE_IMAGE | e::CMP_NODE_R_LAYERS) {
                continue;
            }
            for s in tree.sockets(main, node, Out) {
                let storage = main.get::<bNodeSocket>(s, 0).and_then(|s| main.resolve(tree.owner, s.storage));
                if let Some(b) = storage {
                    main.remove(b);
                }
                main.modify::<bNodeSocket>(s, 0, |s| s.storage = Ptr::NULL);
            }
        }
    }
    if !main.version_file_atleast(501, 15) {
        light_use_nodes(main);
    }
    if !main.version_file_atleast(501, 17) {
        each_node(main, Some(NTREE_COMPOSIT), |main, _, node| {
            main.modify::<dna::bNode>(node, 0, |n| {
                if i32::from(n.type_legacy) == e::CMP_NODE_MOVIEDISTORTION {
                    n.storage = Ptr::NULL;
                }
            });
        });
    }
    if !main.version_file_atleast(501, 18) {
        string_to_curves_inputs(main);
    }
    if !main.version_file_atleast(501, 19) {
        for me in main.ids(*b"ME") {
            mesh_convert_customdata_to_storage(main, me);
        }
    }
    if !main.version_file_atleast(501, 20) {
        // Snap to frame range was bit 8, now bit 9 (bit 8 is snap to increment).
        const SEQ_SNAP_TO_FRAME_RANGE_OLD: i16 = 1 << 8;
        each_sequencer_tool_settings(main, |t| {
            if t.snap_mode & SEQ_SNAP_TO_FRAME_RANGE_OLD != 0 {
                t.snap_mode &= !SEQ_SNAP_TO_FRAME_RANGE_OLD;
                t.snap_mode |= SEQ_SNAP_TO_FRAME_RANGE;
            }
        });
    }
    if !main.version_file_atleast(501, 21) {
        // `do_version_render_layers_node_albedo_normal_swap`.
        for tree in trees_of(main, e::NTREE_COMPOSIT) {
            for node in tree.nodes_of(main, e::CMP_NODE_R_LAYERS) {
                let mut outputs = tree.sockets(main, node, Out);
                let find = |id: &str| tree.output(main, node, id).and_then(|s| outputs.iter().position(|&o| o == s));
                if let (Some(a), Some(b)) = (find("Denoising Albedo"), find("Denoising Normal")) {
                    outputs.swap(a, b);
                    main.set_list(Tree::sockets_at(node, Out), &outputs);
                }
            }
        }
    }
    if !main.version_file_atleast(501, 22) {
        free_forward_compatible_storage(main);
    }
    if !main.version_file_atleast(501, 23) {
        each_brush(main, brush_flags_to_stroke_method);
    }
    if !main.version_file_atleast(501, 24) {
        // The "Viewer Region" option left the interface.
        for (_, tree) in node_trees(main) {
            main.modify::<dna::bNodeTree>(tree, 0, |t| {
                if t.r#type == NTREE_COMPOSIT {
                    t.flag &= !NTREE_VIEWER_BORDER;
                }
            });
        }
    }
    if !main.version_file_atleast(501, 25) {
        each_scene(main, |s| {
            s.eevee.direct_light_intensity = 1.0;
            s.eevee.indirect_light_intensity = 1.0;
        });
    }
    if !main.version_file_atleast(501, 27) {
        // Vertex | edge | face | edge midpoint | edge perpendicular, as the old default.
        const SNAP_GEOM_OLD: i16 = 63;
        each_tool_settings(main, |ts| {
            if ts.snap_mode_tools == SNAP_GEOM_OLD {
                ts.snap_mode_tools = SCE_SNAP_TO_GEOM;
            }
        });
    }
}

/// `version_mesh_uv_map_strings` (5.1.7): a mesh's active and default UV maps named by
/// attribute, taken from the active and render `CD_PROP_FLOAT2` layers of its corners
/// (`CustomData_get_active_layer_name`, `CustomData_get_render_layer_name`).
pub(super) fn version_mesh_uv_map_strings(main: &mut Main<'_>) {
    const CD_PROP_FLOAT2: i32 = 49;
    for me in main.ids(*b"ME") {
        let Some(mut mesh) = main.get::<dna::Mesh>(me, 0) else { continue };
        let cd = mesh.corner_data;
        let layers: Vec<dna::CustomDataLayer> = main
            .resolve(me, cd.layers)
            .map(|b| main.get_all(b))
            .unwrap_or_default()
            .into_iter()
            .take(usize::try_from(cd.totlayer).unwrap_or(0))
            .collect();
        // `typemap[type]`: the first layer of the type (layers are kept sorted by type).
        let Some(first) = layers.iter().position(|l| l.r#type == CD_PROP_FLOAT2) else { continue };
        let name_at = |offset: i32| {
            usize::try_from(offset).ok().and_then(|o| layers.get(first + o)).map(|l| dna::str_of(&l.name).into_owned())
        };
        let (active, render) = layers.get(first).map_or((None, None), |l| (name_at(l.active), name_at(l.active_rnd)));
        let mut changed = false;
        if mesh.active_uv_map_attribute.is_null()
            && let Some(n) = active
        {
            let mut bytes = n.into_bytes();
            bytes.push(0);
            mesh.active_uv_map_attribute = main.add_raw(me, bytes);
            changed = true;
        }
        if mesh.default_uv_map_attribute.is_null()
            && let Some(n) = render
        {
            let mut bytes = n.into_bytes();
            bytes.push(0);
            mesh.default_uv_map_attribute = main.add_raw(me, bytes);
            changed = true;
        }
        if changed {
            main.modify::<dna::Mesh>(me, 0, |m| *m = mesh);
        }
    }
}

/// `do_version_mix_node_mix_mode_compositor` and `_geometry` (5.1.1): the Mix node's "Mix" mode
/// mixes alpha too, where it kept the first colour's: nodes after it put that alpha back.
fn mix_node_alpha(main: &mut Main<'_>) {
    for (kind, geometry) in [(e::NTREE_COMPOSIT, false), (e::NTREE_GEOMETRY, true)] {
        for tree in trees_of(main, kind) {
            for node in tree.nodes_of(main, e::SH_NODE_MIX) {
                if !tree.ensure_storage(main, node) {
                    continue;
                }
                let mix = tree.storage::<dna::NodeShaderMix>(main, node);
                let blends = |s: dna::NodeShaderMix| {
                    i32::from(s.data_type) == e::SOCK_RGBA && i32::from(s.blend_type) == e::MA_RAMP_BLEND
                };
                if !mix.is_some_and(blends) {
                    continue;
                }
                let (Some(n), Some(first), Some(result)) =
                    (tree.node(main, node), tree.input(main, node, "A_Color"), tree.output(main, node, "Result_Color"))
                else {
                    continue;
                };
                let source = tree.link_into(main, first).and_then(|l| tree.link_from(main, l));
                let colour = tree.rgba(main, first);
                let at = [n.location[0] - 10.0, n.location[1]];
                let new = |main: &mut Main<'_>, idname: &str| {
                    let m = tree.add_empty(main, idname);
                    tree.place(main, m, n.parent, at);
                    if !geometry && n.flag & e::NODE_MUTED != 0 {
                        main.modify::<bNode>(m, 0, |m| m.flag |= e::NODE_MUTED);
                    }
                    m
                };
                if geometry {
                    let rgb = |main: &mut Main<'_>, m: usize| {
                        let mut s = dna::NodeCombSepColor::zeroed();
                        s.mode = e::NODE_COMBSEP_COLOR_RGB as i8;
                        tree.set_storage(main, m, &s);
                    };
                    let separate_alpha = new(main, "FunctionNodeSeparateColor");
                    rgb(main, separate_alpha);
                    let alpha_in = tree.add_socket(main, separate_alpha, In, "NodeSocketColor", "Color");
                    let alpha_out = tree.add_socket(main, separate_alpha, Out, "NodeSocketFloat", "Alpha");
                    tree.set_rgba(main, alpha_in, colour);
                    if let Some(from) = source {
                        tree.add_link(main, from, (separate_alpha, alpha_in));
                    }
                    let separate = new(main, "FunctionNodeSeparateColor");
                    rgb(main, separate);
                    let color_in = tree.add_socket(main, separate, In, "NodeSocketColor", "Color");
                    let channels = ["Red", "Green", "Blue"];
                    let outs = channels.map(|c| tree.add_socket(main, separate, Out, "NodeSocketFloat", c));
                    tree.add_link(main, (node, result), (separate, color_in));
                    let combine = new(main, "FunctionNodeCombineColor");
                    rgb(main, combine);
                    let ins = channels.map(|c| tree.add_socket(main, combine, In, "NodeSocketFloat", c));
                    let combine_alpha = tree.add_socket(main, combine, In, "NodeSocketFloat", "Alpha");
                    let combined = tree.add_socket(main, combine, Out, "NodeSocketColor", "Color");
                    for (o, i) in outs.into_iter().zip(ins) {
                        tree.add_link(main, (separate, o), (combine, i));
                    }
                    tree.add_link(main, (separate_alpha, alpha_out), (combine, combine_alpha));
                    tree.relink_outputs(main, result, (combine, combined), Some(separate));
                } else {
                    let separate = new(main, "CompositorNodeSeparateColor");
                    tree.set_storage(main, separate, &dna::NodeCMPCombSepColor::zeroed());
                    let image = tree.add_socket(main, separate, In, "NodeSocketColor", "Image");
                    let alpha = tree.add_socket(main, separate, Out, "NodeSocketFloat", "Alpha");
                    tree.set_rgba(main, image, colour);
                    if let Some(from) = source {
                        tree.add_link(main, from, (separate, image));
                    }
                    let set_alpha = new(main, "CompositorNodeSetAlpha");
                    tree.set_storage(main, set_alpha, &dna::NodeCMPCombSepColor::zeroed());
                    let set_image = tree.add_socket(main, set_alpha, In, "NodeSocketColor", "Image");
                    let set_value = tree.add_socket(main, set_alpha, In, "NodeSocketFloat", "Alpha");
                    tree.add_menu(main, set_alpha, "Type", e::CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA);
                    let out = tree.add_socket(main, set_alpha, Out, "NodeSocketColor", "Image");
                    tree.add_link(main, (node, result), (set_alpha, set_image));
                    tree.add_link(main, (separate, alpha), (set_alpha, set_value));
                    tree.relink_outputs(main, result, (set_alpha, out), Some(set_alpha));
                }
            }
        }
    }
}

/// `init_node_tool_operator_idnames` (5.1.9): node groups used as tools get an operator name.
fn node_tool_idnames(main: &mut Main<'_>) {
    for nt in main.ids(*b"NT") {
        let Some(tree) = main.get::<dna::bNodeTree>(nt, 0).filter(|t| t.r#type == e::NTREE_GEOMETRY) else { continue };
        let Some(traits) = main.resolve(nt, tree.geometry_node_asset_traits) else { continue };
        let Some(t) = main.get::<dna::GeometryNodeAssetTraits>(traits, 0) else { continue };
        if main.resolve(nt, t.node_tool_idname).is_some() {
            continue;
        }
        let mut name = String::from("geometry.");
        for c in dna::str_of(&tree.id.name).bytes().skip(2).map(|c| c.to_ascii_lowercase()) {
            if c.is_ascii_alphanumeric() || c == b'_' {
                name.push(char::from(c));
            } else if !name.ends_with('_') {
                name.push('_');
            }
        }
        let ptr = main.add_str(nt, &name);
        main.modify::<dna::GeometryNodeAssetTraits>(traits, 0, |t| t.node_tool_idname = ptr);
        set_asset_string(main, nt, "node_tool_idname", &name);
    }
}

/// 5.1.13: outputs of Render Layers nodes have the full names of their passes.
fn render_pass_names(main: &mut Main<'_>) {
    fn new_name(name: &str) -> &str {
        match name {
            "DiffDir" => "Diffuse Direct",
            "DiffInd" => "Diffuse Indirect",
            "DiffCol" => "Diffuse Color",
            "GlossDir" => "Glossy Direct",
            "GlossInd" => "Glossy Indirect",
            "GlossCol" => "Glossy Color",
            "TransDir" => "Transmission Direct",
            "TransInd" => "Transmission Indirect",
            "TransCol" => "Transmission Color",
            "VolumeDir" => "Volume Direct",
            "VolumeInd" => "Volume Indirect",
            "VolumeCol" => "Volume Color",
            "AO" => "Ambient Occlusion",
            "Env" => "Environment",
            "IndexMA" => "Material Index",
            "IndexOB" => "Object Index",
            "GreasePencil" => "Grease Pencil",
            "Emit" => "Emission",
            "Z" => "Depth",
            "Speed" => "Vector",
            name => name,
        }
    }
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_R_LAYERS) {
            for s in tree.sockets(main, node, Out) {
                main.modify::<bNodeSocket>(s, 0, |s| {
                    let (name, identifier) =
                        (dna::str_of(&s.name).into_owned(), dna::str_of(&s.identifier).into_owned());
                    dna::set_str(&mut s.name, new_name(&name));
                    dna::set_str(&mut s.identifier, new_name(&identifier));
                });
            }
        }
    }
}

/// `do_version_light_remove_use_nodes` (5.1.15): a light whose nodes were off gets an emission of
/// its own colour and strength.
fn light_use_nodes(main: &mut Main<'_>) {
    for la in main.ids(*b"LA") {
        let Some(light) = main.get::<dna::Light>(la, 0).filter(|l| l.use_nodes == 0) else { continue };
        let tree = match main.resolve(la, light.nodetree) {
            Some(block) => Tree { owner: la, block },
            None => {
                let t = add_embedded_shader_tree(main, la, "Light Node Tree Versioning");
                let ptr = main.address(t.block);
                main.modify::<dna::Light>(la, 0, |l| l.nodetree = ptr);
                t
            }
        };
        let mut old = None;
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            if dna::str_of(&n.idname) == "ShaderNodeOutputLight" && n.flag & e::NODE_DO_OUTPUT != 0 {
                main.modify::<bNode>(node, 0, |n| n.flag &= !e::NODE_DO_OUTPUT);
                old = Some(n);
            }
        }
        let output = tree.add_empty(main, "ShaderNodeOutputLight");
        let surface = tree.add_socket(main, output, In, "NodeSocketShader", "Surface");
        main.modify::<bNode>(output, 0, |n| n.flag |= e::NODE_DO_OUTPUT);
        let emission = tree.add_empty(main, "ShaderNodeEmission");
        let color = tree.add_socket(main, emission, In, "NodeSocketColor", "Color");
        let strength = tree.add_socket(main, emission, In, "NodeSocketFloat", "Strength");
        let shader = tree.add_socket(main, emission, Out, "NodeSocketShader", "Emission");
        tree.add_link(main, (emission, shader), (output, surface));
        tree.set_rgba(main, color, [1.0; 4]);
        tree.set_float(main, strength, 1.0);
        let at = old.map_or([-200.0, 100.0], |o| [o.location[0] + 1.5 * o.width, o.location[1]]);
        let width = tree.node(main, emission).map_or(0.0, |n| n.width);
        tree.place(main, emission, Ptr::NULL, at);
        tree.place(main, output, Ptr::NULL, [at[0] + 2.0 * width, at[1]]);
    }
}

/// `version_string_to_curves_node_inputs` (5.1.18).
fn string_to_curves_inputs(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes_of(main, e::GEO_NODE_STRING_TO_CURVES) {
            let (Some(n), Some(s)) =
                (tree.node(main, node), tree.storage::<dna::NodeGeometryStringToCurves>(main, node))
            else {
                continue;
            };
            if tree.input(main, node, "Font").is_none() {
                let font = tree.add_socket(main, node, In, "NodeSocketFont", "Font");
                tree.with_value::<dna::bNodeSocketValueFont>(main, font, |v| v.value = n.id);
                main.modify::<bNode>(node, 0, |n| n.id = Ptr::NULL);
            }
            tree.option_to_menu(main, node, "Overflow", i32::from(s.overflow));
            tree.option_to_menu(main, node, "Align X", i32::from(s.align_x));
            tree.option_to_menu(main, node, "Align Y", i32::from(s.align_y));
            tree.option_to_menu(main, node, "Pivot Point", i32::from(s.pivot_mode));
        }
    }
}

/// `free_compositor_forward_compatibility_storage` (5.1.22): storage these nodes no longer have,
/// written by 4.5 for older versions.
fn free_forward_compatible_storage(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            if matches!(
                tree.node_type(main, node),
                e::CMP_NODE_BOKEHIMAGE
                    | e::CMP_NODE_MASK
                    | e::CMP_NODE_ANTIALIASING
                    | e::CMP_NODE_VECBLUR
                    | e::CMP_NODE_CHROMA_MATTE
                    | e::CMP_NODE_COLOR_MATTE
                    | e::CMP_NODE_DIFF_MATTE
                    | e::CMP_NODE_LUMA_MATTE
                    | e::CMP_NODE_COLORCORRECTION
                    | e::CMP_NODE_MASK_BOX
                    | e::CMP_NODE_MASK_ELLIPSE
                    | e::CMP_NODE_SUNBEAMS_DEPRECATED
                    | e::CMP_NODE_DBLUR
                    | e::CMP_NODE_BILATERALBLUR
                    | e::CMP_NODE_CROP
                    | e::CMP_NODE_COLORBALANCE
            ) {
                tree.free_storage(main, node);
            }
        }
    }
}
