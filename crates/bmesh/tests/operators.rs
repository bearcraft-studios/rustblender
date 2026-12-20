// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Every ported operator on the test meshes, compared with what Blender 5.3.1 made of them
//! (`tests/data/v503_bmesh_ops.json.gz`, from `tools/bmesh_reference.py ... ops`): elements in
//! order, positions, normals, every attribute, the output slots and the selection history.
//!
//! `BMESH_OPS=name,name` picks operators, `BMESH_SHOW=n` prints the first `n` differences of each, and
//! `BMESH_REFERENCE=file` reads another file than the one in the repository.

// `clippy.toml` lets tests unwrap and index; these are their helpers.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]

mod common;

use blenlib::math_matrix::Float4x4;
use bmesh::bmesh_class::{BM_EDGE, BM_FACE, BM_VERT, BMesh, EdgeId, Elem, FaceId, LoopId, VertId};
use bmesh::bmesh_error::ErrorLevel;
use bmesh::bmesh_mods::EdgeRotateCheck;
use bmesh::bmesh_operators::{MapValue, SlotMap, SlotValue, Slots};
use bmesh::{BMOperator, FromMeshParams, MeshData};
use common::{Diff, Report, compare_mesh, compare_unordered, fixture, floats, ints, load_mesh, normal_eps};
use serde_json::Value;
use std::collections::BTreeMap;

// Arguments and results.

struct Tables {
    verts: Vec<VertId>,
    edges: Vec<EdgeId>,
    faces: Vec<FaceId>,
}

impl Tables {
    fn new(bm: &BMesh) -> Self {
        Self { verts: bm.verts.ids().collect(), edges: bm.edges.ids().collect(), faces: bm.faces.ids().collect() }
    }

    fn at(&self, kind: &str, i: usize) -> Elem {
        match kind {
            "v" => self.verts[i].into(),
            "e" => self.edges[i].into(),
            _ => self.faces[i].into(),
        }
    }

    /// An element by its name in the fixture, such as `v3`.
    fn named(&self, name: &str) -> Elem {
        self.at(&name[..1], name[1..].parse().unwrap())
    }

    fn geom(&self, v: &Value) -> Vec<Elem> {
        let mut out = Vec::new();
        for (kind, n) in [("v", self.verts.len()), ("e", self.edges.len()), ("f", self.faces.len())] {
            match &v[kind] {
                Value::Null => {}
                Value::String(_) => out.extend((0..n).map(|i| self.at(kind, i))),
                list => out.extend(ints(list).iter().map(|&i| self.at(kind, i as usize))),
            }
        }
        out
    }
}

fn matrix(v: &Value) -> Float4x4 {
    let rows: Vec<f32> = v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect();
    let n = if rows.len() == 9 { 3 } else { 4 };
    let mut m = [[0.0; 4]; 4];
    m[3][3] = 1.0;
    for (i, &x) in rows.iter().enumerate() {
        m[i % n][i / n] = x;
    }
    Float4x4(m)
}

fn set_slot(s: &mut Slots, t: &Tables, name: &str, v: &Value) {
    let ok = match v {
        Value::Bool(b) => {
            s.set_bool(name, *b);
            true
        }
        Value::String(item) => s.set_enum(name, item),
        Value::Number(n) => {
            if matches!(s.value(name), Some(SlotValue::Float(_))) {
                s.set_float(name, n.as_f64().unwrap() as f32);
            } else {
                s.set_int(name, n.as_i64().unwrap() as i32);
            }
            true
        }
        Value::Array(v) => {
            s.set_vec(name, [0, 1, 2].map(|i| v[i].as_f64().unwrap() as f32));
            true
        }
        Value::Object(o) => {
            let (kind, v) = o.iter().next().unwrap();
            match kind.as_str() {
                "geom" => s.set_elems(name, t.geom(v)),
                "one" => s.set_elems(name, t.geom(v)),
                "mat" => s.set_mat4(name, matrix(v)),
                "set" => {
                    let mut map = SlotMap::default();
                    t.geom(v).into_iter().for_each(|e| map.insert(e, MapValue::Empty));
                    s.set_map(name, map);
                }
                "flags" => {
                    let mut all = 0;
                    for item in v.as_array().unwrap() {
                        assert!(s.set_enum(name, item.as_str().unwrap()), "{name} has no {item}");
                        all |= s.int(name);
                    }
                    s.set_int(name, all);
                }
                "map" => {
                    let mut map = SlotMap::default();
                    for pair in v.as_array().unwrap() {
                        let value = pair[1].as_str().map_or_else(
                            || MapValue::Float(pair[1].as_f64().unwrap() as f32),
                            |e| MapValue::Elem(t.named(e)),
                        );
                        map.insert(t.named(pair[0].as_str().unwrap()), value);
                    }
                    s.set_map(name, map);
                }
                _ => panic!("argument {kind}"),
            }
            true
        }
        Value::Null => false,
    };
    assert!(ok && s.exists(name), "argument {name} is not {v}");
}

