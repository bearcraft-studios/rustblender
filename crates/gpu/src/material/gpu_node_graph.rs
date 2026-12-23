// SPDX-FileCopyrightText: 2005 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/intern/gpu_node_graph.cc and gpu_node_graph.hh (v5.3.1).

//! The graph a material's nodes are turned into: every node function called, with where each of
//! its inputs comes from. The original's pointers are indices here: a link to an output names its
//! node by a number that stays when other nodes are pruned, and attributes and textures keep their
//! places in their lists (a freed one leaves a hole).
//!
//! Where the original takes C varargs, `link` and `stack_link` take the inputs as a list in the
//! order of the function's input parameters and give the output links back in the order of its
//! output parameters. `GPUNodeLink::socket` is set by nothing in v5.3.1 and is left out.

use super::gpu_material_library::{GPUFunctionQual, GPUType, gpu_material_library_get_function};

/// `GPU_MAX_ATTR`.
pub const GPU_MAX_ATTR: usize = 15;

/// `GPUNodeTag`, a set of bits.
pub type GPUNodeTag = u32;
pub const GPU_NODE_TAG_NONE: GPUNodeTag = 0;
pub const GPU_NODE_TAG_SURFACE: GPUNodeTag = 1 << 0;
pub const GPU_NODE_TAG_VOLUME: GPUNodeTag = 1 << 1;
pub const GPU_NODE_TAG_DISPLACEMENT: GPUNodeTag = 1 << 2;
pub const GPU_NODE_TAG_THICKNESS: GPUNodeTag = 1 << 3;
pub const GPU_NODE_TAG_AOV: GPUNodeTag = 1 << 4;
pub const GPU_NODE_TAG_FUNCTION: GPUNodeTag = 1 << 5;
pub const GPU_NODE_TAG_COMPOSITOR: GPUNodeTag = 1 << 6;

/// `GPUNodeLinkData` and `GPUInputConstantData`: the values of a constant or a uniform.
#[derive(Clone, Debug, PartialEq)]
pub enum GPUConstantData {
    Float(Vec<f32>),
    Int(Vec<i32>),
    Bool(bool),
}

/// An output of a node: the node's lasting number and the output's place in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GPUOutputRef {
    pub node: u32,
    pub output: u32,
}

/// `GPUNodeLink` with its `GPUNodeLinkType`.
#[derive(Clone, Debug, PartialEq)]
pub enum GPUNodeLink {
    Attr(usize),
    UniformAttr(usize),
    LayerAttr(usize),
    Colorband(usize),
    Constant(GPUConstantData),
    Image(usize),
    ImageTiled(usize),
    ImageTiledMapping(usize),
    ImageSky(usize),
    Output(GPUOutputRef),
    Uniform(GPUConstantData),
    DifferentiateFloatFn { function_name: String, filter_width: f32 },
    ShadingData,
    KernelGlobals,
}

/// `GPUDataSource` with what the original keeps in the input's union.
#[derive(Clone, Debug, PartialEq)]
pub enum GPUDataSource {
    Output,
    Constant(GPUConstantData),
    Uniform(GPUConstantData),
    Attr(usize),
    UniformAttr(usize),
    LayerAttr(usize),
    Struct,
    Tex(usize),
    TexTiledMapping(usize),
    FunctionCall(String),
    Cryptomatte(f32),
    ThicknessMode(bool),
    ShadingData,
    KernelGlobals,
}

/// `GPUInput`.
#[derive(Clone, Debug)]
pub struct GPUInput {
    pub ty: GPUType,
    /// The output it reads, for `GPUDataSource::Output`.
    pub link: Option<GPUOutputRef>,
    pub id: i32,
    pub source: GPUDataSource,
    pub is_zone_io: bool,
    pub is_duplicate: bool,
}

/// `GPUOutput`.
#[derive(Clone, Debug)]
pub struct GPUOutput {
    pub ty: GPUType,
    pub id: i32,
    pub is_zone_io: bool,
    pub is_duplicate: bool,
}

/// `GPUNode`.
#[derive(Clone, Debug)]
pub struct GPUNode {
    /// The number `GPUOutputRef::node` names it by.
    pub uid: u32,
    pub name: String,
    pub tag: GPUNodeTag,
    pub inputs: Vec<GPUInput>,
    pub outputs: Vec<GPUOutput>,
    pub zone_index: i32,
    pub is_zone_end: bool,
}

/// What `GPUMaterialAttribute::type` can be (`eCustomDataType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GPUAttributeDomain {
    Orco,
    Tangent,
    AutoFromName,
}

/// `GPUMaterialAttribute`.
#[derive(Clone, Debug)]
pub struct GPUMaterialAttribute {
    pub ty: GPUAttributeDomain,
    pub name: String,
    pub input_name: String,
    pub gputype: GPUType,
    pub id: i32,
    pub users: i32,
    pub is_default_color: bool,
    pub is_hair_length: bool,
    pub is_hair_intercept: bool,
    /// `GPU_DEFAULT_1`: ones and not zeros where a mesh has none.
    pub default_is_one: bool,
}

