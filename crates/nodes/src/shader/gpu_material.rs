// SPDX-FileCopyrightText: 2006 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/intern/gpu_material.cc (v5.3.1): `GPU_material_from_nodetree`.

//! A tree's material for the GPU. It is here and not in the `gpu` crate, as it calls the nodes.

use crate::intern::shader_nodes_inline::{
    ErrorMessage, InlineShaderNodeTreeParams, TreeOwner, inline_shader_node_tree,
};
use crate::shader::node_shader_tree::ntree_gpu_material_nodes;
use blenkernel::node::NodeTree;
use dna::Ptr;
use gpu::material::gpu_material::GPUMaterial;
use std::sync::Arc;

/// What a node needs to know of an image (`Image`, and its colour space's settings).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImageInfo {
    /// The image's lasting number.
    pub id: u64,
    /// `IMA_SRC_TILED`.
    pub is_tiled: bool,
    /// `IMA_ALPHA_IGNORE`, `IMA_ALPHA_CHANNEL_PACKED`, ...
    pub alpha_mode: i32,
    /// `IMB_colormanagement_space_name_is_data`.
    pub is_data: bool,
}

/// The data-blocks nodes use, and what is worked out outside of the tree.
pub trait MaterialSources {
    fn image(&self, id: Ptr) -> Option<ImageInfo>;

    /// `world_to_object` of an object, by columns.
    fn world_to_object(&self, _id: Ptr) -> Option<[[f32; 4]; 4]> {
        None
    }

    /// `Material::index` of the material the tree is of.
    fn material_index(&self) -> f32 {
        0.0
    }
}

/// No data-blocks at all.
impl MaterialSources for () {
    fn image(&self, _id: Ptr) -> Option<ImageInfo> {
        None
    }
}

/// `GPU_material_from_nodetree` up to the pass: the material with its graph, and the errors for the
/// interface. `params` says which engine it is for.
pub fn gpu_material_from_nodetree(
    tree: &Arc<NodeTree>,
    owner: TreeOwner,
    target_engine: i16,
    sources: &dyn MaterialSources,
) -> (GPUMaterial, Vec<ErrorMessage>) {
    let mut params =
        InlineShaderNodeTreeParams { allow_preserving_repeat_zones: true, target_engine, owner, ..Default::default() };
    let mut localtree = inline_shader_node_tree(tree, &mut params);
    let mut material = GPUMaterial::new(tree.name.clone());
    ntree_gpu_material_nodes(&mut localtree, &mut material, sources);
    (material, params.error_messages)
}
