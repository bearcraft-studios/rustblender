// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the 3D view and renders draw, from the depsgraph: [`object_iter`](Depsgraph::object_iter)'s
//! objects and instances, with their evaluated meshes, poses and world matrices, as a
//! [`DisplayScene`] the draw crate takes. The original's draw manager walks the same iterator
//! (`DRW_render_object_iter`); the scene of a file is opened, evaluated and moved to other frames
//! by [`EvaluatedScene`].
//!
//! **Seams:** the evaluated mesh's colour and UV layers aren't drawn yet (the draw crate reads them
//! from the mesh block: an evaluated mesh has none, so vertex colour and texture shading show it
//! in its material colour), nor its custom normals unless the modifiers kept them as the
//! `custom_normal` attribute; objects' colours and materials are the originals', not animated ones.

use crate::depsgraph::{Depsgraph, EvalMode};
use crate::mesh_data_update::EvaluatedMesh;
use crate::parts::Parts;
use crate::query_iter::{DrawObject, ObjectIterSettings};
use crate::rig::EvalPose;
use blenkernel::attribute_storage::{AttrData, AttrValues};
use blenkernel::bmain::{IdRef, Main};
use blenkernel::dna_enums::{BASE_SELECTED, OB_ARMATURE, OB_MESH};
use blenkernel::object::Object as FileObject;
use blenkernel::object_runtime::OB_VISIBLE_SELF;
use blenkernel::scene::{EVALUATED_MESH_KEYS, PosedBone, object_materials, world_color};
use blenkernel::{DisplayObject, DisplayScene, Mesh};
use blenloader::BlendFile;
use bmesh::MeshData;
use rustc_hash::FxHashMap;
use std::sync::Arc;

/// A file's scene, evaluated by a depsgraph of its first view layer.
pub struct EvaluatedScene {
    pub main: Main,
    pub graph: Depsgraph,
}

impl EvaluatedScene {
    /// Reads the IDs of `file` and evaluates its active scene at its current frame. `None` when
    /// it has no scene.
    pub fn new(file: &Arc<BlendFile>, mode: EvalMode) -> Result<Option<EvaluatedScene>, String> {
        let mut main = Main::from_file(file).map_err(|e| e.to_string())?;
        let Some(scene) = main.curscene else { return Ok(None) };
        let Some((layer, _)) = blenkernel::layer::view_layers(&main, scene).next() else { return Ok(None) };
        let mut graph = Depsgraph::new(&main, scene, layer, mode, Parts::default());
        graph.is_active = true;
        graph.tag_on_visible_update(true);
        graph.relations_update(&mut main);
        graph.update_tagged(&mut main);
        Ok(Some(EvaluatedScene { main, graph }))
    }

    /// The scene's current frame, and its first and last (`r.cfra`, `r.sfra`, `r.efra`).
    #[must_use]
    pub fn frames(&self) -> (i32, i32, i32) {
        self.main.own::<dna::Scene>(self.graph.scene).map_or((1, 1, 250), |s| (s.r.cfra, s.r.sfra, s.r.efra))
    }

    /// Moves to another frame and evaluates what changes with it (`BKE_scene_graph_update_for_newframe`).
    pub fn frame_set(&mut self, frame: f32) {
        self.main.scene_frame_set(self.graph.scene, frame);
        self.graph.update_for_newframe(&mut self.main);
    }

    /// The next frame of playback: one on, back to the first after the last.
    pub fn frame_step(&mut self) -> i32 {
        let (cfra, sfra, efra) = self.frames();
        let next = if cfra >= efra { sfra } else { cfra + 1 };
        self.frame_set(next as f32);
        next
    }

    /// What to draw, for the draw crate.
    #[must_use]
    pub fn display_scene(&self, file: &BlendFile) -> DisplayScene {
        display_scene(&self.graph, &self.main, file)
    }
}

/// The block of `file` an original ID is, by its place in the file, else by its name (IDs that
/// versioning rewrote are no longer the file's bytes).
struct Blocks<'f> {
    file: &'f BlendFile,
    by_name: FxHashMap<String, u32>,
}

impl Blocks<'_> {
    fn of(&self, main: &Main, id: IdRef) -> Option<u32> {
        let id = main.id(id)?;
        let at = id.data.block(id.data.addr).and_then(|b| b.in_file()).map(|(f, i)| (std::ptr::eq(&**f, self.file), i));
        match at {
            Some((true, i)) => Some(i),
            _ => self.by_name.get(&id.name).copied(),
        }
    }
}

