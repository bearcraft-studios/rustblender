// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/nodes/shader/node_shader_util.cc (v5.3.1), the parts that make
// shaders of nodes.

//! What the shader nodes' GPU functions share, and the walk over a tree that calls them.

use crate::intern::node_exec::{NodeStack, NodeTreeExec};
use crate::intern::shader_nodes_inline::luminance;
use crate::shader::gpu_material::MaterialSources;
use crate::shader::nodes::{gpu_fn, is_output_class};
use blenkernel::node::{
    InOut, Node, NodeId, NodeTree, SOCK_BOOLEAN, SOCK_FLOAT, SOCK_HIDE_VALUE, SOCK_INT, SOCK_RGBA, SOCK_ROTATION,
    SOCK_SHADER, SOCK_VECTOR, Socket, SocketValue,
};
use dna::DnaStruct;
use gpu::material::gpu_material::GPUMaterial;
use gpu::material::gpu_material_library::GPUType;
use gpu::material::gpu_node_graph::{GPUAttributeDomain, GPUConstantData, GPUNodeLink, GPUNodeSockets, GPUNodeStack};

/// The node a GPU function is called for.
#[derive(Clone, Copy)]
pub struct ShaderNode<'a> {
    pub tree: &'a NodeTree,
    pub id: NodeId,
    pub node: &'a Node,
    /// The images and other data-blocks nodes use.
    pub sources: &'a dyn MaterialSources,
}

impl ShaderNode<'_> {
    #[must_use]
    pub fn storage<T: DnaStruct>(&self) -> T {
        self.node.storage()
    }

    /// The input with this place.
    #[must_use]
    pub fn input(&self, index: usize) -> &Socket {
        self.tree.socket(self.node.inputs.get(index).copied().unwrap_or_default())
    }

    #[must_use]
    pub fn output(&self, index: usize) -> &Socket {
        self.tree.socket(self.node.outputs.get(index).copied().unwrap_or_default())
    }

    /// The place of an output.
    #[must_use]
    pub fn output_index(&self, identifier: &str) -> Option<usize> {
        self.node.outputs.iter().position(|s| &*self.tree.socket(*s).identifier == identifier)
    }

    /// `node_find_socket` of the inputs, as its place.
    #[must_use]
    pub fn input_index(&self, identifier: &str) -> Option<usize> {
        self.node.inputs.iter().position(|s| &*self.tree.socket(*s).identifier == identifier)
    }
}

/// `GPU_shading_data`.
pub const SHADING_DATA: GPUNodeLink = GPUNodeLink::ShadingData;
/// `GPU_kernel_globals`.
pub const KERNEL_GLOBALS: GPUNodeLink = GPUNodeLink::KernelGlobals;

/// The link of a socket, a uniform of its value if it has none (`GPU_node_get_input_link`).
#[must_use]
pub fn link_or_uniform(socket: Option<&GPUNodeStack>) -> GPUNodeLink {
    socket.map_or_else(|| uniform(&[0.0; 4]), |s| s.link.clone().unwrap_or_else(|| s.uniform()))
}

/// `GPU_stack_link`.
pub fn stack_link(
    material: &mut GPUMaterial,
    node: &ShaderNode<'_>,
    name: &str,
    ins: &mut [GPUNodeStack],
    outs: &mut [GPUNodeStack],
    extra: Vec<GPUNodeLink>,
) -> bool {
    material.graph.stack_link(Some(node), name, ins, outs, extra).is_some()
}

/// The link of an input or output, None where there is no such socket.
#[must_use]
pub fn link_of(sockets: &[GPUNodeStack], index: usize) -> Option<GPUNodeLink> {
    sockets.get(index).and_then(|s| s.link.clone())
}

/// Changes an unlinked input to what `name` gives of the shading data.
pub fn default_from_shading(material: &mut GPUMaterial, ins: &mut [GPUNodeStack], index: usize, name: &str) {
    if let Some(socket) = ins.get_mut(index).filter(|s| s.link.is_none()) {
        socket.link = material.link1(name, vec![SHADING_DATA]);
    }
}

/// A name of a DNA struct: up to its first zero.
#[must_use]
pub fn dna_name(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(bytes.get(..end).unwrap_or_default()).into_owned()
}

