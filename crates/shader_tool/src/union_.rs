// SPDX-FileCopyrightText: 2024 Blender Authors
// SPDX-FileCopyrightText: 2026 RustBlender authors
//
// SPDX-License-Identifier: GPL-2.0-or-later
//
// Ported from source/blender/gpu/shader_tool/union.cc (v5.3.1).

//! Unions and bit fields.

use std::collections::HashMap;

use crate::ast::{ClassDecl, VarDecl};
use crate::intermediate::ParserException;
use crate::lexit::TokenType;
use crate::processor::{Parser, SourceProcessor};
use crate::scope::Scope;
use crate::token::Token;

/// A member of a structure or a union, as `lower_unions` lays them out. A builtin trivial type (e.g. uint, float3) is
/// a structure of one member without type and name.
#[derive(Clone, Debug, Default)]
struct Member {
    type_: String,
    name: String,
    offset: usize,
    size: usize,
    is_enum: bool,
}

impl Member {
    /// Return true for builtin trivial types (e.g. uint, float3).
    fn is_trivial(&self) -> bool {
        self.type_.is_empty()
    }

    /// The type and whether it is an enum, those of the union's member for a trivial type.
    fn accounted_type<'m>(&'m self, union_member: &'m Member) -> (&'m str, bool) {
        let member = if self.is_trivial() { union_member } else { self };
        (&member.type_, member.is_enum)
    }

    /// `member_from_float`.
    fn float_as_member(&self, union_member: &Member, access: &str) -> String {
        let (type_, is_enum) = self.accounted_type(union_member);
        if is_enum {
            format!("{}(floatBitsToUint({access}))", self.type_)
        } else if type_.starts_with("uint") {
            format!("floatBitsToUint({access})")
        } else if type_.starts_with("int") {
            format!("floatBitsToInt({access})")
        } else if type_ == "bool" {
            format!("floatBitsToInt({access}) != 0")
        } else {
            access.to_owned()
        }
    }

    /// `member_to_float`.
    fn member_as_float(&self, union_member: &Member, access: &str) -> String {
        let (type_, is_enum) = self.accounted_type(union_member);
        if is_enum {
            format!("uintBitsToFloat(uint({access}))")
        } else if type_.starts_with("uint") {
            format!("uintBitsToFloat({access})")
        } else if type_.starts_with("int") {
            format!("intBitsToFloat({access})")
        } else if type_ == "bool" {
            format!("intBitsToFloat(int({access}))")
        } else {
            access.to_owned()
        }
    }

    /// `union_data_access`: where the member lies in the union's floats.
    fn data_access(&self, union_size: usize) -> String {
        let offset = self.offset;
        let swizzle = match (self.size, offset % 16) {
            (12, _) => ".xyz",
            (8, 0) => ".xy",
            (8, _) => ".zw",
            // Special case if last member is a scalar.
            (4, 0) if union_size.wrapping_sub(offset) == 4 => "",
            (4, 0) => ".x",
            (4, 4) => ".y",
            (4, 8) => ".z",
            (4, 12) => ".w",
            _ => "",
        };
        format!(".data{}{swizzle}", offset / 16)
    }
}

/// Structure name to structure members.
struct StructMembers(HashMap<String, Vec<Member>>);

impl StructMembers {
    /// The builtin types.
    fn new() -> Self {
        let mut members = HashMap::new();
        for (size, types) in [
            (4, &["float", "bool32_t", "int", "uint", "string_t"][..]),
            (8, &["float2", "int2", "uint2"]),
            (12, &["packed_float3", "packed_int3", "packed_uint3"]),
            (16, &["float4", "int4", "uint4"]),
        ] {
            for type_ in types {
                members.insert((*type_).to_owned(), vec![Member { size, ..Default::default() }]);
            }
        }
        for (type_, rows) in [("float2x4", 2), ("float3x4", 3), ("float4x4", 4)] {
            let row = |i: usize| Member {
                type_: "float4".to_owned(),
                name: format!("[{i}]"),
                offset: i * 16,
                size: 16,
                is_enum: false,
            };
            members.insert(type_.to_owned(), (0..rows).map(row).collect());
        }
        StructMembers(members)
    }

