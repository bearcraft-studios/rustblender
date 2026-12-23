// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The steps on the test files of every version, and the value steps of brushes.

use super::nodes;
use super::v405::sculpt_planar_brush;
use super::v501::brush_flags_to_stroke_method;
use crate::bmain::Main;

fn brush(flag: u32, sculpt_brush_type: u8) -> dna::Brush {
    let mut b: dna::Brush = bytemuck::Zeroable::zeroed();
    b.flag = flag;
    b.sculpt_brush_type = sculpt_brush_type;
    b
}

#[test]
fn stroke_flags_become_the_stroke_method() {
    // No flag: dots. Space (bit 10): 3, its flag cleared, others kept. The first set wins.
    for (flag, method, left) in [(0, 0, 0), (1 << 10 | 1 << 26, 3, 1 << 26), (1 << 31, 6, 0), (1 | 1 << 10, 1, 1 << 10)]
    {
        let mut b = brush(flag, 0);
        b.stroke_method = 5;
        brush_flags_to_stroke_method(&mut b);
        assert_eq!((b.stroke_method, b.flag), (method, left), "flags {flag:#x}");
    }
}

#[test]
fn flatten_fill_and_scrape_become_plane_brushes() {
    // Scrape with inversion, plane trim and the original normal.
    let mut b = brush(1 << 1 | 1 << 26 | 1 << 15, 10);
    (b.plane_trim, b.plane_offset) = (0.5, 0.25);
    sculpt_planar_brush(&mut b);
    assert_eq!((b.sculpt_brush_type, b.plane_height, b.plane_depth), (33, 0.5, 0.0));
    assert_eq!((b.plane_inversion_mode, b.plane_offset), (1, -0.25));
    assert_eq!((b.stabilize_normal, b.stabilize_plane, b.flag), (1.0, 0.0, 1 << 1 | 1 << 26));
    // Flatten always inverts the displacement.
    let mut b = brush(1 << 1, 7);
    sculpt_planar_brush(&mut b);
    assert_eq!((b.plane_height, b.plane_depth, b.area_radius_factor, b.plane_inversion_mode), (1.0, 1.0, 1.0, 0));
    // Others are left alone.
    let mut b = brush(1 << 15, 1);
    sculpt_planar_brush(&mut b);
    assert_eq!((b.sculpt_brush_type, b.flag), (1, 1 << 15));
}

/// The test scenes and the files of `tests/data/versions` (tools/make_version_files.py).
fn corpus() -> Vec<(String, crate::BlendFile)> {
    let data = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data");
    let mut files = Vec::new();
    for dir in [data.clone(), data.join("versions")] {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "blend") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
        .into_iter()
        .map(|p| (p.file_stem().unwrap().to_string_lossy().into_owned(), crate::BlendFile::open(&p).unwrap()))
        .collect()
}

/// A file after all steps, as `save --upgrade` makes it, with the first address of what they added.
fn upgraded(file: &crate::BlendFile) -> (Main<'_>, u64) {
    let (blocks, _) = crate::upgrade::upgraded_blocks(file).unwrap();
    let mut main = Main::new(file.header.version, file.subversion(), blocks).with_sdna(&file.sdna);
    let first_new = main.new_addresses();
    super::read_legacy_data(&mut main);
    super::do_versions(&mut main);
    (main, first_new)
}

/// Every step runs on files of every version, for every kind of data: what they add is pointed at
/// from where it is, links join sockets of their nodes, and lists are whole in both directions.
#[test]
fn upgraded_files_hold_together() {
    let files = corpus();
    assert!(files.len() > 90, "{} files", files.len());
    for (name, file) in &files {
        let (main, first_new) = upgraded(file);
        let mut lost = main.dangling(first_new);
        // A node editor names the tree of its data-block, which is in that one's scope.
        let editors =
            [<dna::SpaceNode as dna::DnaStruct>::SDNA_INDEX, <dna::bNodeTreePath as dna::DnaStruct>::SDNA_INDEX];
        lost.retain(|(_, index, _)| !editors.contains(&(*index as usize)));
        assert!(lost.is_empty(), "{name}: pointers to nothing: {:?}", lost.iter().take(5).collect::<Vec<_>>());
        for tree in nodes::all_trees(&main) {
            let list = tree.nodes(&main);
            for link in tree.links(&main) {
                let l = main.get::<dna::bNodeLink>(link, 0).unwrap();
                for (end, node, io) in [
                    (tree.link_from(&main, link), l.fromnode, nodes::InOut::Out),
                    (tree.link_to(&main, link), l.tonode, nodes::InOut::In),
                ] {
                    let (n, s) = end.unwrap_or_else(|| panic!("{name}: a link to {node:?}, of no node"));
                    assert!(list.contains(&n), "{name}: a link to a node of no tree");
                    assert!(tree.sockets(&main, n, io).contains(&s), "{name}: a link to a socket of no node");
                }
            }
            for at in [tree.nodes_at(), tree.links_at()] {
                let items = main.list_at(at);
                let last = items.last().map_or(dna::Ptr::NULL, |&i| main.address(i));
                assert_eq!(main.list_base(at).last_, last, "{name}: the end of a list");
                for pair in items.windows(2) {
                    assert_eq!(main.pointer_at(pair[1], 8), main.address(pair[0]), "{name}: a list backwards");
                }
            }
        }
    }
}

