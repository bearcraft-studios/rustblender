// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a scene shows in the viewport: the objects of its view layer that are visible
//! (collections not excluded or hidden, objects not hidden), with their world matrices,
//! materials and selection state. Follows the rules of the original's
//! `BKE_layer_collection_sync` and `BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT`, without the
//! depsgraph: [`DisplayScene::read`] has no modifiers, constraints, drivers or instancing. The
//! depsgraph crate makes the same from what it evaluated, with all of those
//! (`depsgraph::display_scene`): evaluated meshes, poses and world matrices go in the fields below.

use crate::Mesh;
use crate::bmain::{IdData, Main};
use crate::material::MaterialDisplay;
use crate::object::{self, Object, ob_type};
use crate::view3d;
use blenlib::Float4x4;
use blenloader::{BlendFile, BlockRef, StructRef};
use dna::Ptr;
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::Arc;

const BASE_SELECTED: i64 = 1 << 0;
const BASE_HIDDEN: i64 = 1 << 8;
const LAYER_COLLECTION_EXCLUDE: i64 = 1 << 4;
const LAYER_COLLECTION_HIDE: i64 = 1 << 7;
const COLLECTION_HIDE_VIEWPORT: i64 = 1 << 0;

/// An ID as the depsgraph evaluated it, with its block in the file (none for a node tree within another ID). Two are equal while neither was
/// evaluated again.
#[derive(Clone)]
pub struct EvaluatedId {
    pub block: Option<u32>,
    pub data: IdData,
}

impl PartialEq for EvaluatedId {
    fn eq(&self, other: &Self) -> bool {
        self.block == other.block && self.data.is_shared_with(&other.data)
    }
}

impl std::fmt::Debug for EvaluatedId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EvaluatedId").field("block", &self.block).finish_non_exhaustive()
    }
}

/// Evaluated IDs by the addresses of their originals, which pointers in evaluated data still are.
#[derive(Debug, Clone, Default)]
pub struct EvaluatedIds {
    ids: FxHashMap<Ptr, EvaluatedId>,
    /// The original of each block of the file.
    of_block: FxHashMap<u32, Ptr>,
}

impl EvaluatedIds {
    pub fn insert(&mut self, original: Ptr, id: EvaluatedId) {
        self.of_block.extend(id.block.map(|b| (b, original)));
        self.ids.insert(original, id);
    }

    #[must_use]
    pub fn get(&self, original: Ptr) -> Option<&EvaluatedId> {
        self.ids.get(&original)
    }

    #[must_use]
    pub fn of_block(&self, block: u32) -> Option<&EvaluatedId> {
        self.get(*self.of_block.get(&block)?)
    }
}

/// One object to draw.
#[derive(Debug, Clone, PartialEq)]
pub struct DisplayObject {
    pub object: u32,
    /// The object and its data as they were evaluated: what engines read settings from. `None` when only
    /// the file was read ([`DisplayScene::read`]).
    pub ob: Option<EvaluatedId>,
    pub ob_data: Option<EvaluatedId>,
    pub name: String,
    pub kind: i64,
    /// The object's data block (a mesh for mesh objects).
    pub data: Option<u32>,
    pub world: Float4x4,
    /// Per material slot (at least one).
    pub materials: Vec<MaterialDisplay>,
    /// The material block of each slot, as many as `materials` (`BKE_object_material_get_eval`).
    pub material_blocks: Vec<Option<u32>>,
    pub selected: bool,
    pub active: bool,
    /// The evaluated mesh to draw, a key of [`DisplayScene::evaluated_meshes`]; `None` draws the
    /// mesh block `data`.
    pub mesh: Option<u32>,
    /// The evaluated pose of an armature, in place of the one saved in the file.
    pub pose: Option<Arc<[PosedBone]>>,
    /// `Object::color`, as the object is evaluated (animated colours).
    pub color: [f32; 4],
}

impl DisplayObject {
    /// The key of the mesh drawn: an evaluated one, else the data block.
    #[must_use]
    pub fn mesh_key(&self) -> Option<u32> {
        self.mesh.or(self.data)
    }
}

/// A bone of an evaluated pose, in the armature object's space.
#[derive(Debug, Clone, PartialEq)]
pub struct PosedBone {
    pub name: String,
    pub pose_mat: Float4x4,
    pub head: [f32; 3],
    pub tail: [f32; 3],
}