    /// `type_size_get`: 0 for an unknown type.
    fn size(&self, type_: &str) -> usize {
        self.0.get(type_).map_or(0, |members| members.iter().map(|member| member.size).sum())
    }
}

/// Whether a structure's attributes hold `host_shared`: its size is known then.
fn is_struct_size_known(attributes: Scope<'_>) -> bool {
    let mut is_shared = false;
    if attributes.is_valid() {
        attributes.foreach_attribute(|attr, _| is_shared |= attr.str() == "host_shared");
    }
    is_shared
}

impl SourceProcessor {
    /// `lower_unions`.
    pub(crate) fn lower_unions(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Description of each union types.
        let mut union_members: HashMap<String, Vec<Member>> = HashMap::new();

        // First, lower anonymous unions into separate struct.
        parser.global_scope().foreach_struct(|struct_tok, attrs, struct_name, body| {
            let mut union_index = 0;
            body.foreach_match("o{..};", |t| {
                let union_name = format!("union{union_index}");
                let union_type = format!("{}_{union_name}", struct_name.str());

                // Parse members of the union for later use.
                let mut members: Vec<Member> = Vec::new();
                t[1].scope().foreach_declaration(|_, _, type_, _, name, array, _| {
                    if array.is_valid() {
                        self.report_error(name, "Arrays are not supported inside unions.");
                    }
                    members.push(Member {
                        type_: type_.str().to_owned(),
                        name: name.str().to_owned(),
                        is_enum: type_.prev() == TokenType::Enum,
                        ..Default::default()
                    });
                });

                let Some(first) = members.first() else {
                    self.report_error(t[0], "Empty union");
                    return;
                };

                let keyword = if attrs.contains_str("host_shared") { "struct " } else { "" };
                parser.insert_before(t.front(), &format!("{keyword}{union_type} {union_name};"));
                parser.erase((t.front(), t.back()));

                // Temporary storage (use first member, still valid since all members should have the same
                // size). The real storage can only be set once we know the size of the union, which we can
                // only know after lowering them as outside types.
                let type_decl =
                    format!("struct [[host_shared]] {union_type} {{\n  {} {};\n}};\n", first.type_, first.name);
                union_members.entry(union_type).or_insert(members);

                let before_struct = struct_tok.str_index_start().wrapping_sub(1);
                parser.insert_line_number(before_struct, t[0].line_number(), "");
                parser.insert_before(struct_tok, &type_decl);
                parser.insert_line_number(before_struct, struct_tok.line_number(), "");

                union_index += 1;
            });
        });
        parser.apply_mutations()?;

        // Map structure name to structure members.
        let mut struct_members = StructMembers::new();

        // Then populate struct members.
        parser.global_scope().foreach_struct(|_, attributes, struct_name, body| {
            if !is_struct_size_known(attributes) {
                return;
            }
            let mut members: Vec<Member> = Vec::new();
            let mut offset = 0;
            body.foreach_declaration(|_, _, type_, _, name, array, _| {
                // Assume size to be zero by default. It will create invalid size error later on.
                let array_size = if array.is_valid() { self.static_array_size(array, 0) } else { 1 };
                let is_enum = type_.prev() == TokenType::Enum;
                let size = if is_enum { 4 } else { struct_members.size(type_.str()) };

                for i in 0..array_size {
                    let index = if array.is_valid() { format!("[{i}]") } else { String::new() };
                    if size != 0 {
                        members.push(Member {
                            type_: type_.str().to_owned(),
                            name: format!(".{}{index}", name.str()),
                            offset,
                            size,
                            is_enum,
                        });
                    }
                    offset += size;
                }
            });
            struct_members.0.entry(struct_name.str().to_owned()).or_insert(members);
        });

        parser.global_scope().foreach_struct(|_, _, struct_name, body| {
            if union_members.contains_key(struct_name.str()) {
                self.replace_placeholder_member(parser, body, &struct_members);
                return;
            }

            body.foreach_declaration(|_, _, type_, _, name, _, _| {
                let Some(members) = union_members.get(type_.str()) else { return };
                for member in members {
                    let Some(structure) = struct_members.0.get(&member.type_) else {
                        self.report_error(
                            type_,
                            "Unknown union member type. Type must be defined in this file and decorated with \
                             [[host_shared]] attribute.",
                        );
                        return;
                    };
                    let mut structure = structure.clone();
                    // Flatten references to other structures, recursively.
                    while self.flatten_members(type_, &mut structure, &struct_members) {}

                    let end = body.back().prev();
                    let union_size = struct_members.size(type_.str());
                    for is_setter in [false, true] {
                        let accessor = self.union_accessor(type_, name, member, &structure, union_size, is_setter);
                        parser.insert_after(end, &accessor);
                    }
                }
            });
        });

        self.lower_union_setters(parser)
    }

