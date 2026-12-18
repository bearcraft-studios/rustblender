// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.
// SPDX-FileCopyrightText: 2002-2026 Blender Authors
// SPDX-FileCopyrightText: 2026 BlenderCraft authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/makesdna/intern/makesdna.cc (v5.3.1): the type table, struct sizes
// and the alignment rules, the renames of dna_rename_defs.h, and the SDNA blob (`DNAstr`) every
// saved file carries. Where the original writes C++ (`dna_verify.cc`, `dna_type_offsets.h`), this
// port writes Rust: one `#[repr(C)]` struct per DNA struct, with the same layout, checked at
// compile time as `dna_verify.cc` checks the C++ structs.

//! Making the SDNA and the Rust structs from the DNA headers.

use crate::parse::{self, ParsedMember, ParsedStruct};
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

/// Pointer size of the platforms we build for (the original's `sizeof(void *)`).
const NATIVE_POINTER: usize = 8;

/// An SDNA built-in or struct type (`TypeInfo`).
#[derive(Debug, Clone)]
pub struct TypeInfo {
    pub name: String,
    pub size_native: usize,
    pub size_32: usize,
    pub size_64: usize,
    pub align_32: usize,
    pub align_64: usize,
    pub is_struct: bool,
}

/// The unique SDNA types in order of first use (`TypeTable`).
#[derive(Debug, Clone, Default)]
pub struct TypeTable {
    pub types: Vec<TypeInfo>,
    index: HashMap<String, usize>,
}

impl TypeTable {
    fn add_builtin(&mut self, name: &str, size: usize) {
        self.index.insert(name.to_owned(), self.types.len());
        self.types.push(TypeInfo {
            name: name.to_owned(),
            size_native: size,
            size_32: size,
            size_64: size,
            align_32: size,
            align_64: size,
            is_struct: false,
        });
    }

    /// Adds a struct type unless a type of that name exists; sizes come later.
    fn add_struct(&mut self, name: &str) {
        if self.index.contains_key(name) {
            return;
        }
        self.index.insert(name.to_owned(), self.types.len());
        self.types.push(TypeInfo {
            name: name.to_owned(),
            size_native: 0,
            size_32: 0,
            size_64: 0,
            align_32: 0,
            align_64: 0,
            is_struct: true,
        });
    }

    #[must_use]
    pub fn lookup_index(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }

    #[must_use]
    pub fn lookup(&self, name: &str) -> Option<&TypeInfo> {
        self.types.get(self.lookup_index(name)?)
    }
}

/// `build_type_table`. The built-ins come first, in `eSDNA_Type` order.
fn build_type_table(structs: &[ParsedStruct]) -> TypeTable {
    let mut table = TypeTable::default();
    for (name, size) in [
        ("char", 1),
        ("uchar", 1),
        ("short", 2),
        ("ushort", 2),
        ("int", 4),
        // `long` isn't supported: place-holders keeping the `eSDNA_Type` numbers.
        ("long", 4),
        ("ulong", 4),
        ("float", 4),
        ("double", 8),
        ("int64_t", 8),
        ("uint64_t", 8),
        ("void", 0),
        ("int8_t", 1),
    ] {
        table.add_builtin(name, size);
    }
    // Raw, untyped bytes: SDNA struct 0.
    table.add_struct("raw_data");
    for st in structs {
        table.add_struct(&st.type_name);
        for m in &st.members {
            table.add_struct(&m.type_name);
        }
    }
    table
}

/// `cp[0] == '*' || cp[1] == '*'`: a pointer or a function pointer.
#[must_use]
pub fn is_pointer_name(name: &str) -> bool {
    let b = name.as_bytes();
    b.first() == Some(&b'*') || b.get(1) == Some(&b'*')
}

fn array_num_if_array(name: &str) -> usize {
    if name.ends_with(']') { crate::array_len(name) } else { 1 }
}