fn name_of(bm: &BMesh, e: Elem) -> String {
    let (kind, live) = match e {
        Elem::Vert(v) => ("v", bm.verts.contains(v)),
        Elem::Edge(e) => ("e", bm.edges.contains(e)),
        Elem::Face(f) => ("f", bm.faces.contains(f)),
        Elem::Loop(l) => ("l", bm.loops.contains(l)),
    };
    if live { format!("{kind}{}", bm.head(e).index) } else { format!("{kind}x") }
}

fn names(bm: &BMesh, list: &[Elem]) -> String {
    list.iter().map(|&e| name_of(bm, e)).collect::<Vec<_>>().join(" ")
}

type Out = Vec<(String, Vec<Elem>)>;

/// The functions of `bmesh.utils`, with their checks.
fn utils_call(bm: &mut BMesh, op: &str, args: &Value) -> Result<Out, &'static str> {
    let t = Tables::new(bm);
    let elem = |name: &str| t.named(args[name].as_str().unwrap());
    let vert = |name: &str| elem(name).vert().unwrap();
    let edge = |name: &str| elem(name).edge().unwrap();
    let face = |name: &str| elem(name).face().unwrap();
    let fac = || args["fac"].as_f64().unwrap() as f32;
    let one = |kind: &str, e: Option<Elem>| vec![(kind.to_owned(), e.into_iter().collect())];
    Ok(match op {
        "edge_split" => {
            let (v, e) = bm.edge_split(edge("e"), vert("v"), fac());
            vec![("e".into(), vec![e.into()]), ("v".into(), vec![v.into()])]
        }
        "edge_rotate" => {
            let e = bm.edge_rotate(edge("e"), args["ccw"].as_bool().unwrap(), EdgeRotateCheck::default());
            one("e", e.map(Elem::Edge))
        }
        "face_split" => {
            let f = face("f");
            let l_a = bm.face_vert_share_loop(f, vert("a")).unwrap();
            let l_b = bm.face_vert_share_loop(f, vert("b")).unwrap();
            let cos: Vec<[f32; 3]> = args["coords"].as_array().map_or_else(Vec::new, |v| {
                v.iter().map(|c| [0, 1, 2].map(|i| c[i].as_f64().unwrap() as f32)).collect()
            });
            let got = if cos.is_empty() {
                bm.face_split(f, l_a, l_b, None, true)
            } else {
                bm.face_split_n(f, l_a, l_b, &cos, None)
            };
            let Some((f, l)) = got else { return Err("couldn't split the face") };
            vec![("f".into(), vec![f.into()]), ("e".into(), vec![bm.loops[l].e.into()])]
        }
        "face_join" => {
            let faces: Vec<FaceId> = ints(&args["faces"]).iter().map(|&i| t.faces[i as usize]).collect();
            let f = bm.faces_join(&faces, true, None);
            one("f", f.map(Elem::Face))
        }
        "face_flip" => {
            bm.face_normal_flip(face("f"));
            Vec::new()
        }
        "vert_collapse_edge" | "vert_collapse_faces" => {
            let (e, v) = (edge("e"), vert("v"));
            if bm.vert_edge_count_is_over(v, 2) {
                return Err("vert has more than 2 connected edges");
            }
            let e = if op == "vert_collapse_edge" {
                bm.vert_collapse_edge(e, v, true, true, true)
            } else {
                bm.vert_collapse_faces(e, v, fac(), true, true, true, true)
            };
            let Some(e) = e else { return Err("no new edge created") };
            one("e", Some(e.into()))
        }
        "vert_dissolve" => {
            let ok = bm.vert_dissolve(vert("v"));
            vec![(if ok { "ok" } else { "no" }.into(), Vec::new())]
        }
        "vert_separate" => {
            let edges: Vec<EdgeId> = ints(&args["edges"]).iter().map(|&i| t.edges[i as usize]).collect();
            let verts = bm.vert_separate(vert("v"), &edges, false);
            vec![("v".into(), verts.into_iter().map(Elem::Vert).collect())]
        }
        "vert_splice" => {
            let (v, into) = (vert("v"), vert("into"));
            if bm.edge_exists(v, into).is_some() {
                return Err("verts cannot share an edge");
            }
            if bm.vert_pair_share_face_check(v, into) {
                return Err("verts cannot share a face");
            }
            bm.vert_splice(into, v);
            Vec::new()
        }
        "loop_separate" | "face_vert_separate" => {
            let l: LoopId = if op == "loop_separate" {
                let at = ints(&args["loop"]);
                bm.loops_of_face(t.faces[at[0] as usize]).nth(at[1] as usize).unwrap()
            } else {
                bm.face_vert_share_loop(face("f"), vert("v")).unwrap()
            };
            let old = bm.loops[l].v;
            let new = bm.face_loop_separate(l);
            one("v", (new != old).then_some(new.into()))
        }
        "normal_update" => {
            bm.normals_update();
            Vec::new()
        }
        "select_flush_mode" => {
            let mode = match args["mode"][0].as_str().unwrap() {
                "VERT" => 1,
                "EDGE" => 2,
                _ => 4,
            };
            bm.selectmode = mode;
            bm.select_mode_flush();
            Vec::new()
        }
        "select_verts" => {
            let list = ints(&args["verts"]);
            for (i, &v) in t.verts.iter().enumerate() {
                bm.vert_select_set(v, list.contains(&(i as i32)));
            }
            bm.select_flush_from_verts(true);
            Vec::new()
        }
        "remove" => {
            for name in args["order"].as_array().unwrap() {
                match t.named(name.as_str().unwrap()) {
                    Elem::Vert(v) if bm.verts.contains(v) => bm.vert_kill(v),
                    Elem::Edge(e) if bm.edges.contains(e) => bm.edge_kill(e),
                    Elem::Face(f) if bm.faces.contains(f) => bm.face_kill(f),
                    _ => {}
                }
            }
            Vec::new()
        }
        _ => panic!("no {op}"),
    })
}