/// Meshes the depsgraph evaluated, by their keys.
pub type EvaluatedMeshes = FxHashMap<u32, Arc<Mesh<'static>>>;

/// The colour attributes and UV maps an evaluated mesh draws with: the attributes of the mesh by name,
/// and the names its settings give (`Mesh::active_color_attribute`, `default_color_attribute`,
/// `active_uv_map_attribute`, `default_uv_map_attribute`; `BKE_mesh_copy_parameters_for_eval` keeps them).
/// Only the attributes those names can reach are held.
#[derive(Debug, Clone, Default)]
pub struct EvaluatedAttributes {
    pub storage: crate::attribute_storage::AttributeStorage<'static>,
    pub active_color: Option<String>,
    pub default_color: Option<String>,
    pub active_uv_map: Option<String>,
    pub default_uv_map: Option<String>,
}

/// [`EvaluatedAttributes`] of evaluated meshes, by the same keys.
pub type EvaluatedAttributeMap = FxHashMap<u32, Arc<EvaluatedAttributes>>;

/// Keys of evaluated meshes start here, above any block index of a file.
pub const EVALUATED_MESH_KEYS: u32 = 1 << 31;

/// The visible contents of a scene.
#[derive(Debug, Clone, Default)]
pub struct DisplayScene {
    pub scene: Option<u32>,
    pub objects: Arc<Vec<DisplayObject>>,
    /// Scene camera: world matrix and camera data block.
    pub camera: Option<(Float4x4, Option<u32>)>,
    /// The world's colour (linear), the render background. Without a world a render is transparent black.
    pub world_color: Option<[f32; 3]>,
    pub all_objects: Arc<FxHashMap<u32, Object>>,
    /// The blocks of `objects`.
    pub shown_objects: FxHashSet<u32>,
    /// Meshes as modifiers and shape keys left them, by [`DisplayObject::mesh`].
    pub evaluated_meshes: EvaluatedMeshes,
    /// What colours and UV maps of those meshes are, by the same keys.
    pub evaluated_attributes: EvaluatedAttributeMap,
    /// World matrices as the depsgraph evaluated them, by object block; they come before the
    /// file's own in [`Self::object_world`].
    pub evaluated_worlds: FxHashMap<u32, Float4x4>,
    /// The IDs the depsgraph evaluated.
    pub evaluated_ids: EvaluatedIds,
}

impl DisplayScene {
    /// Mesh objects only.
    pub fn mesh_objects(&self) -> impl Iterator<Item = &DisplayObject> {
        self.objects.iter().filter(|o| o.kind == ob_type::MESH && o.mesh_key().is_some())
    }

    /// The distinct meshes (blocks or evaluated ones) used by visible objects.
    #[must_use]
    pub fn meshes(&self) -> Vec<u32> {
        let mut seen = FxHashSet::default();
        self.mesh_objects().filter_map(DisplayObject::mesh_key).filter(|m| seen.insert(*m)).collect()
    }

    /// World matrix and data of any object (for camera views).
    #[must_use]
    pub fn object_world(&self, ob: Option<u32>) -> Option<(Float4x4, Option<u32>)> {
        let ob = ob?;
        let o = self.all_objects.get(&ob)?;
        let world = self.evaluated_worlds.get(&ob).copied();
        Some((world.unwrap_or_else(|| object::world_matrix(&self.all_objects, ob)), o.data))
    }

    /// The evaluated ID an evaluated one points to.
    #[must_use]
    pub fn evaluated_id(&self, original: Ptr) -> Option<&EvaluatedId> {
        self.evaluated_ids.get(original)
    }

    /// The evaluated scene.
    #[must_use]
    pub fn scene_eval(&self) -> Option<&dna::Scene> {
        self.evaluated_ids.of_block(self.scene?)?.data.own()
    }

    /// The evaluated data of the scene's camera.
    #[must_use]
    pub fn camera_eval(&self) -> Option<&dna::Camera> {
        let ob = self.evaluated_id(self.scene_eval()?.camera)?.data.own::<dna::Object>()?;
        self.evaluated_id(ob.data)?.data.own()
    }