/// What a texture of the material shows: an image with its user and sampler, a row of the colour
/// band texture, or a layer of the sky texture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GPUTextureSource {
    /// The image's lasting number, none for bands and skies.
    pub image: Option<u64>,
    /// The image user's frame, layer, pass, view and tile, where there is one.
    pub iuser: Option<[i32; 9]>,
    pub colorband: Option<u32>,
    pub sky: Option<u32>,
    /// `GPUSamplerState` as bits.
    pub sampler_state: u32,
}

/// `GPUMaterialTexture`.
#[derive(Clone, Debug)]
pub struct GPUMaterialTexture {
    pub source: GPUTextureSource,
    pub sampler_name: String,
    pub tiled_mapping_name: String,
    pub users: i32,
}

/// `GPUUniformAttr`.
#[derive(Clone, Debug)]
pub struct GPUUniformAttr {
    pub name: String,
    pub hash_code: u32,
    pub use_dupli: bool,
    pub id: i32,
    pub users: i32,
}

/// `GPULayerAttr`.
#[derive(Clone, Debug)]
pub struct GPULayerAttr {
    pub name: String,
    pub hash_code: u32,
    pub users: i32,
}

/// `GPUNodeStack`: a socket's value as a node's `gpu_fn` gets it.
#[derive(Clone, Debug, Default)]
pub struct GPUNodeStack {
    pub ty: Option<GPUType>,
    /// None is the original's `std::monostate`.
    pub value: Option<GPUConstantData>,
    pub link: Option<GPUNodeLink>,
    pub hasinput: bool,
    pub hasoutput: bool,
    /// The type of the socket the value comes from (`eNodeSocketDatatype`).
    pub sockettype: i16,
}

/// What `gpu_uniformbuffer_link` asks of the node's socket: no `SOCK_HIDE_VALUE`, and a type of
/// boolean, integer, float, vector or colour.
pub trait GPUNodeSockets {
    fn input_can_be_uniform(&self, index: usize) -> bool;
}

const NO_PLACE: u32 = u32::MAX;

/// `GPUNodeGraph`.
#[derive(Clone, Debug, Default)]
pub struct GPUNodeGraph {
    pub nodes: Vec<GPUNode>,
    pub outlink_surface: Option<GPUNodeLink>,
    pub outlink_volume: Option<GPUNodeLink>,
    pub outlink_displacement: Option<GPUNodeLink>,
    pub outlink_thickness: Option<GPUNodeLink>,
    pub outlink_aovs: Vec<(i32, GPUNodeLink)>,
    pub material_functions: Vec<(String, GPUNodeLink)>,
    pub outlink_compositor: Vec<(i32, GPUNodeLink)>,
    pub attributes: Vec<Option<GPUMaterialAttribute>>,
    pub textures: Vec<Option<GPUMaterialTexture>>,
    pub uniform_attrs: Vec<Option<GPUUniformAttr>>,
    pub uniform_attrs_hash_code: u32,
    pub layer_attrs: Vec<Option<GPULayerAttr>>,
    next_uid: u32,
    /// Where each node is in `nodes`, by its number (`NO_PLACE` before it is there and after it is
    /// pruned): what the original has in a link's pointer.
    places: Vec<u32>,
}

/// `GPU_vertformat_safe_attr_name` (gpu_vertex_format.cc): eleven letters and digits made of the
/// name's first bytes, with a hash of the rest when it is longer than eight.
fn gpu_vertformat_safe_attr_name(attr_name: &str) -> String {
    const SAFE_CHARS: &[u8; 62] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let bytes = attr_name.as_bytes();
    let mut data = [0u8; 8];
    if bytes.len() > 8 {
        let (head, rest) = bytes.split_at(4);
        let hash = blenlib::hash::hash_mm2(rest, 0).to_le_bytes();
        for (to, from) in data.iter_mut().zip(head.iter().chain(&hash)) {
            *to = *from;
        }
    } else {
        for (to, from) in data.iter_mut().zip(bytes) {
            *to = *from;
        }
    }
    let mut value = u64::from_le_bytes(data);
    let mut safe = String::with_capacity(11);
    for _ in 0..11 {
        safe.push(SAFE_CHARS.get((value % 62) as usize).copied().map_or('a', char::from));
        value /= 62;
    }
    safe
}

/// `BLI_ghashutil_strhash_p`.
fn ghashutil_strhash(text: &str) -> u32 {
    blenlib::hash::strhash(text.as_bytes())
}

/// `BLI_ghashutil_uinthash`.
fn ghashutil_uinthash(mut key: u32) -> u32 {
    key = key.wrapping_add(!(key << 16));
    key ^= key >> 5;
    key = key.wrapping_add(key << 3);
    key ^= key >> 13;
    key = key.wrapping_add(!(key << 9));
    key ^= key >> 17;
    key
}

