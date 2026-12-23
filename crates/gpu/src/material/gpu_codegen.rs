// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/intern/gpu_codegen.cc and gpu_codegen.hh, with
// `GPU_uniformbuf_inputs_sort` of gpu_uniform_buffer.cc (v5.3.1).

//! Shader text from a node graph: `GPUCodegen`. It writes two dialects. `Dialect::Glsl` is the
//! original's text to the letter, which is what the tests compare with the sources the original
//! writes out; `Dialect::Wgsl` is the same calls for our shaders, where a variable is declared with
//! `var`, a constant with `let` and an output is handed over as a pointer.

use super::gpu_material_library::{GPUType, gpu_material_library_get_function};
use super::gpu_node_graph::*;
use blenlib::hash::HashMurmur2A;
use std::collections::HashMap;
use std::fmt::Write as _;

/// The language the code is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialect {
    Glsl,
    Wgsl,
}

/// `GPUGraphOutput`: the body of one tree's function and the library files it calls into.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GPUGraphOutput {
    pub serialized: String,
    pub dependencies: Vec<&'static str>,
}

/// `GPUCodegenOutput`.
#[derive(Clone, Debug, Default)]
pub struct GPUCodegenOutput {
    pub attr_load: String,
    pub surface: GPUGraphOutput,
    pub volume: GPUGraphOutput,
    pub thickness: GPUGraphOutput,
    pub displacement: GPUGraphOutput,
    pub composite: GPUGraphOutput,
    pub material_functions: Vec<GPUGraphOutput>,
    /// The `NodeTree` and `UniformAttrs` structs (`typedef_source_generated`).
    pub typedef_source: String,
    /// The vertex inputs of the attributes: slot, type, name (slots count down from 15).
    pub vertex_inputs: Vec<(u32, GPUType, String)>,
    /// What the attributes hand from vertex to fragment stage (`var_attrs`): type and name.
    pub interface: Vec<(GPUType, String)>,
    /// The samplers: slot, type, name.
    pub samplers: Vec<(u32, GPUType, String)>,
}

/// One member of the `NodeTree` uniform block.
#[derive(Clone, Debug, PartialEq)]
pub struct UboInput {
    pub ty: GPUType,
    pub name: String,
    pub data: GPUConstantData,
}

/// The links of a `ListBase` of so many items, which stand in their order at first.
struct Links {
    /// Of each item, and at the end those of the list itself: its first and its last.
    next: Vec<usize>,
    prev: Vec<usize>,
}

impl Links {
    fn new(n: usize) -> Self {
        Self { next: (1..=n).chain([0]).collect(), prev: [n].into_iter().chain(0..n).collect() }
    }

    fn next(&self, link: usize) -> Option<usize> {
        self.next.get(link).copied().filter(|next| next + 1 < self.next.len())
    }

    fn join(&mut self, a: usize, b: usize) {
        if let (Some(next), Some(prev)) = (self.next.get_mut(a), self.prev.get_mut(b)) {
            (*next, *prev) = (b, a);
        }
    }

    /// `BLI_remlink` and `BLI_insertlinkafter`.
    fn move_after(&mut self, link: usize, new: usize) {
        let around = |links: &Self| Some((*links.prev.get(new)?, *links.next.get(new)?));
        let Some((before, after)) = around(self).filter(|_| link != new) else { return };
        self.join(before, after);
        let Some(&after) = self.next.get(link) else { return };
        self.join(link, new);
        self.join(new, after);
    }

    fn order(&self) -> Vec<usize> {
        let first = self.next.last().copied().filter(|first| first + 1 < self.next.len());
        std::iter::successors(first, |link| self.next(*link)).collect()
    }
}

