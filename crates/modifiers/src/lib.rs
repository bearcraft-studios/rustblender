// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The modifiers of meshes and the stack that evaluates them: a port of the original's
//! `source/blender/modifiers` with what they need of `blenkernel` and `geometry` (GPL-2.0-or-later,
//! version 5.3.1), in the same files and under the same names. The settings are the DNA structs, as files
//! have them.

// Ported comparisons stay as the original wrote them: they decide what happens to a number that
// isn't one.
#![allow(clippy::neg_cmp_op_on_partial_ord)]
// The choices of the DNA keep their names.
#![allow(non_upper_case_globals)]

pub mod attribute_math;
pub mod bvh;
pub mod deform;
pub mod dna_modifier_types;
pub mod mesh_boolean;
pub mod mesh_build;
pub mod mesh_merge_verts;
pub mod mesh_mirror;
pub mod meshlaplacian;
pub mod mod_armature;
pub mod mod_array;
pub mod mod_bevel;
pub mod mod_boolean;
pub mod mod_build;
pub mod mod_cast;
pub mod mod_correctivesmooth;
pub mod mod_decimate;
pub mod mod_displace;
pub mod mod_edgesplit;
pub mod mod_hook;
pub mod mod_laplaciandeform;
pub mod mod_laplaciansmooth;
pub mod mod_mask;
pub mod mod_meshdeform;
pub mod mod_mirror;
pub mod mod_screw;
pub mod mod_simpledeform;
pub mod mod_smooth;
pub mod mod_solidify;
pub mod mod_subsurf;
pub mod mod_surfacedeform;
pub mod mod_triangulate;
pub mod mod_uvproject;
pub mod mod_uvwarp;
pub mod mod_warp;
pub mod mod_wave;
pub mod mod_weld;
pub mod mod_wireframe;
pub mod modifier;
pub mod runs;
pub mod subdiv;

pub use modifier::{Modifier, ModifierEvalContext, Object, PosedArmature, mesh_calc_modifiers};