/// `gpu_input_constant_data_from_link`: as many values as the type has, the rest of the link left.
fn constant_data_for_type(data: &GPUConstantData, ty: GPUType) -> GPUConstantData {
    let count = ty.element_count().max(1);
    match data {
        GPUConstantData::Float(values) => {
            GPUConstantData::Float((0..count).map(|i| values.get(i).copied().unwrap_or(0.0)).collect())
        }
        GPUConstantData::Int(values) => {
            GPUConstantData::Int((0..count).map(|i| values.get(i).copied().unwrap_or(0)).collect())
        }
        GPUConstantData::Bool(value) => GPUConstantData::Bool(*value),
    }
}

/// `gpu_uniform_set_function_from_type`.
fn gpu_uniform_set_function_from_type(ty: GPUType) -> Option<&'static str> {
    match ty {
        GPUType::Float => Some("set_value"),
        GPUType::Int => Some("set_int"),
        GPUType::Bool => Some("set_bool"),
        GPUType::Vec2 => Some("set_vec2"),
        GPUType::Vec3 => Some("set_rgb"),
        GPUType::Vec4 => Some("set_rgba"),
        _ => None,
    }
}

const NEAR_ZERO: f32 = 1e-5;
const NEAR_ONE: f32 = 1.0 - 1e-5;

impl GPUNodeStack {
    /// The value's numbers, zeros where there are none.
    #[must_use]
    pub fn vec(&self) -> [f32; 4] {
        let mut out = [0.0; 4];
        match &self.value {
            Some(GPUConstantData::Float(values)) => out.iter_mut().zip(values).for_each(|(o, v)| *o = *v),
            Some(GPUConstantData::Int(values)) => out.iter_mut().zip(values).for_each(|(o, v)| *o = *v as f32),
            Some(GPUConstantData::Bool(value)) => out = [f32::from(u8::from(*value)), 0.0, 0.0, 0.0],
            None => {}
        }
        out
    }

    /// Whether it is linked, has a value of another kind than asked for, or `test` holds for it.
    fn linked_or(&self, test: impl Fn(&GPUConstantData) -> Option<bool>) -> bool {
        self.link.is_some() || self.value.as_ref().and_then(test).unwrap_or(true)
    }

    /// `might_be_tinted`: whether it can be another color than a gray.
    #[must_use]
    pub fn might_be_tinted(&self) -> bool {
        self.linked_or(|v| match v {
            GPUConstantData::Float(v) => v.get(..3).map(|v| v.windows(2).any(|w| w.first() != w.last())),
            _ => None,
        })
    }

    /// `socket_not_zero`.
    #[must_use]
    pub fn socket_not_zero(&self) -> bool {
        self.linked_or(|v| match v {
            GPUConstantData::Float(v) if v.len() == 1 => v.first().map(|v| v.clamp(0.0, 1.0) > NEAR_ZERO),
            GPUConstantData::Int(v) if v.len() == 1 => v.first().map(|v| *v != 0),
            GPUConstantData::Bool(v) => Some(*v),
            _ => None,
        })
    }

    /// `socket_not_one`.
    #[must_use]
    pub fn socket_not_one(&self) -> bool {
        self.linked_or(|v| match v {
            GPUConstantData::Float(v) if v.len() == 1 => v.first().map(|v| v.clamp(0.0, 1.0) < NEAR_ONE),
            GPUConstantData::Int(v) if v.len() == 1 => v.first().map(|v| *v != 1),
            GPUConstantData::Bool(v) => Some(!*v),
            _ => None,
        })
    }

    /// `socket_not_black`.
    #[must_use]
    pub fn socket_not_black(&self) -> bool {
        self.linked_or(|v| match v {
            GPUConstantData::Float(v) => v.get(..3).map(|v| v.iter().any(|v| v.clamp(0.0, 1.0) > NEAR_ZERO)),
            _ => None,
        })
    }

    /// `socket_not_white`.
    #[must_use]
    pub fn socket_not_white(&self) -> bool {
        self.linked_or(|v| match v {
            GPUConstantData::Float(v) => v.get(..3).map(|v| v.iter().any(|v| v.clamp(0.0, 1.0) < NEAR_ONE)),
            _ => None,
        })
    }

    /// `GPU_constant(const GPUNodeStack &)`; a socket without a value gives four zeros.
    pub fn constant(&self) -> GPUNodeLink {
        GPUNodeLink::Constant(self.value.clone().unwrap_or(GPUConstantData::Float(vec![0.0; 4])))
    }

    /// `GPU_uniform(const GPUNodeStack &)`.
    pub fn uniform(&self) -> GPUNodeLink {
        GPUNodeLink::Uniform(self.value.clone().unwrap_or(GPUConstantData::Float(vec![0.0; 4])))
    }
}

