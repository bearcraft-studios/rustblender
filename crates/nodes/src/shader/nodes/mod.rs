// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/shader/nodes (v5.3.1): the GPU functions of the nodes, a module for each of
// the menu's sections, in it one function for each node_shader_*.cc, in their order.

//! What each shader node adds to a material's graph (`bNodeType::gpu_fn`), and what it gives when
//! all its inputs are known (`build_multi_function`).

mod closures;
mod converters;
mod fold;
mod inputs;
pub mod names_generated;
mod outputs;
mod textures;

pub use fold::{Folded, fold};

use crate::shader::node_shader_util::{KERNEL_GLOBALS, SHADING_DATA, ShaderNode, default_from_shading, stack_link};
use blenkernel::node::{InOut, NodeId, NodeTree, SOCK_UNAVAIL};
use gpu::material::gpu_material::GPUMaterial;
use gpu::material::gpu_node_graph::{GPUNodeLink, GPUNodeStack};

/// `NodeGPUExecFunction`: false where a node does nothing.
pub type GpuFn = fn(&mut GPUMaterial, &ShaderNode<'_>, &mut [GPUNodeStack], &mut [GPUNodeStack]) -> bool;

/// The arguments after a node's sockets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Extra {
    None,
    Shading,
    Globals,
    GlobalsAndShading,
}

impl Extra {
    fn links(self) -> Vec<GPUNodeLink> {
        match self {
            Self::None => Vec::new(),
            Self::Shading => vec![SHADING_DATA],
            Self::Globals => vec![KERNEL_GLOBALS],
            Self::GlobalsAndShading => vec![KERNEL_GLOBALS, SHADING_DATA],
        }
    }
}

/// The body most nodes have: the normal for the inputs at `normals` that have no link, the flags,
/// and one function of the sockets.
struct Plain {
    normals: &'static [usize],
    flags: u32,
    function: &'static str,
    extra: Extra,
}

impl Plain {
    fn run(
        &self,
        mat: &mut GPUMaterial,
        node: &ShaderNode<'_>,
        ins: &mut [GPUNodeStack],
        outs: &mut [GPUNodeStack],
    ) -> bool {
        for &index in self.normals {
            default_from_shading(mat, ins, index, "world_normals_get");
        }
        if self.flags != 0 {
            mat.flag_set(self.flags);
        }
        stack_link(mat, node, self.function, ins, outs, self.extra.links())
    }
}

/// A [`GpuFn`] that is only a [`Plain`].
macro_rules! plain {
    ($function:literal, $normals:expr, $flags:expr, $extra:ident) => {
        |mat, node, ins, outs| {
            const PLAIN: $crate::shader::nodes::Plain = $crate::shader::nodes::Plain {
                normals: &$normals,
                flags: $flags,
                function: $function,
                extra: $crate::shader::nodes::Extra::$extra,
            };
            PLAIN.run(mat, node, ins, outs)
        }
    };
}
use plain;

/// `bNodeType::gpu_fn` of a type, None for one that has none.
#[must_use]
pub fn gpu_fn(idname: &str) -> Option<GpuFn> {
    closures::gpu_fn(idname)
        .or_else(|| inputs::gpu_fn(idname))
        .or_else(|| converters::gpu_fn(idname))
        .or_else(|| textures::gpu_fn(idname))
        .or_else(|| outputs::gpu_fn(idname))
}

/// `NODE_CLASS_OUTPUT`.
#[must_use]
pub fn is_output_class(idname: &str) -> bool {
    matches!(
        idname,
        "ShaderNodeOutputMaterial"
            | "ShaderNodeOutputWorld"
            | "ShaderNodeOutputLight"
            | "ShaderNodeOutputLineStyle"
            | "ShaderNodeOutputAOV"
    )
}

/// `node_shader_update_vector_math`: which sockets a Vector Math node's operation uses.
pub fn update_vector_math(tree: &mut NodeTree, node: NodeId) {
    use names_generated as n;
    let Some(name) = n::vector_math(i32::from(tree.node(node).custom1)) else { return };
    let is = |names: &[&str]| names.contains(&name.strip_prefix("vector_math_").unwrap_or(name));
    let unary = is(&[
        "sine",
        "cosine",
        "tangent",
        "floor",
        "ceil",
        "scale",
        "fraction",
        "length",
        "absolute",
        "normalize",
        "round",
        "sign",
    ]);
    let gives_number = is(&["length", "distance", "dot"]);
    let available = [
        (InOut::In, 1, !unary),
        (InOut::In, 2, is(&["wrap", "faceforward", "multiply_add"])),
        (InOut::In, 3, is(&["scale", "refract"])),
        (InOut::Out, 0, !gives_number),
        (InOut::Out, 1, gives_number),
    ];
    for (in_out, index, is_available) in available {
        if let Some(&socket) = tree.sockets_of(node, in_out).get(index) {
            tree.with_socket(socket, |s| {
                s.flag = if is_available { s.flag & !SOCK_UNAVAIL } else { s.flag | SOCK_UNAVAIL };
            });
        }
    }
}
