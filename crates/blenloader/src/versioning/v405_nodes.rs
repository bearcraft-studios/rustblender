// SPDX-FileCopyrightText: 2025 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/blenloader/intern/versioning_405.cc (v5.3.1): the steps that change
// node trees, and `adjust_fcurve_key_frame_values` of blenloader/versioning_common.hh.

//! 4.5's changes to node trees: options of compositor nodes that became inputs, options replaced
//! by nodes.

use super::anim::{animdata, escape, fcurves, set_string, tree_id};
use super::enums as e;
use super::nodes::{End, InOut, Tree, interface_items, trees_of};
use crate::bmain::Main;
use InOut::{In, Out};
use Value::{Bool, Float, Int, Rgb, Xy};
use bytemuck::Zeroable;
use dna::{Ptr, bNode, bNodeSocket, bNodeSocketValueVector};

/// The value of a new input.
#[derive(Clone, Copy)]
enum Value {
    Bool(bool),
    Int(i32),
    Float(f32),
    Xy([f32; 2]),
    Rgb([f32; 3]),
}

/// Adds inputs (socket type, identifier, name, value) to a node, those it has not yet.
fn add_inputs(main: &mut Main<'_>, tree: Tree, node: usize, inputs: &[(&str, &str, &str, Value)]) {
    for &(idname, identifier, name, value) in inputs {
        if tree.input(main, node, identifier).is_some() {
            continue;
        }
        let s = tree.add_static_named_socket(main, node, In, idname, identifier, name);
        match value {
            Bool(v) => tree.set_bool(main, s, v),
            Int(v) => tree.set_int(main, s, v),
            Float(v) => tree.set_float(main, s, v),
            Xy(v) => tree.set_vector(main, s, v),
            Rgb([r, g, b]) => tree.set_rgba(main, s, [r, g, b, 1.0]),
        }
    }
}

/// An animated option that became an input: the end of its old path, the new path on the node, the
/// component it is of the input's value, and how its values change (with whether they are
/// booleans).
type Animated = (&'static str, &'static str, Option<i32>, Option<(fn(f32) -> f32, bool)>);

/// `adjust_fcurve_key_frame_values`. The original works the automatic handles out again after; as
/// every change here is linear, they change with the rest.
pub(super) fn adjust_keys(
    main: &mut Main<'_>,
    owner: usize,
    fcurve: usize,
    change: &dyn Fn(f32) -> f32,
    boolean: bool,
) {
    let Some(f) = main.get::<dna::FCurve>(fcurve, 0) else { return };
    let n = usize::try_from(f.totvert).unwrap_or(0);
    if let Some(b) = main.resolve(owner, f.bezt) {
        let mut keys = main.get_all::<dna::BezTriple>(b);
        for k in keys.iter_mut().take(n) {
            for v in &mut k.vec {
                v[1] = change(v[1]);
            }
        }
        main.set_array(b, &keys);
    }
    if let Some(b) = main.resolve(owner, f.fpt) {
        let mut points = main.get_all::<dna::FPoint>(b);
        for p in points.iter_mut().take(n) {
            p.vec[1] = change(p.vec[1]);
        }
        main.set_array(b, &points);
    }
    main.modify::<dna::FCurve>(fcurve, 0, |f| {
        f.flag &= !((e::FCURVE_INT_VALUES | e::FCURVE_DISCRETE_VALUES) as i16);
        if boolean {
            f.flag |= (e::FCURVE_INT_VALUES | e::FCURVE_DISCRETE_VALUES) as i16;
        }
    });
}

/// `BKE_fcurves_id_cb`: the F-curves animating a tree, as (the block whose scope they are in, the
/// curve): those of its action, of its drivers and of its NLA strips' actions.
pub(super) fn curves_of(main: &Main<'_>, tree: Tree) -> Vec<(usize, usize)> {
    let id = tree_id(tree);
    let adt = animdata(main, id).and_then(|b| main.get::<dna::AnimData>(b, 0));
    let Some(adt) = adt else { return Vec::new() };
    let mut uses = vec![(adt.action, adt.slot_handle), (adt.tmpact, adt.tmp_slot_handle)];
    let strips = super::anim::all_nla_strips(main, id);
    uses.extend(
        strips.into_iter().filter_map(|s| main.get::<dna::NlaStrip>(s, 0)).map(|s| (s.act, s.action_slot_handle)),
    );
    let mut out = Vec::new();
    for (action, slot) in uses {
        if let Some(a) = main.resolve(tree.owner, action) {
            out.extend(fcurves(main, a, slot).into_iter().map(|f| (a, f)));
        }
    }
    out.extend(main.list(tree.owner, adt.drivers.first_).into_iter().map(|f| (tree.owner, f)));
    out
}

/// The animation of the options of 4.5.`subversion`, moved to the inputs they became.
pub(super) fn options_animation(main: &mut Main<'_>, subversion: i32) {
    if let Some((node_type, renames)) = animated_options(subversion) {
        rename_animation(main, node_type, renames);
    }
}

/// An option that moved, as [`Animated`] for changes worked out from the node.
pub(super) type Moved<'a> = (&'a str, &'a str, Option<&'a dyn Fn(f32) -> f32>);

/// Moves the animation of the options of one node.
pub(super) fn rename_animation_of(main: &mut Main<'_>, tree: Tree, n: &bNode, renames: &[Moved<'_>]) {
    let prefix = format!("nodes[\"{}\"]", escape(&dna::str_of(&n.name)));
    for (owner, curve) in curves_of(main, tree) {
        let Some(block) = super::anim::path_block(main, owner, curve) else { continue };
        let path = dna::str_of(main.data(block)).into_owned();
        let Some(&(_, new, change)) = renames.iter().find(|r| path.ends_with(r.0)) else { continue };
        if !path.starts_with(&prefix) {
            continue;
        }
        set_string(main, block, &format!("{prefix}.{new}"));
        if let Some(change) = change {
            adjust_keys(main, owner, curve, change, false);
        }
    }
}

/// Moves the animation of options of the compositor nodes of a type.
pub(super) fn rename_animation(main: &mut Main<'_>, node_type: i32, renames: &[Animated]) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        let curves = curves_of(main, tree);
        if curves.is_empty() {
            continue;
        }
        for node in tree.nodes_of(main, node_type) {
            let Some(n) = tree.node(main, node) else { continue };
            let prefix = format!("nodes[\"{}\"]", escape(&dna::str_of(&n.name)));
            for &(owner, curve) in &curves {
                let Some(block) = main.get::<dna::FCurve>(curve, 0).and_then(|f| main.resolve(owner, f.rna_path_ptr))
                else {
                    continue;
                };
                let path = dna::str_of(main.data(block)).into_owned();
                if !path.starts_with(&prefix) {
                    continue;
                }
                let Some(&(_, new, index, change)) = renames.iter().find(|r| path.ends_with(r.0)) else { continue };
                set_string(main, block, &format!("{prefix}.{new}"));
                if let Some(i) = index {
                    main.modify::<dna::FCurve>(curve, 0, |f| f.array_index = i);
                }
                if let Some((change, boolean)) = change {
                    adjust_keys(main, owner, curve, &change, boolean);
                }
            }
        }
    }
}

/// `do_version_new_glare_clamp_input` (4.5.12).
pub(super) fn glare_clamp(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_GLARE) {
            let (Some(clamp), Some(maximum)) =
                (tree.input(main, node, "Clamp Highlights"), tree.input(main, node, "Maximum Highlights"))
            else {
                continue;
            };
            if is_linked(main, maximum) || tree.float(main, maximum) != 0.0 {
                tree.set_bool(main, clamp, true);
            }
        }
    }
}

/// `version_node_socket_is_used`.
pub(super) fn is_linked(main: &Main<'_>, sock: usize) -> bool {
    main.get::<bNodeSocket>(sock, 0).is_some_and(|s| i32::from(s.flag) & e::SOCK_IS_LINKED != 0)
}

/// Puts a new node of type `idname` between the ends of a link: `input` and `output` name its
/// sockets, `left` says on which side of the node `beside` it goes. Returns the new node.
pub(super) fn insert_on_link(
    main: &mut Main<'_>,
    tree: Tree,
    link: usize,
    idname: &str,
    (input, output): (&str, &str),
    beside: &bNode,
    left: bool,
) -> Option<usize> {
    let (from, to) = (tree.link_from(main, link)?, tree.link_to(main, link)?);
    let node = tree.add_node(main, idname);
    let x = if left { -beside.width - 20.0 } else { beside.width + 20.0 };
    tree.place(main, node, beside.parent, [beside.location[0] + x, beside.location[1]]);
    let (i, o) = (tree.input(main, node, input)?, tree.output(main, node, output)?);
    tree.add_link(main, from, (node, i));
    tree.add_link(main, (node, o), to);
    tree.remove_link(main, link);
    Some(node)
}

