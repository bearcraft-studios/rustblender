// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later

//! A property changed, and what is drawn again because of it: update, notifiers, messages and listeners
//! end to end, against what Blender does (`tools/notifiers_reference.py`).

use super::outliner_ops::tests::{lay_out, open};
use super::*;
use editors::screen::draw::{window_drawn, window_paint};
use rna::*;
use serde_json::Value;
use std::collections::BTreeMap;
use std::io::Read as _;
use std::path::Path;
use windowmanager::space::space_type as st;

/// Regions that differ: those that stay undrawn, those drawn without need, those drawn another way. They
/// only go down.
const KNOWN: [usize; 3] = [6, 0, 0];
/// Updates asked for that aren't ported (one more is reached since more changes can be made), and changes
/// that couldn't be made.
const SEAMS: [usize; 2] = [90, 1404];

fn unesc(s: &str) -> String {
    let (mut out, mut chars) = (String::new(), s.chars());
    while let Some(c) = chars.next() {
        out.push(match c {
            '\\' => match chars.next() {
                Some('t') => '\t',
                Some('n') => '\n',
                Some(c) => c,
                None => '\\',
            },
            c => c,
        });
    }
    out
}

fn id(r: &Rna<'_>, of: &Value) -> Res<PointerRna> {
    let (code, name) = (of[0].as_str().unwrap().as_bytes(), of[1].as_str().unwrap());
    let main = r.main()?;
    let is = |at: &DataPtr| main.dna::<dna::ID>(*at).is_ok_and(|i| dna::str_of(&i.name[2..]) == name);
    r.id_pointer_create(main.ids([code[0], code[1]]).into_iter().find(is).ok_or(RnaError::NoData)?)
}

/// Sets a property to a value as the script wrote it down.
fn write_value(r: &mut Rna<'_>, data: &PointerRna, prop: PropId, value: &Value) -> Res<()> {
    let p = r.brna.prop(prop);
    if p.type_ == PROP_POINTER {
        let to = if value.is_null() { PointerRna::default() } else { id(r, value)? };
        return r.pointer_set(data, prop, &to);
    }
    let text = value.as_str().unwrap();
    let parts = || text.split(',').filter(|t| !t.is_empty());
    match p.type_ {
        PROP_BOOLEAN => r.boolean_set_array(data, prop, &parts().map(|t| t == "1").collect::<Vec<_>>()),
        PROP_INT => r.int_set_array(data, prop, &parts().map(|t| t.parse().unwrap()).collect::<Vec<_>>()),
        PROP_FLOAT => {
            let bits = |t: &str| f32::from_bits(u32::from_str_radix(t, 16).unwrap());
            r.float_set_array(data, prop, &parts().map(bits).collect::<Vec<_>>())
        }
        PROP_STRING => r.string_set(data, prop, unesc(text).as_bytes()),
        _ => {
            let items = r.enum_items(data, prop)?.into_owned();
            let find = |t: &str| enum_from_identifier(&items, t).map(|i| items[i].value);
            let new = if p.flag & PROP_ENUM_FLAG != 0 {
                parts().filter_map(find).fold(0, |a, b| a | b)
            } else {
                find(text).ok_or(RnaError::WrongType)?
            };
            r.enum_set(data, prop, new)
        }
    }
}

/// What a script's assignment does: the write, the update when the property asks for one
/// (`RNA_property_update_check`; a button updates and tells the message bus always), and all that follows.
/// Whether the write worked, and the update that isn't ported.
fn set(p: &mut Program, data: &PointerRna, prop: PropId, value: &Value) -> (Res<()>, Option<String>) {
    let mut missing = None;
    let done = p.scripts.s.write(|r| {
        write_value(r, data, prop, value)?;
        if r.property_update_check(data, prop)? {
            missing = r.property_update(data, prop).err().map(|e| e.to_string());
        }
        Ok(())
    });
    p.pull_spaces();
    p.do_notifiers();
    (done, missing)
}

fn set_named(p: &mut Program, data: &PointerRna, prop: &str, value: &Value) {
    let prop = p.scripts.s.brna.struct_find_property(data.type_.unwrap(), prop).unwrap();
    set(p, data, prop, value).0.unwrap();
}

