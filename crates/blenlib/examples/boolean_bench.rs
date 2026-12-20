// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! How long exact booleans take: `boolean_bench SHAPES.json [RUNS]`, with the shapes that
//! `tools/boolean_bench.py` wrote and timed in the original. Prints medians in milliseconds, and whether
//! the results are as large as the original's.

use blenlib::Float3;
use blenlib::mesh_boolean::{BoolOpType, Operand, boolean_polygons};
use blenlib::offset_indices::OffsetIndices;
use serde_json::Value;
use std::error::Error;
use std::time::Instant;

struct Shape {
    positions: Vec<Float3>,
    offsets: Vec<i32>,
    corner_verts: Vec<i32>,
    corner_edges: Vec<i32>,
    edges_num: usize,
}

fn read(shape: &Value) -> Result<Shape, Box<dyn Error>> {
    let get = |name: &str| shape.get(name).cloned().unwrap_or(Value::Null);
    let faces: Vec<Vec<i32>> = serde_json::from_value(get("faces"))?;
    let mut offsets = vec![0];
    let mut end = 0;
    for f in &faces {
        end += f.len() as i32;
        offsets.push(end);
    }
    Ok(Shape {
        positions: serde_json::from_value(get("verts"))?,
        offsets,
        corner_verts: faces.concat(),
        corner_edges: serde_json::from_value(get("corner_edges"))?,
        edges_num: serde_json::from_value(get("edges"))?,
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("boolean_bench SHAPES.json [RUNS]")?;
    let runs: usize = args.next().and_then(|r| r.parse().ok()).unwrap_or(5);
    let file: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    for case in file.get("cases").and_then(Value::as_array).ok_or("no cases")? {
        let get = |name: &str| case.get(name).unwrap_or(&Value::Null);
        let shapes = get("shapes").as_array().ok_or("no shapes")?;
        let shapes = shapes.iter().map(read).collect::<Result<Vec<_>, _>>()?;
        let operands: Vec<Operand<'_>> = shapes
            .iter()
            .map(|s| Operand {
                positions: &s.positions,
                faces: OffsetIndices::new(&s.offsets),
                corner_verts: &s.corner_verts,
                corner_edges: &s.corner_edges,
                edges_num: s.edges_num,
                transform: None,
            })
            .collect();
        let op = match get("operation").as_str() {
            Some("INTERSECT") => BoolOpType::Intersect,
            Some("UNION") => BoolOpType::Union,
            _ => BoolOpType::Difference,
        };
        let mut times = Vec::with_capacity(runs);
        let mut size = [0; 2];
        for _ in 0..runs {
            let start = Instant::now();
            let out = boolean_polygons(&operands, op, false, false);
            times.push(start.elapsed().as_secs_f64() * 1e3);
            size = [out.positions.len(), out.face_orig.len()];
        }
        times.sort_by(f64::total_cmp);
        let median = times.get(times.len() / 2).copied().unwrap_or(0.0);
        let same = if serde_json::json!(size) == *get("size") { "as large" } else { "ANOTHER SIZE" };
        println!(
            "{}: ours {median:.1} ms, original {:.1} ms; {size:?} {same}",
            get("name"),
            get("ms").as_f64().unwrap_or(0.0)
        );
    }
    Ok(())
}
