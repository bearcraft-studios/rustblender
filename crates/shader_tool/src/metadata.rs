// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/metadata.hh and metadata.cc (v5.3.1).

//! Metadata extracted from a shader source file, and its two written forms: the C++ function the original's
//! build compiles in (`Source::serialize`) and the create-info declarations (`Source::serialize_infos`).
//!
//! `Builtin`, `Qualifier` and `Type` are hashes of names in the original (enums over `uint64_t` that any parsed
//! word is cast to), so they are `u64` newtypes with named constants here.
#![allow(non_upper_case_globals)]

use std::fmt::Write as _;
use std::ops::{Deref, DerefMut};

/// `metadata::hash`: converts a string to a 64 bit hash. A `char` is signed in the original's builds, so a byte
/// over 127 is sign extended before the xor.
pub const fn hash(name: &str) -> u64 {
    let mut bytes = name.as_bytes();
    let mut hash: u64 = 2166136261;
    // A C string ends at its first zero byte.
    while let [byte, rest @ ..] = bytes {
        if *byte == 0 {
            break;
        }
        hash = hash.wrapping_mul(16777619);
        hash ^= *byte as i8 as i64 as u64;
        bytes = rest;
    }
    hash
}

macro_rules! hashed_names {
    ($type:ident { $($name:ident = $text:expr,)* }) => {
        impl $type {
            $(pub const $name: $type = $type(hash($text));)*
        }
    };
}

/// `metadata::Builtin`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Builtin(pub u64);

hashed_names!(Builtin {
    ClipDistance = "gl_ClipDistance",
    FragCoord = "gl_FragCoord",
    FragStencilRef = "gl_FragStencilRefARB",
    FrontFacing = "gl_FrontFacing",
    GlobalInvocationID = "gl_GlobalInvocationID",
    InstanceIndex = "gpu_InstanceIndex",
    BaseInstance = "gpu_BaseInstance",
    InstanceID = "gl_InstanceID",
    LocalInvocationID = "gl_LocalInvocationID",
    LocalInvocationIndex = "gl_LocalInvocationIndex",
    NumWorkGroup = "gl_NumWorkGroup",
    PointCoord = "gl_PointCoord",
    PointSize = "gl_PointSize",
    PrimitiveID = "gl_PrimitiveID",
    VertexID = "gl_VertexID",
    WorkGroupID = "gl_WorkGroupID",
    WorkGroupSize = "gl_WorkGroupSize",
    drw_debug = "drw_debug_",
    printf = "printf",
    assert = "assert",
    runtime_generated = "runtime_generated",
});

/// `metadata::Qualifier`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Qualifier(pub u64);

hashed_names!(Qualifier {
    in_ = "in",
    out = "out",
    inout = "inout",
});

/// `metadata::Type`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Type(pub u64);

