// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The dependency graph, after the original's `source/blender/depsgraph`: which data depends on
//! which, what has to be evaluated again when something changes, the evaluated copies of the
//! [`Main`](blenkernel::bmain::Main)'s IDs and their evaluation on all threads.
//!
//! - [`Depsgraph`]: the graph for a view layer. [`Depsgraph::build`] makes it from the data
//!   (`builder`), tags say what changed (`depsgraph_tag`), [`Depsgraph::evaluate_on_refresh`] and
//!   [`Depsgraph::evaluate_on_framechange`] bring the evaluated copies up to date (`eval`).
//! - The evaluated data is asked for through [`query`] and the objects to draw through
//!   [`query_iter`].
//! - What other parts of the program evaluate (modifiers, poses, constraints, curves, animation)
//!   comes in through the traits of [`parts`].

// Constants have the original's names.
#![allow(non_upper_case_globals)]

pub mod anim;
pub mod anim_props;
pub mod builder;
mod depsgraph;
pub mod depsgraph_debug;
mod depsgraph_tag;
pub mod display;
pub mod eval;
mod geometry;
mod idprop;
pub mod mball;
pub mod mesh_data_update;
pub mod node;
pub mod object_bounds;
pub mod object_dupli;
pub mod parts;
pub mod query;
pub mod query_iter;
pub mod rig;
mod rna_data;
mod scene_update;

pub use depsgraph::{Depsgraph, EvalId, EvalMode, EvalRead, Names};
pub use depsgraph_tag::{UpdateSource, collection_sync_remap, id_tag_update};
pub use geometry::{curve_point, mesh, mesh_attribute, positions};
pub use object_dupli::DupliObject;
pub use query::Update;
pub use query_iter::{DrawObject, ObjectIterSettings};
