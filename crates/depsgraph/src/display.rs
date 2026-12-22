// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the 3D view and renders draw, from the depsgraph: [`object_iter`](Depsgraph::object_iter)'s
//! objects and instances, with their evaluated meshes, poses and world matrices, as a
//! [`DisplayScene`] the draw crate takes. The original's draw manager walks the same iterator
//! (`DRW_render_object_iter`); the scene of a file is opened, evaluated and moved to other frames
//! by [`EvaluatedScene`].
//!
//! The original keeps what it draws of a mesh with the evaluated mesh (`Mesh::runtime->batch_cache`), and
//! the evaluation that makes another mesh drops it (`BKE_mesh_batch_cache_dirty_tag`). Here an evaluated
//! mesh has a number of its own, which its extracted arrays and its buffers are found by, for as long as
//! the depsgraph keeps that very mesh ([`ShownMeshes`]).
//!
//! The evaluated mesh's colour attributes and UV maps, the objects' colours and the materials' values
//! are the evaluated ones' (animated ones included); a bone shape's `custom_tx` finds its channel in the
//! evaluated pose (draw's `overlay_bone`).
//!
//! The material of each slot is `BKE_object_material_get_eval`'s: the evaluated object's own, else the
//! slot of its evaluated data (a Boolean in Transfer mode brings its operand's materials).
//!
//! **Seams:** an evaluated mesh's custom normals unless the modifiers kept them as the `custom_normal`
//! attribute; the bone overlay in edit mode with the graph; the evaluated edit mesh's materials of a mesh in
//! edit mode (`get_evaluated_object_data_with_materials`); Grease Pencil's materials.

use crate::builder::eval_copy_is_needed;
use crate::builder::lookup::data_materials;
use crate::depsgraph::{Depsgraph, EvalMode};
use crate::mesh_data_update::{EvaluatedMesh, gpu_subdiv_written, mesh_data_of};
use crate::parts::Parts;
use crate::query_iter::{DrawObject, ObjectIterSettings};
use crate::rig::{EvalCurveData, EvalPose};
use blenkernel::attribute_storage::{AttrData, AttrValues, Attribute};
use blenkernel::bmain::{IdData, IdRef, Main};
use blenkernel::dna_enums::{
    BASE_SELECTED, OB_ARMATURE, OB_CURVES_LEGACY, OB_EMPTY, OB_FONT, OB_MBALL, OB_MESH, OB_MODE_EDIT, OB_SURF,
};
use blenkernel::material::MaterialDisplay;
use blenkernel::mesh_data::{Geometry, mesh_of_geometry};
use blenkernel::object::{Object as FileObject, material_count_eval, material_get_eval};
use blenkernel::object_runtime::{EvalData, OB_VISIBLE_SELF};
use blenkernel::scene::{EVALUATED_MESH_KEYS, EvaluatedAttributes, EvaluatedId, PosedBone, object_color};
use blenkernel::{DisplayObject, DisplayScene, Mesh};
use blenloader::BlendFile;
use bmesh::MeshData;
use dna::Ptr;
use rustc_hash::FxHashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

/// A file's scene, evaluated by a depsgraph of its first view layer.
pub struct EvaluatedScene {
    pub main: Main,
    pub graph: Depsgraph,
    file: Arc<BlendFile>,
    /// The block of the file each original ID was read from, and the file's objects.
    blocks: FxHashMap<IdRef, u32>,
    all_objects: Arc<FxHashMap<u32, FileObject>>,
    meshes: ShownMeshes,
}

/// What an evaluated mesh was made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum MeshSource {
    /// The evaluated data of an object, by where it is.
    Object(usize),
    /// A mesh without modifiers that was written to since the file was read, and the evaluation that
    /// copied it.
    Edited(IdRef, u64),
}

struct ShownMesh {
    /// Its key in [`DisplayScene::evaluated_meshes`]: never another mesh's.
    key: u32,
    /// Kept so that nothing else can be where it is.
    _source: Option<Arc<dyn EvalData>>,
    mesh: Arc<Mesh<'static>>,
    attributes: Arc<EvaluatedAttributes>,
}

