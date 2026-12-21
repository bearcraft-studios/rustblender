// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The Subsurf modifier that is last in the stack leaves its subdivision to the draw code
//! (`MOD_subsurf.cc`'s `modify_mesh`), where "last" means the last modifier that is on in the modes the mesh
//! is evaluated for: Realtime, and Editmode too for an object in edit mode
//! (`BKE_subsurf_modifier_eval_required_mode`). The mesh is the cube with byte colours and a Subsurf
//! modifier of `tools/depsgraph_picture_reference.py`.

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use blenkernel::bmain::Main;
use blenloader::BlendFile;
use depsgraph::mesh_data_update::EvaluatedMesh;
use depsgraph::parts::Parts;
use depsgraph::{Depsgraph, EvalMode};
use dna::ModifierData;
use std::path::PathBuf;
use std::sync::Arc;

const OB_MODE_EDIT: i32 = 1;
const MODE_EDITMODE: u32 = 4;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/data").join(name)
}

/// The cube evaluated with its object in `object_mode`, and its Subsurf modifier's mode flags `modifier_mode`:
/// its faces, and whether the draw code has colours to spread (the modifier ran last, as the draw code's).
fn evaluate(object_mode: i32, modifier_mode: Option<u32>) -> (usize, bool) {
    let file = Arc::new(BlendFile::open(data("v503_graph_attrs_vertex.blend")).unwrap());
    let mut main = Main::from_file(&file).unwrap();
    let ob = *main.ids(*b"OB").iter().find(|id| main.id(**id).unwrap().name.ends_with("PaintedSubsurf")).unwrap();
    main.edit(ob, |id| {
        let at = id.addr;
        let mut o: dna::Object = bytemuck::pod_read_unaligned(&id.bytes_at(at).unwrap()[..size_of::<dna::Object>()]);
        o.mode = object_mode;
        id.bytes_at_mut(at).unwrap()[..size_of::<dna::Object>()].copy_from_slice(bytemuck::bytes_of(&o));
        if let Some(mode) = modifier_mode {
            let md_at = id.list::<ModifierData>(o.modifiers).next().unwrap().0;
            let bytes = &mut id.bytes_at_mut(md_at).unwrap()[..size_of::<ModifierData>()];
            let mut md: ModifierData = bytemuck::pod_read_unaligned(bytes);
            md.mode = mode;
            bytes.copy_from_slice(bytemuck::bytes_of(&md));
        }
    })
    .unwrap();
    let scene = main.curscene.unwrap();
    let (layer, _) = blenkernel::layer::view_layers(&main, scene).next().unwrap();
    let mut graph = Depsgraph::new(&main, scene, layer, EvalMode::Viewport, Parts::default());
    graph.is_active = true;
    graph.tag_on_visible_update(true);
    graph.relations_update(&mut main);
    graph.update_tagged(&mut main);
    let e = graph.evaluated(ob).unwrap();
    let mesh = EvaluatedMesh::of(e.object.data_eval.as_ref()).unwrap();
    let faces = mesh.changed().map_or(0, |m| m.face_offsets.len().saturating_sub(1));
    (faces, mesh.gpu_subdiv_color.is_some())
}

#[test]
fn edit_mode_asks_the_modifiers_that_are_on_in_edit_mode() {
    let on: u32 = 1 | 2;
    // Object mode: the modifier is on (Realtime and Render), whatever it says about edit mode.
    assert_eq!(evaluate(0, Some(on)), (24, true), "object mode: the cube is subdivided, its colours spread");
    // Edit mode, the modifier shows there: still the last that runs.
    assert_eq!(evaluate(OB_MODE_EDIT, Some(on | MODE_EDITMODE)), (24, true), "edit mode, shown there");
    // Edit mode, the modifier is not shown there: it does not run, and nothing is left to the draw code.
    assert_eq!(evaluate(OB_MODE_EDIT, Some(on)), (0, false), "edit mode, off there: no modifier runs");
}