/// Runs a case; `None` if its operator isn't ported.
fn run(case: &Value, mesh: &MeshData) -> Option<Diff> {
    let op_name = case["op"].as_str().unwrap();
    let mut bm = BMesh::default();
    bm.selectmode = 1;
    bm.from_mesh(mesh, &FromMeshParams::default()).unwrap();
    let mut d = Diff::default();
    let their_err = case.get("err").and_then(Value::as_str);
    let mut ours_err = None;
    let mut slots: Vec<(String, Vec<Elem>)> = Vec::new();
    let mut maps: Vec<(String, SlotMap)> = Vec::new();
    if let Some(util) = op_name.strip_prefix("utils.") {
        match utils_call(&mut bm, util, &case["args"]) {
            Ok(out) => slots = out,
            Err(e) => ours_err = Some(e.to_owned()),
        }
    } else {
        let mut op = BMOperator::new(op_name).unwrap();
        if !op.is_ported() {
            return None;
        }
        let t = Tables::new(&bm);
        for (name, v) in case["args"].as_object().unwrap() {
            set_slot(&mut op.slots_in, &t, name, v);
        }
        bm.op_exec(&mut op);
        // Python doesn't hear of the lesser ones.
        if bm.error_occurred_at_level(ErrorLevel::Fatal) {
            ours_err = bm.error_pop().map(|e| e.msg);
        }
        for slot in op.slots_out.types() {
            let name = slot.name.strip_suffix(".out").unwrap_or(slot.name).to_owned();
            match op.slots_out.value(slot.name) {
                Some(SlotValue::Map(m)) => maps.push((name, m.clone())),
                Some(SlotValue::Elems(_)) => slots.push((name, op.slots_out.elems(slot.name).to_vec())),
                _ => {}
            }
        }
    }
    d.checks += 2;
    if let Err(e) = bm.validate() {
        d.wrong.push(format!("the structure's own links: {e}"));
    }
    if their_err.is_some() != ours_err.is_some() {
        d.wrong.push(format!("error {ours_err:?}, Blender {their_err:?}"));
    }
    bm.elem_index_ensure(BM_VERT | BM_EDGE | BM_FACE);
    let ours = bm.to_mesh();
    if case.get("u").is_some() {
        compare_unordered(&mut d, &ours, &case["mesh"]);
        return Some(d);
    }
    let vn: Vec<f32> = bm.verts.ids().flat_map(|v| bm.verts[v].no).collect();
    let fn_: Vec<f32> = bm.faces.ids().flat_map(|f| bm.faces[f].no).collect();
    compare_mesh(&mut d, &ours, &case["mesh"]);
    let (face_eps, vert_eps) = normal_eps(&ours);
    d.normals("vertex normals", &vn, &floats(&case["vn"]), &vert_eps);
    d.normals("face normals", &fn_, &floats(&case["fn"]), &face_eps);
    d.text("selection history", &names(&bm, &bm.selected), case["h"].as_str().unwrap());
    let theirs = &case["out"];
    if op_name == "utils.vert_dissolve" {
        d.equal("dissolved", &[i32::from(slots[0].0 == "ok")], &[theirs["ok"].as_i64().unwrap() as i32]);
    } else if their_err.is_none() {
        for (name, elems) in &slots {
            d.text(&format!("output {name}"), &names(&bm, elems), theirs[name].as_str().unwrap_or("nothing"));
        }
    }
    for (name, map) in &maps {
        let mut ours: Vec<[String; 2]> = map
            .iter()
            .map(|(k, v)| {
                let value = match v {
                    MapValue::Elem(e) => name_of(&bm, e),
                    v => format!("{v:?}"),
                };
                [name_of(&bm, k), value]
            })
            .collect();
        ours.sort();
        let of = |p: &Value| [0, 1].map(|i| p[i].as_str().unwrap_or("?").to_owned());
        let mut them: Vec<[String; 2]> = theirs[name].as_array().unwrap().iter().map(of).collect();
        them.sort();
        d.equal(&format!("output {name}"), &ours, &them);
    }
    Some(d)
}

#[test]
fn operators_as_blender() {
    let doc = fixture("BMESH_REFERENCE", "v503_bmesh_ops.json.gz");
    let only = std::env::var("BMESH_OPS").ok();
    let meshes: BTreeMap<&str, MeshData> =
        doc["meshes"].as_object().unwrap().iter().map(|(k, v)| (k.as_str(), load_mesh(v))).collect();
    let mut report = Report::new("BMESH_SHOW");
    for (n, case) in doc["cases"].as_array().unwrap().iter().enumerate() {
        let op = case["op"].as_str().unwrap();
        if only.as_ref().is_some_and(|o| !o.split(',').any(|x| x == op)) {
            continue;
        }
        let input = case["in"].as_str().unwrap();
        let got = std::panic::catch_unwind(|| run(case, &meshes[input]));
        report.add(op, &format!("case {n} on {input}"), &case["args"], got);
    }
    assert_eq!(report.finish(), 0, "differences to Blender");
}