impl GPUNodeGraph {
    pub fn node(&self, uid: u32) -> Option<&GPUNode> {
        self.nodes.get(*self.places.get(uid as usize)? as usize)
    }

    fn node_mut(&mut self, uid: u32) -> Option<&mut GPUNode> {
        self.nodes.get_mut(*self.places.get(uid as usize)? as usize)
    }

    /// `BLI_addtail(&graph->nodes, node)`.
    fn add_node(&mut self, node: GPUNode) {
        if let Some(place) = self.places.get_mut(node.uid as usize) {
            *place = self.nodes.len() as u32;
        }
        self.nodes.push(node);
    }

    /// Notes again where each node is, after some were taken out.
    fn renumber_places(&mut self) {
        self.places.fill(NO_PLACE);
        for (place, node) in self.nodes.iter().enumerate() {
            if let Some(slot) = self.places.get_mut(node.uid as usize) {
                *slot = place as u32;
            }
        }
    }

    /// The output a link points at, if its node still stands.
    pub fn output(&self, reference: GPUOutputRef) -> Option<&GPUOutput> {
        self.node(reference.node)?.outputs.get(reference.output as usize)
    }

    fn gpu_node_create(&mut self, name: &str) -> GPUNode {
        let uid = self.next_uid;
        self.next_uid += 1;
        self.places.push(NO_PLACE);
        GPUNode {
            uid,
            name: name.to_owned(),
            tag: GPU_NODE_TAG_NONE,
            inputs: Vec::new(),
            outputs: Vec::new(),
            zone_index: -1,
            is_zone_end: false,
        }
    }

    fn add_users(&mut self, source: &GPUDataSource, by: i32) {
        match *source {
            GPUDataSource::Attr(i) => {
                if let Some(Some(attr)) = self.attributes.get_mut(i) {
                    attr.users += by;
                }
            }
            GPUDataSource::UniformAttr(i) => {
                if let Some(Some(attr)) = self.uniform_attrs.get_mut(i) {
                    attr.users += by;
                }
            }
            GPUDataSource::LayerAttr(i) => {
                if let Some(Some(attr)) = self.layer_attrs.get_mut(i) {
                    attr.users += by;
                }
            }
            GPUDataSource::Tex(i) => {
                if let Some(Some(texture)) = self.textures.get_mut(i) {
                    texture.users += by;
                }
            }
            _ => {}
        }
    }

    /// `gpu_node_input_link`.
    fn gpu_node_input_link(&mut self, node: &mut GPUNode, link: GPUNodeLink, ty: GPUType) {
        if let GPUNodeLink::Output(reference) = link {
            // A value that only passes through a `set_*` node is read where that node reads it.
            let first = self.node(reference.node).and_then(|outnode| {
                let passes = matches!(outnode.name.as_str(), "set_value" | "set_vec2" | "set_rgb" | "set_rgba");
                outnode.inputs.first().filter(|input| passes && input.ty == ty).cloned()
            });
            if let Some(input) = first {
                self.add_users(&input.source, 1);
                node.inputs.push(input);
                return;
            }
        }
        let mut input =
            GPUInput { ty, link: None, id: 0, source: GPUDataSource::Output, is_zone_io: false, is_duplicate: false };
        match link {
            GPUNodeLink::Output(reference) => input.link = Some(reference),
            GPUNodeLink::Image(i)
            | GPUNodeLink::ImageTiled(i)
            | GPUNodeLink::ImageSky(i)
            | GPUNodeLink::Colorband(i) => {
                input.source = GPUDataSource::Tex(i);
            }
            GPUNodeLink::ImageTiledMapping(i) => input.source = GPUDataSource::TexTiledMapping(i),
            GPUNodeLink::Attr(i) => {
                input.source = GPUDataSource::Attr(i);
                if let Some(Some(attr)) = self.attributes.get_mut(i)
                    && (attr.gputype == GPUType::None || attr.gputype.element_count() < ty.element_count())
                {
                    attr.gputype = ty;
                }
            }
            GPUNodeLink::UniformAttr(i) => input.source = GPUDataSource::UniformAttr(i),
            GPUNodeLink::LayerAttr(i) => input.source = GPUDataSource::LayerAttr(i),
            GPUNodeLink::KernelGlobals => input.source = GPUDataSource::KernelGlobals,
            GPUNodeLink::ShadingData => input.source = GPUDataSource::ShadingData,
            GPUNodeLink::Constant(data) => {
                input.source = if ty == GPUType::Closure {
                    GPUDataSource::Struct
                } else {
                    GPUDataSource::Constant(constant_data_for_type(&data, ty))
                };
            }
            GPUNodeLink::Uniform(data) => input.source = GPUDataSource::Uniform(constant_data_for_type(&data, ty)),
            GPUNodeLink::DifferentiateFloatFn { function_name, filter_width } => {
                input.source = GPUDataSource::FunctionCall(format!(
                    "dF_branch_incomplete({function_name}(kg, sd), {}, ",
                    format_g(filter_width)
                ));
            }
        }
        node.inputs.push(input);
    }