hashed_names!(Type {
    float1 = "float",
    float2 = "float2",
    float3 = "float3",
    float4 = "float4",
    float3x3 = "float3x3",
    float4x4 = "float4x4",
    int1 = "int",
    int2 = "int2",
    int3 = "int3",
    int4 = "int4",
    bool1 = "bool",
    sampler1DArray = "sampler1DArray",
    sampler2DArray = "sampler2DArray",
    sampler2D = "sampler2D",
    sampler3D = "sampler3D",
    Closure = "Closure",
    KernelGlobals = "KernelGlobals",
    ShadingData = "ShadingData",
});

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArgumentFormat {
    pub qualifier: Qualifier,
    pub type_: Type,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct FunctionFormat {
    pub name: String,
    pub arguments: Vec<ArgumentFormat>,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct PrintfFormat {
    pub hash: u32,
    pub format: String,
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct SharedVariable {
    pub type_: String,
    pub name: String,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ParsedResource {
    /// Line this resource was defined.
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub var_array: String,
    pub res_type: String,
    /// For images, storage, uniforms and samplers.
    pub res_slot: String,
    /// For images & storage.
    pub res_qualifier: String,
    /// For specialization & compilation constants.
    pub res_value: String,
    /// For images.
    pub res_format: String,
    /// Optional condition to enable this resource.
    pub res_condition: String,
    /// For images, storage, uniforms and samplers.
    pub res_frequency: String,
}

impl Default for ParsedResource {
    fn default() -> Self {
        ParsedResource {
            line: 0,
            var_type: String::new(),
            var_name: String::new(),
            var_array: String::new(),
            res_type: String::new(),
            res_slot: String::new(),
            res_qualifier: String::new(),
            res_value: String::new(),
            res_format: String::new(),
            res_condition: String::new(),
            res_frequency: "PASS".to_owned(),
        }
    }
}

/// The original's `struct X : std::vector<Y> { std::string name; }`: a named list that is used as the list.
macro_rules! named_list {
    ($(#[$meta:meta])* $list:ident of $item:ident) => {
        $(#[$meta])*
        #[derive(Clone, PartialEq, Eq, Debug, Default)]
        pub struct $list {
            pub name: String,
            pub items: Vec<$item>,
        }

        impl Deref for $list {
            type Target = Vec<$item>;
            fn deref(&self) -> &Self::Target {
                &self.items
            }
        }

        impl DerefMut for $list {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.items
            }
        }
    };
}

named_list!(ResourceTable of ParsedResource);

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ParsedAttribute {
    /// Line this resource was defined.
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub interpolation_mode: String,
}

named_list!(StageInterface of ParsedAttribute);

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ParsedFragOuput {
    /// Line this resource was defined.
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    pub dual_source: String,
    pub raster_order_group: String,
}

named_list!(FragmentOutputs of ParsedFragOuput);

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ParsedFragInput {
    /// Line this resource was defined.
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    pub image_type: String,
    pub raster_order_group: String,
}

named_list!(FragmentInputs of ParsedFragInput);

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct ParsedVertInput {
    /// Line this resource was defined.
    pub line: usize,
    pub var_type: String,
    pub var_name: String,
    pub slot: String,
    /// Optional condition to enable this resource.
    pub res_condition: String,
}

named_list!(VertexInputs of ParsedVertInput);

/// Equal when the identifier and the namespace are, as the original's `operator==`.
#[derive(Clone, Debug, Default)]
pub struct TemplateDefinition {
    pub identifier: String,
    pub name_space: String,
    pub definition: String,
    pub filepath: String,
    pub definition_line: usize,
    pub is_method: bool,
    pub is_static: bool,
    pub is_struct: bool,
}

impl PartialEq for TemplateDefinition {
    fn eq(&self, other: &Self) -> bool {
        self.identifier == other.identifier && self.name_space == other.name_space
    }
}

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Symbol {
    pub identifier: String,
    pub name_space: String,
    pub definition_line: usize,
    pub is_method: bool,
    pub is_static: bool,
    pub is_struct: bool,
    /// For structures only.
    pub members: Vec<(String, String)>,
}

impl Symbol {
    /// `operator<`: the order symbols are sorted by.
    pub fn less(&self, other: &Symbol) -> bool {
        if self.is_static != other.is_static {
            return self.is_static && !other.is_static;
        }
        if self.is_method != other.is_method {
            // Methods are supposed to have more precedence.
            // So make them smaller than anything else.
            return self.is_method && !other.is_method;
        }
        if self.name_space != other.name_space {
            return self.name_space.as_bytes() > other.name_space.as_bytes();
        }
        if self.definition_line != other.definition_line {
            return self.definition_line < other.definition_line;
        }
        if self.identifier != other.identifier {
            return self.identifier.as_bytes() < other.identifier.as_bytes();
        }
        if self.is_struct != other.is_struct {
            return !self.is_struct && other.is_struct;
        }
        false
    }

    /// `less` as an ordering, for `sort_by`.
    pub fn order(&self, other: &Symbol) -> std::cmp::Ordering {
        if self.less(other) {
            std::cmp::Ordering::Less
        } else if other.less(self) {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    }
}

/// `metadata::Source`.
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub builtins: Vec<Builtin>,
    /// Note: Could be a set, but for now the order matters.
    pub dependencies: Vec<String>,
    pub shared_variables: Vec<SharedVariable>,
    pub printf_formats: Vec<PrintfFormat>,
    pub functions: Vec<FunctionFormat>,
    pub create_infos: Vec<String>,
    pub create_infos_declarations: Vec<String>,
    pub create_infos_dependencies: Vec<String>,
    pub create_infos_defines: Vec<String>,
    pub resource_tables: Vec<ResourceTable>,
    pub stage_interfaces: Vec<StageInterface>,
    pub fragment_outputs: Vec<FragmentOutputs>,
    pub fragment_inputs: Vec<FragmentInputs>,
    pub vertex_inputs: Vec<VertexInputs>,
    pub symbol_table: Vec<Symbol>,
    pub template_definitions: Vec<TemplateDefinition>,
    pub visited_files: Vec<String>,
}

/// `std::string::substr(pos, count)` on bytes, empty where the original would throw.
fn substr(s: &str, pos: usize, count: usize) -> &str {
    let end = pos.saturating_add(count).min(s.len());
    s.get(pos..end).unwrap_or("")
}

fn condition_lambda(res_condition: &str) -> String {
    let mut lambda = String::new();
    if !res_condition.is_empty() {
        lambda.push_str(", [](blender::Span<CompilationConstant> constants) { ");
        lambda.push_str(res_condition);
        lambda.push('}');
    }
    lambda
}

// Writing to a `String` cannot fail, so the results of `write!` are dropped below.

impl ParsedResource {
    pub fn serialize(&self) -> String {
        let res_condition_lambda = condition_lambda(&self.res_condition);
        let (var_type, var_name, var_array) = (&self.var_type, &self.var_name, &self.var_array);
        let (res_slot, res_frequency, res_qualifier) = (&self.res_slot, &self.res_frequency, &self.res_qualifier);
        let mut ss = String::new();
        match self.res_type.as_str() {
            "legacy_info" => {
                let _ = write!(ss, "ADDITIONAL_INFO({var_name})");
            }
            "legacy_iface" => {
                let _ = write!(ss, "VERTEX_OUT({var_type}_t)");
            }
            "resource_table" => {
                if !self.res_condition.is_empty() {
                    let _ = write!(ss, ".additional_info_with_condition(\"{var_type}\"{res_condition_lambda})");
                } else {
                    let _ = write!(ss, ".additional_info(\"{var_type}\")");
                }
            }
            "sampler" => {
                let _ = write!(ss, ".sampler({res_slot}");
                let _ = write!(ss, ", ImageType::{var_type}");
                let _ = write!(ss, ", \"{var_name}\"");
                let _ = write!(ss, ", Frequency::{res_frequency}");
                let _ = write!(ss, "{res_condition_lambda})");
            }
            "image" => {
                let _ = write!(ss, ".image({res_slot}");
                let _ = write!(ss, ", blender::gpu::TextureFormat::{}", self.res_format);
                let _ = write!(ss, ", Qualifier::{res_qualifier}");
                let _ = write!(ss, ", ImageReadWriteType::{var_type}");
                let _ = write!(ss, ", \"{var_name}\"");
                let _ = write!(ss, ", Frequency::{res_frequency}");
                let _ = write!(ss, "{res_condition_lambda})");
            }
            "uniform" => {
                let _ = write!(ss, ".uniform_buf({res_slot}");
                let _ = write!(ss, ", \"{var_type}\"");
                let _ = write!(ss, ", \"{var_name}{var_array}\"");
                let _ = write!(ss, ", Frequency::{res_frequency}");
                let _ = write!(ss, "{res_condition_lambda})");
            }
            "storage" => {
                let _ = write!(ss, ".storage_buf({res_slot}");
                let _ = write!(ss, ", Qualifier::{res_qualifier}");
                let _ = write!(ss, ", \"{var_type}\"");
                let _ = write!(ss, ", \"{var_name}{var_array}\"");
                let _ = write!(ss, ", Frequency::{res_frequency}");
                let _ = write!(ss, "{res_condition_lambda})");
            }
            "acceleration_structure" => {
                let _ = write!(ss, ".acceleration_structure({res_slot}");
                let _ = write!(ss, ", \"{var_name}\"");
                let _ = write!(ss, ", Frequency::{res_frequency}");
                let _ = write!(ss, "{res_condition_lambda})");
            }
            "shared" => {
                let _ = write!(ss, "GROUP_SHARED({var_type}, {var_name}{var_array})");
            }
            "push_constant" => {
                if !var_array.is_empty() {
                    let size = substr(var_array, 1, var_array.len().wrapping_sub(2));
                    let _ = write!(ss, "PUSH_CONSTANT_ARRAY({var_type}, {var_name}, {size})");
                } else {
                    let _ = write!(ss, ".push_constant(Type::{var_type}_t, \"{var_name}\", 0{res_condition_lambda})");
                }
            }
            "compilation_constant" => {
                // Needs to be defined on the shader declaration.
                // WORKAROUND: Avoid unused expression warning.
                ss.push_str(".noop()\n");
            }
            "specialization_constant" => {
                let _ = write!(ss, "SPECIALIZATION_CONSTANT({var_type}, {var_name}, {})", self.res_value);
            }
            _ => {}
        }
        ss
    }
}

impl ParsedAttribute {
    pub fn serialize(&self) -> String {
        let (var_type, var_name) = (&self.var_type, &self.var_name);
        match self.interpolation_mode.as_str() {
            "flat" => format!("FLAT({var_type}, {var_name})"),
            "smooth" => format!("SMOOTH({var_type}, {var_name})"),
            "no_perspective" => format!("NO_PERSPECTIVE({var_type}, {var_name})"),
            _ => String::new(),
        }
    }
}

impl StageInterface {
    pub fn serialize(&self) -> String {
        let mut ss = String::new();
        let _ = writeln!(ss, "GPU_SHADER_INTERFACE_INFO({}_t)", self.name);
        for res in &self.items {
            let _ = writeln!(ss, "{}", res.serialize());
        }
        ss.push_str("GPU_SHADER_INTERFACE_END()\n");
        ss
    }
}

impl ParsedFragOuput {
    pub fn serialize(&self) -> String {
        let (slot, var_type, var_name) = (&self.slot, &self.var_type, &self.var_name);
        if !self.dual_source.is_empty() {
            format!("FRAGMENT_OUT_DUAL({slot}, {var_type}, {var_name}, SRC_{})", self.dual_source)
        } else if !self.raster_order_group.is_empty() {
            format!("FRAGMENT_OUT_ROG({slot}, {var_type}, {var_name}, {})", self.raster_order_group)
        } else {
            format!("FRAGMENT_OUT({slot}, {var_type}, {var_name})")
        }
    }
}

impl ParsedFragInput {
    pub fn serialize(&self) -> String {
        format!(
            "SUBPASS_IN({}, {}, {}, {}, {})",
            self.slot, self.var_type, self.image_type, self.var_name, self.raster_order_group
        )
    }
}

/// `GPU_SHADER_CREATE_INFO(name)`, one line per entry, `GPU_SHADER_CREATE_END()`.
fn serialize_create_info(name: &str, lines: impl Iterator<Item = String>) -> String {
    let mut ss = String::new();
    let _ = writeln!(ss, "GPU_SHADER_CREATE_INFO({name})");
    for line in lines {
        let _ = writeln!(ss, "{line}");
    }
    ss.push_str("GPU_SHADER_CREATE_END()\n");
    ss
}

impl FragmentOutputs {
    pub fn serialize(&self) -> String {
        serialize_create_info(&self.name, self.items.iter().map(ParsedFragOuput::serialize))
    }
}

impl FragmentInputs {
    pub fn serialize(&self) -> String {
        serialize_create_info(&self.name, self.items.iter().map(ParsedFragInput::serialize))
    }
}

impl ParsedVertInput {
    pub fn serialize(&self) -> String {
        let res_condition_lambda = condition_lambda(&self.res_condition);
        format!(".vertex_in({}, Type::{}_t, \"{}\"{res_condition_lambda})", self.slot, self.var_type, self.var_name)
    }
}

impl VertexInputs {
    pub fn serialize(&self) -> String {
        serialize_create_info(&self.name, self.items.iter().map(ParsedVertInput::serialize))
    }
}

/// `enum_to_string(metadata::Qualifier)`.
fn qualifier_to_string(qualifier: Qualifier) -> &'static str {
    match qualifier {
        Qualifier::in_ => "in",
        Qualifier::out => "out",
        Qualifier::inout => "inout",
        _ => "",
    }
}

/// `enum_to_string(metadata::Type)`.
fn type_to_string(type_enum: Type) -> &'static str {
    match type_enum {
        Type::float1 => "float1",
        Type::float2 => "float2",
        Type::float3 => "float3",
        Type::float4 => "float4",
        Type::float3x3 => "float3x3",
        Type::float4x4 => "float4x4",
        Type::int1 => "int1",
        Type::int2 => "int2",
        Type::int3 => "int3",
        Type::int4 => "int4",
        Type::bool1 => "bool1",
        Type::sampler1DArray => "sampler1DArray",
        Type::sampler2DArray => "sampler2DArray",
        Type::sampler2D => "sampler2D",
        Type::sampler3D => "sampler3D",
        Type::Closure => "Closure",
        Type::KernelGlobals => "KernelGlobals",
        Type::ShadingData => "ShadingData",
        _ => "",
    }
}

impl Source {
    /// Serialize Metadata for this source file.
    pub fn serialize(&self, function_name: &str) -> String {
        let mut ss = String::new();
        let _ = writeln!(
            ss,
            "static void {function_name}(GPUSource &source, GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {{"
        );
        for function in &self.functions {
            ss.push_str("  {\n");
            ss.push_str("    Vector<metadata::ArgumentFormat> args = {\n");
            for arg in &function.arguments {
                let _ = writeln!(
                    ss,
                    "      metadata::ArgumentFormat{{metadata::Qualifier::{}, metadata::Type::{}}},",
                    qualifier_to_string(arg.qualifier),
                    type_to_string(arg.type_)
                );
            }
            ss.push_str("    };\n");
            let _ = writeln!(ss, "    source.add_function(\"{}\", args, g_functions);", function.name);
            ss.push_str("  }\n");
        }
        for builtin in &self.builtins {
            let _ = writeln!(ss, "  source.add_builtin(metadata::Builtin({}LLU));", builtin.0);
        }
        for dependency in &self.dependencies {
            let _ = writeln!(ss, "  source.add_dependency(\"{dependency}\");");
        }
        for var in &self.shared_variables {
            let _ = writeln!(ss, "  source.add_shared_variable(Type::{}_t, \"{}\");", var.type_, var.name);
        }
        for format in &self.printf_formats {
            let _ =
                writeln!(ss, "  source.add_printf_format(uint32_t({}), {}, g_formats);", format.hash, format.format);
        }
        // Avoid warnings.
        ss.push_str("  UNUSED_VARS(source, g_functions, g_formats);\n");
        ss.push_str("}\n");
        ss
    }

    /// Serialize Create Infos for this source file.
    pub fn serialize_infos(&self) -> String {
        let mut ss = String::new();
        ss.push_str("#pragma once\n");
        ss.push('\n');
        for dependency in &self.create_infos_dependencies {
            let _ = writeln!(ss, "#include \"{dependency}\"");
        }
        // Do not serialize create infos for runtime generated files.
        if self.builtins.contains(&Builtin::runtime_generated) {
            return ss;
        }
        ss.push('\n');
        for define in &self.create_infos_defines {
            ss.push_str(define);
        }
        ss.push('\n');
        for vert_inputs in &self.vertex_inputs {
            let _ = writeln!(ss, "{}", vert_inputs.serialize());
        }
        ss.push('\n');
        for frag_outputs in &self.fragment_outputs {
            let _ = writeln!(ss, "{}", frag_outputs.serialize());
        }
        for frag_inputs in &self.fragment_inputs {
            let _ = writeln!(ss, "{}", frag_inputs.serialize());
        }
        ss.push('\n');
        for iface in &self.stage_interfaces {
            let _ = writeln!(ss, "{}", iface.serialize());
        }
        ss.push('\n');
        for res_table in &self.resource_tables {
            let _ = writeln!(ss, "GPU_SHADER_CREATE_INFO({})", res_table.name);
            if res_table.is_empty() {
                // Add unused define to avoid warning about unused expression.
                ss.push_str("DEFINE(\"EMPTY_CREATE_INFO\")\n");
            }
            for res in &res_table.items {
                let _ = writeln!(ss, "{}", res.serialize());
            }
            ss.push_str("GPU_SHADER_CREATE_END()\n");
        }
        ss.push('\n');
        for declaration in &self.create_infos_declarations {
            let _ = writeln!(ss, "{declaration}");
        }
        ss
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The expected text is the original's own (`tests/metadata_test.cc`, `Include`), which reaches it through
    /// the processor; here the dependencies are given directly.
    #[test]
    fn serialize_writes_the_originals_function() {
        let source = Source {
            dependencies: vec!["a.hh".to_owned(), "b.glsl".to_owned(), "d.hh".to_owned()],
            ..Default::default()
        };
        let expect = r#"static void test(GPUSource &source, GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {
  source.add_dependency("a.hh");
  source.add_dependency("b.glsl");
  source.add_dependency("d.hh");
  UNUSED_VARS(source, g_functions, g_formats);
}
"#;
        assert_eq!(expect, source.serialize("test"));
    }

    /// From the original's rules, by hand: methods before the rest, then namespaces in falling order, then lines.
    #[test]
    fn symbols_order_as_the_originals_less_than() {
        let symbol = |identifier: &str, name_space: &str, line: usize, is_method: bool| Symbol {
            identifier: identifier.to_owned(),
            name_space: name_space.to_owned(),
            definition_line: line,
            is_method,
            ..Default::default()
        };
        let method = symbol("m", "a", 9, true);
        let early = symbol("x", "b", 1, false);
        let late = symbol("x", "b", 2, false);
        let other = symbol("x", "a", 1, false);
        assert!(method.less(&early) && !early.less(&method));
        assert!(early.less(&late) && !late.less(&early));
        assert!(late.less(&other), "a greater namespace comes first");
        assert!(!early.less(&early));
        assert_eq!(early.order(&late), std::cmp::Ordering::Less);
    }

    /// The array form drops the brackets of `[N]`; a lone character leaves nothing, as `substr(1, npos)` does.
    #[test]
    fn push_constant_arrays_lose_their_brackets() {
        let mut res = ParsedResource {
            res_type: "push_constant".to_owned(),
            var_type: "float4".to_owned(),
            var_name: "colors".to_owned(),
            var_array: "[8]".to_owned(),
            ..Default::default()
        };
        assert_eq!(res.serialize(), "PUSH_CONSTANT_ARRAY(float4, colors, 8)");
        res.var_array = "[".to_owned();
        assert_eq!(res.serialize(), "PUSH_CONSTANT_ARRAY(float4, colors, )");
        res.var_array.clear();
        assert_eq!(res.serialize(), ".push_constant(Type::float4_t, \"colors\", 0)");
        assert_eq!(res.res_frequency, "PASS");
    }
}