/// `buffer_reorder_scalar_after_size3_vec`. As in the original, once the scalars run out what was
/// moved already is moved on, and the last vectors change places.
fn reorder_scalar_after_size3_vec(
    types: &[GPUType],
    links: &mut Links,
    first: Option<usize>,
    size3: GPUType,
    first_links: &mut [(GPUType, Option<usize>)],
) {
    let mut link = first;
    while let Some(at) = link.filter(|i| types.get(*i) == Some(&size3)) {
        let next = links.next(at);
        if next.and_then(|i| types.get(i)).is_none_or(|ty| ty.is_ubo_scalar()) {
            break;
        }
        for scalar_type in [GPUType::Float, GPUType::Int, GPUType::Bool] {
            let Some((_, scalar)) = first_links.iter_mut().find(|(ty, _)| *ty == scalar_type) else { continue };
            if let Some(input) = *scalar {
                *scalar = links.next(input);
                links.move_after(at, input);
                break;
            }
        }
        link = next;
    }
}

/// `GPUCodegen`.
pub struct GPUCodegen<'a> {
    pub graph: &'a mut GPUNodeGraph,
    pub dialect: Dialect,
    pub output: GPUCodegenOutput,
    /// The weights of red, green and blue in a grey (`IMB_colormanagement_get_luminance_coefficients`).
    pub luminance_coefficients: [f32; 3],
    ubo_inputs: Vec<UboInput>,
    hm2a: HashMurmur2A,
    hash: u32,
    nodes_total: u32,
    textures_total: u32,
    uniforms_total: u32,
}

fn input_name(graph: &GPUNodeGraph, input: &GPUInput) -> String {
    let zone_or = |name: &str| format!("{}{}", if input.is_zone_io { "zone" } else { name }, input.id);
    match &input.source {
        GPUDataSource::FunctionCall(_) | GPUDataSource::Output => zone_or("tmp"),
        GPUDataSource::Constant(_) => zone_or("cons"),
        GPUDataSource::Uniform(_) => format!("node_tree.u{}{}", input.id, if input.is_duplicate { "b" } else { "" }),
        GPUDataSource::Attr(i) => {
            format!("var_attrs.v{}", graph.attributes.get(*i).and_then(|a| a.as_ref()).map_or(-1, |a| a.id))
        }
        GPUDataSource::UniformAttr(i) => format!(
            "UNI_ATTR(unf_attrs[resource_id].attr{})",
            graph.uniform_attrs.get(*i).and_then(|a| a.as_ref()).map_or(-1, |a| a.id)
        ),
        GPUDataSource::LayerAttr(i) => {
            format!(
                "attr_load_layer(kg, {})",
                graph.layer_attrs.get(*i).and_then(|a| a.as_ref()).map_or(0, |a| a.hash_code)
            )
        }
        GPUDataSource::Struct => zone_or("strct"),
        GPUDataSource::ShadingData => "sd".to_owned(),
        GPUDataSource::KernelGlobals => "kg".to_owned(),
        GPUDataSource::Tex(i) => {
            graph.textures.get(*i).and_then(|t| t.as_ref()).map_or(String::new(), |t| t.sampler_name.clone())
        }
        GPUDataSource::TexTiledMapping(i) => {
            graph.textures.get(*i).and_then(|t| t.as_ref()).map_or(String::new(), |t| t.tiled_mapping_name.clone())
        }
        GPUDataSource::Cryptomatte(_) | GPUDataSource::ThicknessMode(_) => String::new(),
    }
}

fn output_name(output: &GPUOutput) -> String {
    format!("{}{}", if output.is_zone_io { "zone" } else { "tmp" }, output.id)
}

fn float_type_from_element_count(count: usize) -> GPUType {
    match count {
        1 => GPUType::Float,
        2 => GPUType::Vec2,
        3 => GPUType::Vec3,
        4 => GPUType::Vec4,
        9 => GPUType::Mat3,
        _ => GPUType::Mat4,
    }
}