/// The links of a tree, last first, with the nodes and sockets at both ends.
pub(super) fn links_reversed(main: &Main<'_>, tree: Tree) -> Vec<(usize, End, End)> {
    tree.links(main)
        .into_iter()
        .rev()
        .filter_map(|l| Some((l, tree.link_from(main, l)?, tree.link_to(main, l)?)))
        .collect()
}

/// Whether a socket has this identifier.
pub(super) fn named(main: &Main<'_>, sock: usize, identifier: &str) -> bool {
    main.get::<bNodeSocket>(sock, 0).is_some_and(|s| dna::str_of(&s.identifier) == identifier)
}

/// `do_version_composite_viewer_remove_alpha` (4.5.61): the alpha input and option of output nodes
/// become Set Alpha nodes before them.
pub(super) fn viewer_alpha(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            if !matches!(i32::from(n.type_legacy), e::CMP_NODE_COMPOSITE_DEPRECATED | e::CMP_NODE_VIEWER) {
                continue;
            }
            let Some(image) = tree.input(main, node, "Image") else { continue };
            let image_link = tree.link_into(main, image);
            let alpha_link = tree.input(main, node, "Alpha").and_then(|s| tree.link_into(main, s));
            let ignore = i32::from(n.custom2) & e::CMP_NODE_OUTPUT_IGNORE_ALPHA != 0;
            if ignore && image_link.is_none() {
                let [r, g, b, _] = tree.rgba(main, image);
                tree.set_rgba(main, image, [r, g, b, 1.0]);
                continue;
            }
            if !ignore && alpha_link.is_none() {
                continue;
            }
            let set_alpha = tree.add_node(main, "CompositorNodeSetAlpha");
            tree.place(main, set_alpha, n.parent, [n.location[0] - n.width - 20.0, n.location[1]]);
            let (Some(input), Some(alpha), Some(ty), Some(output)) = (
                tree.input(main, set_alpha, "Image"),
                tree.input(main, set_alpha, "Alpha"),
                tree.input(main, set_alpha, "Type"),
                tree.output(main, set_alpha, "Image"),
            ) else {
                continue;
            };
            tree.set_menu(main, ty, e::CMP_NODE_SETALPHA_MODE_REPLACE_ALPHA);
            let image_from = image_link.and_then(|l| tree.link_from(main, l));
            if ignore {
                if let Some(from) = image_from {
                    tree.add_link(main, from, (set_alpha, input));
                }
                tree.add_link(main, (set_alpha, output), (node, image));
            } else {
                if let Some(link) = alpha_link {
                    if let Some(from) = tree.link_from(main, link) {
                        tree.add_link(main, from, (set_alpha, alpha));
                    }
                    tree.add_link(main, (set_alpha, output), (node, image));
                    tree.remove_link(main, link);
                }
                match image_from {
                    Some(from) => {
                        tree.add_link(main, from, (set_alpha, input));
                    }
                    None => {
                        let colour = tree.rgba(main, image);
                        tree.set_rgba(main, input, colour);
                    }
                }
            }
            if let Some(link) = image_link {
                tree.remove_link(main, link);
            }
        }
    }
}

/// `do_version_bright_contrast_remove_premultiplied` (4.5.62): the option becomes Alpha Convert
/// nodes around the node.
pub(super) fn bright_contrast(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for (before, mode) in
            [(true, e::CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY), (false, e::CMP_NODE_ALPHA_CONVERT_PREMULTIPLY)]
        {
            for (link, from, to) in links_reversed(main, tree) {
                let Some(n) = tree.node(main, if before { to.0 } else { from.0 }) else { continue };
                if i32::from(n.type_legacy) != e::CMP_NODE_BRIGHTCONTRAST
                    || n.custom1 == 0
                    || (before && !named(main, to.1, "Image"))
                {
                    continue;
                }
                let convert =
                    insert_on_link(main, tree, link, "CompositorNodePremulKey", ("Image", "Image"), &n, before);
                if let Some(ty) = convert.and_then(|c| tree.input(main, c, "Type")) {
                    tree.set_menu(main, ty, mode);
                }
            }
        }
    }
}

/// `do_version_alpha_over_remove_premultiply` (4.5.63): the premultiplied factor becomes a mix of
/// the foreground with its straight form.
pub(super) fn alpha_over_premultiply(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for (link, from, to) in links_reversed(main, tree) {
            let Some(n) = tree.node(main, to.0) else { continue };
            if i32::from(n.type_legacy) != e::CMP_NODE_ALPHAOVER || !named(main, to.1, "Image_001") {
                continue;
            }
            let factor = tree.storage::<dna::NodeTwoFloats>(main, to.0).map_or(0.0, |s| s.x);
            if factor == 0.0 {
                continue;
            }
            main.modify::<bNode>(to.0, 0, |n| n.custom1 = 0);
            let mut at = [n.location[0] - n.width - 20.0, n.location[1]];
            let mix = tree.add_node(main, "ShaderNodeMix");
            tree.place(main, mix, n.parent, at);
            tree.with_storage::<dna::NodeShaderMix>(main, mix, |s| s.data_type = e::SOCK_RGBA as _);
            at[0] -= tree.node(main, mix).map_or(0.0, |m| m.width) + 20.0;
            let mut convert = |main: &mut Main<'_>, mode: i32| -> Option<(End, End)> {
                let c = tree.add_node(main, "CompositorNodePremulKey");
                tree.place(main, c, n.parent, at);
                at[0] -= tree.node(main, c).map_or(0.0, |m| m.width) + 20.0;
                let ty = tree.input(main, c, "Type")?;
                tree.set_menu(main, ty, mode);
                Some(((c, tree.input(main, c, "Image")?), (c, tree.output(main, c, "Image")?)))
            };
            let straight = convert(main, e::CMP_NODE_ALPHA_CONVERT_UNPREMULTIPLY);
            let premultiplied = convert(main, e::CMP_NODE_ALPHA_CONVERT_PREMULTIPLY);
            let (Some(a), Some(b), Some(f), Some(result), Some(straight), Some(premultiplied)) = (
                tree.input(main, mix, "A_Color"),
                tree.input(main, mix, "B_Color"),
                tree.input(main, mix, "Factor_Float"),
                tree.output(main, mix, "Result_Color"),
                straight,
                premultiplied,
            ) else {
                continue;
            };
            tree.set_float(main, f, factor);
            tree.add_link(main, from, premultiplied.0);
            tree.add_link(main, premultiplied.1, straight.0);
            tree.add_link(main, premultiplied.1, (mix, b));
            tree.add_link(main, straight.1, (mix, a));
            tree.add_link(main, (mix, result), to);
            tree.remove_link(main, link);
        }
        for node in tree.nodes_of(main, e::CMP_NODE_ALPHAOVER) {
            if tree.ensure_storage(main, node) {
                tree.free_storage(main, node);
            }
        }
    }
}

/// `do_version_scale_node_remove_translate` (4.5.70): the offset of Scale nodes in render size mode
/// becomes a Translate node.
pub(super) fn scale_offset(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for (link, from, _) in links_reversed(main, tree) {
            let Some(n) = tree.node(main, from.0).filter(|n| i32::from(n.type_legacy) == e::CMP_NODE_SCALE) else {
                continue;
            };
            if !tree.ensure_storage(main, from.0)
                || i32::from(n.custom1) != e::CMP_NODE_SCALE_RENDER_SIZE
                || (n.custom3 == 0.0 && n.custom4 == 0.0)
            {
                continue;
            }
            let interpolation = tree.storage::<dna::NodeScaleData>(main, from.0).map_or(0, |s| s.interpolation);
            let Some(translate) =
                insert_on_link(main, tree, link, "CompositorNodeTranslate", ("Image", "Image"), &n, false)
            else {
                continue;
            };
            let mut data = tree.storage::<dna::NodeTranslateData>(main, translate).unwrap_or_else(Zeroable::zeroed);
            data.interpolation = interpolation as _;
            data.relative = 1;
            if !tree.with_storage::<dna::NodeTranslateData>(main, translate, |d| *d = data) {
                tree.set_storage(main, translate, &data);
            }
            for (identifier, value) in [("X", n.custom3), ("Y", n.custom4)] {
                if let Some(s) = tree.input(main, translate, identifier) {
                    tree.set_float(main, s, value);
                }
            }
        }
    }
}