    /// Gives what was read from the file alone the IDs of `main`, as if they had been evaluated without
    /// changing anything.
    #[must_use]
    pub fn with_originals(mut self, file: &BlendFile, main: &Main) -> Self {
        let mut blocks: FxHashMap<[u8; 2], FxHashMap<String, u32>> = FxHashMap::default();
        for (_, id) in main.all_ids() {
            let of_code = || file.ids(id.data.code).map(|b| (b.id_name(), b.index)).collect();
            let names = blocks.entry(id.data.code).or_insert_with(of_code);
            // Node trees within other IDs all have the same name.
            let block = id.name.get(2..).filter(|_| id.owner.is_none()).and_then(|n| names.get(n)).copied();
            self.evaluated_ids.insert(id.data.addr, EvaluatedId { block, data: id.data.clone() });
        }
        for o in Arc::make_mut(&mut self.objects) {
            let of = |b: u32| self.evaluated_ids.of_block(b).cloned();
            (o.ob, o.ob_data) = (of(o.object), o.data.and_then(of));
        }
        self
    }

    /// Gathers the active scene of `file`.
    #[must_use]
    pub fn read(file: &BlendFile) -> Self {
        let all_objects: Arc<FxHashMap<u32, Object>> =
            Arc::new(file.ids(*b"OB").filter_map(|b| Object::read(b).map(|o| (b.index, o))).collect());
        let Some(scene_block) = view3d::active_scene(file) else {
            return Self { all_objects, ..Default::default() };
        };
        let Some(scene) = scene_block.first() else { return Self { all_objects, ..Default::default() } };

        // Objects of the first view layer, with collection visibility.
        let mut visible: Vec<(u32, bool)> = Vec::new();
        let mut seen = FxHashSet::default();
        let view_layer = scene.list("view_layers").next();
        let mut bases: FxHashMap<u32, i64> = FxHashMap::default();
        let mut active_object = None;
        if let Some(vl) = &view_layer {
            for base in vl.list("object_bases") {
                if let Some(ob) = base.deref("object") {
                    bases.insert(ob.index, base.int("flag").unwrap_or(0));
                }
            }
            active_object = vl.deref("basact").and_then(|b| b.first()).and_then(|b| b.deref("object")).map(|b| b.index);
            for lc in vl.list("layer_collections") {
                walk_layer_collection(&lc, false, &mut visible, &mut seen, 0);
            }
        }
        if (view_layer.is_none() || (visible.is_empty() && bases.is_empty()))
            && let Some(master) = scene.deref("master_collection").and_then(|b| b.first())
        {
            walk_collection(&master, false, &mut visible, &mut seen, 0);
        }

        let mut objects = Vec::new();
        for (block, hidden_by_collection) in visible {
            let Some(ob) = all_objects.get(&block) else { continue };
            let base_flag = bases.get(&block).copied().unwrap_or(0);
            if hidden_by_collection || ob.hide_viewport || base_flag & BASE_HIDDEN != 0 {
                continue;
            }
            let material_blocks = object_material_blocks(file, ob);
            let materials = materials_of_blocks(file, &material_blocks);
            objects.push(DisplayObject {
                object: block,
                ob: None,
                ob_data: None,
                name: ob.name.clone(),
                kind: ob.kind,
                data: ob.data,
                world: object::world_matrix(&all_objects, block),
                materials,
                material_blocks,
                selected: base_flag & BASE_SELECTED != 0,
                active: active_object == Some(block),
                mesh: None,
                pose: None,
                color: object_color(file.block(block)),
            });
        }

        let camera = scene.deref("camera").and_then(|c| {
            let o = all_objects.get(&c.index)?;
            Some((object::world_matrix(&all_objects, c.index), o.data))
        });
        Self {
            scene: Some(scene_block.index),
            shown_objects: objects.iter().map(|o| o.object).collect(),
            objects: Arc::new(objects),
            camera,
            world_color: world_color(&scene),
            all_objects,
            ..Default::default()
        }
    }
}

/// The world's horizon colour of a scene, the background of renders; `None` for a scene without a
/// world (`workbench::SceneState::init`: the background stays transparent black then).
#[must_use]
pub fn world_color(scene: &StructRef<'_>) -> Option<[f32; 3]> {
    let world = scene.deref("world")?;
    let w = world.first()?;
    Some([w.float("horr")?, w.float("horg")?, w.float("horb")?])
}