impl Dialect {
    fn type_name(self, ty: GPUType) -> &'static str {
        if self == Dialect::Glsl { ty.name() } else { ty.wgsl_name() }
    }

    /// The constructor of a span of floats, each written by its bits so that none is rounded.
    fn floats(self, values: &[f32]) -> String {
        let (ty, wrap) = (self.type_name(float_type_from_element_count(values.len())), self == Dialect::Glsl);
        let parts: Vec<String> = values
            .iter()
            .map(|v| {
                if wrap {
                    format!("uintBitsToFloat({}u)", v.to_bits())
                } else {
                    format!("bitcast<f32>({}u)", v.to_bits())
                }
            })
            .collect();
        format!("{ty}({})", parts.join(", "))
    }

    fn constant(self, ty: GPUType, data: &GPUConstantData) -> String {
        match data {
            GPUConstantData::Float(values) => self.floats(values),
            GPUConstantData::Int(values) => {
                let parts: Vec<String> = values.iter().map(i32::to_string).collect();
                format!("{}({})", self.type_name(ty), parts.join(", "))
            }
            GPUConstantData::Bool(value) => format!("bool({value})"),
        }
    }

    /// `TYPE NAME` of a declaration; a duplicate is assigned to, not declared.
    fn declare(self, ty: Option<GPUType>, name: &str, constant: bool) -> String {
        match (self, ty) {
            (Dialect::Glsl, Some(ty)) => format!("{} {name}", ty.name()),
            (Dialect::Glsl, None) => format!(" {name}"),
            (Dialect::Wgsl, Some(ty)) => format!("{} {name}: {}", if constant { "let" } else { "var" }, ty.wgsl_name()),
            (Dialect::Wgsl, None) => name.to_owned(),
        }
    }
}

impl<'a> GPUCodegen<'a> {
    /// `GPUCodegen::GPUCodegen`: the hash starts from the material's number and flags.
    pub fn new(graph: &'a mut GPUNodeGraph, dialect: Dialect, material_uuid: u32, material_flag: i32) -> Self {
        let mut hm2a = HashMurmur2A::new(material_uuid);
        hm2a.add_int(material_flag);
        Self {
            graph,
            dialect,
            output: GPUCodegenOutput::default(),
            luminance_coefficients: [0.2126, 0.7152, 0.0722],
            ubo_inputs: Vec::new(),
            hm2a,
            hash: 0,
            nodes_total: 0,
            textures_total: 0,
            uniforms_total: 0,
        }
    }

    /// `hash_get`: the same for two materials that need the same shader.
    pub fn hash_get(&self) -> u32 {
        self.hash
    }

    /// The members of the `NodeTree` block in the order of the buffer, with their values.
    pub fn ubo_inputs(&self) -> &[UboInput] {
        &self.ubo_inputs
    }

    /// `should_optimize_heuristic`.
    pub fn should_optimize_heuristic(&self) -> bool {
        (self.nodes_total >= 60 || self.textures_total >= 4 || self.uniforms_total >= 64)
            && (self.textures_total >= 1 && self.uniforms_total >= 8 && self.nodes_total >= 4)
    }

    /// `generate_material_props`: the material's cryptomatte hash (zero without a material) and
    /// whether its thickness is that of a slab.
    pub fn generate_material_props(&mut self, cryptomatte_hash: f32, thickness_mode: bool) {
        self.ubo_inputs.push(UboInput {
            ty: GPUType::Float,
            name: "crypto_hash".to_owned(),
            data: GPUConstantData::Float(vec![cryptomatte_hash]),
        });
        self.ubo_inputs.push(UboInput {
            ty: GPUType::Bool,
            name: "thickness_mode".to_owned(),
            data: GPUConstantData::Bool(thickness_mode),
        });
    }

    /// `extract_uniform_list`, after `set_unique_ids` so that the members have their names.
    pub fn extract_uniform_list(&mut self) {
        for input in self.graph.nodes.iter().flat_map(|node| &node.inputs) {
            if let (GPUDataSource::Uniform(data), None) = (&input.source, input.link) {
                let name = format!("u{}{}", input.id, if input.is_duplicate { "b" } else { "" });
                self.ubo_inputs.push(UboInput { ty: input.ty, name, data: data.clone() });
                self.uniforms_total += 1;
            }
        }
    }

