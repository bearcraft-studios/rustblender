// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the tests against the original's Python share: files, what is active, and values as text.

use rna::*;
use std::mem::offset_of;

/// How many items of each collection are gone into.
pub const ITEMS: usize = 4;
pub const DEPTH: usize = 8;
/// How many items of a collection are looked through for types not seen among the first.
pub const MOST: usize = 2000;

pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

/// A test file with the versioning steps ported, as data RNA reads.
pub fn load(name: &str) -> FileData {
    let of_crate = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let here = of_crate.join(format!("tests/data/{name}.blend"));
    let blend = if here.exists() { here } else { of_crate.join(format!("../../tests/data/{name}.blend")) };
    let file = blenloader::BlendFile::open(&blend).unwrap();
    let (blocks, _) = blenloader::upgrade::upgraded_blocks(&file).unwrap();
    let mut main = blenloader::bmain::Main::new(file.header.version, file.subversion(), blocks);
    blenloader::versioning::read_legacy_data(&mut main);
    blenloader::versioning::do_versions(&mut main);
    FileData::new(&main.into_blocks())
}

/// What is active in the first window, as in the original without a screen.
pub fn context(rna: &Rna) -> ContextPointers {
    let main = rna.main().unwrap();
    let mut c = ContextPointers { window_manager: main.ids(*b"WM").first().copied(), ..ContextPointers::default() };
    let at = |p: DataPtr, offset: usize| main.follow(p.offset(offset)).unwrap();
    c.window = c.window_manager.and_then(|w| at(w, offset_of!(dna::wmWindowManager, windows)));
    let Some(window) = c.window else { return c };
    c.scene = at(window, offset_of!(dna::wmWindow, scene));
    c.screen = at(window, offset_of!(dna::wmWindow, screen));
    let wanted = dna::str_of(&main.dna::<dna::wmWindow>(window).unwrap().view_layer_name).into_owned();
    let mut layer = c.scene.and_then(|s| at(s, offset_of!(dna::Scene, view_layers)));
    c.view_layer = layer;
    while let Some(l) = layer {
        if dna::str_of(&main.dna::<dna::ViewLayer>(l).unwrap().name) == wanted {
            c.view_layer = Some(l);
        }
        layer = at(l, 0);
    }
    let base = c.view_layer.and_then(|l| at(l, offset_of!(dna::ViewLayer, basact)));
    c.object = base.and_then(|b| at(b, offset_of!(dna::Base, object)));
    c
}

/// A value as `tools/dump_values.py` writes it.
pub fn value(rna: &Rna, ptr: &PointerRna, id: PropId) -> Res<String> {
    let p = rna.brna.prop(id);
    fn all<T>(array: bool, v: Vec<T>, one: impl Fn(T) -> String) -> String {
        if array && v.len() > 64 {
            return format!("{} values", v.len());
        }
        v.into_iter().map(one).collect::<Vec<_>>().join(",")
    }
    Ok(match p.type_ {
        PROP_BOOLEAN => all(p.is_array(), rna.boolean_get_array(ptr, id)?, |v| i32::from(v).to_string()),
        PROP_INT => all(p.is_array(), rna.int_get_array(ptr, id)?, |v| v.to_string()),
        PROP_FLOAT => all(p.is_array(), rna.float_get_array(ptr, id)?, |v| format!("{:08x}", v.to_bits())),
        PROP_STRING => esc(&rna.string_get(ptr, id)?),
        _ => {
            let items = rna.enum_items(ptr, id)?;
            let v = rna.enum_get(ptr, id)?;
            if p.flag & PROP_ENUM_FLAG != 0 {
                let mut on = enum_bitflag_identifiers(&items, v);
                on.sort_unstable();
                on.join(",")
            } else {
                enum_from_value(&items, v).map_or(String::new(), |i| items[i].identifier.to_string())
            }
        }
    })
}