/// Every property that Blender's script could change, there and back.
#[test]
fn changes_draw_what_blender_draws() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let packed = std::fs::read(root.join("tests/data/notifiers.json.gz")).unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(packed.as_slice()).read_to_string(&mut text).unwrap();
    let want: Value = serde_json::from_str(&text).unwrap();
    let results: Vec<Vec<i16>> = serde_json::from_value(want["results"].clone()).unwrap();
    let (mut checks, mut changes, mut wrong) = (0, 0, [0; 3]);
    let mut differ: BTreeMap<String, usize> = BTreeMap::new();
    let (mut updates, mut unwritten): (BTreeMap<String, usize>, BTreeMap<String, usize>) = Default::default();
    for of_set in want["sets"].as_array().unwrap() {
        let mut p = open(&root.join("crates/makesrna/tests/data/v503_everything.blend"));
        p.do_notifiers();
        // What is evaluated decides nothing here, and takes most of the time.
        p.evaluated = None;
        lay_out(&mut p);
        // The object and the tab of the Properties.
        let read = |p: &Program, of: &Value, path: &str| {
            p.scripts.s.read(|r| {
                let id = id(r, of)?;
                if path.is_empty() {
                    return Ok(id);
                }
                let found = r.path_resolve(&id, path)?.ok_or(RnaError::NoData)?;
                Ok(if found.item.is_null() { found.ptr } else { found.item })
            })
        };
        let objects = read(&p, &serde_json::json!(["SC", "Scene"]), "view_layers[0]").unwrap();
        let objects = PointerRna { type_: p.scripts.s.brna.struct_find("LayerObjects"), ..objects };
        set_named(&mut p, &objects, "active", &serde_json::json!(["OB", of_set["active"]]));
        let buttons = p
            .ctx
            .area_refs(p.win)
            .into_iter()
            .find(|a| p.ctx.area(p.win, *a).is_some_and(|a| a.spacetype == st::PROPERTIES));
        let buttons = buttons.unwrap();
        let region = p.ctx.area(p.win, buttons).unwrap().region_of_type(0).unwrap();
        let place = p.place((buttons, region));
        let space = place.space.unwrap();
        p.scripts
            .s
            .write(|r| {
                let ptr =
                    PointerRna::new(place.screen, r.brna.struct_find("SpaceProperties").unwrap(), Data::Dna(space));
                let prop = r.brna.struct_find_property(ptr.type_.unwrap(), "context").unwrap();
                r.enum_set(&ptr, prop, of_set["tab"].as_i64().unwrap() as i32)?;
                r.property_update(&ptr, prop)
            })
            .unwrap();
        p.pull_spaces();
        p.do_notifiers();
        for r in window_paint(&p.ctx, p.win).regions {
            if !(r.spacetype == st::VIEW3D && r.regiontype == 0) {
                p.region_list(&r);
            }
            p.subscribe((r.area, r.region));
        }
        window_drawn(&mut p.ctx, p.win);
        // Blender's regions, by editor and kind.
        let regions: Vec<Option<RegionKey>> = of_set["regions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let mut areas = p.ctx.area_refs(p.win).into_iter();
                let a = areas.find(|a| i64::from(p.ctx.area(p.win, *a).unwrap().spacetype) == r[0])?;
                Some((a, p.ctx.area(p.win, a)?.region_of_type(r[1].as_i64()? as i16)?))
            })
            .collect();
        let names = of_set["regions"].as_array().unwrap();
        for (r, name) in regions.iter().zip(names) {
            assert!(r.is_some(), "no region {name}");
        }
        let place = format!("{} {}", of_set["active"], of_set["tab"]);
        // All found before anything changes, as the script does: changes move and rename what paths name.
        let subjects = of_set["subjects"].as_array().unwrap();
        let found: Vec<_> = subjects.iter().map(|s| read(&p, &s["id"], s["path"].as_str().unwrap())).collect();
        for (s, data) in subjects.iter().zip(found) {
            let path = s["path"].as_str().unwrap();
            let kind = s["type"].as_str().unwrap();
            let all = s["props"].as_array().unwrap();
            let data = match data {
                Ok(d) => d,
                Err(e) => {
                    *unwritten.entry(format!("{} {path}: {e}", s["id"])).or_default() += 2 * all.len();
                    continue;
                }
            };
            for row in all {
                let name = row[0].as_str().unwrap();
                let Some(prop) = p.scripts.s.brna.struct_find_property(data.type_.unwrap(), name) else {
                    *unwritten.entry(format!("no {kind}.{name}")).or_default() += 2;
                    continue;
                };
                for (value, result) in [(&row[1], &row[3]), (&row[2], &row[4])] {
                    if value.as_bool() == Some(false) {
                        continue;
                    }
                    let (done, missing) = set(&mut p, &data, prop, value);
                    if let Err(e) = done {
                        *unwritten.entry(format!("{kind}.{name}: {e}")).or_default() += 1;
                        window_drawn(&mut p.ctx, p.win);
                        continue;
                    }
                    if let Some(m) = &missing {
                        *updates.entry(m.clone()).or_default() += 1;
                    }
                    changes += 1;
                    let theirs = &results[result.as_u64().unwrap() as usize];
                    for ((key, name_of), hers) in regions.iter().zip(names).zip(theirs) {
                        let key = key.unwrap();
                        checks += 1;
                        let ours = p.ctx.region(p.win, key.0, key.1).map_or(0, |r| r.runtime.do_draw);
                        if ours == *hers {
                            continue;
                        }
                        let how = usize::from(ours != 0) + usize::from(ours != 0 && *hers != 0);
                        wrong[how] += 1;
                        let how = ["UNDRAWN", "NEEDLESS", "OTHERWISE"][how];
                        let missing = missing.as_deref().unwrap_or("");
                        let line =
                            format!("{how} {kind}.{name} region {name_of} {hers} ours {ours} ({place}) {missing}");
                        *differ.entry(line).or_default() += 1;
                    }
                    window_drawn(&mut p.ctx, p.win);
                }
            }
        }
    }
    for (l, n) in &differ {
        println!("NDIFF {n} {l}");
    }
    for (l, n) in &updates {
        println!("NUPDATE {n} {l}");
    }
    for (l, n) in &unwritten {
        println!("NUNWRITTEN {n} {l}");
    }
    let [undrawn, needless, otherwise] = wrong;
    let not_made: usize = unwritten.values().sum();
    println!(
        "notifiers: {changes} changes, {checks} checks, {undrawn} undrawn, {needless} drawn needlessly, {otherwise} \
         otherwise; {} updates not ported, {not_made} changes not made",
        updates.len()
    );
    assert!(wrong.iter().zip(KNOWN).all(|(n, k)| *n <= k), "{wrong:?}, known {KNOWN:?}");
    assert!(updates.len() <= SEAMS[0] && not_made <= SEAMS[1], "{} updates, {not_made} changes", updates.len());
    assert!(changes > 5000);
}