impl GPUNodeSockets for ShaderNode<'_> {
    /// The tests `gpu_uniformbuffer_link` makes of the socket.
    fn input_can_be_uniform(&self, index: usize) -> bool {
        let socket = self.input(index);
        socket.flag & SOCK_HIDE_VALUE == 0
            && matches!(socket.ty, SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN | SOCK_VECTOR | SOCK_RGBA)
    }
}

/// `nodestack_get_vec`: the value as a socket of the type `ty` reads it.
fn nodestack_get_vec(ty: i16, ns: &NodeStack) -> [f32; 4] {
    let from = ns.vec;
    let [x, y, z, w] = from;
    let one = |v: f32| [v, 0.0, 0.0, 0.0];
    let is_number = matches!(ns.sockettype, SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN);
    match (ty, ns.sockettype) {
        (SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN, _) if is_number => one(x),
        (SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN, SOCK_RGBA) => one(luminance(&from)),
        (SOCK_FLOAT | SOCK_INT, SOCK_VECTOR) => one((x + y + z) / 3.0),
        (SOCK_FLOAT | SOCK_INT, SOCK_ROTATION) => one((x + y + z + w) / 4.0),
        (SOCK_BOOLEAN, SOCK_VECTOR) => one(f32::from(u8::from([x, y, z] != [0.0; 3]))),
        (SOCK_BOOLEAN, SOCK_ROTATION) => one(f32::from(u8::from(from != [0.0; 4]))),
        (SOCK_VECTOR, _) if is_number => [x; 4],
        (SOCK_RGBA, _) if is_number => [x, x, x, 1.0],
        (SOCK_RGBA, SOCK_VECTOR) => [x, y, z, 1.0],
        (SOCK_VECTOR | SOCK_RGBA | SOCK_ROTATION, SOCK_VECTOR | SOCK_RGBA | SOCK_ROTATION) if ty != SOCK_ROTATION => {
            from
        }
        (SOCK_ROTATION, SOCK_RGBA | SOCK_ROTATION) => from,
        (SOCK_ROTATION, _) if is_number => crate::intern::node_exec::eul_to_quat([x; 3]),
        (SOCK_ROTATION, SOCK_VECTOR) => crate::intern::node_exec::eul_to_quat([x, y, z]),
        _ => [0.0; 4],
    }
}

/// `node_gpu_stack_from_data`.
fn node_gpu_stack_from_data(socket: &Socket, ns: Option<&NodeStack>) -> GPUNodeStack {
    let Some(ns) = ns else { return GPUNodeStack { sockettype: socket.ty, ..Default::default() } };
    let vec = nodestack_get_vec(socket.ty, ns);
    let [x, y, z, _] = vec;
    let float = |values: &[f32]| Some(GPUConstantData::Float(values.to_vec()));
    let (ty, value) = match (socket.ty, &socket.value) {
        (SOCK_FLOAT, _) => (GPUType::Float, float(&[x])),
        (SOCK_INT, _) => (GPUType::Int, Some(GPUConstantData::Int(vec![x as i32]))),
        (SOCK_BOOLEAN, _) => (GPUType::Bool, Some(GPUConstantData::Bool(x > 0.0))),
        (SOCK_VECTOR, SocketValue::Vector { dimensions: 2, .. }) => (GPUType::Vec2, float(&[x, y])),
        (SOCK_VECTOR, SocketValue::Vector { dimensions: 4, .. }) => (GPUType::Vec4, float(&vec)),
        (SOCK_VECTOR, _) => (GPUType::Vec3, float(&[x, y, z])),
        (SOCK_RGBA | SOCK_ROTATION, _) => (GPUType::Vec4, float(&vec)),
        (SOCK_SHADER, _) => (GPUType::Closure, None),
        _ => (GPUType::None, None),
    };
    GPUNodeStack {
        ty: Some(ty),
        value,
        link: ns.data.clone(),
        hasinput: ns.hasinput && ns.data.is_some(),
        hasoutput: ns.hasoutput,
        sockettype: ns.sockettype,
    }
}