/// `do_version_blur_defocus_nodes_remove_gamma` (4.5.71): the gamma option becomes Gamma nodes
/// around the node.
pub(super) fn blur_gamma(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for (before, gamma) in [(true, 2.0), (false, 0.5)] {
            for (link, from, to) in links_reversed(main, tree) {
                let at = if before { to.0 } else { from.0 };
                let Some(n) = tree.node(main, at) else { continue };
                if !matches!(i32::from(n.type_legacy), e::CMP_NODE_BLUR | e::CMP_NODE_DEFOCUS)
                    || !tree.ensure_storage(main, at)
                {
                    continue;
                }
                let on = tree.storage::<dna::NodeBlurData>(main, at).is_some_and(|s| s.gamma != 0)
                    || tree.storage::<dna::NodeDefocus>(main, at).is_some_and(|s| s.gamco != 0);
                if !on || (before && !named(main, to.1, "Image")) {
                    continue;
                }
                let node = insert_on_link(main, tree, link, "ShaderNodeGamma", ("Color", "Color"), &n, before);
                if let Some(s) = node.and_then(|g| tree.input(main, g, "Gamma")) {
                    tree.set_float(main, s, gamma);
                }
            }
        }
    }
}

/// What a Relative to Pixel node converts: how far below the node it goes, the image's dimension
/// it is relative to, the value and the link into it, and the input it feeds.
struct Relative<'a> {
    down: f32,
    dimension: i32,
    value: f32,
    link: Option<usize>,
    to: &'a str,
}

/// A Relative to Pixel node left of `near`, reading the size of `image`, feeding one of `near`'s
/// inputs.
fn relative_to_pixel(main: &mut Main<'_>, tree: Tree, near: usize, image: End, r: &Relative<'_>) {
    let Some(n) = tree.node(main, near) else { return };
    let node = tree.add_node(main, "CompositorNodeRelativeToPixel");
    tree.place(main, node, n.parent, [n.location[0] - n.width - 20.0, n.location[1] - r.down]);
    main.modify::<bNode>(node, 0, |n| {
        n.custom1 = e::CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_FLOAT as i16;
        n.custom2 = r.dimension as i16;
    });
    let (Some(image_in), Some(value_in), Some(out), Some(to)) = (
        tree.input(main, node, "Image"),
        tree.input(main, node, "Float Value"),
        tree.output(main, node, "Float Value"),
        tree.input(main, near, r.to),
    ) else {
        return;
    };
    tree.set_float(main, value_in, r.value);
    tree.add_link(main, (node, out), (near, to));
    tree.add_link(main, image, (node, image_in));
    if let Some(link) = r.link {
        if let Some(from) = tree.link_from(main, link) {
            tree.add_link(main, from, (node, value_in));
        }
        tree.remove_link(main, link);
    }
}

/// `do_version_translate_node_remove_relative` (4.5.74).
pub(super) fn translate_relative(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            let is_translate =
                tree.node(main, node).is_some_and(|n| dna::str_of(&n.idname) == "CompositorNodeTranslate");
            if !is_translate || !tree.ensure_storage(main, node) {
                continue;
            }
            if tree.storage::<dna::NodeTranslateData>(main, node).is_none_or(|s| s.relative == 0) {
                continue;
            }
            let link = |main: &Main<'_>, id: &str| tree.input(main, node, id).and_then(|s| tree.link_into(main, s));
            let Some(image) = link(main, "Image").and_then(|l| tree.link_from(main, l)) else { continue };
            let links = [link(main, "X"), link(main, "Y")];
            for ((to, dimension, down), link) in [
                ("X", e::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_X, 0.0),
                ("Y", e::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_Y, 20.0),
            ]
            .into_iter()
            .zip(links)
            {
                let value = tree.input(main, node, to).map_or(0.0, |s| tree.float(main, s));
                relative_to_pixel(main, tree, node, image, &Relative { down, dimension, value, link, to });
            }
        }
    }
}

/// `do_version_crop_node_options_to_inputs` (4.5.75).
pub(super) fn crop_options(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_CROP) {
            let (Some(n), Some(s)) = (tree.node(main, node), tree.storage::<dna::NodeTwoXYs>(main, node)) else {
                continue;
            };
            let [x1, x2, y1, y2] = [s.x1, s.x2, s.y1, s.y2].map(i32::from);
            add_inputs(
                main,
                tree,
                node,
                &[
                    ("NodeSocketInt", "X", "X", Int(x1)),
                    ("NodeSocketInt", "Y", "Y", Int(y2)),
                    ("NodeSocketInt", "Width", "Width", Int(x2 - x1)),
                    ("NodeSocketInt", "Height", "Height", Int(y1 - y2)),
                    ("NodeSocketBool", "Alpha Crop", "Alpha Crop", Bool(n.custom1 == 0)),
                ],
            );
            let link = tree.input(main, node, "Image").and_then(|s| tree.link_into(main, s));
            if let Some(image) = link.filter(|_| n.custom2 != 0).and_then(|l| tree.link_from(main, l)) {
                let (dx, dy) = (
                    e::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_X,
                    e::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_Y,
                );
                for (to, dimension, down, value) in [
                    ("X", dx, 0.0, s.fac_x1),
                    ("Y", dy, 10.0, s.fac_y2),
                    ("Width", dx, 20.0, s.fac_x2 - s.fac_x1),
                    ("Height", dy, 30.0, s.fac_y1 - s.fac_y2),
                ] {
                    relative_to_pixel(main, tree, node, image, &Relative { down, dimension, value, link: None, to });
                }
            }
            tree.free_storage(main, node);
        }
    }
}

/// `do_version_replace_image_info_node_coordinates` (4.5.78).
pub(super) fn image_coordinates(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            if dna::str_of(&n.idname) != "CompositorNodeImageInfo" {
                continue;
            }
            let input = tree.sockets(main, node, In).into_iter().filter_map(|s| tree.link_into(main, s)).next_back();
            let out = |main: &Main<'_>, id: &str| {
                tree.output(main, node, id).and_then(|s| tree.links_out_of(main, s).last().copied())
            };
            let (texture, pixel) = (out(main, "Texture Coordinates"), out(main, "Pixel Coordinates"));
            if texture.is_none() && pixel.is_none() {
                continue;
            }
            let new = tree.add_node(main, "CompositorNodeImageCoordinates");
            tree.place(main, new, n.parent, [n.location[0], n.location[1] - n.height - 10.0]);
            if let (Some(from), Some(s)) = (input.and_then(|l| tree.link_from(main, l)), tree.input(main, new, "Image"))
            {
                tree.add_link(main, from, (new, s));
            }
            for (link, identifier) in [(texture, "Uniform"), (pixel, "Pixel")] {
                if let Some(link) = link
                    && let (Some(to), Some(s)) = (tree.link_to(main, link), tree.output(main, new, identifier))
                {
                    tree.add_link(main, (new, s), to);
                    tree.remove_link(main, link);
                }
            }
        }
    }
}