    /// `replace_placeholder_member`: replace placeholder struct with a generic one, of float members.
    fn replace_placeholder_member(&self, parser: &Parser<'_>, body: Scope<'_>, struct_members: &StructMembers) {
        let size = struct_members.size(body.front().next().str());
        if size == 0 {
            self.report_error(
                body.front().next(),
                "Can't infer size of member. Type must be defined in this file and have the [[host_shared]] attribute.",
            );
        }
        for i in (0..size).step_by(16) {
            let data_type = match size - i {
                4 => "float",
                8 => "float2",
                12 => "float3",
                _ => "float4",
            };
            parser
                .insert_after(body.front().str_index_last_no_whitespace(), &format!("\n  {data_type} data{};", i / 16));
        }
        parser.erase((body.front().next(), body.back().prev()));
    }

    /// `create_getter` and `create_setter`: the accessor of one member of a union, for the structure that holds it.
    fn union_accessor(
        &self,
        // Tokens of the union declaration inside the struct.
        union_type_tok: Token<'_>,
        union_var_tok: Token<'_>,
        // Union member we are creating the accessor for.
        union_member: &Member,
        // Definition of the type of the accessed member.
        struct_members: &[Member],
        union_size: usize,
        is_setter: bool,
    ) -> String {
        if union_size == 0 {
            self.report_error(
                union_type_tok,
                "Can't infer size of member. Type must be defined in this file and have the [[host_shared]] attribute.",
            );
            return String::new();
        }
        // The original reads past the start for a structure without members.
        if struct_members.last().is_none_or(|last| last.offset + last.size != union_size) {
            self.report_error(union_type_tok, "union has members of different sizes");
            return String::new();
        }

        let Member { type_, name, .. } = union_member;
        let union_var = union_var_tok.str();
        // A trivial type has no name: the value itself.
        if is_setter {
            let mut text = format!("\nvoid {name}_set_({type_} value) {{\n");
            for member in struct_members {
                let access = format!("value{}", member.name);
                text += &format!(
                    "  this->{union_var}{} = {};\n",
                    member.data_access(union_size),
                    member.member_as_float(union_member, &access)
                );
            }
            text + "}\n"
        } else {
            // Declare return variable of the same type as the accessed member.
            let mut text = format!("\n{type_} {name}() const {{\n  {type_} val;\n");
            for member in struct_members {
                let access = format!("this_.{union_var}{}", member.data_access(union_size));
                text += &format!("  val{} = {};\n", member.name, member.float_as_member(union_member, &access));
            }
            text + "  return val;\n}\n"
        }
    }