/// `member_size_native`.
fn member_size_native(member_type: &TypeInfo, m: &ParsedMember) -> usize {
    let n = array_num_if_array(&m.member_name);
    if is_pointer_name(&m.member_name) { NATIVE_POINTER * n } else { member_type.size_native * n }
}

/// `check_member_alignment`.
fn check_member_alignment(
    struct_name: &str,
    member_type: &TypeInfo,
    len: usize,
    align_override: usize,
    name: &str,
    detail: &str,
    errors: &mut Vec<String>,
) {
    let type_size = member_type.size_native;
    if align_override > 0 && !len.is_multiple_of(align_override) {
        errors.push(format!(
            "Align {align_override} error ({detail}) in struct: {struct_name} {name} (add {} padding bytes)",
            align_override - len % align_override
        ));
    }
    if !member_type.is_struct && type_size > 4 && !len.is_multiple_of(8) {
        errors
            .push(format!("Align 8 error ({detail}) in struct: {struct_name} {name} (add {} padding bytes)", len % 8));
    }
    if type_size > 3 && !len.is_multiple_of(4) {
        errors
            .push(format!("Align 4 error ({detail}) in struct: {struct_name} {name} (add {} padding bytes)", len % 4));
    }
    if type_size == 2 && !len.is_multiple_of(2) {
        errors
            .push(format!("Align 2 error ({detail}) in struct: {struct_name} {name} (add {} padding bytes)", len % 2));
    }
}

/// `compute_type_size_and_alignment`: every struct's size, in as many passes as nesting needs.
fn compute_type_size_and_alignment(table: &mut TypeTable, structs: &[ParsedStruct]) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let mut unknown = structs.len();
    while unknown > 0 {
        let last_unknown = unknown;
        unknown = 0;
        for st in structs {
            let Some(si) = table.lookup_index(&st.type_name) else { continue };
            if table.types.get(si).is_some_and(|t| t.size_native != 0) {
                continue;
            }
            let (mut size_native, mut size_32, mut size_64) = (0usize, 0usize, 0usize);
            let (mut max_align_32, mut max_align_64) = (0usize, 0usize);
            for m in &st.members {
                let Some(mt) = table.lookup(&m.type_name).cloned() else {
                    size_native = 0;
                    break;
                };
                let cp = m.member_name.as_str();
                if is_pointer_name(cp) {
                    let n = array_num_if_array(cp);
                    if n == 0 {
                        errors.push(format!("Zero array size found or could not parse {}: '{cp}'", st.type_name));
                    }
                    if !size_native.is_multiple_of(8) {
                        errors.push(format!("Align pointer error in struct (size_native 8): {} {cp}", st.type_name));
                    }
                    if !size_64.is_multiple_of(8) {
                        errors.push(format!("Align pointer error in struct (size_64 8): {} {cp}", st.type_name));
                    }
                    size_native += member_size_native(&mt, m);
                    size_32 += 4 * n;
                    size_64 += 8 * n;
                    max_align_32 = max_align_32.max(4);
                    max_align_64 = max_align_64.max(8);
                } else if cp.starts_with('[') {
                    errors.push(format!("Parse error in struct, invalid member name: {} {cp}", st.type_name));
                } else if mt.size_native != 0 {
                    let n = array_num_if_array(cp);
                    if n == 0 {
                        errors.push(format!("Zero array size found or could not parse {}: '{cp}'", st.type_name));
                    }
                    if mt.is_struct && !size_native.is_multiple_of(8) {
                        errors.push(format!(
                            "Align struct error: {}::{cp} (starts at {size_native} on the native platform; {size_native} % 8 = {} bytes)",
                            st.type_name,
                            size_native % 8
                        ));
                    }
                    check_member_alignment(&st.type_name, &mt, size_32, m.alignment, cp, "32 bit", &mut errors);
                    check_member_alignment(&st.type_name, &mt, size_64, m.alignment, cp, "64 bit", &mut errors);
                    size_native += member_size_native(&mt, m);
                    size_32 += n * mt.size_32;
                    size_64 += n * mt.size_64;
                    max_align_32 = max_align_32.max(mt.align_32).max(m.alignment);
                    max_align_64 = max_align_64.max(mt.align_64).max(m.alignment);
                } else {
                    size_native = 0;
                    break;
                }
            }
            if size_native == 0 {
                unknown += 1;
                continue;
            }
            if max_align_32 == 0 || max_align_64 == 0 {
                errors.push(format!("Zero alignment in struct: {}", st.type_name));
                continue;
            }
            if !size_32.is_multiple_of(max_align_32) {
                if size_64.is_multiple_of(max_align_64) && size_32 % max_align_32 == 4 {
                    errors.push(format!("Sizeerror in 32 bit struct: {} (add padding pointer)", st.type_name));
                } else {
                    errors.push(format!(
                        "Sizeerror in 32 bit struct: {} (add {} bytes)",
                        st.type_name,
                        max_align_32 - size_32 % max_align_32
                    ));
                }
            }
            if !size_64.is_multiple_of(max_align_64) {
                errors.push(format!(
                    "Sizeerror in 64 bit struct: {} (add {} bytes)",
                    st.type_name,
                    max_align_64 - size_64 % max_align_64
                ));
            }
            if !size_native.is_multiple_of(4) && !matches!(size_native, 1 | 2) {
                errors.push(format!("Sizeerror 4 in struct: {} (add {} bytes)", st.type_name, size_native % 4));
            }
            if size_native > i16::MAX as usize {
                errors.push(format!("Struct too big for SDNA: {} ({size_native} bytes)", st.type_name));
            }
            if let Some(t) = table.types.get_mut(si) {
                t.size_native = size_native;
                t.size_32 = size_32;
                t.size_64 = size_64;
                t.align_32 = max_align_32;
                t.align_64 = max_align_64;
            }
        }
        if unknown == last_unknown {
            break;
        }
    }
    if unknown > 0 {
        let names: Vec<&str> = structs
            .iter()
            .filter(|st| table.lookup(&st.type_name).is_some_and(|t| t.size_native == 0))
            .map(|st| st.type_name.as_str())
            .collect();
        errors.push(format!("ERROR: still {unknown} structs unknown: {}", names.join(", ")));
    }
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