/// `do_version_vector_sockets_dimensions` (4.5.79): vectors had three components.
pub(super) fn vector_dimensions(main: &mut Main<'_>, tree: Tree) {
    let vector = |main: &mut Main<'_>, value: Ptr| {
        if let Some(b) = main.resolve(tree.owner, value) {
            main.modify::<bNodeSocketValueVector>(b, 0, |v| v.dimensions = 3);
        }
    };
    for (item, _) in interface_items(main, tree) {
        let Some(s) = main.get::<dna::bNodeTreeInterfaceSocket>(item, 0) else { continue };
        let is_vector = main.string(tree.owner, s.socket_type).is_some_and(|t| t.starts_with("NodeSocketVector"));
        if is_vector {
            vector(main, s.socket_data);
        }
    }
    for node in tree.nodes(main) {
        for s in [In, Out].into_iter().flat_map(|io| tree.sockets(main, node, io)).collect::<Vec<_>>() {
            let value = main.get::<bNodeSocket>(s, 0).filter(|s| i32::from(s.r#type) == e::SOCK_VECTOR);
            if let Some(s) = value {
                vector(main, s.default_value);
            }
        }
    }
}

/// `do_version_blur_node_options_to_inputs` (4.5.80): the size factor and the two sizes become one
/// input of two sizes, in pixels.
pub(super) fn blur_options(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_BLUR) {
            let (Some(n), Some(s), Some(size)) =
                (tree.node(main, node), tree.storage::<dna::NodeBlurData>(main, node), tree.input(main, node, "Size"))
            else {
                continue;
            };
            let old = tree.float(main, size);
            let sizes = [f32::from(s.sizex), f32::from(s.sizey)];
            tree.set_socket_type(main, size, "NodeSocketVector");
            tree.set_vector(main, size, sizes.map(|v| old * v));
            add_inputs(
                main,
                tree,
                node,
                &[
                    ("NodeSocketBool", "Extend Bounds", "Extend Bounds", Bool(n.custom1 & (1 << 1) != 0)),
                    ("NodeSocketBool", "Separable", "Separable", Bool(s.bokeh == 0)),
                ],
            );
            let image_link = tree.input(main, node, "Image").and_then(|s| tree.link_into(main, s));
            let mut size_link = tree.link_into(main, size);
            let percent = [s.percentx / 100.0, s.percenty / 100.0];
            if let Some(link) = size_link {
                let multiply = tree.add_node(main, "ShaderNodeVectorMath");
                tree.place(main, multiply, n.parent, [n.location[0] - n.width - 40.0, n.location[1]]);
                main.modify::<bNode>(multiply, 0, |m| m.custom1 = e::NODE_VECTOR_MATH_SCALE as i16);
                let (Some(vector), Some(scale), Some(out)) = (
                    tree.input(main, multiply, "Vector"),
                    tree.input(main, multiply, "Scale"),
                    tree.output(main, multiply, "Vector"),
                ) else {
                    continue;
                };
                tree.set_vector(main, vector, if s.relative != 0 { percent } else { sizes });
                if let Some(from) = tree.link_from(main, link) {
                    tree.add_link(main, from, (multiply, scale));
                }
                size_link = Some(tree.add_link(main, (multiply, out), (node, size)));
                tree.remove_link(main, link);
            }
            let Some(image) = image_link.filter(|_| s.relative != 0).and_then(|l| tree.link_from(main, l)) else {
                continue;
            };
            let r = tree.add_node(main, "CompositorNodeRelativeToPixel");
            tree.place(main, r, n.parent, [n.location[0] - n.width - 20.0, n.location[1]]);
            let dimension = match i32::from(s.aspect) {
                e::CMP_NODE_BLUR_ASPECT_Y => e::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_Y,
                e::CMP_NODE_BLUR_ASPECT_X => e::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_X,
                _ => e::CMP_NODE_RELATIVE_TO_PIXEL_REFERENCE_DIMENSION_PER_DIMENSION,
            };
            main.modify::<bNode>(r, 0, |r| {
                r.custom1 = e::CMP_NODE_RELATIVE_TO_PIXEL_DATA_TYPE_VECTOR as i16;
                r.custom2 = dimension as i16;
            });
            let (Some(image_in), Some(vector), Some(out)) = (
                tree.input(main, r, "Image"),
                tree.input(main, r, "Vector Value"),
                tree.output(main, r, "Vector Value"),
            ) else {
                continue;
            };
            tree.add_link(main, image, (r, image_in));
            match size_link {
                Some(link) => {
                    if let Some(from) = tree.link_from(main, link) {
                        tree.add_link(main, from, (r, vector));
                    }
                    tree.remove_link(main, link);
                }
                None => tree.set_vector(main, vector, percent.map(|p| p * old)),
            }
            tree.add_link(main, (r, out), (node, size));
        }
    }
}

/// `version_escape_curly_braces` (4.5.67): braces mark variables in paths now.
pub(super) fn escape_braces(path: &mut [u8]) {
    let text = dna::str_of(path).replace('{', "{{").replace('}', "}}");
    dna::set_str(path, &text);
}

/// 4.5.67 for the paths of File Output nodes.
pub(super) fn file_output_braces(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes_of(main, e::CMP_NODE_OUTPUT_FILE) {
            if !tree.ensure_storage(main, node) {
                continue;
            }
            tree.with_storage::<dna::NodeCompositorFileOutput>(main, node, |s| escape_braces(&mut s.directory));
            for input in tree.sockets(main, node, In) {
                let storage = main.get::<bNodeSocket>(input, 0).and_then(|s| main.resolve(tree.owner, s.storage));
                if let Some(b) = storage {
                    main.modify::<dna::NodeImageMultiFileSocket>(b, 0, |s| escape_braces(&mut s.path));
                }
            }
        }
    }
}

/// `do_version_node_curve_to_mesh_scale_input` (4.5.4): the radius that scaled the profile is an
/// input, fed with the attribute it was read from.
pub(super) fn curve_to_mesh_scale(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            let profile = tree.input(main, node, "Profile Curve");
            if dna::str_of(&n.idname) != "GeometryNodeCurveToMesh"
                || !profile.is_some_and(|s| is_linked(main, s))
                || tree.input(main, node, "Scale").is_some()
            {
                continue;
            }
            let scale = tree.add_static_socket(main, node, In, "NodeSocketFloat", "Scale");
            tree.set_float(main, scale, 1.0);
            let new = |main: &mut Main<'_>, idname: &str| {
                let m = tree.add_empty(main, idname);
                tree.place(main, m, n.parent, [n.location[0] - 25.0, n.location[1]]);
                main.modify::<bNode>(m, 0, |m| m.flag &= !e::NODE_SELECT);
                m
            };
            let attribute = new(main, "GeometryNodeInputNamedAttribute");
            let mut s = dna::NodeGeometryInputNamedAttribute::zeroed();
            s.data_type = e::CD_PROP_FLOAT as _;
            tree.set_storage(main, attribute, &s);
            let name = tree.add_static_socket(main, attribute, In, "NodeSocketString", "Name");
            tree.with_value::<dna::bNodeSocketValueString>(main, name, |v| dna::set_str(&mut v.value, "radius"));
            let exists = tree.add_static_socket(main, attribute, Out, "NodeSocketBool", "Exists");
            let value = tree.add_static_socket(main, attribute, Out, "NodeSocketFloat", "Attribute");
            let switch = new(main, "GeometryNodeSwitch");
            let mut s = dna::NodeSwitch::zeroed();
            s.input_type = e::SOCK_FLOAT as _;
            tree.set_storage(main, switch, &s);
            let condition = tree.add_static_socket(main, switch, In, "NodeSocketBool", "Switch");
            let no = tree.add_static_socket(main, switch, In, "NodeSocketFloat", "False");
            tree.set_float(main, no, 1.0);
            let yes = tree.add_static_socket(main, switch, In, "NodeSocketFloat", "True");
            tree.add_link(main, (attribute, exists), (switch, condition));
            tree.add_link(main, (attribute, value), (switch, yes));
            let output = tree.add_static_socket(main, switch, Out, "NodeSocketFloat", "Output");
            tree.add_link(main, (switch, output), (node, scale));
        }
        tree.update_is_used(main);
    }
}

/// `clamp_subdivision_node_level_input` (4.5.87): levels of subdivision are at most 11.
pub(super) fn subdivision_levels(main: &mut Main<'_>) {
    for tree in trees_of(main, e::NTREE_GEOMETRY) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            if !matches!(i32::from(n.type_legacy), e::GEO_NODE_SUBDIVISION_SURFACE | e::GEO_NODE_SUBDIVIDE_MESH) {
                continue;
            }
            let Some(level) = tree.input(main, node, "Level") else { continue };
            let Some(link) = tree.link_into(main, level) else {
                tree.with_value::<dna::bNodeSocketValueInt>(main, level, |v| v.value = v.value.clamp(0, 11));
                continue;
            };
            let Some(from) = tree.link_from(main, link) else { continue };
            // A Clamp node with a low enough maximum does it already.
            if tree.node_type(main, from.0) == e::SH_NODE_CLAMP
                && let Some(max) = tree.input(main, from.0, "Max")
                && tree.link_into(main, max).is_none()
                && tree.value::<dna::bNodeSocketValueFloat>(main, max).is_some_and(|v| v.value <= 11.0)
            {
                continue;
            }
            let clamp = tree.add_empty(main, "ShaderNodeClamp");
            tree.place(main, clamp, n.parent, [n.location[0] - 25.0, n.location[1]]);
            let value = tree.add_socket(main, clamp, In, "NodeSocketFloat", "Value");
            let min = tree.add_socket(main, clamp, In, "NodeSocketFloat", "Min");
            let max = tree.add_socket(main, clamp, In, "NodeSocketFloat", "Max");
            let result = tree.add_socket(main, clamp, Out, "NodeSocketFloat", "Result");
            tree.set_float(main, min, 0.0);
            tree.set_float(main, max, 11.0);
            // As the original leaves it: the link ends at the new socket, but still names the
            // subdivision node (5.0.109 repairs such links).
            let to = main.address(value);
            main.modify::<dna::bNodeLink>(link, 0, |l| l.tosock = to);
            tree.add_link(main, (clamp, result), (node, level));
        }
        tree.update_is_used(main);
    }
}