/// `DisplayScene` of what `graph` evaluated: an entry for each object and each instance the
/// iterator gives that shows itself.
#[must_use]
pub fn display_scene(graph: &Depsgraph, main: &Main, file: &BlendFile) -> DisplayScene {
    let mut by_name = FxHashMap::default();
    for code in [*b"OB", *b"ME", *b"AR", *b"CA", *b"PT", *b"CV", *b"SC"] {
        let prefix = String::from_utf8_lossy(&code).into_owned();
        by_name.extend(file.ids(code).map(|b| (format!("{prefix}{}", b.id_name()), b.index)));
    }
    let blocks = Blocks { file, by_name };
    let mut out = DisplayScene {
        scene: blocks.of(main, graph.scene),
        all_objects: file.ids(*b"OB").filter_map(|b| FileObject::read(b).map(|o| (b.index, o))).collect(),
        ..DisplayScene::default()
    };
    out.world_color =
        out.scene.and_then(|s| file.block(s)).and_then(|b| b.first()).map_or([0.05; 3], |s| world_color(&s));
    let active = main.layer_bases(graph.scene, graph.view_layer).active;
    let mut materials = FxHashMap::default();
    for shown in graph.object_iter(main, ObjectIterSettings::RENDER_ENGINE) {
        if let Some(block) = blocks.of(main, shown.ob)
            && let Some(o) = display_object(graph, main, &blocks, &shown, block, active, &mut out, &mut materials)
        {
            out.objects.push(o);
        }
    }
    // Every object's evaluated place, for cameras and what they focus on.
    for (id_node, node) in (0u32..).zip(&graph.id_nodes) {
        if node.code != *b"OB" {
            continue;
        }
        if let (Some(block), Some(e)) = (blocks.of(main, node.id), graph.eval(id_node)) {
            out.evaluated_worlds.insert(block, e.object.object_to_world);
        }
    }
    let camera = main.own::<dna::Scene>(graph.scene).and_then(|s| main.find(s.camera));
    out.camera = camera.and_then(|c| {
        let block = blocks.of(main, c)?;
        let data = out.all_objects.get(&block)?.data;
        Some((out.evaluated_worlds.get(&block).copied()?, data))
    });
    out
}

fn display_object(
    graph: &Depsgraph,
    main: &Main,
    blocks: &Blocks<'_>,
    shown: &DrawObject,
    block: u32,
    active: Option<IdRef>,
    out: &mut DisplayScene,
    materials: &mut FxHashMap<u32, Vec<blenkernel::material::MaterialDisplay>>,
) -> Option<DisplayObject> {
    if shown.visibility & OB_VISIBLE_SELF == 0 {
        return None;
    }
    let ob = main.own::<dna::Object>(shown.ob)?;
    let original = out.all_objects.get(&block)?;
    let name = original.name.clone();
    let materials = materials.entry(block).or_insert_with(|| object_materials(blocks.file, original)).clone();
    let eval = graph.eval(shown.id_node)?;
    let data_eval = eval.object.data_eval.as_ref();
    let kind = i64::from(ob.r#type);
    let mut mesh = None;
    if kind == i64::from(OB_MESH)
        && let Some(changed) = EvaluatedMesh::of(data_eval).and_then(EvaluatedMesh::changed)
    {
        let key = EVALUATED_MESH_KEYS | shown.id_node;
        out.evaluated_meshes.entry(key).or_insert_with(|| Arc::new(display_mesh(changed, key, name.clone())));
        mesh = Some(key);
    }
    let pose = (kind == i64::from(OB_ARMATURE)).then(|| EvalPose::of(data_eval)).flatten().map(|p| {
        let pose = p.pose.view();
        pose.channels
            .iter()
            .map(|c| PosedBone { name: c.name.clone(), pose_mat: c.pose_mat, head: c.pose_head, tail: c.pose_tail })
            .collect::<Arc<[PosedBone]>>()
    });
    Some(DisplayObject {
        object: block,
        name,
        kind,
        data: shown.ob_data.and_then(|d| blocks.of(main, d)),
        world: shown.object_to_world,
        materials,
        selected: shown.base_flag & BASE_SELECTED != 0,
        active: shown.dupli.is_none() && active == Some(shown.ob),
        mesh,
        pose,
    })
}

/// One value per element: a single value stands for all `n`.
fn per_element<T: Clone>(data: &AttrData<'_>, values: &[T], n: usize) -> Vec<T> {
    match data {
        AttrData::Array(_) => values.to_vec(),
        AttrData::Single(_) => values.first().map_or_else(Vec::new, |v| vec![v.clone(); n]),
    }
}

/// An evaluated mesh as the draw crate reads meshes.
fn display_mesh(m: &MeshData, key: u32, name: String) -> Mesh<'static> {
    let faces = m.face_offsets.len().saturating_sub(1);
    let corners = m.corner_verts.len();
    let data = |name: &str| m.attributes.lookup(name).map(|a| &a.data);
    let flags = |name: &str, n: usize| match data(name) {
        Some(d @ AttrData::Array(AttrValues::Bool(v)) | d @ AttrData::Single(AttrValues::Bool(v))) => {
            Some(per_element(d, v, n).into_iter().map(|b| b != 0).collect())
        }
        _ => None,
    };
    Mesh {
        name,
        block: key,
        positions: m.positions.clone().into(),
        edges: m.edges.clone().into(),
        face_offsets: m.face_offsets.clone().into(),
        corner_verts: m.corner_verts.clone().into(),
        corner_edges: m.corner_edges.clone().into(),
        sharp_faces: flags("sharp_face", faces),
        material_indices: match data("material_index") {
            Some(d @ AttrData::Array(AttrValues::Int32(v)) | d @ AttrData::Single(AttrValues::Int32(v))) => {
                Some(per_element(d, v, faces).into())
            }
            _ => None,
        },
        materials: Vec::new(),
        sharp_edges: flags("sharp_edge", m.edges.len()),
        custom_normals: match data("custom_normal") {
            Some(d @ AttrData::Array(AttrValues::Int16_2D(v)) | d @ AttrData::Single(AttrValues::Int16_2D(v))) => {
                Some(per_element(d, v, corners).into())
            }
            _ => None,
        },
        format: blenkernel::mesh::MeshFormat::Attributes,
    }
}