/// The evaluated meshes shown last, which are taken again while the depsgraph has no others.
#[derive(Default)]
struct ShownMeshes {
    shown: FxHashMap<MeshSource, ShownMesh>,
    /// The data of the meshes as they were read. One that isn't its mesh's any more was edited.
    in_file: FxHashMap<IdRef, IdData>,
}

impl ShownMeshes {
    /// The key of the mesh made of `source`, put in the scene; `make` is asked when it isn't there yet.
    fn show(
        &mut self,
        out: &mut DisplayScene,
        source: MeshSource,
        data: Option<&Arc<dyn EvalData>>,
        make: impl FnOnce(u32) -> (Mesh<'static>, EvaluatedAttributes),
    ) -> u32 {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let m = self.shown.entry(source).or_insert_with(|| {
            let key = EVALUATED_MESH_KEYS | NEXT.fetch_add(1, Ordering::Relaxed);
            let (mesh, attributes) = make(key);
            ShownMesh { key, _source: data.cloned(), mesh: Arc::new(mesh), attributes: Arc::new(attributes) }
        });
        out.evaluated_meshes.entry(m.key).or_insert_with(|| Arc::clone(&m.mesh));
        out.evaluated_attributes.entry(m.key).or_insert_with(|| Arc::clone(&m.attributes));
        m.key
    }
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
        let blocks = blocks_of_ids(file, &main);
        let all_objects = file.ids(*b"OB").filter_map(|b| FileObject::read(b).map(|o| (b.index, o))).collect();
        let in_file = main.ids(*b"ME").iter().filter_map(|m| Some((*m, main.id(*m)?.data.clone()))).collect();
        let meshes = ShownMeshes { in_file, ..ShownMeshes::default() };
        let file = Arc::clone(file);
        Ok(Some(EvaluatedScene { main, graph, file, blocks, all_objects: Arc::new(all_objects), meshes }))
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

    /// What to draw, for the draw crate: an entry for each object and each instance the iterator gives
    /// that shows itself. Meshes that weren't evaluated again since the last time keep their keys.
    #[must_use]
    pub fn display_scene(&mut self) -> DisplayScene {
        let EvaluatedScene { main, graph, file, blocks, all_objects, meshes } = self;
        let blocks = Blocks { file, blocks };
        let mut out = DisplayScene {
            scene: blocks.of(graph.scene),
            all_objects: Arc::clone(all_objects),
            ..DisplayScene::default()
        };
        display_scene(graph, main, &blocks, meshes, &mut out);
        meshes.shown.retain(|_, m| out.evaluated_meshes.contains_key(&m.key));
        out
    }
}

/// The block of `file` each ID just read is, by its place in the file, else by its name (IDs that
/// versioning rewrote are no longer the file's bytes).
fn blocks_of_ids(file: &Arc<BlendFile>, main: &Main) -> FxHashMap<IdRef, u32> {
    let mut by_name: FxHashMap<[u8; 2], FxHashMap<String, u32>> = FxHashMap::default();
    let mut out = FxHashMap::default();
    for (r, id) in main.all_ids() {
        let at = id.data.block(id.data.addr).and_then(|b| b.in_file()).filter(|(f, _)| Arc::ptr_eq(f, file));
        let block = at.map(|(_, i)| i).or_else(|| {
            let of_code = |code| file.ids(code).map(|b| (b.id_name(), b.index)).collect::<FxHashMap<String, u32>>();
            by_name.entry(id.data.code).or_insert_with(|| of_code(id.data.code)).get(id.name.get(2..)?).copied()
        });
        out.extend(block.map(|b| (r, b)));
    }
    out
}

/// The file and which block of it each original ID was.
struct Blocks<'f> {
    file: &'f BlendFile,
    blocks: &'f FxHashMap<IdRef, u32>,
}

impl Blocks<'_> {
    fn of(&self, id: IdRef) -> Option<u32> {
        self.blocks.get(&id).copied()
    }
}