/// `do_version_*_node_options_to_inputs`: the inputs the nodes of 4.5.`subversion` got for their
/// options, with the options' values.
pub(super) fn options_to_inputs(main: &mut Main<'_>, subversion: i32) {
    for tree in trees_of(main, e::NTREE_COMPOSIT) {
        for node in tree.nodes(main) {
            let Some(n) = tree.node(main, node) else { continue };
            match (subversion, i32::from(n.type_legacy)) {
                (21, e::CMP_NODE_GLARE) => {
                    let Some(s) = tree.storage::<dna::NodeGlare>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[("NodeSocketBool", "Diagonal Star", "Diagonal", Bool(s.star_45 != 0))],
                    );
                }
                (22, e::CMP_NODE_BOKEHIMAGE) => {
                    let Some(s) = tree.storage::<dna::NodeBokehImage>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Flaps", "Flaps", Int(s.flaps)),
                            ("NodeSocketFloatAngle", "Angle", "Angle", Float(s.angle)),
                            ("NodeSocketFloatFactor", "Roundness", "Roundness", Float(s.rounding)),
                            ("NodeSocketFloatFactor", "Catadioptric Size", "Catadioptric Size", Float(s.catadioptric)),
                            ("NodeSocketFloatFactor", "Color Shift", "Color Shift", Float(s.lensshift)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (23, e::CMP_NODE_TIME) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Start Frame", "Start Frame", Int(i32::from(n.custom1))),
                            ("NodeSocketInt", "End Frame", "End Frame", Int(i32::from(n.custom2))),
                        ],
                    );
                }
                (24, e::CMP_NODE_MASK) => {
                    let Some(s) = tree.storage::<dna::NodeMask>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Size X", "Size X", Int(s.size_x)),
                            ("NodeSocketInt", "Size Y", "Size Y", Int(s.size_y)),
                            (
                                "NodeSocketBool",
                                "Feather",
                                "Feather",
                                Bool(i32::from(n.custom1) & e::CMP_NODE_MASK_FLAG_NO_FEATHER == 0),
                            ),
                            (
                                "NodeSocketBool",
                                "Motion Blur",
                                "Motion Blur",
                                Bool(i32::from(n.custom1) & e::CMP_NODE_MASK_FLAG_MOTION_BLUR != 0),
                            ),
                            ("NodeSocketInt", "Motion Blur Samples", "Samples", Int(i32::from(n.custom2))),
                            ("NodeSocketFloatFactor", "Motion Blur Shutter", "Shutter", Float(n.custom3)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (25, e::CMP_NODE_SWITCH) => {
                    add_inputs(main, tree, node, &[("NodeSocketBool", "Switch", "Switch", Bool(n.custom1 != 0))]);
                }
                (26, e::CMP_NODE_SPLIT) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[("NodeSocketFloatFactor", "Factor", "Factor", Float(f32::from(n.custom1) / 100.0))],
                    );
                }
                (27, e::CMP_NODE_INVERT) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            (
                                "NodeSocketBool",
                                "Invert Color",
                                "Invert Color",
                                Bool(i32::from(n.custom1) & e::CMP_CHAN_RGB != 0),
                            ),
                            (
                                "NodeSocketBool",
                                "Invert Alpha",
                                "Invert Alpha",
                                Bool(i32::from(n.custom1) & e::CMP_CHAN_A != 0),
                            ),
                        ],
                    );
                }
                (28, e::CMP_NODE_ZCOMBINE) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketBool", "Use Alpha", "Use Alpha", Bool(n.custom1 != 0)),
                            ("NodeSocketBool", "Anti-Alias", "Anti-Alias", Bool(n.custom2 == 0)),
                        ],
                    );
                }
                (29, e::CMP_NODE_TONEMAP) => {
                    let Some(s) = tree.storage::<dna::NodeTonemap>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloat", "Key", "Key", Float(s.key)),
                            ("NodeSocketFloat", "Balance", "Balance", Float(s.offset)),
                            ("NodeSocketFloat", "Gamma", "Gamma", Float(s.gamma)),
                            ("NodeSocketFloat", "Intensity", "Intensity", Float(s.f)),
                            ("NodeSocketFloat", "Contrast", "Contrast", Float(s.m)),
                            ("NodeSocketFloatFactor", "Light Adaptation", "Light Adaptation", Float(s.a)),
                            ("NodeSocketFloatFactor", "Chromatic Adaptation", "Chromatic Adaptation", Float(s.c)),
                        ],
                    );
                }
                (30, e::CMP_NODE_DILATEERODE) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Size", "Size", Int(i32::from(n.custom2))),
                            ("NodeSocketFloat", "Falloff Size", "Falloff Size", Float(n.custom3)),
                        ],
                    );
                }
                (31, e::CMP_NODE_INPAINT) => {
                    add_inputs(main, tree, node, &[("NodeSocketInt", "Size", "Size", Int(i32::from(n.custom2)))]);
                }
                (32, e::CMP_NODE_PIXELATE) => {
                    add_inputs(main, tree, node, &[("NodeSocketInt", "Size", "Size", Int(i32::from(n.custom1)))]);
                }
                (33, e::CMP_NODE_KUWAHARA) => {
                    let Some(s) = tree.storage::<dna::NodeKuwaharaData>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Uniformity", "Uniformity", Int(s.uniformity)),
                            ("NodeSocketFloatFactor", "Sharpness", "Sharpness", Float(s.sharpness)),
                            ("NodeSocketFloatFactor", "Eccentricity", "Eccentricity", Float(s.eccentricity)),
                            ("NodeSocketBool", "High Precision", "High Precision", Bool(s.high_precision != 0)),
                        ],
                    );
                }
                (34, e::CMP_NODE_DESPECKLE) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloat", "Color Threshold", "Color Threshold", Float(n.custom3)),
                            ("NodeSocketFloatFactor", "Neighbor Threshold", "Neighbor Threshold", Float(n.custom4)),
                        ],
                    );
                }
                (35, e::CMP_NODE_DENOISE) => {
                    let Some(s) = tree.storage::<dna::NodeDenoise>(main, node) else { continue };
                    add_inputs(main, tree, node, &[("NodeSocketBool", "HDR", "HDR", Bool(s.hdr != 0))]);
                }
                (36, e::CMP_NODE_ANTIALIASING) => {
                    let Some(s) = tree.storage::<dna::NodeAntiAliasingData>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloatFactor", "Threshold", "Threshold", Float(s.threshold)),
                            ("NodeSocketFloat", "Contrast Limit", "Contrast Limit", Float(s.contrast_limit * 10.0)),
                            ("NodeSocketFloatFactor", "Corner Rounding", "Corner Rounding", Float(s.corner_rounding)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (37, e::CMP_NODE_VECBLUR) => {
                    let Some(s) = tree.storage::<dna::NodeBlurData>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Samples", "Samples", Int(i32::from(s.samples))),
                            ("NodeSocketFloat", "Shutter", "Shutter", Float(s.fac * 2.0)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (38, e::CMP_NODE_CHANNEL_MATTE) => {
                    let Some(s) = tree.storage::<dna::NodeChroma>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloatFactor", "Minimum", "Minimum", Float(s.t2)),
                            ("NodeSocketFloatFactor", "Maximum", "Maximum", Float(s.t1)),
                        ],
                    );
                }
                (39, e::CMP_NODE_CHROMA_MATTE) => {
                    let Some(s) = tree.storage::<dna::NodeChroma>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloatAngle", "Minimum", "Minimum", Float(s.t2)),
                            ("NodeSocketFloatAngle", "Maximum", "Maximum", Float(s.t1)),
                            ("NodeSocketFloatFactor", "Falloff", "Falloff", Float(s.fstrength)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (40, e::CMP_NODE_COLOR_MATTE) => {
                    let Some(s) = tree.storage::<dna::NodeChroma>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloatFactor", "Hue", "Hue", Float(s.t1)),
                            ("NodeSocketFloatFactor", "Saturation", "Saturation", Float(s.t2)),
                            ("NodeSocketFloatFactor", "Value", "Value", Float(s.t3)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (41, e::CMP_NODE_DIFF_MATTE) => {
                    let Some(s) = tree.storage::<dna::NodeChroma>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloatFactor", "Tolerance", "Tolerance", Float(s.t1)),
                            ("NodeSocketFloatFactor", "Falloff", "Falloff", Float(s.t2)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (42, e::CMP_NODE_DIST_MATTE) => {
                    let Some(s) = tree.storage::<dna::NodeChroma>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloatFactor", "Tolerance", "Tolerance", Float(s.t1)),
                            ("NodeSocketFloatFactor", "Falloff", "Falloff", Float(s.t2)),
                        ],
                    );
                }
                (43, e::CMP_NODE_LUMA_MATTE) => {
                    let Some(s) = tree.storage::<dna::NodeChroma>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloatFactor", "Minimum", "Minimum", Float(s.t2)),
                            ("NodeSocketFloatFactor", "Maximum", "Maximum", Float(s.t1)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (44, e::CMP_NODE_COLOR_SPILL) => {
                    let Some(s) = tree.storage::<dna::NodeColorspill>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketFloatFactor", "Limit Strength", "Limit Strength", Float(s.limscale)),
                            ("NodeSocketBool", "Use Spill Strength", "Use Spill Strength", Bool(s.unspill != 0)),
                            (
                                "NodeSocketColor",
                                "Spill Strength",
                                "Spill Strength",
                                Rgb([s.uspillr, s.uspillg, s.uspillb]),
                            ),
                        ],
                    );
                }
                (45, e::CMP_NODE_KEYINGSCREEN) => {
                    let Some(s) = tree.storage::<dna::NodeKeyingScreenData>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[("NodeSocketFloatFactor", "Smoothness", "Smoothness", Float(s.smoothness))],
                    );
                }
                (47, e::CMP_NODE_KEYING) => {
                    let Some(s) = tree.storage::<dna::NodeKeyingData>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Preprocess Blur Size", "Preprocess Blur Size", Int(s.blur_pre)),
                            ("NodeSocketFloatFactor", "Key Balance", "Key Balance", Float(s.screen_balance)),
                            ("NodeSocketInt", "Edge Search Size", "Edge Search Size", Int(s.edge_kernel_radius)),
                            (
                                "NodeSocketFloatFactor",
                                "Edge Tolerance",
                                "Edge Tolerance",
                                Float(s.edge_kernel_tolerance),
                            ),
                            ("NodeSocketFloatFactor", "Black Level", "Black Level", Float(s.clip_black)),
                            ("NodeSocketFloatFactor", "White Level", "White Level", Float(s.clip_white)),
                            ("NodeSocketInt", "Postprocess Blur Size", "Postprocess Blur Size", Int(s.blur_post)),
                            (
                                "NodeSocketInt",
                                "Postprocess Dilate Size",
                                "Postprocess Dilate Size",
                                Int(s.dilate_distance),
                            ),
                            (
                                "NodeSocketInt",
                                "Postprocess Feather Size",
                                "Postprocess Feather Size",
                                Int(s.feather_distance),
                            ),
                            ("NodeSocketFloatFactor", "Despill Strength", "Despill Strength", Float(s.despill_factor)),
                            ("NodeSocketFloatFactor", "Despill Balance", "Despill Balance", Float(s.despill_balance)),
                        ],
                    );
                }
                (48, e::CMP_NODE_ID_MASK) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Index", "Index", Int(i32::from(n.custom1))),
                            ("NodeSocketBool", "Anti-Alias", "Anti-Alias", Bool(n.custom2 != 0)),
                        ],
                    );
                }
                (49, e::CMP_NODE_STABILIZE2D) => {
                    add_inputs(main, tree, node, &[("NodeSocketBool", "Invert", "Invert", Bool(n.custom2 != 0))]);
                }
                (50, e::CMP_NODE_PLANETRACKDEFORM) => {
                    let Some(s) = tree.storage::<dna::NodePlaneTrackDeformData>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketBool", "Motion Blur", "Motion Blur", Bool(s.flag != 0)),
                            (
                                "NodeSocketInt",
                                "Motion Blur Samples",
                                "Samples",
                                Int(s.motion_blur_samples.cast_unsigned().into()),
                            ),
                            ("NodeSocketFloatFactor", "Motion Blur Shutter", "Shutter", Float(s.motion_blur_shutter)),
                        ],
                    );
                }
                (52, e::CMP_NODE_COLORCORRECTION) => {
                    let Some(s) = tree.storage::<dna::NodeColorCorrection>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            (
                                "NodeSocketFloatFactor",
                                "Master Saturation",
                                "Master Saturation",
                                Float(s.master.saturation),
                            ),
                            ("NodeSocketFloatFactor", "Master Contrast", "Master Contrast", Float(s.master.contrast)),
                            ("NodeSocketFloatFactor", "Master Gamma", "Master Gamma", Float(s.master.gamma)),
                            ("NodeSocketFloatFactor", "Master Gain", "Master Gain", Float(s.master.gain)),
                            ("NodeSocketFloatFactor", "Master Lift", "Master Lift", Float(s.master.lift)),
                            (
                                "NodeSocketFloatFactor",
                                "Shadows Saturation",
                                "Shadows Saturation",
                                Float(s.shadows.saturation),
                            ),
                            (
                                "NodeSocketFloatFactor",
                                "Shadows Contrast",
                                "Shadows Contrast",
                                Float(s.shadows.contrast),
                            ),
                            ("NodeSocketFloatFactor", "Shadows Gamma", "Shadows Gamma", Float(s.shadows.gamma)),
                            ("NodeSocketFloatFactor", "Shadows Gain", "Shadows Gain", Float(s.shadows.gain)),
                            ("NodeSocketFloatFactor", "Shadows Lift", "Shadows Lift", Float(s.shadows.lift)),
                            (
                                "NodeSocketFloatFactor",
                                "Midtones Saturation",
                                "Midtones Saturation",
                                Float(s.midtones.saturation),
                            ),
                            (
                                "NodeSocketFloatFactor",
                                "Midtones Contrast",
                                "Midtones Contrast",
                                Float(s.midtones.contrast),
                            ),
                            ("NodeSocketFloatFactor", "Midtones Gamma", "Midtones Gamma", Float(s.midtones.gamma)),
                            ("NodeSocketFloatFactor", "Midtones Gain", "Midtones Gain", Float(s.midtones.gain)),
                            ("NodeSocketFloatFactor", "Midtones Lift", "Midtones Lift", Float(s.midtones.lift)),
                            (
                                "NodeSocketFloatFactor",
                                "Highlights Saturation",
                                "Highlights Saturation",
                                Float(s.highlights.saturation),
                            ),
                            (
                                "NodeSocketFloatFactor",
                                "Highlights Contrast",
                                "Highlights Contrast",
                                Float(s.highlights.contrast),
                            ),
                            (
                                "NodeSocketFloatFactor",
                                "Highlights Gamma",
                                "Highlights Gamma",
                                Float(s.highlights.gamma),
                            ),
                            ("NodeSocketFloatFactor", "Highlights Gain", "Highlights Gain", Float(s.highlights.gain)),
                            ("NodeSocketFloatFactor", "Highlights Lift", "Highlights Lift", Float(s.highlights.lift)),
                            ("NodeSocketFloatFactor", "Midtones Start", "Midtones Start", Float(s.startmidtones)),
                            ("NodeSocketFloatFactor", "Midtones End", "Midtones End", Float(s.endmidtones)),
                            ("NodeSocketBool", "Apply On Red", "Apply On Red", Bool(n.custom1 & (1 << 0) != 0)),
                            ("NodeSocketBool", "Apply On Green", "Apply On Green", Bool(n.custom1 & (1 << 1) != 0)),
                            ("NodeSocketBool", "Apply On Blue", "Apply On Blue", Bool(n.custom1 & (1 << 2) != 0)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (53, e::CMP_NODE_LENSDIST) => {
                    let Some(s) = tree.storage::<dna::NodeLensDist>(main, node) else { continue };
                    tree.with_storage::<dna::NodeLensDist>(main, node, |s| {
                        s.distortion_type = if s.proj != 0 {
                            e::CMP_NODE_LENS_DISTORTION_HORIZONTAL as _
                        } else {
                            e::CMP_NODE_LENS_DISTORTION_RADIAL as _
                        };
                    });
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketBool", "Jitter", "Jitter", Bool(s.jit != 0)),
                            ("NodeSocketBool", "Fit", "Fit", Bool(s.fit != 0)),
                        ],
                    );
                }
                (54, e::CMP_NODE_MASK_BOX) => {
                    let Some(s) = tree.storage::<dna::NodeBoxMask>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketVectorFactor", "Position", "Position", Xy([s.x, s.y])),
                            ("NodeSocketVectorFactor", "Size", "Size", Xy([s.width, s.height])),
                            ("NodeSocketFloatAngle", "Rotation", "Rotation", Float(s.rotation)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (55, e::CMP_NODE_MASK_ELLIPSE) => {
                    let Some(s) = tree.storage::<dna::NodeEllipseMask>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketVectorFactor", "Position", "Position", Xy([s.x, s.y])),
                            ("NodeSocketVectorFactor", "Size", "Size", Xy([s.width, s.height])),
                            ("NodeSocketFloatAngle", "Rotation", "Rotation", Float(s.rotation)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (58, e::CMP_NODE_SUNBEAMS_DEPRECATED) => {
                    let Some(s) = tree.storage::<dna::NodeSunBeams>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketVectorFactor", "Source", "Source", Xy(s.source)),
                            ("NodeSocketFloatFactor", "Length", "Length", Float(s.ray_length)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (59, e::CMP_NODE_DBLUR) => {
                    let Some(s) = tree.storage::<dna::NodeDBlurData>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Samples", "Samples", Int(i32::from(s.iter))),
                            ("NodeSocketVectorFactor", "Center", "Center", Xy([s.center_x, s.center_y])),
                            ("NodeSocketFloatFactor", "Translation Amount", "Amount", Float(s.distance)),
                            ("NodeSocketFloatAngle", "Translation Direction", "Direction", Float(s.angle)),
                            ("NodeSocketFloatAngle", "Rotation", "Rotation", Float(s.spin)),
                            ("NodeSocketFloat", "Scale", "Scale", Float(s.zoom + 1.0)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (60, e::CMP_NODE_BILATERALBLUR) => {
                    let Some(s) = tree.storage::<dna::NodeBilateralBlurData>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketInt", "Size", "Size", Int((s.iter as f32 + s.sigma_space).ceil() as i32)),
                            ("NodeSocketFloat", "Threshold", "Threshold", Float(s.sigma_color / 3.0)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (64, e::CMP_NODE_ALPHAOVER) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[("NodeSocketBool", "Straight Alpha", "Straight Alpha", Bool(n.custom1 != 0))],
                    );
                }
                (69, e::CMP_NODE_BOKEHBLUR) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[("NodeSocketBool", "Extend Bounds", "Extend Bounds", Bool(n.custom1 != 0))],
                    );
                }
                (77, e::CMP_NODE_COLORBALANCE) => {
                    let Some(s) = tree.storage::<dna::NodeColorBalance>(main, node) else { continue };
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketColor", "Color Lift", "Lift", Rgb(s.lift)),
                            ("NodeSocketColor", "Color Gamma", "Gamma", Rgb(s.gamma)),
                            ("NodeSocketColor", "Color Gain", "Gain", Rgb(s.gain)),
                            ("NodeSocketColor", "Color Offset", "Offset", Rgb(s.offset)),
                            ("NodeSocketColor", "Color Power", "Power", Rgb(s.power)),
                            ("NodeSocketColor", "Color Slope", "Slope", Rgb(s.slope)),
                            ("NodeSocketFloat", "Base Offset", "Offset", Float(s.offset_basis)),
                            (
                                "NodeSocketFloatColorTemperature",
                                "Input Temperature",
                                "Temperature",
                                Float(s.input_temperature),
                            ),
                            ("NodeSocketFloat", "Input Tint", "Tint", Float(s.input_tint)),
                            (
                                "NodeSocketFloatColorTemperature",
                                "Output Temperature",
                                "Temperature",
                                Float(s.output_temperature),
                            ),
                            ("NodeSocketFloat", "Output Tint", "Tint", Float(s.output_tint)),
                        ],
                    );
                    tree.free_storage(main, node);
                }
                (85, e::CMP_NODE_FLIP) => {
                    add_inputs(
                        main,
                        tree,
                        node,
                        &[
                            ("NodeSocketBool", "Flip X", "Flip X", Bool(matches!(n.custom1, 0 | 2))),
                            ("NodeSocketBool", "Flip Y", "Flip Y", Bool(matches!(n.custom1, 1 | 2))),
                        ],
                    );
                }
                _ => {}
            }
        }
    }
}

