// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The basic library, after the original's `source/blender/blenlib`: math in the original's
//! conventions (column-major `m[col][row]`, right-handed, Z up), geometry, search trees, random
//! numbers and hashes with the original's exact sequences, and the containers its code is
//! written with. Modules are named after the original's files.

// Ported comparisons stay as the original wrote them: they decide what happens to a number that
// isn't one.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod bits;
pub mod bounds;
pub mod boxpack_2d;
pub mod colamd;
pub mod convexhull_2d;
pub mod delaunay_2d;
pub mod easing;
pub mod eigen_inverse;
pub mod eigen_svd;
pub mod expr_pylike_eval;
pub mod fnmatch;
pub mod fraction;
pub mod hash;
pub mod hash_tables;
pub mod heap;
pub mod heap_simple;
pub mod index_mask;
pub mod kdopbvh;
pub mod kdtree;
pub mod kdtree_new;
pub mod length_parameterize;
pub mod linear_solver;
pub mod math_base;
pub mod math_color;
pub mod math_color_blend;
pub mod math_geom;
pub mod math_interp;
pub mod math_matrix;
pub mod math_quaternion;
pub mod math_rotation;
pub mod math_solvers;
pub mod math_vector;
pub mod math_vector_types;
pub mod mesh_boolean;
pub mod mesh_intersect;
pub mod noise;
pub mod noise_c;
pub mod offset_indices;
pub mod path_utils;
pub mod polyfill;
pub mod polyfill_beautify;
pub mod quadric;
pub mod rand;
pub mod scanfill;
pub mod sort;
pub mod sparse_lu;
pub mod stack;
pub mod string_search;
pub mod string_utils;
pub mod threading;
pub mod timecode;
pub mod vector_set;

pub use math_matrix::{Float3x3, Float4x4};
pub use math_vector::{add_v3, cross_v3, dot_v3, len_v3, mul_v3_fl, mul_v3_v3, normalize_v3, sub_v3};

/// Three floats, as the original's `float3`.
pub type Float3 = [f32; 3];

/// A 2x2 matrix, `m[col][row]` as the original's `float[2][2]`.
pub type Float2x2 = [[f32; 2]; 2];