/// Fills the scene with what `graph` evaluated.
fn display_scene(
    graph: &Depsgraph,
    main: &Main,
    blocks: &Blocks<'_>,
    meshes: &mut ShownMeshes,
    out: &mut DisplayScene,
) {
    // Every evaluated ID by its original, and every object's evaluated place, for cameras and what they focus on.
    for (id_node, node) in (0u32..).zip(&graph.id_nodes) {
        let (block, Some(e)) = (blocks.of(node.id), graph.eval(id_node)) else { continue };
        if let Some(block) = block.filter(|_| node.code == *b"OB") {
            out.evaluated_worlds.insert(block, e.object.object_to_world);
        }
        // Of images and the like there is no copy: the original is what is shown.
        let original = main.id(node.id).filter(|_| !eval_copy_is_needed(node.code));
        let data = original.map_or(&e.data, |id| &id.data).clone();
        out.evaluated_ids.insert(data.addr, EvaluatedId { block, data });
    }
    let world = out.scene_eval().and_then(|s| out.evaluated_id(s.world));
    out.world_color = world.and_then(|w| w.data.own::<dna::World>()).map(|w| [w.horr, w.horg, w.horb]);
    let active = main.layer_bases(graph.scene, graph.view_layer).active;
    // The material IDs of the file by their blocks.
    let material_ids: FxHashMap<u32, IdRef> =
        main.ids(*b"MA").iter().filter_map(|id| Some((blocks.of(*id)?, *id))).collect();
    let mut materials = FxHashMap::default();
    let mut objects = Vec::new();
    for shown in graph.object_iter(main, ObjectIterSettings::RENDER_ENGINE) {
        if let Some(block) = blocks.of(shown.ob)
            && let Some(o) =
                display_object(graph, main, blocks, &material_ids, &shown, block, active, out, meshes, &mut materials)
        {
            out.shown_objects.insert(block);
            objects.push(o);
        }
    }
    out.objects = Arc::new(objects);
    let camera = main.own::<dna::Scene>(graph.scene).and_then(|s| main.find(s.camera));
    out.camera = camera.and_then(|c| {
        let block = blocks.of(c)?;
        let data = out.all_objects.get(&block)?.data;
        Some((out.evaluated_worlds.get(&block).copied()?, data))
    });
}