/// `do_version_*_node_options_to_inputs_animation`: where the animation of the options of 4.5.
/// `subversion` goes: for each node type, the end of the old path, the new path on the node, the
/// component for options that are parts of one input, and how values change.
fn animated_options(subversion: i32) -> Option<(i32, &'static [Animated])> {
    Some(match subversion {
        20 => (e::CMP_NODE_GLARE, &[("use_rotate_45", "inputs[14].default_value", None, None)]),
        22 => (
            e::CMP_NODE_BOKEHIMAGE,
            &[
                ("flaps", "inputs[0].default_value", None, None),
                ("angle", "inputs[1].default_value", None, None),
                ("rounding", "inputs[2].default_value", None, None),
                ("catadioptric", "inputs[3].default_value", None, None),
                ("shift", "inputs[4].default_value", None, None),
            ],
        ),
        23 => (
            e::CMP_NODE_TIME,
            &[
                ("frame_start", "inputs[0].default_value", None, None),
                ("frame_end", "inputs[1].default_value", None, None),
            ],
        ),
        24 => (
            e::CMP_NODE_MASK,
            &[
                ("size_x", "inputs[0].default_value", None, None),
                ("size_y", "inputs[1].default_value", None, None),
                ("use_feather", "inputs[2].default_value", None, None),
                ("use_motion_blur", "inputs[3].default_value", None, None),
                ("motion_blur_samples", "inputs[4].default_value", None, None),
                ("motion_blur_shutter", "inputs[5].default_value", None, None),
            ],
        ),
        25 => (
            e::CMP_NODE_SWITCH,
            &[
                ("check", "inputs[0].default_value", None, None),
                ("inputs[0].default_value", "inputs[1].default_value", None, None),
                ("inputs[1].default_value", "inputs[2].default_value", None, None),
            ],
        ),
        26 => (
            e::CMP_NODE_SPLIT,
            &[
                ("factor", "inputs[0].default_value", None, Some((|v| v / 100.0, false))),
                ("inputs[0].default_value", "inputs[1].default_value", None, None),
                ("inputs[1].default_value", "inputs[2].default_value", None, None),
            ],
        ),
        27 => (
            e::CMP_NODE_INVERT,
            &[
                ("invert_rgb", "inputs[2].default_value", None, None),
                ("invert_alpha", "inputs[3].default_value", None, None),
            ],
        ),
        28 => (
            e::CMP_NODE_ZCOMBINE,
            &[
                ("use_alpha", "inputs[4].default_value", None, None),
                ("use_antialias_z", "inputs[5].default_value", None, None),
            ],
        ),
        29 => (
            e::CMP_NODE_TONEMAP,
            &[
                ("key", "inputs[1].default_value", None, None),
                ("offset", "inputs[2].default_value", None, None),
                ("gamma", "inputs[3].default_value", None, None),
                ("intensity", "inputs[4].default_value", None, None),
                ("contrast", "inputs[5].default_value", None, None),
                ("adaptation", "inputs[6].default_value", None, None),
                ("correction", "inputs[7].default_value", None, None),
            ],
        ),
        30 => (
            e::CMP_NODE_DILATEERODE,
            &[("distance", "inputs[1].default_value", None, None), ("edge", "inputs[2].default_value", None, None)],
        ),
        31 => (e::CMP_NODE_INPAINT, &[("distance", "inputs[1].default_value", None, None)]),
        32 => (e::CMP_NODE_PIXELATE, &[("pixel_size", "inputs[1].default_value", None, None)]),
        33 => (
            e::CMP_NODE_KUWAHARA,
            &[
                ("uniformity", "inputs[2].default_value", None, None),
                ("sharpness", "inputs[3].default_value", None, None),
                ("eccentricity", "inputs[4].default_value", None, None),
                ("high_precision", "inputs[5].default_value", None, None),
            ],
        ),
        34 => (
            e::CMP_NODE_DESPECKLE,
            &[
                ("threshold", "inputs[2].default_value", None, None),
                ("threshold_neighbor", "inputs[3].default_value", None, None),
            ],
        ),
        35 => (e::CMP_NODE_DENOISE, &[("use_hdr", "inputs[3].default_value", None, None)]),
        36 => (
            e::CMP_NODE_ANTIALIASING,
            &[
                ("threshold", "inputs[1].default_value", None, None),
                ("contrast_limit", "inputs[2].default_value", None, Some((|v| v * 10.0, false))),
                ("corner_rounding", "inputs[3].default_value", None, None),
            ],
        ),
        37 => (
            e::CMP_NODE_VECBLUR,
            &[
                ("samples", "inputs[3].default_value", None, None),
                ("factor", "inputs[4].default_value", None, Some((|v| v * 2.0, false))),
            ],
        ),
        38 => (
            e::CMP_NODE_CHANNEL_MATTE,
            &[
                ("limit_min", "inputs[1].default_value", None, None),
                ("limit_max", "inputs[2].default_value", None, None),
            ],
        ),
        39 => (
            e::CMP_NODE_CHROMA_MATTE,
            &[
                ("threshold", "inputs[2].default_value", None, None),
                ("tolerance", "inputs[3].default_value", None, None),
                ("gain", "inputs[4].default_value", None, None),
            ],
        ),
        40 => (
            e::CMP_NODE_COLOR_MATTE,
            &[
                ("color_hue", "inputs[2].default_value", None, None),
                ("color_saturation", "inputs[3].default_value", None, None),
                ("color_value", "inputs[4].default_value", None, None),
            ],
        ),
        41 => (
            e::CMP_NODE_DIFF_MATTE,
            &[("tolerance", "inputs[2].default_value", None, None), ("falloff", "inputs[3].default_value", None, None)],
        ),
        42 => (
            e::CMP_NODE_DIST_MATTE,
            &[("tolerance", "inputs[2].default_value", None, None), ("falloff", "inputs[3].default_value", None, None)],
        ),
        43 => (
            e::CMP_NODE_LUMA_MATTE,
            &[
                ("limit_min", "inputs[1].default_value", None, None),
                ("limit_max", "inputs[2].default_value", None, None),
            ],
        ),
        44 => (
            e::CMP_NODE_COLOR_SPILL,
            &[
                ("ratio", "inputs[2].default_value", None, None),
                ("use_unspill", "inputs[3].default_value", None, None),
                ("unspill_red", "inputs[4].default_value", Some(0), None),
                ("unspill_green", "inputs[4].default_value", Some(1), None),
                ("unspill_blue", "inputs[4].default_value", Some(2), None),
            ],
        ),
        45 => (e::CMP_NODE_KEYINGSCREEN, &[("smoothness", "inputs[0].default_value", None, None)]),
        47 => (
            e::CMP_NODE_KEYING,
            &[
                ("blur_pre", "inputs[2].default_value", None, None),
                ("screen_balance", "inputs[3].default_value", None, None),
                ("clip_black", "inputs[4].default_value", None, None),
                ("clip_white", "inputs[5].default_value", None, None),
                ("edge_kernel_radius", "inputs[6].default_value", None, None),
                ("edge_kernel_tolerance", "inputs[7].default_value", None, None),
                ("blur_post", "inputs[10].default_value", None, None),
                ("dilate_distance", "inputs[11].default_value", None, None),
                ("feather_distance", "inputs[12].default_value", None, None),
                ("despill_factor", "inputs[13].default_value", None, None),
                ("despill_balance", "inputs[14].default_value", None, None),
            ],
        ),
        48 => (
            e::CMP_NODE_ID_MASK,
            &[
                ("index", "inputs[1].default_value", None, None),
                ("use_antialiasing", "inputs[2].default_value", None, None),
            ],
        ),
        49 => (e::CMP_NODE_STABILIZE2D, &[("invert", "inputs[1].default_value", None, None)]),
        50 => (
            e::CMP_NODE_PLANETRACKDEFORM,
            &[
                ("use_motion_blur", "inputs[1].default_value", None, None),
                ("motion_blur_samples", "inputs[2].default_value", None, None),
                ("motion_blur_shutter", "inputs[3].default_value", None, None),
            ],
        ),
        52 => (
            e::CMP_NODE_COLORCORRECTION,
            &[
                ("use_motion_blur", "inputs[1].default_value", None, None),
                ("master_saturation", "inputs[2].default_value", None, None),
                ("master_contrast", "inputs[3].default_value", None, None),
                ("master_gamma", "inputs[4].default_value", None, None),
                ("master_gain", "inputs[5].default_value", None, None),
                ("master_lift", "inputs[6].default_value", None, None),
                ("highlights_saturation", "inputs[7].default_value", None, None),
                ("highlights_contrast", "inputs[8].default_value", None, None),
                ("highlights_gamma", "inputs[9].default_value", None, None),
                ("highlights_gain", "inputs[10].default_value", None, None),
                ("highlights_lift", "inputs[11].default_value", None, None),
                ("midtones_saturation", "inputs[12].default_value", None, None),
                ("midtones_contrast", "inputs[13].default_value", None, None),
                ("midtones_gamma", "inputs[14].default_value", None, None),
                ("midtones_gain", "inputs[15].default_value", None, None),
                ("midtones_lift", "inputs[16].default_value", None, None),
                ("shadows_saturation", "inputs[17].default_value", None, None),
                ("shadows_contrast", "inputs[18].default_value", None, None),
                ("shadows_gamma", "inputs[19].default_value", None, None),
                ("shadows_gain", "inputs[20].default_value", None, None),
                ("shadows_lift", "inputs[21].default_value", None, None),
                ("midtones_start", "inputs[22].default_value", None, None),
                ("midtones_end", "inputs[23].default_value", None, None),
                ("red", "inputs[24].default_value", None, None),
                ("green", "inputs[25].default_value", None, None),
                ("blue", "inputs[26].default_value", None, None),
            ],
        ),
        53 => (
            e::CMP_NODE_LENSDIST,
            &[
                ("use_jitter", "inputs[3].default_value", None, None),
                ("use_fit", "inputs[4].default_value", None, None),
                ("use_projector", "distortion_type", None, None),
            ],
        ),
        54 => (
            e::CMP_NODE_MASK_BOX,
            &[
                ("x", "inputs[2].default_value", Some(0), None),
                ("y", "inputs[2].default_value", Some(1), None),
                ("mask_width", "inputs[3].default_value", Some(0), None),
                ("mask_height", "inputs[3].default_value", Some(1), None),
                ("rotation", "inputs[4].default_value", None, None),
            ],
        ),
        55 => (
            e::CMP_NODE_MASK_ELLIPSE,
            &[
                ("x", "inputs[2].default_value", Some(0), None),
                ("y", "inputs[2].default_value", Some(1), None),
                ("mask_width", "inputs[3].default_value", Some(0), None),
                ("mask_height", "inputs[3].default_value", Some(1), None),
                ("rotation", "inputs[4].default_value", None, None),
            ],
        ),
        58 => (
            e::CMP_NODE_SUNBEAMS_DEPRECATED,
            &[("source", "inputs[1].default_value", None, None), ("ray_length", "inputs[2].default_value", None, None)],
        ),
        59 => (
            e::CMP_NODE_DBLUR,
            &[
                ("iterations", "inputs[1].default_value", None, None),
                ("center_x", "inputs[2].default_value", Some(0), None),
                ("center_y", "inputs[2].default_value", Some(1), None),
                ("spin", "inputs[3].default_value", None, None),
                ("zoom", "inputs[4].default_value", None, Some((|v| v + 1.0, false))),
                ("distance", "inputs[5].default_value", None, None),
                ("angle", "inputs[6].default_value", None, None),
            ],
        ),
        60 => (
            e::CMP_NODE_BILATERALBLUR,
            &[
                ("iterations", "inputs[2].default_value", None, None),
                ("sigma_color", "inputs[3].default_value", None, None),
            ],
        ),
        64 => (e::CMP_NODE_ALPHAOVER, &[("use_premultiply", "inputs[3].default_value", None, None)]),
        69 => (e::CMP_NODE_BOKEHBLUR, &[("use_extended_bounds", "inputs[4].default_value", None, None)]),
        75 => (
            e::CMP_NODE_CROP,
            &[
                ("min_x", "inputs[1].default_value", None, None),
                ("max_y", "inputs[2].default_value", None, None),
                ("max_x", "inputs[3].default_value", None, None),
                ("min_y", "inputs[4].default_value", None, None),
                ("use_crop_size", "inputs[5].default_value", None, Some((|v| 1.0 - v, true))),
            ],
        ),
        77 => (
            e::CMP_NODE_COLORBALANCE,
            &[
                ("lift", "inputs[3].default_value", None, None),
                ("gamma", "inputs[5].default_value", None, None),
                ("gain", "inputs[7].default_value", None, None),
                ("offset_basis", "inputs[8].default_value", None, None),
                ("offset", "inputs[9].default_value", None, None),
                ("power", "inputs[11].default_value", None, None),
                ("slope", "inputs[13].default_value", None, None),
                ("input_temperature", "inputs[14].default_value", None, None),
                ("input_tint", "inputs[15].default_value", None, None),
                ("output_temperature", "inputs[16].default_value", None, None),
                ("output_tint", "inputs[17].default_value", None, None),
            ],
        ),
        80 => (
            e::CMP_NODE_BLUR,
            &[
                ("size_x", "inputs[1].default_value", Some(0), None),
                ("size_y", "inputs[1].default_value", Some(1), None),
                ("use_extended_bounds", "inputs[2].default_value", None, None),
                ("use_bokeh", "inputs[3].default_value", None, Some((|v| 1.0 - v, true))),
            ],
        ),
        _ => return None,
    })
}