/// The renames of `dna_rename_defs.h`: `DNA_STRUCT_RENAME(old, new)` and
/// `DNA_STRUCT_RENAME_MEMBER(new_struct, old, new)`, in file order.
#[derive(Debug, Clone, Default)]
pub struct RenameDefs {
    pub structs: Vec<(String, String)>,
    pub members: Vec<(String, String, String)>,
}

impl RenameDefs {
    /// Reads the macro calls of `dna_rename_defs.h` (comments ignored).
    #[must_use]
    pub fn parse(text: &str) -> RenameDefs {
        let mut defs = RenameDefs::default();
        let src = strip_comments(text);
        for line in src.lines() {
            let line = line.trim();
            let args = |prefix: &str| -> Option<Vec<String>> {
                let inner = line.strip_prefix(prefix)?.strip_prefix('(')?.strip_suffix(')')?;
                Some(inner.split(',').map(|a| a.trim().to_owned()).collect())
            };
            if let Some(a) = args("DNA_STRUCT_RENAME_MEMBER")
                && let [s, old, new] = a.as_slice()
            {
                defs.members.push((s.clone(), old.clone(), new.clone()));
            } else if let Some(a) = args("DNA_STRUCT_RENAME")
                && let [old, new] = a.as_slice()
            {
                defs.structs.push((old.clone(), new.clone()));
            }
        }
        defs
    }

    /// `DNA_rename_maps_alias_to_static`: (types alias to static, (static struct, alias member) to
    /// static member).
    #[must_use]
    pub fn alias_to_static(&self) -> (HashMap<String, String>, HashMap<(String, String), String>) {
        let types: HashMap<String, String> = self.structs.iter().map(|(old, new)| (new.clone(), old.clone())).collect();
        let members = self
            .members
            .iter()
            .map(|(s, old, new)| {
                let st = types.get(s).cloned().unwrap_or_else(|| s.clone());
                ((st, new.clone()), old.clone())
            })
            .collect();
        (types, members)
    }
}