    /// `gpu_node_input_socket` (with `gpu_uniformbuffer_link`).
    fn gpu_node_input_socket(
        &mut self,
        bnode: Option<&dyn GPUNodeSockets>,
        node: &mut GPUNode,
        sock: &mut GPUNodeStack,
        index: usize,
    ) {
        let ty = sock.ty.unwrap_or(GPUType::None);
        if sock.link.is_none()
            && bnode.is_some_and(|bnode| bnode.input_can_be_uniform(index))
            && let Some(set_function) = gpu_uniform_set_function_from_type(ty)
        {
            sock.link = self.link(set_function, vec![sock.uniform()]).and_then(|mut outputs| outputs.pop());
        }
        let link = sock.link.clone().unwrap_or_else(|| sock.constant());
        self.gpu_node_input_link(node, link, ty);
    }

    fn gpu_node_output(node: &mut GPUNode, ty: GPUType) -> GPUNodeLink {
        node.outputs.push(GPUOutput { ty, id: 0, is_zone_io: false, is_duplicate: false });
        GPUNodeLink::Output(GPUOutputRef { node: node.uid, output: node.outputs.len() as u32 - 1 })
    }

    /// `GPU_link`. None, with a line in the log, for a function the library does not have or for
    /// too few inputs.
    pub fn link(&mut self, name: &str, inputs: Vec<GPUNodeLink>) -> Option<Vec<GPUNodeLink>> {
        let Some(function) = gpu_material_library_get_function(name) else {
            log::error!("GPU failed to find function {name}");
            return None;
        };
        let mut node = self.gpu_node_create(name);
        let mut inputs = inputs.into_iter();
        let mut outputs = Vec::new();
        for &(ty, qual) in function.params {
            if qual == GPUFunctionQual::Out {
                outputs.push(Self::gpu_node_output(&mut node, ty));
            } else {
                self.gpu_node_input_link(&mut node, inputs.next()?, ty);
            }
        }
        self.add_node(node);
        Some(outputs)
    }

    /// `GPU_stack_link`: the sockets with a type are the first inputs and outputs, `extra` are the
    /// inputs after them; given back are the links of the outputs after the sockets'.
    pub fn stack_link(
        &mut self,
        bnode: Option<&dyn GPUNodeSockets>,
        name: &str,
        ins: &mut [GPUNodeStack],
        outs: &mut [GPUNodeStack],
        extra: Vec<GPUNodeLink>,
    ) -> Option<Vec<GPUNodeLink>> {
        let Some(function) = gpu_material_library_get_function(name) else {
            log::error!("GPU failed to find function {name}");
            return None;
        };
        let mut node = self.gpu_node_create(name);
        let (mut totin, mut totout) = (0, 0);
        for (index, sock) in ins.iter_mut().enumerate() {
            if sock.ty.is_some_and(|ty| ty != GPUType::None) {
                self.gpu_node_input_socket(bnode, &mut node, sock, index);
                totin += 1;
            }
        }
        for sock in outs.iter_mut() {
            if let Some(ty) = sock.ty.filter(|ty| *ty != GPUType::None) {
                sock.link = Some(Self::gpu_node_output(&mut node, ty));
                totout += 1;
            }
        }
        let mut extra = extra.into_iter();
        let mut outputs = Vec::new();
        for &(ty, qual) in function.params {
            if qual == GPUFunctionQual::Out {
                if totout == 0 {
                    outputs.push(Self::gpu_node_output(&mut node, ty));
                } else {
                    totout -= 1;
                }
            } else if totin == 0 {
                self.gpu_node_input_link(&mut node, extra.next()?, ty);
            } else {
                totin -= 1;
            }
        }
        self.add_node(node);
        Some(outputs)
    }

    /// `GPU_stack_link_zone`.
    #[allow(clippy::too_many_arguments)]
    pub fn stack_link_zone(
        &mut self,
        bnode: Option<&dyn GPUNodeSockets>,
        name: &str,
        ins: &mut [GPUNodeStack],
        outs: &mut [GPUNodeStack],
        zone_index: i32,
        is_zone_end: bool,
        in_argument_count: usize,
        out_argument_count: usize,
    ) {
        let mut node = self.gpu_node_create(name);
        node.zone_index = zone_index;
        node.is_zone_end = is_zone_end;
        for (index, sock) in ins.iter_mut().enumerate() {
            if sock.ty.is_some_and(|ty| ty != GPUType::None) {
                self.gpu_node_input_socket(bnode, &mut node, sock, index);
            }
        }
        for sock in outs.iter_mut() {
            if let Some(ty) = sock.ty.filter(|ty| *ty != GPUType::None) {
                sock.link = Some(Self::gpu_node_output(&mut node, ty));
            }
        }
        for (i, input) in node.inputs.iter_mut().enumerate() {
            input.is_zone_io = i >= in_argument_count;
            input.is_duplicate = input.is_zone_io && is_zone_end;
        }
        for (i, output) in node.outputs.iter_mut().enumerate() {
            output.is_zone_io = i >= out_argument_count;
            output.is_duplicate = output.is_zone_io;
        }
        self.add_node(node);
    }