/// `ntreeExecGPUNodes`: calls the nodes' GPU functions in order; of the outputs only `output`'s, and
/// only nodes `depth_level` Shader to RGB nodes deep.
pub fn ntree_exec_gpu_nodes(
    exec: &mut NodeTreeExec<'_>,
    material: &mut GPUMaterial,
    output: Option<NodeId>,
    depth_level: i16,
    sources: &dyn MaterialSources,
) {
    for id in exec.nodes.clone() {
        let node = exec.tree.node(id);
        if node.tmp_flag != depth_level {
            continue;
        }
        if is_output_class(&node.idname) {
            if output != Some(id) {
                continue;
            }
        } else {
            let need_exec = node.need_exec;
            exec.tree.with_node(id, |n| n.need_exec = false);
            if !need_exec {
                continue;
            }
        }
        let tree = &*exec.tree;
        let node = tree.node(id);
        let stacks = |in_out| -> Vec<GPUNodeStack> {
            let sockets = tree.sockets_of(id, in_out).iter().map(|s| tree.socket(*s));
            sockets.map(|s| node_gpu_stack_from_data(s, exec.stack.get(s.stack_index as usize))).collect()
        };
        let (mut ins, mut outs) = (stacks(InOut::In), stacks(InOut::Out));
        let shader_node = ShaderNode { tree, id, node, sources };
        let Some(function) = gpu_fn(&node.idname) else { continue };
        if !function(material, &shader_node, &mut ins, &mut outs) {
            continue;
        }
        // `data_from_gpu_stack_list`.
        let is_kept = |ty| matches!(ty, SOCK_FLOAT | SOCK_INT | SOCK_BOOLEAN | SOCK_VECTOR | SOCK_RGBA | SOCK_SHADER);
        let kept = node.outputs.iter().filter(|s| is_kept(tree.socket(**s).ty)).count();
        let places: Vec<_> = node.outputs.iter().take(kept).map(|s| tree.socket(*s).stack_index).collect();
        for (place, gs) in places.into_iter().zip(outs) {
            if let Some(ns) = exec.stack.get_mut(place as usize) {
                ns.vec = gs.vec();
                ns.sockettype = gs.sockettype;
                ns.data = gs.link;
            }
        }
    }
}

/// `node_shader_gpu_bump_tex_coord`.
pub fn node_shader_gpu_bump_tex_coord(material: &mut GPUMaterial, link: &mut Option<GPUNodeLink>) {
    if let Some(from) = link.take() {
        *link = material.link1("differentiate_texco", vec![from]);
    }
}

/// `node_shader_gpu_default_tex_coord`.
pub fn node_shader_gpu_default_tex_coord(material: &mut GPUMaterial, link: &mut Option<GPUNodeLink>) {
    if link.is_none() {
        *link = Some(material.attribute(GPUAttributeDomain::Orco, ""));
        node_shader_gpu_bump_tex_coord(material, link);
    }
}

/// A uniform of these numbers (`GPU_uniform`).
#[must_use]
pub fn uniform(values: &[f32]) -> GPUNodeLink {
    GPUNodeLink::Uniform(GPUConstantData::Float(values.to_vec()))
}

/// A constant of these numbers (`GPU_constant`).
#[must_use]
pub fn constant(values: &[f32]) -> GPUNodeLink {
    GPUNodeLink::Constant(GPUConstantData::Float(values.to_vec()))
}

const TEXMAP_CLIP_MIN: i32 = 1;
const TEXMAP_CLIP_MAX: i32 = 2;
const TEXMAP_UNIT_MATRIX: i32 = 4;
const TEXMAP_TYPE_NORMAL: i32 = 3;

/// `node_shader_gpu_tex_mapping`.
pub fn node_shader_gpu_tex_mapping(material: &mut GPUMaterial, base: &dna::NodeTexBase, coord: &mut GPUNodeStack) {
    let texmap = &base.tex_mapping;
    let flag = texmap.flag;
    let (domin, domax) = (flag & TEXMAP_CLIP_MIN != 0, flag & TEXMAP_CLIP_MAX != 0);
    if !(domin || domax || flag & TEXMAP_UNIT_MATRIX == 0) {
        return;
    }
    let mut inputs: Vec<_> = coord.link.take().into_iter().collect();
    inputs.extend(texmap.mat.iter().map(|row| uniform(row)));
    inputs.push(uniform(&if domin { texmap.min } else { [-f32::MAX; 3] }));
    inputs.push(uniform(&if domax { texmap.max } else { [f32::MAX; 3] }));
    coord.link = material.link1("mapping_mat4", inputs);
    if texmap.r#type == TEXMAP_TYPE_NORMAL
        && let Some(link) = coord.link.take()
    {
        coord.link = material.link1("vector_normalize", vec![link]);
    }
}
