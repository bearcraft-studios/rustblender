// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The graph of the start-up scene's material, built by the calls its Principled node makes, gives
//! the code the original writes for it (`tests/data/material`), to the letter.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use gpu::material::gpu_codegen::{Dialect, GPUCodegen};
use gpu::material::gpu_material_library::GPUType;
use gpu::material::gpu_node_graph::{GPUConstantData, GPUNodeGraph, GPUNodeLink, GPUNodeSockets, GPUNodeStack};

/// The Principled node's sockets as its function takes them: type (f, b, 3, 4) and whether the value
/// is a uniform (U), a constant because the socket hides its value (C), or linked to a normal (L).
const PRINCIPLED: &str =
    "4U fU fU fU fU bU 3L fU fU fC 3U fU fU fU fU 4U fU fU 3C fC fU fU fC fU fU 4U 3L fU fU 4U 4U fU fU fU";

struct Sockets(Vec<bool>);

impl GPUNodeSockets for Sockets {
    fn input_can_be_uniform(&self, index: usize) -> bool {
        self.0[index]
    }
}

fn default_material() -> GPUNodeGraph {
    let mut graph = GPUNodeGraph::default();
    let mut normals = Vec::new();
    for _ in 0..2 {
        normals.push(graph.link("world_normals_get", vec![GPUNodeLink::ShadingData]).unwrap().remove(0));
    }
    let mut normals = normals.into_iter();
    let mut ins = Vec::new();
    let mut uniform = Vec::new();
    for socket in PRINCIPLED.split(' ') {
        let (ty, value) = match &socket[..1] {
            "f" => (GPUType::Float, GPUConstantData::Float(vec![0.0])),
            "b" => (GPUType::Bool, GPUConstantData::Bool(false)),
            "3" => (GPUType::Vec3, GPUConstantData::Float(vec![0.0; 3])),
            _ => (GPUType::Vec4, GPUConstantData::Float(vec![0.0; 4])),
        };
        let link = (&socket[1..] == "L").then(|| normals.next().unwrap());
        uniform.push(&socket[1..] == "U");
        ins.push(GPUNodeStack { ty: Some(ty), value: Some(value), link, ..Default::default() });
    }
    let mut outs = vec![GPUNodeStack { ty: Some(GPUType::Closure), ..Default::default() }];
    let extra = vec![
        GPUNodeLink::Constant(GPUConstantData::Float(vec![1.0])),
        GPUNodeLink::Constant(GPUConstantData::Float(vec![f32::from_bits(1_095_307_227)])),
        GPUNodeLink::KernelGlobals,
        GPUNodeLink::ShadingData,
    ];
    let rest = graph.stack_link(Some(&Sockets(uniform)), "node_bsdf_principled", &mut ins, &mut outs, extra).unwrap();
    assert!(rest.is_empty());
    let surface = graph.link("node_output_material_surface", vec![outs[0].link.clone().unwrap()]).unwrap().remove(0);
    graph.outlink_surface = Some(surface);
    graph
}

fn generate(graph: &mut GPUNodeGraph, dialect: Dialect) -> (String, String, Vec<&'static str>) {
    graph.prune_unused();
    let mut codegen = GPUCodegen::new(graph, dialect, 0, 0);
    codegen.generate_material_props(0.0, false);
    codegen.generate_graphs();
    codegen.extract_uniform_list();
    codegen.sort_uniform_inputs();
    codegen.generate_resources();
    codegen.generate_attribs();
    assert!(codegen.output.volume.serialized.is_empty() && codegen.output.displacement.serialized.is_empty());
    (
        codegen.output.surface.serialized.clone(),
        codegen.output.typedef_source.clone(),
        codegen.output.surface.dependencies.clone(),
    )
}

#[test]
fn the_default_material_is_written_as_the_original_writes_it() {
    let mut graph = default_material();
    // A `set_*` node was made for each of the 28 uniforms; all but the boolean's are passed by.
    assert_eq!(graph.nodes.len(), 2 + 28 + 1 + 1);
    let (surface, node_tree, dependencies) = generate(&mut graph, Dialect::Glsl);
    assert_eq!(graph.nodes.len(), 5);
    let expected = include_str!("data/material/default_surface.glsl").replace("\r\n", "\n");
    let differing = surface.lines().zip(expected.lines()).filter(|(ours, theirs)| ours != theirs).count();
    assert_eq!(surface.trim_end(), expected.trim_end(), "{differing} lines differ");
    let expected = include_str!("data/material/default_node_tree.glsl").replace("\r\n", "\n");
    assert_eq!(node_tree.trim_end(), expected.trim_end());
    assert_eq!(
        dependencies,
        [
            "gpu_shader_material_implicit_defaults.bsl.hh",
            "gpu_shader_material_output_material.bsl.hh",
            "gpu_shader_material_principled.bsl.hh",
            "gpu_shader_material_set.bsl.hh"
        ]
    );
}

#[test]
fn the_same_calls_in_wgsl() {
    let (surface, node_tree, _) = generate(&mut default_material(), Dialect::Wgsl);
    for line in [
        "var tmp2: vec3f;\nworld_normals_get(sd, &tmp2);",
        "var tmp6: bool;\nset_bool(node_tree.u5, &tmp6);",
        "let cons16: f32 = f32(bitcast<f32>(0u));",
        "let cons25: vec3f = vec3f(bitcast<f32>(0u), bitcast<f32>(0u), bitcast<f32>(0u));",
        "cons41, cons42, kg, sd, &tmp45);",
        "var tmp47: Closure;\nnode_output_material_surface(tmp45, &tmp47);\n\nreturn tmp47;",
    ] {
        assert!(surface.contains(line), "{line} is not in\n{surface}");
    }
    assert!(
        node_tree.starts_with("struct NodeTree {\n  u7: vec4f,\n")
            && node_tree.contains("  thickness_mode: u32,\n  u5: u32,\n}")
    );
}

#[test]
fn a_function_the_library_lacks_is_refused_and_unused_resources_go() {
    let mut graph = GPUNodeGraph::default();
    assert!(graph.link("node_that_is_not_there", Vec::new()).is_none());
    let image = graph.image(7, None, 0);
    assert_eq!(graph.image(7, None, 0), image);
    let _band = graph.color_band(0, 0);
    assert_eq!(
        graph.textures.iter().flatten().map(|t| t.sampler_name.as_str()).collect::<Vec<_>>(),
        ["samp0", "samp1"]
    );
    graph.prune_unused();
    // Nothing reads them through a node that is kept, but their users are the links made.
    assert_eq!(graph.textures.iter().flatten().count(), 2);
}