    /// `GPU_attribute` (with `gpu_node_graph_add_attribute`); the default colour, hair length and
    /// hair intercept attributes are the three flags. More than `GPU_MAX_ATTR` gives a constant zero.
    pub fn attribute(&mut self, ty: GPUAttributeDomain, name: &str, flags: [bool; 3]) -> GPUNodeLink {
        let [is_default_color, is_hair_length, is_hair_intercept] = flags;
        let same = |attr: &GPUMaterialAttribute| {
            attr.ty == ty
                && attr.name == name
                && attr.is_default_color == is_default_color
                && attr.is_hair_length == is_hair_length
                && attr.is_hair_intercept == is_hair_intercept
        };
        let found = self.attributes.iter().position(|attr| attr.as_ref().is_some_and(same));
        let num_attributes = self.attributes.iter().flatten().count();
        let index = match found {
            Some(index) => index,
            None if num_attributes < GPU_MAX_ATTR => {
                let prefix = if is_default_color {
                    'c'
                } else if is_hair_length {
                    'l'
                } else if is_hair_intercept {
                    'i'
                } else if ty == GPUAttributeDomain::Tangent {
                    't'
                } else {
                    'a'
                };
                let input_name = if ty == GPUAttributeDomain::Orco {
                    "orco".to_owned()
                } else if name.is_empty() {
                    prefix.to_string()
                } else {
                    format!("{prefix}{}", gpu_vertformat_safe_attr_name(name))
                };
                self.attributes.push(Some(GPUMaterialAttribute {
                    ty,
                    name: name.to_owned(),
                    input_name,
                    gputype: GPUType::None,
                    id: num_attributes as i32,
                    users: 0,
                    is_default_color,
                    is_hair_length,
                    is_hair_intercept,
                    default_is_one: false,
                }));
                self.attributes.len() - 1
            }
            None => return GPUNodeLink::Constant(GPUConstantData::Float(vec![0.0; 16])),
        };
        self.add_users(&GPUDataSource::Attr(index), 1);
        GPUNodeLink::Attr(index)
    }

    /// `GPU_attribute_with_default` with `GPU_DEFAULT_1`: ones where a mesh has no such attribute.
    pub fn attribute_default_one(&mut self, link: &GPUNodeLink) {
        if let GPUNodeLink::Attr(index) = link
            && let Some(Some(attr)) = self.attributes.get_mut(*index)
        {
            attr.default_is_one = true;
        }
    }

    /// `GPU_uniform_attribute`: the link and the attribute's hash.
    pub fn uniform_attribute(&mut self, name: &str, use_dupli: bool) -> (GPUNodeLink, u32) {
        let same = |attr: &GPUUniformAttr| attr.name == name && attr.use_dupli == use_dupli;
        let index = self.uniform_attrs.iter().position(|attr| attr.as_ref().is_some_and(same)).unwrap_or_else(|| {
            let hash_code = (ghashutil_strhash(name) << 1) | u32::from(!use_dupli);
            self.uniform_attrs.push(Some(GPUUniformAttr {
                name: name.to_owned(),
                hash_code,
                use_dupli,
                id: -1,
                users: 0,
            }));
            self.uniform_attrs.len() - 1
        });
        self.add_users(&GPUDataSource::UniformAttr(index), 1);
        let hash_code = self.uniform_attrs.get(index).and_then(|a| a.as_ref()).map_or(0, |a| a.hash_code);
        (GPUNodeLink::UniformAttr(index), hash_code)
    }

    /// `GPU_layer_attribute`.
    pub fn layer_attribute(&mut self, name: &str) -> GPUNodeLink {
        let index =
            self.layer_attrs.iter().position(|a| a.as_ref().is_some_and(|a| a.name == name)).unwrap_or_else(|| {
                self.layer_attrs.push(Some(GPULayerAttr {
                    name: name.to_owned(),
                    hash_code: ghashutil_strhash(name),
                    users: 0,
                }));
                self.layer_attrs.len() - 1
            });
        self.add_users(&GPUDataSource::LayerAttr(index), 1);
        GPUNodeLink::LayerAttr(index)
    }

    /// `gpu_node_graph_add_texture`: the place of a texture showing `source`, added if new.
    fn add_texture(&mut self, source: GPUTextureSource, is_tiled: bool) -> usize {
        let found = self.textures.iter().position(|tex| tex.as_ref().is_some_and(|tex| tex.source == source));
        let index = found.unwrap_or_else(|| {
            let num_textures = self.textures.iter().flatten().count();
            self.textures.push(Some(GPUMaterialTexture {
                source,
                sampler_name: format!("samp{num_textures}"),
                tiled_mapping_name: if is_tiled { format!("tsamp{num_textures}") } else { String::new() },
                users: 0,
            }));
            self.textures.len() - 1
        });
        self.add_users(&GPUDataSource::Tex(index), 1);
        index
    }