    /// `flatten_members`: puts the members of nested structures in their place, one level. Whether there were any.
    fn flatten_members(&self, type_: Token<'_>, members: &mut Vec<Member>, struct_members: &StructMembers) -> bool {
        let mut dst: Vec<Member> = Vec::with_capacity(members.len());
        let mut expanded = false;
        for member in members.iter() {
            if member.is_trivial() || member.is_enum {
                dst.push(member.clone());
                continue;
            }
            let Some(nested_structure) = struct_members.0.get(&member.type_) else {
                self.report_error(
                    type_,
                    "Unknown type encountered while unwrapping union. Contained types must be defined in this file and \
                     decorated with [[host_shared]] attribute.",
                );
                continue;
            };
            for nested_member in nested_structure {
                if nested_member.is_trivial() || nested_member.is_enum {
                    dst.push(member.clone());
                } else {
                    expanded = true;
                    dst.push(Member {
                        name: format!("{}{}", member.name, nested_member.name),
                        offset: member.offset + nested_member.offset,
                        ..nested_member.clone()
                    });
                }
            }
        }
        *members = dst;
        expanded
    }

    /// `lower_union_accessor_templates`. As `lower_union_accessor_templates_ast`, on the tokens.
    pub(crate) fn lower_union_accessor_templates(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        parser.global_scope().foreach_struct(|_, _, _, body| {
            body.foreach_match("o{..};", |t| {
                t[1].scope().foreach_declaration(|_, _, type_, template_scope, name, _, _| {
                    if type_.str() != "union_t" {
                        self.report_error(
                            name,
                            "All union members must have their type wrapped using the union_t<T> template.",
                        );
                        parser.erase((type_, type_.find_next(TokenType::SemiColon)));
                        return;
                    }
                    // Remove the template but not the wrapped type.
                    parser.erase(type_);
                    if template_scope.is_valid() {
                        parser.erase(template_scope.front());
                        parser.erase(template_scope.back());
                    }
                });
            });
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_union_setters`.
    pub(crate) fn lower_union_setters(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Replace assignment pattern.
        // Example: `a.b() = c;` >  `a.b_set_(c);`
        // This pattern is currently only allowed for `union_t`.
        parser.global_scope().foreach_match("A()=", |t| {
            parser.insert_before(t[1], "_set_");
            parser.erase((t[2], t[3]));
            parser.insert_after(t[3].scope().back(), ")");
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_bitfield_setters`.
    pub(crate) fn lower_bitfield_setters(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        // Replace assignment pattern.
        // Example: `a.bitfieldExtract(1,2) = c;` >  `a.bitfieldInsert(c,1,2);`
        parser.global_scope().foreach_match("A(..)=", |t| {
            if t[0].str() != "bitfieldExtract" {
                return;
            }
            let assign = t[5].scope();
            let value = parser.substr(assign.front().next(), assign.back(), false);
            parser.replace(t[0], "bitfieldInsertAssign");
            parser.insert_after(t[1], &format!("{value}, "));
            parser.replace(assign, "");
        });
        parser.apply_mutations()?;
        Ok(())
    }

    /// `lower_union_accessor_templates_ast`.
    ///
    /// For safety reason, union members need to be declared with the union_t template.
    /// This avoid raw member access which we cannot emulate. Instead this forces the use of the `()`
    /// operator for accessing the members of the enum.
    ///
    /// Need to run before lower_unions.
    pub(crate) fn lower_union_accessor_templates_ast(&self, parser: &mut Parser<'_>) -> Result<(), ParserException> {
        for decl in parser.root().descendants_of_type::<ClassDecl>() {
            if !decl.is_union() {
                continue;
            }
            for var in decl.body().children_of_type::<VarDecl>() {
                let type_ = var.type_();
                let name = type_.identifier().name();
                if name.str() != "union_t" {
                    continue;
                }
                // Remove the template but not the wrapped type.
                parser.erase(*name);
                let param = type_.identifier().template_params();
                if param.is_valid() {
                    parser.erase(param.front());
                    parser.erase(param.back());
                }
            }
        }
        parser.apply_mutations()?;
        Ok(())
    }
}
