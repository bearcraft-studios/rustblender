// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The objects the draw engines are given (`ObjectRef` of the original's `draw_handle.hh`, and the
//! iteration of `draw_context.cc`).
//!
//! **Seam, until the depsgraph:** the original hands out evaluated objects, with modifiers applied
//! and instances expanded. Here an [`ObjectRef`] is filled from a `DisplayScene` and the object's
//! block in the file, so it is the object as it was saved.

use crate::engines::overlay::overlay_object::OverlayObject;
use blenkernel::material::MaterialDisplay;
use blenkernel::object::ob_type;
use blenkernel::scene::{DisplayObject, DisplayScene};
use blenlib::Float4x4;
use blenlib::hash::{hash_int_2d_to_float, hash_string};
use blenloader::BlendFile;

/// Viewport display types (`eObjectDrawType` in DNA_object_enums.h).
pub mod draw_type {
    pub const BOUNDBOX: i64 = 1;
    pub const WIRE: i64 = 2;
    pub const SOLID: i64 = 3;
    pub const MATERIAL: i64 = 4;
    pub const TEXTURE: i64 = 5;
    pub const RENDER: i64 = 6;
}

/// Object display options (`Object.dtx`).
pub mod draw_extra {
    pub const DRAWWIRE: i64 = 1 << 5;
    pub const DRAW_IN_FRONT: i64 = 1 << 6;
    pub const DRAW_ALL_EDGES: i64 = 1 << 8;
    pub const DRAW_NO_SHADOW_CAST: i64 = 1 << 9;
}

/// `eObjectMode`.
pub mod object_mode {
    pub const OBJECT: i64 = 0;
    pub const EDIT: i64 = 1 << 0;
    pub const SCULPT: i64 = 1 << 1;
    pub const VERTEX_PAINT: i64 = 1 << 2;
    pub const WEIGHT_PAINT: i64 = 1 << 3;
    pub const TEXTURE_PAINT: i64 = 1 << 4;
    pub const POSE: i64 = 1 << 6;
    /// Those of Grease Pencil and curves included.
    pub const ALL_PAINT: i64 = SCULPT | VERTEX_PAINT | WEIGHT_PAINT | TEXTURE_PAINT | (0b1_1111 << 8);
}

/// One object for an engine to draw.
#[derive(Debug, Clone)]
pub struct ObjectRef {
    /// The object's and its data's blocks in the file.
    pub object: u32,
    pub data: Option<u32>,
    /// `ID.name`, with its two-letter type ("OBCube").
    pub id_name: String,
    /// Path of the library it is linked from, if it is.
    pub library: Option<String>,
    pub ob_type: i64,
    pub object_to_world: Float4x4,
    pub color: [f32; 4],
    pub dt: i64,
    pub dtx: i64,
    pub index: i64,
    /// The mode it was saved in ([`object_mode`]).
    pub mode: i64,
    pub is_selected: bool,
    pub is_active: bool,
    /// Lowest and highest corner of its data, object space.
    pub bounds: Option<([f32; 3], [f32; 3])>,
    /// Per material slot, at least one.
    pub materials: Vec<MaterialDisplay>,
    /// Blocks of those materials.
    pub material_blocks: Vec<Option<u32>>,
    /// What only overlays show of it.
    pub overlay: OverlayObject,
}

impl Default for ObjectRef {
    fn default() -> Self {
        Self {
            object: 0,
            data: None,
            id_name: String::new(),
            library: None,
            ob_type: ob_type::MESH,
            object_to_world: Float4x4::IDENTITY,
            color: [1.0; 4],
            dt: draw_type::TEXTURE,
            dtx: 0,
            index: 0,
            mode: object_mode::OBJECT,
            is_selected: false,
            is_active: false,
            bounds: None,
            materials: vec![MaterialDisplay::DEFAULT],
            material_blocks: vec![None],
            overlay: OverlayObject::default(),
        }
    }
}

impl ObjectRef {
    /// Reads what `DisplayObject` does not carry from the object's block.
    #[must_use]
    pub fn read(file: &BlendFile, scene: &DisplayScene, o: &DisplayObject) -> Self {
        let ob = file.block(o.object).and_then(|b| b.first());
        let int = |name: &str, or: i64| ob.as_ref().and_then(|s| s.int(name)).unwrap_or(or);
        let library = ob
            .as_ref()
            .and_then(|s| s.sub("id"))
            .and_then(|id| id.deref("lib"))
            .and_then(|l| l.first())
            .and_then(|l| l.string("filepath").or_else(|| l.string("name")).map(|s| s.into_owned()));
        // Materials of the data (meshes, point clouds and curves), or the object's own in their place.
        let data_slots = o
            .data
            .and_then(|d| file.block(d))
            .filter(|b| matches!(b.bhead().code_str().as_str(), "ME" | "PT" | "CV"))
            .and_then(|b| b.first())
            .map(|data| {
                let n = data.int("totcol").and_then(|n| usize::try_from(n).ok()).unwrap_or(0);
                blenkernel::mesh::material_slots(file, &data, "mat", n)
            })
            .unwrap_or_default();
        let slots = o.materials.len().max(data_slots.len());
        let material_blocks: Vec<Option<u32>> = match file.block(o.object).and_then(blenkernel::object::Object::read) {
            Some(ob) => (0..slots).map(|s| blenkernel::object::material_get(&ob, &data_slots, s)).collect(),
            None => vec![None; slots],
        };
        let materials = material_blocks
            .iter()
            .map(|m| m.and_then(|m| file.block(m)).map_or(MaterialDisplay::DEFAULT, MaterialDisplay::read))
            .collect();
        Self {
            object: o.object,
            // The evaluated mesh, when the depsgraph made one.
            data: o.mesh_key(),
            id_name: format!("OB{}", o.name),
            library,
            ob_type: o.kind,
            object_to_world: o.world,
            color: ob
                .as_ref()
                .and_then(|s| s.floats::<4>("color").or_else(|| s.floats::<4>("col")))
                .unwrap_or([1.0; 4]),
            dt: int("dt", draw_type::TEXTURE),
            dtx: int("dtx", 0),
            index: int("index", 0),
            mode: int("mode", object_mode::OBJECT),
            is_selected: o.selected,
            is_active: o.active,
            bounds: None,
            materials,
            material_blocks,
            overlay: OverlayObject::read(file, scene, o),
        }
    }

    #[must_use]
    pub fn is_mesh(&self) -> bool {
        self.ob_type == ob_type::MESH
    }

    #[must_use]
    pub fn is_in_edit_mode(&self) -> bool {
        self.mode & object_mode::EDIT != 0
    }

    #[must_use]
    pub fn is_in_front(&self) -> bool {
        self.dtx & draw_extra::DRAW_IN_FRONT != 0
    }

    /// `ObjectRef::random`: 0..1, from the object's name.
    #[must_use]
    pub fn random(&self) -> f32 {
        let name = self.id_name.get(2..).unwrap_or("");
        hash_int_2d_to_float(hash_string(name.as_bytes()), 0)
    }
}