    /// `GPU_image`.
    pub fn image(&mut self, image: u64, iuser: Option<[i32; 9]>, sampler_state: u32) -> GPUNodeLink {
        let source = GPUTextureSource { image: Some(image), iuser, colorband: None, sky: None, sampler_state };
        GPUNodeLink::Image(self.add_texture(source, false))
    }

    /// `GPU_image_tiled`: the link of the tiles and the link of their mapping.
    pub fn image_tiled(
        &mut self,
        image: u64,
        iuser: Option<[i32; 9]>,
        sampler_state: u32,
    ) -> (GPUNodeLink, GPUNodeLink) {
        let source = GPUTextureSource { image: Some(image), iuser, colorband: None, sky: None, sampler_state };
        let index = self.add_texture(source, true);
        (GPUNodeLink::ImageTiled(index), GPUNodeLink::ImageTiledMapping(index))
    }

    /// `GPU_color_band`, the band's texture named by a number (the material keeps the rows).
    pub fn color_band(&mut self, colorband: u32, internal_sampler_state: u32) -> GPUNodeLink {
        let source = GPUTextureSource {
            image: None,
            iuser: None,
            colorband: Some(colorband),
            sky: None,
            sampler_state: internal_sampler_state,
        };
        GPUNodeLink::Colorband(self.add_texture(source, false))
    }

    /// `GPU_image_sky`.
    pub fn image_sky(&mut self, sky: u32, sampler_state: u32) -> GPUNodeLink {
        let source = GPUTextureSource { image: None, iuser: None, colorband: None, sky: Some(sky), sampler_state };
        GPUNodeLink::ImageSky(self.add_texture(source, false))
    }

    /// `gpu_node_graph_finalize_uniform_attrs`.
    pub fn finalize_uniform_attrs(&mut self) {
        // `BLI_listbase_sort` keeps the order of equals; `uniform_attr_sort_cmp` puts names in
        // order and, of two with one name, the one of the instancer last.
        self.uniform_attrs.retain(Option::is_some);
        self.uniform_attrs.sort_by(|a, b| match (a, b) {
            (Some(a), Some(b)) => a.name.as_bytes().cmp(b.name.as_bytes()).then(a.use_dupli.cmp(&b.use_dupli)),
            _ => std::cmp::Ordering::Equal,
        });
        self.uniform_attrs_hash_code = 0;
        for (next_id, attr) in self.uniform_attrs.iter_mut().flatten().enumerate() {
            attr.id = next_id as i32;
            self.uniform_attrs_hash_code ^= ghashutil_uinthash(attr.hash_code.wrapping_add(1 << (attr.id + 1)));
        }
    }

    /// `gpu_nodes_tag`.
    pub fn nodes_tag(&mut self, link_start: Option<&GPUNodeLink>, tag: GPUNodeTag) {
        let Some(GPUNodeLink::Output(start)) = link_start else { return };
        let mut stack = vec![start.node];
        let mut zone_stack: Vec<u32> = Vec::new();
        while let Some(uid) = stack.pop().or_else(|| zone_stack.pop()) {
            let Some(node) = self.node_mut(uid) else { continue };
            if node.tag & tag != 0 {
                continue;
            }
            node.tag |= tag;
            stack.extend(node.inputs.iter().filter_map(|input| input.link.map(|link| link.node)));
            if node.is_zone_end {
                let zone_index = node.zone_index;
                for node2 in &mut self.nodes {
                    if node2.zone_index == zone_index && !node2.is_zone_end && node2.tag & tag == 0 {
                        node2.tag |= tag;
                        zone_stack.extend(node2.inputs.iter().filter_map(|input| input.link.map(|link| link.node)));
                    }
                }
            }
        }
    }

