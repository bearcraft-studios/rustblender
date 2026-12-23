// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Materials as shaders: a node tree becomes a graph of calls to the node functions
//! (`gpu_node_graph`), and the graph becomes shader text (`gpu_codegen`). The node functions' names
//! and parameters are in `gpu_material_library`.

pub mod gpu_codegen;
pub mod gpu_material;
pub mod gpu_material_library;
mod gpu_material_library_generated;
pub mod gpu_node_graph;