/// `Object::color` of an object block (`col` in files before 2.8).
#[must_use]
pub fn object_color(block: Option<BlockRef<'_>>) -> [f32; 4] {
    block
        .and_then(|b| b.first())
        .and_then(|s| s.floats::<4>("color").or_else(|| s.floats::<4>("col")))
        .unwrap_or([1.0; 4])
}

/// The materials of object data in a file (`BKE_id_material_array_p` with `BKE_id_material_len_p`): the
/// block of each slot of a mesh, legacy curve (also text and surface), metaball, curves, point cloud or
/// volume. **Not ported:** Grease Pencil (`material_array`, whose materials must carry Grease Pencil
/// settings): it has none here.
#[must_use]
pub fn data_material_blocks(file: &BlendFile, data: u32) -> Vec<Option<u32>> {
    let Some(block) = file.block(data) else { return Vec::new() };
    if !matches!(block.bhead().code_str().as_str(), "ME" | "CU" | "MB" | "CV" | "PT" | "VO") {
        return Vec::new();
    }
    block
        .first()
        .map(|d| {
            let n = d.int("totcol").and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
            crate::mesh::material_slots(file, &d, "mat", n)
        })
        .unwrap_or_default()
}

/// The material block of each of an object's slots (at least one slot): the object's own or its data's
/// (`BKE_object_material_get`).
#[must_use]
pub fn object_material_blocks(file: &BlendFile, ob: &Object) -> Vec<Option<u32>> {
    let data_materials = ob.data.map(|d| data_material_blocks(file, d)).unwrap_or_default();
    let slots = ob.materials.len().max(data_materials.len()).max(1);
    (0..slots).map(|s| object::material_get(ob, &data_materials, s)).collect()
}

/// What each of the material blocks is drawn with.
#[must_use]
pub fn materials_of_blocks(file: &BlendFile, blocks: &[Option<u32>]) -> Vec<MaterialDisplay> {
    blocks
        .iter()
        .map(|m| m.and_then(|m| file.block(m)).map_or(MaterialDisplay::DEFAULT, MaterialDisplay::read))
        .collect()
}

/// What an object is drawn with in each of its material slots (at least one).
#[must_use]
pub fn object_materials(file: &BlendFile, ob: &Object) -> Vec<MaterialDisplay> {
    materials_of_blocks(file, &object_material_blocks(file, ob))
}

fn push_objects(coll: &StructRef<'_>, hidden: bool, out: &mut Vec<(u32, bool)>, seen: &mut FxHashSet<u32>) {
    for co in coll.list("gobject") {
        if let Some(ob) = co.deref("ob")
            && seen.insert(ob.index)
        {
            out.push((ob.index, hidden));
        }
    }
}

fn walk_layer_collection(
    lc: &StructRef<'_>,
    parent_hidden: bool,
    out: &mut Vec<(u32, bool)>,
    seen: &mut FxHashSet<u32>,
    depth: usize,
) {
    if depth > 64 {
        return;
    }
    let flag = lc.int("flag").unwrap_or(0);
    if flag & LAYER_COLLECTION_EXCLUDE != 0 {
        return;
    }
    let Some(coll) = lc.deref("collection").and_then(|b: BlockRef<'_>| b.first()) else { return };
    let hidden = parent_hidden
        || flag & LAYER_COLLECTION_HIDE != 0
        || coll.int("flag").unwrap_or(0) & COLLECTION_HIDE_VIEWPORT != 0;
    push_objects(&coll, hidden, out, seen);
    for child in lc.list("layer_collections") {
        walk_layer_collection(&child, hidden, out, seen, depth + 1);
    }
}

fn walk_collection(
    coll: &StructRef<'_>,
    parent_hidden: bool,
    out: &mut Vec<(u32, bool)>,
    seen: &mut FxHashSet<u32>,
    depth: usize,
) {
    if depth > 64 {
        return;
    }
    let hidden = parent_hidden || coll.int("flag").unwrap_or(0) & COLLECTION_HIDE_VIEWPORT != 0;
    push_objects(coll, hidden, out, seen);
    for child in coll.list("children") {
        if let Some(c) = child.deref("collection").and_then(|b| b.first()) {
            walk_collection(&c, hidden, out, seen, depth + 1);
        }
    }
}