    /// `gpu_node_graph_prune_unused`.
    pub fn prune_unused(&mut self) {
        for node in &mut self.nodes {
            node.tag = GPU_NODE_TAG_NONE;
        }
        let outlinks = [
            (self.outlink_surface.clone(), GPU_NODE_TAG_SURFACE),
            (self.outlink_volume.clone(), GPU_NODE_TAG_VOLUME),
            (self.outlink_displacement.clone(), GPU_NODE_TAG_DISPLACEMENT),
            (self.outlink_thickness.clone(), GPU_NODE_TAG_THICKNESS),
        ];
        let lists = [
            (self.outlink_aovs.iter().map(|(_, link)| link.clone()).collect::<Vec<_>>(), GPU_NODE_TAG_AOV),
            (self.material_functions.iter().map(|(_, link)| link.clone()).collect(), GPU_NODE_TAG_FUNCTION),
            (self.outlink_compositor.iter().map(|(_, link)| link.clone()).collect(), GPU_NODE_TAG_COMPOSITOR),
        ];
        for (link, tag) in &outlinks {
            self.nodes_tag(link.as_ref(), *tag);
        }
        for (links, tag) in &lists {
            for link in links {
                self.nodes_tag(Some(link), *tag);
            }
        }
        let (kept, freed): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.nodes).into_iter().partition(|node| node.tag != GPU_NODE_TAG_NONE);
        self.nodes = kept;
        self.renumber_places();
        for input in freed.iter().flat_map(|node| &node.inputs) {
            self.add_users(&input.source, -1);
        }
        for attr in &mut self.attributes {
            attr.take_if(|attr| attr.users == 0);
        }
        for texture in &mut self.textures {
            texture.take_if(|texture| texture.users == 0);
        }
        for attr in &mut self.uniform_attrs {
            attr.take_if(|attr| attr.users == 0);
        }
        for attr in &mut self.layer_attrs {
            attr.take_if(|attr| attr.users == 0);
        }
    }

    /// `gpu_node_graph_optimize`: every uniform becomes a constant.
    pub fn optimize(&mut self) {
        for input in self.nodes.iter_mut().flat_map(|node| &mut node.inputs) {
            if let GPUDataSource::Uniform(data) = &input.source {
                input.source = if input.ty == GPUType::Closure {
                    GPUDataSource::Struct
                } else {
                    GPUDataSource::Constant(data.clone())
                };
            }
        }
    }
}

/// `%g` of `SNPRINTF` (the C library's): six significant digits without trailing zeros, with an
/// exponent below -4 or above 5.
fn format_g(value: f32) -> String {
    let value = f64::from(value);
    if !value.is_finite() {
        let text = if value.is_nan() { "nan" } else { "inf" };
        return if value.is_sign_negative() { format!("-{text}") } else { text.to_owned() };
    }
    let trimmed = |text: &str| {
        if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.').to_owned() } else { text.to_owned() }
    };
    let scientific = format!("{value:.5e}");
    let (digits, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let exponent = exponent.parse::<i32>().unwrap_or(0);
    if (-4..6).contains(&exponent) {
        return trimmed(&format!("{value:.*}", (5 - exponent) as usize));
    }
    let sign = if exponent < 0 { '-' } else { '+' };
    format!("{}e{sign}{:02}", trimmed(digits), exponent.unsigned_abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worked out in Python from the lines of `BLI_ghashutil_uinthash` (BLI_ghash_utils.cc:76).
    #[test]
    fn numbers_hash_as_blender_s_function_does() {
        for (key, hash) in [
            (0x0, 0xac85e9bd),
            (0x1, 0x9d1ca0ca),
            (0x2, 0x8eb3ebd8),
            (0x1234, 0xcfc391e0),
            (0xdeadbeef, 0x5e8b7e4e),
            (0xffffffff, 0xee985707),
        ] {
            assert_eq!(ghashutil_uinthash(key), hash);
        }
    }

    /// `'%g'` of the same floats in Blender's Python, which has it from the C library's rules.
    #[test]
    fn widths_are_written_as_percent_g_does() {
        for (value, text) in [
            (0.1, "0.1"),
            (1.0, "1"),
            (0.0, "0"),
            (1e-05, "1e-05"),
            (0.0001, "0.0001"),
            (0.00012345678, "0.000123457"),
            (123456.7, "123457"),
            (999999.5, "1e+06"),
            (1234567.0, "1.23457e+06"),
            (1000.0, "1000"),
            (0.3333333, "0.333333"),
            (-2.5, "-2.5"),
            (3.4e+38, "3.4e+38"),
            (16777216.0, "1.67772e+07"),
        ] {
            assert_eq!(format_g(value), text);
        }
    }

    /// Every link finds its node, wherever `stack_link` put it and whatever was pruned.
    #[test]
    fn nodes_are_found_by_their_numbers() {
        let mut graph = GPUNodeGraph::default();
        let value = |v: f32| GPUNodeLink::Uniform(GPUConstantData::Float(vec![v]));
        let mut links = Vec::new();
        for i in 0..100 {
            links.push(graph.link("set_value", vec![value(i as f32)]).unwrap().remove(0));
        }
        graph.outlink_surface = links.get(70).cloned();
        graph.prune_unused();
        assert_eq!(graph.nodes.len(), 1);
        for (i, link) in links.iter().enumerate() {
            let GPUNodeLink::Output(reference) = link else { panic!("not an output") };
            assert_eq!(graph.node(reference.node).map(|node| node.uid), (i == 70).then_some(reference.node));
        }
        // A node made after the pruning is found too.
        let more = graph.link("set_value", vec![value(0.0)]).unwrap().remove(0);
        let GPUNodeLink::Output(reference) = more else { panic!("not an output") };
        assert_eq!(graph.node(reference.node).unwrap().uid, reference.node);
    }
}