    /// `sort_uniform_inputs` (`GPU_uniformbuf_inputs_sort`): the widest first, and a scalar behind
    /// every vector of three so that nothing needs padding.
    pub fn sort_uniform_inputs(&mut self) {
        // `inputs_cmp` under a sort that keeps the order of equals.
        self.ubo_inputs.sort_by(|a, b| b.ty.element_count().cmp(&a.ty.element_count()).then(a.ty.cmp(&b.ty)));
        // The list's links by the members' numbers, one more than the last being none.
        let types: Vec<GPUType> = self.ubo_inputs.iter().map(|input| input.ty).collect();
        let mut links = Links::new(types.len());
        let mut first_links: Vec<(GPUType, Option<usize>)> = Vec::new();
        for (i, ty) in types.iter().enumerate() {
            if first_links.last().is_none_or(|(last, _)| last != ty) {
                first_links.push((*ty, Some(i)));
            }
        }
        for size3 in [GPUType::Vec3, GPUType::Int3] {
            let first = first_links.iter().find(|(ty, _)| *ty == size3).and_then(|(_, first)| *first);
            reorder_scalar_after_size3_vec(&types, &mut links, first, size3, &mut first_links);
        }
        let mut sorted: Vec<Option<UboInput>> = std::mem::take(&mut self.ubo_inputs).into_iter().map(Some).collect();
        self.ubo_inputs = links.order().into_iter().filter_map(|i| sorted.get_mut(i)?.take()).collect();
    }