/// What moves F-curves between actions leaves every channel bag whole: each entry of its arrays is
/// an F-curve or a group that is there, and the groups' ranges lie inside the F-curves. (The arrays
/// are raw data, which `Main::dangling` can't look into.)
#[test]
fn channel_bags_hold_what_they_count() {
    let mut bags = 0;
    for (name, file) in &corpus() {
        let (main, _) = upgraded(file);
        for action in main.ids(*b"AC") {
            for b in super::anim::channelbags(&main, action) {
                let bag = main.get::<dna::ActionChannelbag>(b, 0).unwrap();
                let there = |ptr, num| super::common::pointer_array(&main, action, ptr, num);
                let curves = there(bag.fcurve_array, bag.fcurve_array_num);
                assert_eq!(curves.len() as i32, bag.fcurve_array_num, "{name}: F-curves gone from a channel bag");
                let groups = there(bag.group_array, bag.group_array_num);
                assert_eq!(groups.len() as i32, bag.group_array_num, "{name}: groups gone from a channel bag");
                let grouped: i32 =
                    groups.iter().map(|&g| main.get::<dna::bActionGroup>(g, 0).unwrap().fcurve_range_length).sum();
                assert!(grouped <= bag.fcurve_array_num, "{name}: more F-curves in groups than there are");
                bags += 1;
            }
        }
    }
    assert!(bags > 10, "{bags} channel bags");
}

/// The file made for layer animation that moves to the object holds both drawings: a data-block
/// flagged as run-time data is not saved, and its half of the file then tests nothing.
#[test]
fn the_layer_animation_file_has_both_drawings() {
    let files = corpus();
    let (_, file) = files.iter().find(|(name, _)| name == "v402_gpencilanim").unwrap();
    let (blocks, _) = crate::upgrade::upgraded_blocks(file).unwrap();
    let main = Main::new(file.header.version, file.subversion(), blocks).with_sdna(&file.sdna);
    assert_eq!(main.ids(*b"GD").len(), 2);
}

/// An upgraded file is a current one: written, read and upgraded again it stays as it is. Nodes that
/// steps after linking make get the panels of their type only when they are read, as in the original:
/// a file with such settles one reading later.
#[test]
fn upgrading_again_changes_nothing() {
    type Blocks = Vec<(u64, Vec<u8>)>;
    /// The blocks of a file as written, and after it is read and upgraded.
    fn again(
        name: &str,
        written: Vec<crate::writefile::BlockOut<'_>>,
    ) -> (Blocks, Vec<crate::writefile::BlockOut<'static>>) {
        let bytes = crate::writefile::write_blocks(&crate::upgrade::current_header(), written).concat();
        let file = crate::BlendFile::from_bytes(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (blocks, _) = crate::upgrade::upgraded_blocks(&file).unwrap();
        let before = blocks.iter().map(|b| (b.old, b.data.to_vec())).collect();
        let mut main = Main::new(file.header.version, file.subversion(), blocks).with_sdna(&file.sdna);
        super::do_versions(&mut main);
        assert!(main.missed.is_empty(), "{name}: {:?}", main.missed);
        (before, main.into_blocks().into_iter().map(crate::writefile::BlockOut::into_owned).collect())
    }
    let is = |a: &Blocks, b: &[crate::writefile::BlockOut<'_>]| {
        a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.0 == b.old && a.1 == *b.data)
    };
    let mut settled_later = Vec::new();
    for (name, file) in &corpus() {
        let (before, after) = again(name, upgraded(file).0.into_blocks());
        if !is(&before, &after) {
            settled_later.push(name.clone());
            let (before, after) = again(name, after);
            assert!(is(&before, &after), "{name}: changed");
        }
    }
    assert!(settled_later.iter().all(|n| n.ends_with("_nodes_compositor")), "{settled_later:?}");
}

