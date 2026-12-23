// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! The code made of the materials of `materials.blend` (tools/shader_material_reference.py) against
//! the code Blender's EEVEE made of them: the functions of each tree, the struct of its numbers and
//! the loading of its attributes, line by line. RUSTBLENDER_MATERIALS=FILE writes our side as JSON.
#![allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::print_stdout, clippy::panic)]

use blenkernel::id_read::IdReader;
use blenkernel::node::NodeTree;
use blenloader::BlendFile;
use dna::Ptr;
use gpu::material::gpu_codegen::{Dialect, GPUCodegen};
use gpu::material::gpu_material::*;
use gpu::material::gpu_node_graph::GPUConstantData;
use nodes::intern::shader_nodes_inline::{SHD_OUTPUT_EEVEE, TreeOwner};
use nodes::shader::gpu_material::{ImageInfo, MaterialSources, gpu_material_from_nodetree};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// What is not ported of these materials: numbers worked out before the shader is made, and the skies'
/// settings and picture. Their code is right all the same, its numbers are not.
const NOT_PORTED: &[&str] = &[
    "Sky Texture: the settings of the Hosek / Wilkie model",
    "Sky Texture: the sky's picture and the sun of the scattering models",
    "not ported: FunctionNodeGetVectorComponent",
    "not ported: ShaderNodeMixRGB",
    "not ported: ShaderNodeRadialTiling",
    "not ported: ShaderNodeVectorRotate",
];

struct Sources(HashMap<Ptr, ImageInfo>);

impl MaterialSources for Sources {
    fn image(&self, id: Ptr) -> Option<ImageInfo> {
        self.0.get(&id).cloned()
    }

    fn world_to_object(&self, _id: Ptr) -> Option<[[f32; 4]; 4]> {
        Some([[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]])
    }
}

/// The trees of the file's groups, read when a group node asks for them.
struct Groups<'a> {
    file: &'a BlendFile,
    done: HashMap<Ptr, Option<Arc<NodeTree>>>,
}

impl Groups<'_> {
    fn get(&mut self, id: Ptr) -> Option<Arc<NodeTree>> {
        if let Some(done) = self.done.get(&id) {
            return done.clone();
        }
        let block = self.file.ids(*b"NT").find(|b| Ptr(b.bhead().old) == id)?;
        let tree = block.typed_first::<dna::bNodeTree>()?;
        let read = NodeTree::read(&IdReader::new(block), &tree, &mut |id| self.get(id));
        self.done.insert(id, Some(Arc::new(read)));
        self.done[&id].clone()
    }
}

/// The texts of a material by the names in materials.json, and what is not ported of it.
fn texts(tree: &Arc<NodeTree>, sources: &Sources) -> (BTreeMap<String, String>, Vec<String>) {
    let (mut material, errors) = gpu_material_from_nodetree(tree, TreeOwner::Material, SHD_OUTPUT_EEVEE, sources);
    let flag = material.flag;
    material.graph.prune_unused();
    material.graph.finalize_uniform_attrs();
    let mut codegen = GPUCodegen::new(&mut material.graph, Dialect::Glsl, 0, 0);
    codegen.generate_material_props(0.0, false);
    codegen.generate_graphs();
    codegen.extract_uniform_list();
    codegen.sort_uniform_inputs();
    codegen.generate_resources();
    codegen.generate_attribs();
    check_uniform_buffer(&codegen);
    let out = &codegen.output;
    let or = |text: &str, default: &str| if text.is_empty() { default } else { text }.to_owned();
    let mut texts = BTreeMap::new();
    let reset = |rand: &str, text: String| format!("  closure_weights_reset(kg, sd, {rand});\n{text}");
    let nothing = "return Closure(0);\n";
    texts.insert("nodetree_surface".into(), reset("closure_rand", or(&out.surface.serialized, nothing)));
    texts.insert("nodetree_volume".into(), reset("0.0", or(&out.volume.serialized, nothing)));
    texts.insert("nodetree_displacement".into(), or(&out.displacement.serialized, "return float3(0);\n"));
    let needs_thickness = flag & (GPU_MATFLAG_SUBSURFACE | GPU_MATFLAG_REFRACT | GPU_MATFLAG_TRANSLUCENT) != 0;
    let thickness = if needs_thickness { "the object's size" } else { "return 0.0;\n" };
    texts.insert("nodetree_thickness".into(), or(&out.thickness.serialized, thickness));
    for (index, function) in out.material_functions.iter().enumerate() {
        let body = function.serialized.split_once("{\n").unwrap().1;
        texts.insert(format!("ntree_fn{index}"), body.trim_end().trim_end_matches('}').to_owned());
    }
    let node_tree = out.typedef_source.split_once("struct NodeTree {\n").map_or("", |t| t.1);
    texts.insert("struct".into(), node_tree.split("};").next().unwrap().to_owned());
    texts.insert("attributes".into(), out.attr_load.clone());
    let mut missing = material.not_ported;
    missing.extend(errors.into_iter().map(|e| e.message));
    (texts, missing)
}