fn display_object(
    graph: &Depsgraph,
    main: &Main,
    blocks: &Blocks<'_>,
    material_ids: &FxHashMap<u32, IdRef>,
    shown: &DrawObject,
    block: u32,
    active: Option<IdRef>,
    out: &mut DisplayScene,
    meshes: &mut ShownMeshes,
    materials: &mut FxHashMap<u32, Vec<blenkernel::material::MaterialDisplay>>,
) -> Option<DisplayObject> {
    if shown.visibility & OB_VISIBLE_SELF == 0 {
        return None;
    }
    let ob = main.own::<dna::Object>(shown.ob)?;
    let name = main.id(shown.ob)?.name.get(2..)?.to_owned();
    let eval = graph.eval(shown.id_node)?;
    let data_eval = eval.object.data_eval.as_ref();
    let slots = evaluated_material_blocks(graph, main, blocks, shown, &eval.data, data_eval);
    let materials =
        materials.entry(block).or_insert_with(|| evaluated_materials(graph, blocks.file, material_ids, &slots)).clone();
    let mut kind = i64::from(ob.r#type);
    let mut mesh = None;
    let source = data_eval.map(|d| MeshSource::Object(Arc::as_ptr(d).cast::<()>() as usize));
    if kind == i64::from(OB_MESH)
        && let Some(evaluated) = EvaluatedMesh::of(data_eval)
    {
        if let (Some(changed), Some(source)) = (evaluated.changed(), source) {
            mesh = Some(meshes.show(out, source, data_eval, |key| {
                let attributes = display_attributes(changed, evaluated.gpu_subdiv_color.as_ref());
                (display_mesh(changed, key, name.clone()), attributes)
            }));
        } else if let Some(data) = shown.ob_data
            // Edit mode draws the mesh being edited, which is the file's.
            && ob.mode & OB_MODE_EDIT == 0
            && let Some(id) = main.id(data)
            && meshes.in_file.get(&data).is_none_or(|d| !d.is_shared_with(&id.data))
            && let Some(copied_at) = graph.evaluated(data).map(|e| e.copied_at)
        {
            mesh = Some(meshes.show(out, MeshSource::Edited(data, copied_at), None, |key| {
                let m = mesh_data_of(&evaluated.original.data);
                (display_mesh(&m, key, name.clone()), display_attributes(&m, None))
            }));
        }
    }
    // A curve or surface is drawn as the mesh it evaluated to (the depsgraph's iterator gives a mesh object
    // for the geometry set's mesh); its attributes are only positions and faces, its slots the curve's.
    // A metaball is drawn as the surface of its family, which only the basis object has (`BKE_mball_data_update`).
    let ball = data_eval
        .filter(|_| i32::from(ob.r#type) == OB_MBALL)
        .and_then(|d| d.as_any().downcast_ref::<crate::mball::EvalMballData>())
        .and_then(|b| b.mesh.as_ref());
    let curve = data_eval
        .filter(|_| matches!(i32::from(ob.r#type), OB_CURVES_LEGACY | OB_SURF | OB_FONT))
        .and_then(|d| d.as_any().downcast_ref::<EvalCurveData>())
        .and_then(|c| c.mesh.as_ref());
    if let (Some(m), Some(source)) = (curve.or(ball), source) {
        mesh = Some(meshes.show(out, source, data_eval, |key| {
            let g = Geometry {
                positions: &m.positions,
                edges: &m.edges,
                face_offsets: &m.face_offsets,
                corner_verts: &m.corner_verts,
                corner_edges: &m.corner_edges,
                attributes: &m.attributes,
            };
            (mesh_of_geometry(name.clone(), key, g), EvaluatedAttributes::default())
        }));
        // The geometry set's mesh is an instance of the object (`make_duplis_geometry_set_impl`), and the iterator's
        // temporary object takes the type of its data (`BKE_object_replace_data_on_shallow_copy`): a mesh object.
        kind = i64::from(OB_MESH);
    }
    // A channel for each bone, in the order of the bones: the view holds none of its own until bones change.
    let pose = (kind == i64::from(OB_ARMATURE)).then(|| EvalPose::of(data_eval)).flatten().map(|p| {
        let pose = p.pose.view();
        (0..p.pose.armature.bones.len())
            .map(|i| {
                let c = pose.at(i);
                PosedBone { name: c.name.clone(), pose_mat: c.pose_mat, head: c.pose_head, tail: c.pose_tail }
            })
            .collect::<Arc<[PosedBone]>>()
    });
    let of_original = |id: IdRef| out.evaluated_id(main.id(id)?.data.addr).cloned();
    Some(DisplayObject {
        object: block,
        ob: of_original(shown.ob),
        ob_data: shown.ob_data.and_then(of_original),
        name,
        kind,
        data: shown.ob_data.and_then(|d| blocks.of(d)),
        world: shown.object_to_world,
        materials,
        material_blocks: slots,
        selected: shown.base_flag & BASE_SELECTED != 0,
        active: shown.dupli.is_none() && active == Some(shown.ob),
        mesh,
        pose,
        // `Object::color` of the evaluated copy: an animated colour is in it, the original's is not.
        color: eval.data.own::<dna::Object>().map_or_else(|| object_color(blocks.file.block(block)), |o| o.color),
    })
}

/// The material block of each slot of an evaluated object (at least one), as `BKE_object_material_get_eval`
/// takes them: the evaluated object's own materials where it overrides a slot, else the slots of its
/// evaluated data. The evaluated data of a mesh the modifiers changed is that mesh, with the materials
/// they gave it (a Boolean in Transfer mode adds its operand's, as Main ID indices); of any other data the
/// graph's copy.
fn evaluated_material_blocks(
    graph: &Depsgraph,
    main: &Main,
    blocks: &Blocks<'_>,
    shown: &DrawObject,
    eval: &IdData,
    data_eval: Option<&Arc<dyn EvalData>>,
) -> Vec<Option<u32>> {
    let Some(d) = eval.own::<dna::Object>() else { return vec![None] };
    let block_of = |p: Ptr| main.find(p).and_then(|id| blocks.of(id));
    let own: Vec<Option<u32>> = eval.array::<Ptr>(d.mat, d.totcol).iter().map(|&p| block_of(p)).collect();
    let bits: Vec<bool> = eval.array::<u8>(d.matbits, d.totcol).iter().map(|&b| b != 0).collect();
    let data: Vec<Option<u32>> = match EvaluatedMesh::of(data_eval).and_then(EvaluatedMesh::changed) {
        Some(changed) => changed.materials.iter().map(|m| m.and_then(|m| blocks.of(IdRef(m)))).collect(),
        None => shown
            .ob_data
            .and_then(|id| graph.evaluated(id))
            .map(|e| data_materials(&e.data).into_iter().map(block_of).collect())
            .unwrap_or_default(),
    };
    let is_empty = i32::from(d.r#type) == OB_EMPTY;
    let slots = material_count_eval(is_empty, own.len(), data.len()).max(1);
    (1..=slots)
        .map(|act| material_get_eval(is_empty, &own, &bits, &data, i32::try_from(act).unwrap_or(i32::MAX)))
        .collect()
}

/// What each slot is drawn with, from the materials as the graph evaluated them (`Material::from_material`'s
/// values): animated values are in the evaluated copy, not in the file's block. A material the graph doesn't
/// hold is read from the file.
fn evaluated_materials(
    graph: &Depsgraph,
    file: &BlendFile,
    material_ids: &FxHashMap<u32, IdRef>,
    slots: &[Option<u32>],
) -> Vec<MaterialDisplay> {
    slots
        .iter()
        .map(|block| {
            let Some(block) = *block else { return MaterialDisplay::DEFAULT };
            let evaluated = material_ids.get(&block).and_then(|id| graph.evaluated(*id));
            match evaluated.as_ref().and_then(|e| e.data.own::<dna::Material>()) {
                Some(ma) => MaterialDisplay::of_evaluated(ma),
                None => file.block(block).map_or(MaterialDisplay::DEFAULT, MaterialDisplay::read),
            }
        })
        .collect()
}

/// The colour attribute and UV map an evaluated mesh draws with, and their names
/// (`draw_attributes::active_color_evaluated`, `active_uv_map_evaluated` read them): only these attributes
/// are kept. A colour that Blender subdivides on the GPU is drawn with the values the GPU makes
/// (`EvaluatedMesh::gpu_subdiv_color`).
fn display_attributes(m: &MeshData, gpu_subdiv_color: Option<&(String, Attribute<'static>)>) -> EvaluatedAttributes {
    let mut out = EvaluatedAttributes {
        active_color: m.active_color.clone(),
        default_color: m.default_color.clone(),
        active_uv_map: m.active_uv_map.clone(),
        default_uv_map: m.default_uv_map.clone(),
        ..EvaluatedAttributes::default()
    };
    let names = [&m.active_color, &m.default_color, &m.active_uv_map, &m.default_uv_map];
    for name in names.into_iter().flatten() {
        match gpu_subdiv_color {
            Some((color, a)) if color == name => {
                let data = match &a.data {
                    AttrData::Array(AttrValues::ColorFloat(v)) => {
                        AttrData::Array(AttrValues::ColorFloat(v.iter().map(|c| gpu_subdiv_written(*c)).collect()))
                    }
                    AttrData::Single(AttrValues::ColorFloat(v)) => {
                        AttrData::Single(AttrValues::ColorFloat(v.iter().map(|c| gpu_subdiv_written(*c)).collect()))
                    }
                    other => other.clone(),
                };
                out.storage.add(Attribute { name: name.clone(), domain: a.domain, data });
            }
            _ => {
                if let Some(a) = m.attributes.lookup(name) {
                    out.storage.add(a.clone());
                }
            }
        }
    }
    out
}

/// An evaluated mesh as the draw crate reads meshes.
fn display_mesh(m: &MeshData, key: u32, name: String) -> Mesh<'static> {
    mesh_of_geometry(
        name,
        key,
        Geometry {
            positions: &m.positions,
            edges: &m.edges,
            face_offsets: &m.face_offsets,
            corner_verts: &m.corner_verts,
            corner_edges: &m.corner_edges,
            attributes: &m.attributes,
        },
    )
}