/// No node of a type that steps replace stays in an upgraded file.
#[test]
fn nodes_of_removed_types_are_replaced() {
    use super::enums as e;
    let gone = [
        (e::NTREE_SHADER, e::SH_NODE_TEX_MUSGRAVE_DEPRECATED),
        (e::NTREE_SHADER, e::SH_NODE_BSDF_GLOSSY_LEGACY),
        (e::NTREE_SHADER, e::SH_NODE_SEPRGB_LEGACY),
        (e::NTREE_SHADER, e::SH_NODE_COMBRGB_LEGACY),
        (e::NTREE_GEOMETRY, e::GEO_NODE_TRANSFER_ATTRIBUTE_DEPRECATED),
        (e::NTREE_COMPOSIT, e::CMP_NODE_SPLITVIEWER__DEPRECATED),
        // Last: scripts could still add these in 3.4 and later, and nothing replaces those.
        (e::NTREE_SHADER, e::SH_NODE_MIX_RGB_LEGACY),
    ];
    let mut replaced = 0;
    for (name, file) in &corpus() {
        let (blocks, _) = crate::upgrade::upgraded_blocks(file).unwrap();
        let old = Main::new(file.header.version, file.subversion(), blocks);
        let types = &gone[..gone.len() - usize::from(file.header.version >= 304)];
        let count = |m: &Main<'_>| -> usize {
            let of = |kind, t| nodes::trees_of(m, kind).iter().map(|tree| tree.nodes_of(m, t).len()).sum::<usize>();
            types.iter().map(|&(kind, t)| of(kind, t)).sum()
        };
        replaced += count(&old);
        assert_eq!(count(&upgraded(file).0), 0, "{name}");
    }
    assert!(replaced > 10, "only {replaced} such nodes in the test files");
}

/// Files of before 4.1 with automatic smoothing get one node group, and a modifier with their angle
/// on each object.
#[test]
fn automatic_smoothing_becomes_a_modifier() {
    let mut found = 0;
    for (name, file) in &corpus() {
        let (blocks, _) = crate::upgrade::upgraded_blocks(file).unwrap();
        let old = Main::new(file.header.version, file.subversion(), blocks);
        // `ME_AUTOSMOOTH_LEGACY`.
        let smooth: Vec<usize> =
            old.ids(*b"ME").into_iter().filter(|&m| old.get::<dna::Mesh>(m, 0).unwrap().flag & (1 << 5) != 0).collect();
        let (main, _) = upgraded(file);
        assert!(
            main.ids(*b"ME").iter().all(|&m| main.get::<dna::Mesh>(m, 0).is_none_or(|m| m.flag & (1 << 5) == 0)),
            "{name}"
        );
        if file.header.version >= 401 || smooth.is_empty() {
            continue;
        }
        let groups = main.ids(*b"NT").into_iter().filter(|&n| {
            main.get::<dna::bNodeTree>(n, 0).is_some_and(|t| dna::str_of(&t.id.name).starts_with("NTAuto Smooth"))
        });
        assert!(groups.count() <= 1, "{name}: more than one group");
        for ob in main.ids(*b"OB") {
            found += super::common::modifiers(&main, ob)
                .into_iter()
                .filter_map(|m| main.get::<dna::NodesModifierData>(m, 0))
                .filter(|m| dna::str_of(&m.modifier.name).starts_with("Auto Smooth"))
                .count();
        }
    }
    assert!(found > 0);
}