/// The bytes of the numbers are where the std140 layout of the struct puts its members, by the order
/// and types the struct's text names.
fn check_uniform_buffer(codegen: &GPUCodegen<'_>) {
    let bytes = codegen.uniform_buffer_bytes();
    let text = codegen.output.typedef_source.split_once("struct NodeTree {\n").unwrap().1.split("};").next().unwrap();
    let mut offset = 0usize;
    assert_eq!(text.lines().count(), codegen.ubo_inputs().len());
    for (line, input) in text.lines().zip(codegen.ubo_inputs()) {
        let (ty, name) = line.trim_end_matches(';').split_once(' ').unwrap();
        assert_eq!(name, input.name);
        let (size, align) = match ty {
            "float4x4" => (64, 16),
            "float4" | "int4" => (16, 16),
            "float3" | "int3" => (12, 16),
            "float2" | "int2" => (8, 8),
            "float" | "int" | "bool32_t" => (4, 4),
            _ => panic!("{ty}"),
        };
        offset = offset.next_multiple_of(align);
        let value: Vec<u8> = match &input.data {
            GPUConstantData::Float(v) => v.iter().flat_map(|v| v.to_ne_bytes()).collect(),
            GPUConstantData::Int(v) => v.iter().flat_map(|v| v.to_ne_bytes()).collect(),
            GPUConstantData::Bool(v) => u32::from(*v).to_ne_bytes().to_vec(),
        };
        assert_eq!(bytes[offset..offset + size], value[..size], "{line}");
        offset += size;
    }
    assert_eq!(bytes.len(), offset.next_multiple_of(16));
}

/// The lines of one text that are not in the other, by their longest common run.
fn differing_lines(ours: &str, theirs: &str) -> usize {
    let (a, b): (Vec<_>, Vec<_>) = (ours.trim_end().lines().collect(), theirs.trim_end().lines().collect());
    let mut row = vec![0usize; b.len() + 1];
    for x in &a {
        let mut diagonal = 0;
        for (j, y) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if x == y { diagonal + 1 } else { above.max(row[j]) };
            diagonal = above;
        }
    }
    a.len().max(b.len()) - row[b.len()]
}

#[test]
fn materials_have_the_code_blender_makes() {
    let data = |name: &str| format!("{}/tests/data/{name}", env!("CARGO_MANIFEST_DIR"));
    let file = BlendFile::open(data("materials.blend")).unwrap();
    let want: Value = serde_json::from_str(&std::fs::read_to_string(data("materials.json")).unwrap()).unwrap();
    let want = want["materials"].as_object().unwrap();
    let images = file.ids(*b"IM").enumerate().map(|(i, block)| {
        let image = block.typed_first::<dna::Image>().unwrap();
        let end = image.colorspace_settings.name.iter().position(|c| *c == 0).unwrap();
        let info = ImageInfo {
            id: i as u64,
            is_tiled: i32::from(image.source) == nodes::shader::nodes::names_generated::IMA_SRC_TILED,
            alpha_mode: i32::from(image.alpha_mode),
            is_data: &image.colorspace_settings.name[..end] == b"Non-Color",
        };
        (Ptr(block.bhead().old), info)
    });
    let sources = Sources(images.collect());
    let mut groups = Groups { file: &file, done: HashMap::new() };
    let mut all = BTreeMap::new();
    let mut all_missing = BTreeSet::new();
    let (mut lines, mut equal, mut made, mut table, mut unexpected) = (0, 0, 0, String::new(), Vec::new());
    for block in file.ids(*b"MA") {
        let name = block.id_name();
        let Some(want) = want.get(&name).and_then(Value::as_object) else { continue };
        let material = block.typed_first::<dna::Material>().unwrap();
        let tree_block = IdReader::new(block).block(material.nodetree).unwrap();
        let tree = tree_block.typed_first::<dna::bNodeTree>().unwrap();
        let tree = Arc::new(NodeTree::read(&IdReader::new(tree_block), &tree, &mut |id| groups.get(id)));
        let (ours, missing) = texts(&tree, &sources);
        made += 1;
        // A material Blender wrote no text for proves nothing.
        assert!(want.contains_key("nodetree_surface"), "{name} has no text of Blender's");
        let mut wrong = 0;
        for (key, theirs) in want {
            let theirs = theirs.as_str().unwrap();
            let mine = ours.get(key).map_or("", |s| s.as_str());
            let sized = mine == "the object's size" && theirs.starts_with("ObjectMatrices obj");
            let mine = if sized { theirs } else { mine };
            let here = differing_lines(mine, theirs);
            lines += theirs.trim_end().lines().count();
            wrong += here;
        }
        // A function or attributes we make and Blender does not are a difference too.
        let extra = |k: &&String| {
            (k.starts_with("ntree_fn") || (*k == "attributes" && !ours[*k].is_empty())) && !want.contains_key(*k)
        };
        wrong += ours.keys().filter(extra).count();
        equal += usize::from(wrong == 0);
        if wrong > 0 || !missing.is_empty() {
            table += &format!("{name}: {wrong} {missing:?}\n");
        }
        all.insert(name.clone(), ours);
        all_missing.extend(missing);
        if wrong > 0 {
            unexpected.push(name);
        }
    }
    if let Ok(path) = std::env::var("RUSTBLENDER_MATERIALS") {
        std::fs::write(path, serde_json::to_string(&all).unwrap()).unwrap();
    }
    println!("{table}{made} materials, {equal} equal to the letter, {lines} lines");
    assert_eq!(made, want.len());
    assert_eq!(all_missing.iter().map(String::as_str).collect::<Vec<_>>(), NOT_PORTED);
    assert!(unexpected.is_empty(), "differ: {unexpected:?}");
}
