// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The operators, in the original's files (`source/blender/bmesh/operators`). Their names, inputs and
//! outputs are in [`crate::bmesh_opdefines`].

pub(crate) mod bmo_beautify;
pub(crate) mod bmo_bevel;
pub(crate) mod bmo_bisect_plane;
pub(crate) mod bmo_bridge;
pub(crate) mod bmo_circularize;
pub(crate) mod bmo_connect;
pub(crate) mod bmo_connect_concave;
pub(crate) mod bmo_connect_nonplanar;
pub(crate) mod bmo_connect_pair;
pub(crate) mod bmo_create;
pub(crate) mod bmo_curve_edge_loops_between_selected;
pub(crate) mod bmo_dissolve;
pub(crate) mod bmo_dupe;
pub(crate) mod bmo_edgenet;
pub(crate) mod bmo_extrude;
pub(crate) mod bmo_fill_attribute;
pub(crate) mod bmo_fill_edgeloop;
pub(crate) mod bmo_fill_grid;
pub(crate) mod bmo_fill_holes;
pub(crate) mod bmo_flatten;
pub(crate) mod bmo_inset;
pub(crate) mod bmo_join_triangles;
pub(crate) mod bmo_mirror;
pub(crate) mod bmo_normals;
pub(crate) mod bmo_offset_edgeloops;
pub(crate) mod bmo_planar_faces;
pub(crate) mod bmo_poke;
pub(crate) mod bmo_primitive;
mod bmo_primitive_data;
pub(crate) mod bmo_relax_edge_loops;
pub(crate) mod bmo_removedoubles;
pub(crate) mod bmo_rotate_edges;
pub(crate) mod bmo_space_edge_loops_evenly;
pub(crate) mod bmo_split_edges;
pub(crate) mod bmo_subdivide;
pub(crate) mod bmo_subdivide_edgering;
pub(crate) mod bmo_symmetrize;
pub(crate) mod bmo_triangulate;
pub(crate) mod bmo_unsubdivide;
pub(crate) mod bmo_utils;
pub(crate) mod bmo_wireframe;
pub(crate) mod edge_loop_splines;
