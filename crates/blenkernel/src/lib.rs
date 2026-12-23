// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The data kernel, after the original's `source/blender/blenkernel`: meshes in their
//! struct-of-arrays form, objects and their transforms, what a scene shows in the viewport, and
//! the viewport's saved view, all read from a [`blenloader::BlendFile`].

pub mod action;
pub mod anim_data;
pub mod anim_enums;
pub mod anim_path;
pub mod anim_sys;
pub mod anim_sys_nla;
pub mod armature;
pub mod armature_deform;
pub mod armature_shared;
pub mod armature_update;
pub mod attribute_math;
pub mod attribute_storage;
pub mod bmain;
pub mod camera;
pub mod collection;
pub mod colorband;
pub mod colortools;
pub mod constraint;
pub mod constraint_edit;
pub mod curve;
pub mod curve_bevel;
pub mod curve_bevlist;
pub mod curve_bezier;
pub mod curve_catmull_rom;
pub mod curve_legacy_convert;
pub mod curve_nurbs;
pub mod curve_poly;
pub mod curve_to_mesh_convert;
pub mod curves_geometry;
pub mod customdata;
pub mod displist;
pub mod dna_enums;
pub mod fcurve;
pub mod fcurve_driver;
pub mod fmodifier;
pub mod id_read;
mod ikplugin;
pub mod key;
pub mod layer;
pub mod main_namemap;
pub mod material;
pub mod mball_tessellate;
pub mod mesh;
pub mod mesh_attributes;
pub mod mesh_calc_edges;
pub mod mesh_convert;
pub mod mesh_data;
pub mod mesh_evaluate;
pub mod mesh_flip_faces;
pub mod mesh_geometry;
pub mod mesh_mapping;
pub mod mesh_normals;
pub mod mesh_tessellate;
pub mod mesh_validate;
pub mod nla;
pub mod node;
pub mod node_runtime;
pub mod node_tree_update;
pub mod node_tree_zones;
pub mod object;
pub mod object_bounds;
pub mod object_eval;
pub mod object_runtime;
pub mod object_update;
pub mod rig_enums;
pub mod scene;
pub mod scene_time;
pub mod shrinkwrap;
pub mod threading;
mod until_blenlib;
pub mod vfont;
pub mod vfont_curve;
pub mod view3d;

pub use mesh::Mesh;
pub use object::Object;
pub use scene::{DisplayObject, DisplayScene};