/// A `char` is unsigned in the original: 200 stays 200 when a step moves it into a wider value.
#[test]
fn chars_above_127_stay_positive() {
    use super::enums as e;
    let mut found = 0;
    for (name, file) in corpus().iter().filter(|(n, _)| n == "v402_nodes_compositor") {
        let mut changed = Vec::new();
        let (blocks, _) = crate::upgrade::upgraded_blocks(file).unwrap();
        let mut main = Main::new(file.header.version, file.subversion(), blocks).with_sdna(&file.sdna);
        for tree in nodes::all_trees(&main) {
            for node in tree.nodes_of(&main, e::CMP_NODE_GLARE) {
                if tree.with_storage::<dna::NodeGlare>(&mut main, node, |g| g.streaks = 200) {
                    changed.push(tree.node(&main, node).unwrap().name);
                }
            }
        }
        super::read_legacy_data(&mut main);
        super::do_versions(&mut main);
        for tree in nodes::all_trees(&main) {
            for node in tree.nodes_of(&main, e::CMP_NODE_GLARE) {
                if !changed.contains(&tree.node(&main, node).unwrap().name) {
                    continue;
                }
                let streaks = tree.input(&main, node, "Streaks").unwrap();
                assert_eq!(tree.value::<dna::bNodeSocketValueInt>(&main, streaks).unwrap().value, 200, "{name}");
                found += 1;
            }
        }
    }
    assert!(found > 0);
}

/// The numbers of modifiers come from their names, read as unsigned bytes.
#[test]
fn names_are_hashed_as_unsigned_bytes() {
    // "\u{c9}" is C3 89.
    assert_eq!(nodes::hash_string("\u{c9}"), (5381 * 33 + 0xc3) * 33 + 0x89);
}

/// Every node type that a step adds by name is in the templates: one that is not would be added bare.
#[test]
fn added_nodes_have_templates() {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/versioning");
    let mut names = std::collections::BTreeSet::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") || path.ends_with("tests.rs") {
            continue;
        }
        let text = std::fs::read_to_string(path).unwrap();
        for call in ["add_node(main, \"", "add_empty(main, \""] {
            names.extend(text.split(call).skip(1).filter_map(|t| t.split('"').next()).map(str::to_owned));
        }
    }
    assert!(names.len() > 30, "{names:?}");
    let missing: Vec<&String> = names.iter().filter(|n| !nodes::has_template(n)).collect();
    assert!(missing.is_empty(), "{missing:?}");
}

/// The types of nodes whose sockets are known, per kind of tree. Fewer of them, or more that are
/// left as the file has them, is a table made wrong.
#[test]
fn node_types_have_their_declarations() {
    let (known, by_node) = super::node_socket::declared();
    assert!(known > KNOWN_DECLARATIONS.0 && by_node < KNOWN_DECLARATIONS.1, "{known} known, {by_node} by node");
}
const KNOWN_DECLARATIONS: (usize, usize) = (500, 200);

/// New data-blocks stand among those of their type by name, and taken names got the smallest number
/// free (the order and names the original gives are compared by tools/round_trip.py).
#[test]
fn new_ids_are_sorted_by_name() {
    let files = corpus();
    let mut seen = 0;
    for (_, file) in files.iter().filter(|(name, _)| name.ends_with("_names")) {
        let (main, _) = upgraded(file);
        let before = file.blocks().iter().filter(|b| &b.code == b"NT\0\0").count();
        let mut names = Vec::new();
        for b in main.into_blocks().iter().filter(|b| &b.code == b"NT\0\0") {
            let name = &b.data[core::mem::offset_of!(dna::ID, name)..];
            names.push(dna::str_of(name).to_ascii_lowercase());
        }
        assert!(names.is_sorted(), "{names:?}");
        seen += names.len() - before;
    }
    assert!(seen >= 6, "{seen} new node groups");
}

/// Files of 4.5 and 5.0 get the inputs the Principled BSDF gained, in its order, with its panels.
#[test]
fn the_principled_bsdf_has_its_new_inputs() {
    use super::enums as e;
    let mut seen = 0;
    for (name, file) in &corpus() {
        let (main, _) = upgraded(file);
        for tree in nodes::trees_of(&main, e::NTREE_SHADER) {
            for node in tree.nodes_of(&main, e::SH_NODE_BSDF_PRINCIPLED) {
                let inputs = tree.sockets(&main, node, nodes::InOut::In);
                assert_eq!(inputs.len(), 34, "{name}");
                let thin = main.get::<dna::bNodeSocket>(inputs[5], 0).unwrap();
                assert_eq!(dna::str_of(&thin.identifier), "Thin Wall", "{name}");
                assert_eq!(tree.node(&main, node).unwrap().num_panel_states, 8, "{name}");
                seen += 1;
            }
        }
    }
    assert!(seen > 20, "{seen} nodes");
}