    /// `GPU_uniformbuf_create_from_list`: the block's bytes, once its members are sorted.
    #[must_use]
    pub fn uniform_buffer_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (i, input) in self.ubo_inputs.iter().enumerate() {
            let begin = bytes.len();
            let count = input.ty.element_count();
            match &input.data {
                GPUConstantData::Float(v) => bytes.extend(v.iter().take(count).flat_map(|v| v.to_ne_bytes())),
                GPUConstantData::Int(v) => bytes.extend(v.iter().take(count).flat_map(|v| v.to_ne_bytes())),
                GPUConstantData::Bool(v) => bytes.extend(u32::from(*v).to_ne_bytes()),
            }
            // `get_padded_gpu_type`: a vector of three that no scalar follows takes the room of four.
            let is_padded = matches!(input.ty, GPUType::Vec3 | GPUType::Int3)
                && self.ubo_inputs.get(i + 1).is_some_and(|next| !next.ty.is_ubo_scalar());
            bytes.resize(begin + 4 * (count + usize::from(is_padded)), 0);
        }
        bytes.resize(bytes.len().next_multiple_of(16), 0);
        bytes
    }

    /// `generate_resources`: the samplers and the structs of the uniform blocks.
    pub fn generate_resources(&mut self) {
        let mut slot = 0u32;
        for texture in self.graph.textures.iter().flatten() {
            let name = texture.sampler_name.clone();
            if texture.source.colorband.is_some() {
                self.output.samplers.push((slot, GPUType::Tex1DArray, name));
                slot += 1;
            } else if texture.source.sky.is_some() {
                self.output.samplers.push((0, GPUType::Tex2DArray, name));
            } else if !texture.tiled_mapping_name.is_empty() {
                self.output.samplers.push((slot, GPUType::Tex2DArray, name));
                self.output.samplers.push((slot + 1, GPUType::Tex1DArray, texture.tiled_mapping_name.clone()));
                slot += 2;
            } else {
                self.output.samplers.push((slot, GPUType::Tex2D, name));
                slot += 1;
            }
        }
        self.textures_total = slot;
        let glsl = self.dialect == Dialect::Glsl;
        let mut ss = String::new();
        if !self.ubo_inputs.is_empty() {
            ss.push_str("struct NodeTree {\n");
            for input in &self.ubo_inputs {
                let ty = match (input.ty, glsl) {
                    (GPUType::Bool, true) => "bool32_t",
                    (GPUType::Bool, false) => "u32",
                    (ty, _) => self.dialect.type_name(ty),
                };
                let _ =
                    if glsl { writeln!(ss, "{ty} {};", input.name) } else { writeln!(ss, "  {}: {ty},", input.name) };
            }
            ss.push_str(if glsl {
                "};\n#define NodeTree_host_shared_ NodeTree\n#define NodeTree_host_shared_uniform_ NodeTree\n\n"
            } else {
                "}\n\n"
            });
        }
        let mut uniform_attrs: Vec<i32> = self.graph.uniform_attrs.iter().flatten().map(|attr| attr.id).collect();
        uniform_attrs.sort_unstable();
        if !uniform_attrs.is_empty() {
            ss.push_str("struct UniformAttrs {\n");
            for id in uniform_attrs {
                let _ = if glsl { writeln!(ss, "vec4 attr{id};") } else { writeln!(ss, "  attr{id}: vec4f,") };
            }
            ss.push_str(if glsl { "};\n\n" } else { "}\n\n" });
        }
        self.output.typedef_source = ss;
    }

    /// `generate_attribs`: how the vertex stage loads every attribute the graph reads.
    pub fn generate_attribs(&mut self) {
        self.output.attr_load.clear();
        let mut slot = 15i32;
        for (attr_n, attr) in self.graph.attributes.iter().flatten().enumerate() {
            if slot == -1 {
                log::error!("Too many attributes");
                break;
            }
            let (attr_name, var_name) = (attr.input_name.clone(), format!("v{}", attr.id));
            let (input_type, iface_type, load) = if attr.is_hair_length || attr.is_hair_intercept {
                (GPUType::Float, GPUType::Float, "attr_load_float")
            } else {
                match attr.ty {
                    GPUAttributeDomain::Orco => (GPUType::Vec4, GPUType::Vec3, "attr_load_orco"),
                    GPUAttributeDomain::Tangent => (GPUType::Vec4, GPUType::Vec4, "attr_load_tangent"),
                    GPUAttributeDomain::AutoFromName => (GPUType::Vec4, GPUType::Vec4, "attr_load_float4"),
                }
            };
            let _ = writeln!(self.output.attr_load, "var_attrs.{var_name} = {load}(domain, {attr_name}, {attr_n});");
            self.output.vertex_inputs.push((slot as u32, input_type, attr_name));
            self.output.interface.push((iface_type, var_name));
            slot -= 1;
        }
    }

    /// `set_unique_ids`.
    pub fn set_unique_ids(&mut self) {
        let mut zone_starts: HashMap<i32, usize> = HashMap::new();
        let mut zone_ends: HashMap<i32, usize> = HashMap::new();
        let mut id = 1;
        for (index, node) in self.graph.nodes.iter_mut().enumerate() {
            for input in &mut node.inputs {
                input.id = id;
                id += 1;
            }
            for output in &mut node.outputs {
                output.id = id;
                id += 1;
            }
            if node.zone_index != -1 {
                let map = if node.is_zone_end { &mut zone_ends } else { &mut zone_starts };
                map.entry(node.zone_index).or_insert(index);
            }
        }
        // The values a zone carries round have one name at its start and its end.
        for (zone_index, end) in zone_ends {
            let Some(&start) = zone_starts.get(&zone_index) else { continue };
            let Some(start_node) = self.graph.nodes.get_mut(start) else { continue };
            let first_in = start_node
                .inputs
                .iter()
                .position(|i| i.is_zone_io)
                .unwrap_or(start_node.inputs.len().saturating_sub(1));
            let ids: Vec<i32> = start_node.inputs.iter().skip(first_in).map(|input| input.id).collect();
            let first_out = start_node
                .outputs
                .iter()
                .position(|o| o.is_zone_io)
                .unwrap_or(start_node.outputs.len().saturating_sub(1));
            for (output, id) in start_node.outputs.iter_mut().skip(first_out).zip(&ids) {
                output.id = *id;
            }
            let Some(end_node) = self.graph.nodes.get_mut(end) else { continue };
            let first_in =
                end_node.inputs.iter().position(|i| i.is_zone_io).unwrap_or(end_node.inputs.len().saturating_sub(1));
            for (input, id) in end_node.inputs.iter_mut().skip(first_in).zip(&ids) {
                input.id = *id;
            }
            let first_out =
                end_node.outputs.iter().position(|o| o.is_zone_io).unwrap_or(end_node.outputs.len().saturating_sub(1));
            for (output, id) in end_node.outputs.iter_mut().skip(first_out).zip(&ids) {
                output.id = *id;
            }
        }
    }

    /// `source_reference` of `node_serialize`: an output or an attribute, converted to the type
    /// the input wants.
    fn source_reference(&self, input: &GPUInput) -> String {
        let (from, name) = match (&input.source, input.link.and_then(|link| self.graph.output(link))) {
            (GPUDataSource::Attr(i), _) => (
                self.graph.attributes.get(*i).and_then(|a| a.as_ref()).map_or(GPUType::None, |a| a.gputype),
                input_name(self.graph, input),
            ),
            (_, Some(output)) => (output.ty, output_name(output)),
            // The node it read was pruned: the original would follow a freed pointer here.
            (_, None) => (input.ty, input_name(self.graph, input)),
        };
        let to = input.ty;
        if from == to {
            return name;
        }
        let mut text = format!("{}_from_{}({name}", to.name(), from.name());
        if from == GPUType::Vec4 && matches!(to, GPUType::Float | GPUType::Int | GPUType::Bool) {
            let _ = write!(text, ", {}", self.dialect.floats(&self.luminance_coefficients));
        }
        text.push(')');
        text
    }

    /// `node_serialize`.
    fn node_serialize(&mut self, used_libraries: &mut Vec<&'static str>, eval_ss: &mut String, node: &GPUNode) {
        // `gpu_material_library_use_function`.
        if let Some(function) = gpu_material_library_get_function(&node.name)
            && !used_libraries.contains(&function.source)
        {
            used_libraries.push(function.source);
        }
        let d = self.dialect;
        for input in &node.inputs {
            let ty = (!input.is_duplicate).then_some(input.ty);
            let name = input_name(self.graph, input);
            match &input.source {
                GPUDataSource::FunctionCall(call) => {
                    let pass = if d == Dialect::Glsl { name.clone() } else { format!("&{name}") };
                    let _ = writeln!(eval_ss, "{}; {call}{pass});", d.declare(ty, &name, false));
                }
                GPUDataSource::ShadingData | GPUDataSource::KernelGlobals => {}
                GPUDataSource::Struct => {
                    let _ = writeln!(eval_ss, "{} = CLOSURE_DEFAULT;", d.declare(Some(input.ty), &name, false));
                }
                GPUDataSource::Constant(data) => {
                    if !input.is_duplicate {
                        let _ = writeln!(
                            eval_ss,
                            "{} = {};",
                            d.declare(ty, &name, !input.is_zone_io),
                            d.constant(input.ty, data)
                        );
                    }
                }
                GPUDataSource::Output | GPUDataSource::Attr(_) => {
                    if input.is_zone_io {
                        let _ =
                            writeln!(eval_ss, "{} = {};", d.declare(ty, &name, false), self.source_reference(input));
                    }
                }
                _ => {
                    if input.is_zone_io && (!input.is_duplicate || input.link.is_none()) {
                        let _ = writeln!(eval_ss, "{} = {name};", d.declare(ty, &format!("zone{}", input.id), false));
                    }
                }
            }
        }
        for output in node.outputs.iter().take_while(|output| !output.is_zone_io) {
            if !matches!(output.ty, GPUType::ShadingData | GPUType::KernelGlobals) {
                let _ = writeln!(eval_ss, "{};", d.declare(Some(output.ty), &output_name(output), false));
            }
        }
        let mut arguments: Vec<String> = Vec::new();
        for input in node.inputs.iter().take_while(|input| !input.is_zone_io) {
            arguments.push(match input.source {
                GPUDataSource::Output | GPUDataSource::Attr(_) => self.source_reference(input),
                _ => input_name(self.graph, input),
            });
        }
        for output in node.outputs.iter().take_while(|output| !output.is_zone_io) {
            arguments.push(match output.ty {
                GPUType::KernelGlobals => "kg".to_owned(),
                GPUType::ShadingData => "sd".to_owned(),
                _ if d == Dialect::Glsl => output_name(output),
                _ => format!("&{}", output_name(output)),
            });
        }
        let _ = write!(eval_ss, "{}({});\n\n", node.name, arguments.join(", "));
        self.nodes_total += 1;
    }

    /// `graph_serialize`: the nodes with one of the tags, in the graph's order, and what the tree
    /// gives back. Empty when no node has the tag.
    fn graph_serialize(
        &mut self,
        tree_tag: GPUNodeTag,
        output_link: Option<&GPUNodeLink>,
        output_default: Option<&str>,
        always: bool,
    ) -> GPUGraphOutput {
        if output_link.is_none() && output_default.is_none() && !always {
            return GPUGraphOutput::default();
        }
        let mut used_libraries = Vec::new();
        let mut eval_ss = String::new();
        let nodes: Vec<GPUNode> = self.graph.nodes.iter().filter(|node| node.tag & tree_tag != 0).cloned().collect();
        for node in &nodes {
            self.node_serialize(&mut used_libraries, &mut eval_ss, node);
        }
        if !always {
            if nodes.is_empty() {
                return GPUGraphOutput::default();
            }
            let result = match output_link {
                Some(GPUNodeLink::Output(reference)) => self.graph.output(*reference).map(output_name),
                _ => output_default.map(str::to_owned),
            };
            let _ = writeln!(eval_ss, "return {};", result.unwrap_or_default());
        }
        self.hm2a.add(eval_ss.as_bytes());
        used_libraries.sort_unstable();
        GPUGraphOutput { serialized: eval_ss, dependencies: used_libraries }
    }

    /// `generate_graphs`.
    pub fn generate_graphs(&mut self) {
        self.set_unique_ids();
        let surface = self.graph.outlink_surface.clone();
        self.output.surface = self.graph_serialize(
            GPU_NODE_TAG_SURFACE | GPU_NODE_TAG_AOV,
            surface.as_ref(),
            Some("CLOSURE_DEFAULT"),
            false,
        );
        let volume = self.graph.outlink_volume.clone();
        self.output.volume = self.graph_serialize(GPU_NODE_TAG_VOLUME, volume.as_ref(), Some("CLOSURE_DEFAULT"), false);
        let displacement = self.graph.outlink_displacement.clone();
        self.output.displacement = self.graph_serialize(GPU_NODE_TAG_DISPLACEMENT, displacement.as_ref(), None, false);
        let thickness = self.graph.outlink_thickness.clone();
        self.output.thickness = self.graph_serialize(GPU_NODE_TAG_THICKNESS, thickness.as_ref(), None, false);
        if !self.graph.outlink_compositor.is_empty() {
            self.output.composite = self.graph_serialize(GPU_NODE_TAG_COMPOSITOR, None, None, true);
        }
        let functions = self.graph.material_functions.clone();
        for (name, outlink) in &functions {
            // Only the nodes of this one function carry the tag while it is written.
            for node in &mut self.graph.nodes {
                node.tag &= !GPU_NODE_TAG_FUNCTION;
            }
            self.graph.nodes_tag(Some(outlink), GPU_NODE_TAG_FUNCTION);
            let graph = self.graph_serialize(GPU_NODE_TAG_FUNCTION, Some(outlink), None, false);
            let head = match self.dialect {
                Dialect::Glsl => format!("float {name}(KernelGlobals kg, ShadingData sd) {{\n"),
                Dialect::Wgsl => format!("fn {name}(kg: KernelGlobals, sd: ShadingData) -> f32 {{\n"),
            };
            self.output.material_functions.push(GPUGraphOutput {
                serialized: format!("{head}{}}}\n\n", graph.serialized),
                dependencies: graph.dependencies,
            });
        }
        for (_, outlink) in &functions {
            self.graph.nodes_tag(Some(outlink), GPU_NODE_TAG_FUNCTION);
        }
        for attr in self.graph.attributes.iter().flatten() {
            self.hm2a.add(attr.name.as_bytes());
        }
        self.hash = self.hm2a.end();
    }
}