/// Removes `/* */` and `//` comments.
fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("/*") {
            rest = r.find("*/").and_then(|e| r.get(e + 2..)).unwrap_or("");
        } else if let Some(r) = rest.strip_prefix("//") {
            rest = r.find('\n').and_then(|e| r.get(e..)).unwrap_or("");
        } else {
            let mut chars = rest.chars();
            if let Some(c) = chars.next() {
                out.push(c);
            }
            rest = chars.as_str();
        }
    }
    out
}

/// `apply_renames`: C++ names to the names stored in files.
fn apply_renames(structs: &mut [ParsedStruct], renames: &RenameDefs) -> Result<(), Vec<String>> {
    let (types, members) = renames.alias_to_static();
    let mut errors = Vec::new();
    for st in structs.iter_mut() {
        st.alias_type_name = st.type_name.clone();
        if let Some(s) = types.get(&st.type_name) {
            st.type_name = s.clone();
        }
        let mut unique = HashSet::new();
        for m in &mut st.members {
            m.alias_member_name = m.member_name.clone();
            m.alias_type_name = m.type_name.clone();
            if let Some(s) = types.get(&m.type_name) {
                m.type_name = s.clone();
            }
            let stripped = crate::member_id(&m.member_name).to_owned();
            if let Some(old) = members.get(&(st.type_name.clone(), stripped.clone()))
                && let Some(start) = m.member_name.find(stripped.as_str())
            {
                m.member_name.replace_range(start..start + stripped.len(), old);
            }
            let id = crate::member_id(&m.member_name).to_owned();
            if !unique.insert(id.clone()) {
                errors.push(format!(
                    "Error: duplicate name found '{}.{id}', likely cause is 'dna_rename_defs.h'",
                    st.alias_type_name
                ));
            }
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}

/// `write_sdna_blob`: the SDNA as every saved file stores it.
fn write_sdna_blob(table: &TypeTable, structs: &[ParsedStruct]) -> Vec<u8> {
    let mut names: Vec<&str> = Vec::new();
    let mut name_index: HashMap<&str, usize> = HashMap::new();
    for st in structs {
        for m in &st.members {
            if !name_index.contains_key(m.member_name.as_str()) {
                name_index.insert(m.member_name.as_str(), names.len());
                names.push(m.member_name.as_str());
            }
        }
    }
    let mut out = Vec::new();
    if names.is_empty() || structs.is_empty() {
        return out;
    }
    let pad4 = |out: &mut Vec<u8>| {
        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
    };
    let i16_of = |i: usize| i16::try_from(i).unwrap_or(-1).to_le_bytes();
    out.extend_from_slice(b"SDNANAME");
    out.extend_from_slice(&(names.len() as i32).to_le_bytes());
    for n in &names {
        out.extend_from_slice(n.as_bytes());
        out.push(0);
    }
    pad4(&mut out);
    out.extend_from_slice(b"TYPE");
    out.extend_from_slice(&(table.types.len() as i32).to_le_bytes());
    for t in &table.types {
        out.extend_from_slice(t.name.as_bytes());
        out.push(0);
    }
    pad4(&mut out);
    out.extend_from_slice(b"TLEN");
    for t in &table.types {
        out.extend_from_slice(&i16_of(t.size_native));
    }
    if table.types.len() % 2 == 1 {
        out.extend_from_slice(&[0, 0]);
    }
    out.extend_from_slice(b"STRC");
    out.extend_from_slice(&((1 + structs.len()) as i32).to_le_bytes());
    out.extend_from_slice(&i16_of(table.lookup_index("raw_data").unwrap_or(0)));
    out.extend_from_slice(&0i16.to_le_bytes());
    for st in structs {
        out.extend_from_slice(&i16_of(table.lookup_index(&st.type_name).unwrap_or(0)));
        out.extend_from_slice(&i16_of(st.members.len()));
        for m in &st.members {
            out.extend_from_slice(&i16_of(table.lookup_index(&m.type_name).unwrap_or(0)));
            out.extend_from_slice(&i16_of(name_index.get(m.member_name.as_str()).copied().unwrap_or(0)));
        }
    }
    out
}

/// The result of `make_structDNA`.
#[derive(Debug, Clone)]
pub struct StructDna {
    /// The SDNA blob (`DNAstr`).
    pub sdna: Vec<u8>,
    /// The structs, in SDNA order (struct `i` here is SDNA struct `i + 1`), with renames applied.
    pub structs: Vec<ParsedStruct>,
    pub table: TypeTable,
}

/// `make_structDNA`: parses the headers (name and text, in `SRC_DNA_INC` order), applies the
/// renames and computes the layout.
pub fn make_struct_dna(headers: &[(String, String)], rename_defs: &str) -> Result<StructDna, Vec<String>> {
    let mut structs = Vec::new();
    let mut enums = Vec::new();
    for (name, text) in headers {
        parse::parse_header(text, name, &mut structs, &mut enums).map_err(|e| vec![e.0])?;
    }
    parse::substitute_cpp_types(&mut structs, &enums).map_err(|e| vec![e.0])?;
    apply_renames(&mut structs, &RenameDefs::parse(rename_defs))?;
    let mut table = build_type_table(&structs);
    compute_type_size_and_alignment(&mut table, &structs)?;
    let sdna = write_sdna_blob(&table, &structs);
    Ok(StructDna { sdna, structs, table })
}

/// The header list of `SRC_DNA_INC` in `source/blender/CMakeLists.txt` (file names only).
#[must_use]
pub fn dna_header_list(cmake_lists: &str) -> Vec<String> {
    let Some(start) = cmake_lists.find("set(SRC_DNA_INC") else { return Vec::new() };
    let body = cmake_lists.get(start..).unwrap_or("");
    let body = body.get(..body.find(')').unwrap_or(body.len())).unwrap_or("");
    body.lines()
        .skip(1)
        .filter_map(|l| {
            let l = l.trim();
            l.ends_with(".h").then(|| l.rsplit('/').next().unwrap_or(l).to_owned())
        })
        .collect()
}

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "dyn", "else", "enum", "extern", "false", "fn", "for", "if",
    "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct", "trait",
    "true", "type", "unsafe", "use", "where", "while", "abstract", "become", "box", "do", "final", "gen", "macro",
    "override", "priv", "try", "typeof", "unsized", "virtual", "yield",
];

/// A C identifier as a Rust identifier.
fn rust_ident(name: &str) -> String {
    match name {
        "self" | "Self" | "super" | "crate" | "_" => format!("{name}_"),
        n if RUST_KEYWORDS.contains(&n) => format!("r#{n}"),
        n => n.to_owned(),
    }
}

/// The `[N]` sizes of a member name, outermost first.
fn array_dims(name: &str) -> Vec<usize> {
    let mut dims = Vec::new();
    let mut rest = name;
    while let Some(open) = rest.find('[') {
        let after = rest.get(open + 1..).unwrap_or("");
        let Some(close) = after.find(']') else { break };
        dims.push(after.get(..close).and_then(|s| s.trim().parse().ok()).unwrap_or(0));
        rest = after.get(close + 1..).unwrap_or("");
    }
    dims
}

/// The Rust type of a member.
fn rust_type(m: &ParsedMember, struct_alias: &HashMap<&str, &str>) -> String {
    let name = m.alias_member_name.as_str();
    let mut dims = if name.ends_with(']') { array_dims(name) } else { Vec::new() };
    let mut base = if is_pointer_name(name) {
        "Ptr".to_owned()
    } else if m.alignment > 4 && m.cpp_vector_type.is_some() {
        // Over-aligned matrices keep their alignment through a wrapper.
        let t = m.cpp_vector_type.clone().unwrap_or_default();
        let added = if t.ends_with("x2") || t.ends_with("x4") || t.ends_with("x3") { 2 } else { 1 };
        dims.truncate(dims.len().saturating_sub(added));
        t
    } else {
        match m.code_type_name.as_str() {
            "char" if !dims.is_empty() => "u8".to_owned(),
            "char" | "int8_t" => "i8".to_owned(),
            "uchar" | "uint8_t" => "u8".to_owned(),
            "short" | "int16_t" => "i16".to_owned(),
            "ushort" | "uint16_t" => "u16".to_owned(),
            "int" | "int32_t" => "i32".to_owned(),
            "uint32_t" => "u32".to_owned(),
            "float" => "f32".to_owned(),
            "double" => "f64".to_owned(),
            "int64_t" => "i64".to_owned(),
            "uint64_t" => "u64".to_owned(),
            other => {
                let alias = struct_alias.get(m.type_name.as_str()).copied().unwrap_or(other);
                rust_ident(alias)
            }
        }
    };
    for d in dims.iter().rev() {
        base = format!("[{base}; {d}]");
    }
    base
}

/// The Rust source of the DNA structs: one `#[repr(C)]` struct each, with compile-time checks of
/// every size and member offset against the layout computed here (`dna_verify.cc`).
#[must_use]
pub fn emit_rust(dna: &StructDna, source_tag: &str) -> String {
    let struct_alias: HashMap<&str, &str> =
        dna.structs.iter().map(|s| (s.type_name.as_str(), s.alias_type_name.as_str())).collect();
    let mut o = String::new();
    let _ = writeln!(
        o,
        "// SPDX-FileCopyrightText: 2001-2002 NaN Holding BV. All rights reserved.\n\
         // SPDX-FileCopyrightText: 2002-2026 Blender Authors\n\
         // SPDX-FileCopyrightText: 2026 BlenderCraft authors\n\
         //\n\
         // SPDX-License-Identifier: GPL-2.0-or-later\n\
         //\n\
         // Generated by `makesdna` (crates/makesdna, a port of source/blender/makesdna/intern/makesdna.cc)\n\
         // from source/blender/makesdna/DNA_*.h of {source_tag}. Do not edit; run the generator again.\n\
         \n\
         //! Every DNA struct, in SDNA order, with the layout files are written in (64-bit).\n\
         \n\
         use crate::{{DnaStruct, Ptr}};\n\
         #[allow(unused_imports)]\n\
         use crate::{{float2x2, float4x4}};\n\
         use bytemuck::{{Pod, Zeroable}};\n"
    );
    let _ = writeln!(o, "/// The structs' C++ names, in SDNA order (index `i` is SDNA struct `i + 1`).");
    let _ = writeln!(o, "pub const STRUCT_NAMES: [&str; {}] = [", dna.structs.len());
    for st in &dna.structs {
        let _ = writeln!(o, "    {:?},", st.alias_type_name);
    }
    let _ = writeln!(o, "];\n");
    for (i, st) in dna.structs.iter().enumerate() {
        let size = dna.table.lookup(&st.type_name).map_or(0, |t| t.size_native);
        let ident = rust_ident(&st.alias_type_name);
        let stored = if st.type_name == st.alias_type_name {
            String::new()
        } else {
            format!(" Stored in files as `{}`.", st.type_name)
        };
        let _ =
            writeln!(o, "/// `{}` ({}), SDNA struct {}, {size} bytes.{stored}", st.alias_type_name, st.header, i + 1);
        let _ = writeln!(o, "#[repr(C)]\n#[derive(Clone, Copy, Pod, Zeroable)]\npub struct {ident} {{");
        for m in &st.members {
            let id = crate::member_id(&m.alias_member_name);
            let static_id = crate::member_id(&m.member_name);
            let mut doc = Vec::new();
            if is_pointer_name(&m.alias_member_name) {
                doc.push(format!("`{} {}`", m.alias_type_name, m.alias_member_name));
            }
            if let Some(e) = &m.list_element {
                doc.push(format!("`ListBase` of `{e}`"));
            }
            if static_id != id {
                doc.push(format!("stored in files as `{static_id}`"));
            }
            if !doc.is_empty() {
                let _ = writeln!(o, "    /// {}", doc.join("; "));
            }
            let _ = writeln!(o, "    pub {}: {},", rust_ident(id), rust_type(m, &struct_alias));
        }
        let _ = writeln!(o, "}}");
        let _ = writeln!(
            o,
            "impl DnaStruct for {ident} {{\n    const SDNA_INDEX: usize = {};\n    const NAME: &'static str = {:?};\n}}",
            i + 1,
            st.type_name
        );
        let _ = writeln!(o, "const _: () = assert!(core::mem::size_of::<{ident}>() == {size});");
        let mut offset = 0usize;
        for m in &st.members {
            let id = rust_ident(crate::member_id(&m.alias_member_name));
            let _ = writeln!(o, "const _: () = assert!(core::mem::offset_of!({ident}, {id}) == {offset});");
            let mt_size = dna.table.lookup(&m.type_name).map_or(0, |t| t.size_native);
            let n = array_num_if_array(&m.member_name);
            offset += if is_pointer_name(&m.member_name) { NATIVE_POINTER * n } else { mt_size * n };
        }
        let _ = writeln!(o);
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTBASE: &str = "struct ListBase { void *first, *last; };";

    #[test]
    fn builds_a_small_sdna() {
        let headers = vec![
            ("DNA_listBase.h".to_owned(), LISTBASE.to_owned()),
            (
                "DNA_test_types.h".to_owned(),
                "struct Light { int flag; float energy_new; ListBase list; char name[6]; char _pad[2]; };".to_owned(),
            ),
        ];
        let renames = "DNA_STRUCT_RENAME(Lamp, Light)\nDNA_STRUCT_RENAME_MEMBER(Light, energy, energy_new)\n";
        let dna = make_struct_dna(&headers, renames).unwrap();
        // The renamed struct and member carry their stored names.
        assert_eq!(dna.structs[1].type_name, "Lamp");
        assert_eq!(dna.structs[1].alias_type_name, "Light");
        assert_eq!(dna.structs[1].members[1].member_name, "energy");
        assert_eq!(dna.table.lookup("Lamp").unwrap().size_native, 32);
        // The blob reads back with the decoder used for files.
        let sdna = crate::Sdna::parse(&dna.sdna, 8).unwrap();
        assert_eq!(sdna.structs.len(), 3, "raw_data, ListBase, Lamp");
        let lamp = sdna.struct_by_name("Lamp").unwrap();
        assert_eq!(lamp.size, 32);
        assert_eq!(lamp.member("energy").unwrap().offset, 4);
        assert_eq!(lamp.member("name").unwrap().offset, 24);
        let rust = emit_rust(&dna, "test");
        assert!(rust.contains("pub struct Light {"));
        assert!(rust.contains("pub energy_new: f32,"));
        assert!(rust.contains("pub name: [u8; 6],"));
        assert!(rust.contains("pub first: Ptr,"));
        assert!(rust.contains("offset_of!(Light, list) == 8"));
    }

    #[test]
    fn reports_misaligned_members() {
        let headers = vec![
            ("a.h".to_owned(), LISTBASE.to_owned()),
            ("b.h".to_owned(), "struct Bad { char c; int i; char _pad[3]; };".to_owned()),
        ];
        let err = make_struct_dna(&headers, "").unwrap_err();
        assert!(err.iter().any(|e| e.contains("Align 4 error")), "{err:?}");
    }

    #[test]
    fn reads_the_header_list_from_cmake() {
        let cm =
            "set(SRC_DNA_INC\n  ${CMAKE_CURRENT_SOURCE_DIR}/makesdna/DNA_ID.h\n  ${X}/makesdna/DNA_mesh_types.h\n)\n";
        assert_eq!(dna_header_list(cm), vec!["DNA_ID.h".to_owned(), "DNA_mesh_types.h".to_owned()]);
    }
}
