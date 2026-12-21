// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Mesh editing, after the original's `source/blender/bmesh`: the structure of a mesh whose elements
//! know their neighbours ([`BMesh`]), the steps that edit it, and the operators scripts and tools
//! call. Modules are named after the original's files.
//!
//! Elements are named by typed indices ([`VertId`], [`EdgeId`], [`LoopId`], [`FaceId`]), where the
//! original has pointers. Everything keeps the original's order: new elements, lists and results come
//! out as they would there.

// Ported comparisons stay as the original wrote them: they decide what happens to a number that
// isn't one.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod array;
pub mod bmesh_beautify;
pub mod bmesh_bevel;
pub mod bmesh_bisect_plane;
pub mod bmesh_class;
pub mod bmesh_construct;
pub mod bmesh_core;
pub mod bmesh_decimate_collapse;
pub mod bmesh_decimate_dissolve;
pub mod bmesh_decimate_unsubdivide;
pub mod bmesh_delete;
pub mod bmesh_edgeloop;
pub mod bmesh_edgenet;
pub mod bmesh_edgesplit;
pub mod bmesh_error;
pub mod bmesh_interp;
pub mod bmesh_intersect;
pub mod bmesh_iterators;
pub mod bmesh_marking;
pub mod bmesh_mesh;
pub mod bmesh_mesh_convert;
pub mod bmesh_mesh_normals;
pub mod bmesh_mesh_tessellate;
pub mod bmesh_mods;
pub mod bmesh_opdefines;
pub mod bmesh_operators;
pub mod bmesh_polygon;
pub mod bmesh_polygon_edgenet;
pub mod bmesh_query;
pub mod bmesh_structure;
pub mod bmesh_walkers;
pub mod bmesh_wireframe;
pub mod customdata;
pub mod math_extra;
pub mod noise_perlin;
mod operators;
pub mod sort;

pub use bmesh_class::{BMesh, EdgeId, Elem, FaceId, LoopId, VertId};
pub use bmesh_mesh_convert::{FromMeshParams, MeshData};
pub use bmesh_operators::BMOperator;
pub use operators::bmo_subdivide::{SubdivSelect, SubdivideParams};
